// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/minor-gc-unittest.cc

use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::visitor::CustomWeakCallbackMethod;
use crate::lib::set::SetVoid;
use crate::lib::source_location::source_location_impl;
use crate::opaque::StrongMemberTag;
use crate::src::heap::cppgc_internal::heap;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{AssertHelper, Test, TestInfo};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl, TypeParameterizedTest,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
#[cfg(feature = "unittests")]
use crate::include::cppgc::allocation::make_garbage_collected_ref_in_construction_with_young_ref;
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrMinorGCTestAgeTableIsResetTest,
    UniquePtrMinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest,
    UniquePtrMinorGCTestReexecuteCustomCallbackTest, UniquePtrMinorGCTestRememberedSetInvalidationOnShrinkTest,
    UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest,
    UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest,
    UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest,
    UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest,
    UniquePtrMinorGCTestRevisitNestedInConstructionObjectsTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::heap::cppgc::minor_gc_unittest::{
    NUM_OBJECTS, NestedInConstructionWithYoungRef, run_gc_and_expect_objects_promoted_with,
    run_gc_and_expect_objects_promoted_without,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_107_VALUE, SOURCE_LOCATION_IMPL_110_VALUE, SOURCE_LOCATION_IMPL_197_VALUE,
    SOURCE_LOCATION_IMPL_300_VALUE, SOURCE_LOCATION_IMPL_302_VALUE, SOURCE_LOCATION_IMPL_303_VALUE,
    SOURCE_LOCATION_IMPL_417_VALUE, SOURCE_LOCATION_IMPL_426_VALUE,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_age_table_age;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_minor_gc_test;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_4;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::generate_names;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::GtestTypeParamsMinorGCTestForType;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::allocation;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::allocation::{
    AdditionalBytes, AllocationDispatcher, CanContainMixins, Construct_2, make_garbage_collected,
    make_garbage_collected_5, make_garbage_collected_allocation_handle, make_garbage_collected_allocation_handle_2,
    make_garbage_collected_with_additional_bytes_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::explicit_management::{free_unreferenced_object, resize};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::garbage_collected::GarbageCollected;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::heap::Heap;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::heap_consistency::{HeapConsistency, NoGarbageCollectionScope};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::heap_handle::HeapHandle;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, AgeTableAge, CagedHeapLocalData};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::finalizer_trait::DynDestroy;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::gc_info::{GCInfoTrait, GcInfo};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::write_barrier::{WriteBarrierParams, WriteBarrierType};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::trace_trait::{GetTraceDescriptor, Trace, TraceTraitBase, TraceTraitImpl};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::visitor::Visitor;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_source_location::SourceLocation;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::includes;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::less;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, make_unique};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::set::SetHeapObjectHeader;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::source_location::source_location;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::__tree_node;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::__lazy_synth_three_way_comparator_2;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode, SlotCallbackResult};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::globals::AccessMode;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_visitor::{HeapVisitor, VisitLargePage, VisitNormalPage};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{EqHelper, TestSetupShouldBeSpelledSetUp};

pub unsafe fn is_heap_object_young(obj: *mut rt::c_void) -> bool {
    HeapObjectHeader::is_young(HeapObjectHeader::from_object_mut(obj))
}

pub unsafe fn is_heap_object_old(obj: *mut rt::c_void) -> bool { !is_heap_object_young(obj) }

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCedBase {
    pub vptr: *const rt::Table,
    pub next: BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

#[cfg(feature = "unittests")]
impl SimpleGCedBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: rt::table!(SIMPLE_G_CED_BASE_VTABLE),
            next: <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(SIMPLE_G_CED_BASE_VTABLE);
        *DESTRUCTED_OBJECTS.p() = (*DESTRUCTED_OBJECTS.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) { Visitor::trace::<Self>(v, &raw const (*this).next); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCedBaseVtable {
    pub destroy: unsafe fn(*mut SimpleGCedBase),
    pub delete: unsafe fn(*mut SimpleGCedBase),
    pub trace: unsafe fn(*const SimpleGCedBase, *mut Visitor),
}

#[cfg(feature = "unittests")]
pub static SIMPLE_G_CED_BASE_VTABLE: rt::Const<(rt::VTable<SimpleGCedBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimpleGCedBaseVtable {
        destroy: SimpleGCedBase::destroy,
        delete: |p0| unsafe {
            SimpleGCedBase::destroy(p0);
            GarbageCollected::<SimpleGCedBase>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: SimpleGCedBase::trace,
    },
},));

pub static DESTRUCTED_OBJECTS: rt::Global<usize> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCed<const SIZE: usize> {
    pub vptr: *const rt::Table,
    pub next: BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub array: [i8; SIZE],
}

#[cfg(feature = "unittests")]
pub type Large = SimpleGCed<131072>;

#[cfg(feature = "unittests")]
impl<const SIZE: usize> SimpleGCed<SIZE> {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const SimpleGCedVtable<SIZE>)).destroy)(this) }
}

#[cfg(feature = "unittests")]
pub type Small = SimpleGCed<64>;

#[cfg(feature = "unittests")]
rt::forward!(Large as Construct_2: construct(this: *mut Self) = Self::construct);

#[cfg(feature = "unittests")]
impl<const SIZE: usize> DynDestroy for SimpleGCed<SIZE> {
    #[inline(always)]
    unsafe fn dyn_destroy(this: *mut Self) { SimpleGCed::<SIZE>::dyn_destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(SimpleGCed<16> as allocation::New: new() -> Self = SimpleGCed::<16>::new);
#[cfg(feature = "unittests")]
rt::forward!(Small as allocation::New: new() -> Self = Self::new);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCedVtable<const SIZE: usize> {
    pub destroy: unsafe fn(*mut SimpleGCed<SIZE>),
    pub delete: unsafe fn(*mut SimpleGCed<SIZE>),
    pub trace: unsafe fn(*const SimpleGCed<SIZE>, *mut Visitor),
}

#[cfg(feature = "unittests")]
pub type LargeVtable = SimpleGCedVtable<131072>;

#[cfg(feature = "unittests")]
pub type SmallVtable = SimpleGCedVtable<64>;

#[cfg(feature = "unittests")]
pub unsafe fn expect_page_young(page: *mut BasePage) {
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(BasePage::contains_young_objects(page)),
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
                    string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                    65,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"page.contains_young_objects()".as_ptr(),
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
    let age_table = &raw mut (*CagedHeapLocalData::get()).age_table;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<AgeTableAge, AgeTableAge>(&raw mut gtest_ar, c"AgeTable::Age::kYoung".as_ptr(), c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))".as_ptr(), &AgeTableAge::Young, &AgeTable::get_age_for_range(age_table, CagedHeap::offset_from_address(BasePage::payload_start_mut(page) as *const rt::c_void), CagedHeap::offset_from_address(BasePage::payload_end_mut(page) as *const rt::c_void)));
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
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    70,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn expect_page_mixed(page: *mut BasePage) {
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(BasePage::contains_young_objects(page)),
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
                    string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                    74,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"page.contains_young_objects()".as_ptr(),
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
    let age_table = &raw mut (*CagedHeapLocalData::get()).age_table;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<AgeTableAge, AgeTableAge>(&raw mut gtest_ar, c"AgeTable::Age::kMixed".as_ptr(), c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))".as_ptr(), &AgeTableAge::Mixed, &AgeTable::get_age_for_range(age_table, CagedHeap::offset_from_address(BasePage::payload_start_mut(page) as *const rt::c_void), CagedHeap::offset_from_address(BasePage::payload_end_mut(page) as *const rt::c_void)));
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
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    79,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn expect_page_old(page: *mut BasePage) {
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(BasePage::contains_young_objects(page)),
                expected_result: false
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
                    string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                    83,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"page.contains_young_objects()".as_ptr(),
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
    let age_table = &raw mut (*CagedHeapLocalData::get()).age_table;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<AgeTableAge, AgeTableAge>(&raw mut gtest_ar, c"AgeTable::Age::kOld".as_ptr(), c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))".as_ptr(), &AgeTableAge::Old, &AgeTable::get_age_for_range(age_table, CagedHeap::offset_from_address(BasePage::payload_start_mut(page) as *const rt::c_void), CagedHeap::offset_from_address(BasePage::payload_end_mut(page) as *const rt::c_void)));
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
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    88,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetExtractor {
    pub slots: SetVoid,
}

impl RememberedSetExtractor {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { SetVoid::construct(&raw mut (*this).slots); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SetVoid::destroy(&raw mut (*this).slots); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn extract(ret: *mut SetVoid, heap: *mut Heap) {
        rt::object!(extractor = Self::construct());
        HeapVisitor::<Self>::traverse(
            extractor as *mut HeapVisitor<Self>,
            HeapBase::raw_heap_mut(heap::Heap::from_mut(heap) as *mut HeapBase),
        );
        SetVoid::construct_move(ret, &raw mut (*extractor).slots);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn visit_page(this: *mut Self, page: *mut BasePage) {
        let slot_set = BasePage::slot_set(page);
        if slot_set.is_null() {
            return;
        }
        let page_start = page as usize;
        let buckets_size = BasicSlotSet::<4>::buckets_for_size(BasePage::allocated_size(page));
        BasicSlotSet::<4>::iterate::<
            { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            { BasicSlotSetAccessMode::ATOMIC as u8 },
        >(
            slot_set as *mut BasicSlotSet<4>,
            page_start,
            0,
            buckets_size,
            move |slot: usize| -> SlotCallbackResult {
                SetVoid::insert_void(&raw mut (*this).slots, &mut (slot as *mut rt::c_void));
                SlotCallbackResult::KEEP_SLOT
            },
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        Self::visit_page(this, page as *mut BasePage);
        true
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        Self::visit_page(this, page as *mut BasePage);
        true
    }
}

impl rt::Destroy for RememberedSetExtractor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RememberedSetExtractor) { RememberedSetExtractor::destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(RememberedSetExtractor as VisitNormalPage: visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool = Self::visit_normal_page);
#[cfg(feature = "unittests")]
rt::forward!(RememberedSetExtractor as VisitLargePage: visit_large_page(this: *mut Self, page: *mut LargePage) -> bool = Self::visit_large_page);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest {
    pub base: TestWithHeap,
}

#[cfg(feature = "unittests")]
impl MinorGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(MINOR_GC_TEST_VTABLE);
        // Enable young generation flag and run GC. After the first run the heap
        // will enable minor GC.
        heap::Heap::enable_generational_gc(heap::Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap)));
        Self::collect_major(this);
        *DESTRUCTED_OBJECTS.p() = 0;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(MINOR_GC_TEST_VTABLE);
        HeapBase::terminate(heap::Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase);
        TestWithHeap::destroy(this as *mut TestWithHeap);
    }

    #[inline]
    pub unsafe fn destructed_objects() -> usize { *DESTRUCTED_OBJECTS.p() }

    #[inline]
    pub unsafe fn collect_minor(this: *mut Self) {
        heap::Heap::collect_garbage(
            heap::Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap)),
            GCConfig::minor_precise_atomic_config(),
        );
    }

    #[inline]
    pub unsafe fn collect_minor_with_stack(this: *mut Self) {
        heap::Heap::collect_garbage(
            heap::Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap)),
            GCConfig::minor_conservative_atomic_config(),
        );
    }

    #[inline]
    pub unsafe fn collect_major(this: *mut Self) {
        heap::Heap::collect_garbage(
            heap::Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap)),
            GCConfig::precise_atomic_config(),
        );
    }

    #[inline]
    pub unsafe fn collect_major_with_stack(this: *mut Self) {
        heap::Heap::collect_garbage(
            heap::Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap)),
            GCConfig::conservative_atomic_config(),
        );
    }

    #[inline]
    pub unsafe fn remembered_source_objects(this: *const Self) -> *const SetHeapObjectHeader {
        &raw const (*HeapBase::remembered_set(
            heap::Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase,
        ))
        .remembered_source_objects
    }

    #[inline]
    pub unsafe fn remembered_in_construction_objects(this: *const Self) -> *const SetHeapObjectHeader {
        &raw const (*HeapBase::remembered_set(
            heap::Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase,
        ))
        .remembered_in_construction_objects
        .previous
    }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_VTABLE: rt::Const<(rt::VTable<MinorGCTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestVtable {
        destroy: MinorGCTest::destroy,
        delete: |p0| unsafe {
            MinorGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType<SmallOrLarge> {
    pub base: MinorGCTest,
    pub _of: std::marker::PhantomData<SmallOrLarge>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeVtable<SmallOrLarge> {
    pub destroy: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub delete: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub set_up: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub tear_down: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub test_body: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub setup: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<SmallOrLarge>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GCType {
    Minor,
    Major,
}

#[cfg(feature = "unittests")]
pub unsafe fn run_gc_and_expect_objects_promoted<const N: usize>(
    test: *mut MinorGCTest,
    args: *mut SimpleGCed<N>,
    args_2: *mut SimpleGCed<N>,
    args_3: *mut SimpleGCed<N>,
    args_4: *mut SimpleGCed<N>,
) {
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(
                    is_heap_object_young(args as *mut rt::c_void)
                        && (is_heap_object_young(args_2 as *mut rt::c_void)
                            && (is_heap_object_young(args_3 as *mut rt::c_void)
                                && is_heap_object_young(args_4 as *mut rt::c_void)))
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
                    string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                    201,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectYoung(args) && ...)".as_ptr(),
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
    MinorGCTest::collect_minor(test);
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(
                    is_heap_object_old(args as *mut rt::c_void)
                        && (is_heap_object_old(args_2 as *mut rt::c_void)
                            && (is_heap_object_old(args_3 as *mut rt::c_void)
                                && is_heap_object_old(args_4 as *mut rt::c_void)))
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
                    string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                    215,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectOld(args) && ...)".as_ptr(),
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectRememberedSlotsAdded {
    pub test: *const MinorGCTest,
    pub slots_expected_to_be_remembered: SetVoid,
    pub initial_slots: SetVoid,
}

#[cfg(feature = "unittests")]
impl ExpectRememberedSlotsAdded {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        test: *const MinorGCTest,
        slots_expected_to_be_remembered: initializer_list<*mut rt::c_void>,
    ) {
        (*this).test = test;
        SetVoid::construct_with_il(
            &raw mut (*this).slots_expected_to_be_remembered,
            slots_expected_to_be_remembered,
            rt::zeroed!(less<*mut rt::c_void>),
        );
        RememberedSetExtractor::extract(
            &raw mut (*this).initial_slots,
            TestWithHeap::get_heap(test as *const TestWithHeap),
        );
        // Check that the remembered set doesn't contain specified slots.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(includes::<*mut rt::c_void>(
                        SetVoid::begin_mut(&raw mut (*this).initial_slots),
                        SetVoid::end_mut(&raw mut (*this).initial_slots),
                        SetVoid::begin_mut(&raw mut (*this).slots_expected_to_be_remembered),
                        SetVoid::end_mut(&raw mut (*this).slots_expected_to_be_remembered)
                    )),
                    expected_result: false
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
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        228,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"std::includes(initial_slots_.begin(), initial_slots_.end(), slots_expected_to_be_remembered_.begin(), slots_expected_to_be_remembered_.end())".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            let mut current_slots = rt::room!(SetVoid);
            RememberedSetExtractor::extract(
                &raw mut current_slots,
                TestWithHeap::get_heap((*this).test as *const TestWithHeap),
            );
            let _current_slots = rt::guard(&raw mut current_slots);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"initial_slots_.size() + slots_expected_to_be_remembered_.size()".as_ptr(),
                    c"current_slots.size()".as_ptr(),
                    &SetVoid::size(&raw const (*this).initial_slots)
                        .wrapping_add(SetVoid::size(&raw const (*this).slots_expected_to_be_remembered)),
                    &SetVoid::size(&raw const current_slots),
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            234,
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
                        assertion_result: AssertionResult::from_bool(includes::<*mut rt::c_void>(
                            SetVoid::begin(&raw const current_slots),
                            SetVoid::end(&raw const current_slots),
                            SetVoid::begin_mut(&raw mut (*this).slots_expected_to_be_remembered),
                            SetVoid::end_mut(&raw mut (*this).slots_expected_to_be_remembered)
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
                            string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                            237,
                            string::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"std::includes(current_slots.begin(), current_slots.end(), slots_expected_to_be_remembered_.begin(), slots_expected_to_be_remembered_.end())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        SetVoid::destroy(&raw mut (*this).initial_slots);
        SetVoid::destroy(&raw mut (*this).slots_expected_to_be_remembered);
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for ExpectRememberedSlotsAdded {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectRememberedSlotsAdded) { ExpectRememberedSlotsAdded::destroy(this) }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectRememberedSlotsRemoved {
    pub test: *const MinorGCTest,
    pub slots_expected_to_be_removed: SetVoid,
    pub initial_slots: SetVoid,
}

#[cfg(feature = "unittests")]
impl ExpectRememberedSlotsRemoved {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        test: *const MinorGCTest,
        slots_expected_to_be_removed: initializer_list<*mut rt::c_void>,
    ) {
        (*this).test = test;
        SetVoid::construct_with_il(
            &raw mut (*this).slots_expected_to_be_removed,
            slots_expected_to_be_removed,
            rt::zeroed!(less<*mut rt::c_void>),
        );
        RememberedSetExtractor::extract(
            &raw mut (*this).initial_slots,
            TestWithHeap::get_heap(test as *const TestWithHeap),
        );
        // Check that the remembered set does contain specified slots to be removed.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(includes::<*mut rt::c_void>(
                        SetVoid::begin_mut(&raw mut (*this).initial_slots),
                        SetVoid::end_mut(&raw mut (*this).initial_slots),
                        SetVoid::begin_mut(&raw mut (*this).slots_expected_to_be_removed),
                        SetVoid::end_mut(&raw mut (*this).slots_expected_to_be_removed)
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
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        257,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"std::includes(initial_slots_.begin(), initial_slots_.end(), slots_expected_to_be_removed_.begin(), slots_expected_to_be_removed_.end())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            let mut current_slots = rt::room!(SetVoid);
            RememberedSetExtractor::extract(
                &raw mut current_slots,
                TestWithHeap::get_heap((*this).test as *const TestWithHeap),
            );
            let _current_slots = rt::guard(&raw mut current_slots);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"initial_slots_.size() - slots_expected_to_be_removed_.size()".as_ptr(),
                    c"current_slots.size()".as_ptr(),
                    &SetVoid::size(&raw const (*this).initial_slots)
                        .wrapping_sub(SetVoid::size(&raw const (*this).slots_expected_to_be_removed)),
                    &SetVoid::size(&raw const current_slots),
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            263,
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
                        assertion_result: AssertionResult::from_bool(includes::<*mut rt::c_void>(
                            SetVoid::begin(&raw const current_slots),
                            SetVoid::end(&raw const current_slots),
                            SetVoid::begin_mut(&raw mut (*this).slots_expected_to_be_removed),
                            SetVoid::end_mut(&raw mut (*this).slots_expected_to_be_removed)
                        )),
                        expected_result: false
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
                            string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                            266,
                            string::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"std::includes(current_slots.begin(), current_slots.end(), slots_expected_to_be_removed_.begin(), slots_expected_to_be_removed_.end())".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        SetVoid::destroy(&raw mut (*this).initial_slots);
        SetVoid::destroy(&raw mut (*this).slots_expected_to_be_removed);
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for ExpectRememberedSlotsRemoved {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectRememberedSlotsRemoved) { ExpectRememberedSlotsRemoved::destroy(this) }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectNoRememberedSlotsAdded {
    pub test: *const MinorGCTest,
    pub initial_remembered_slots: SetVoid,
}

#[cfg(feature = "unittests")]
impl ExpectNoRememberedSlotsAdded {
    #[inline]
    pub unsafe fn construct(this: *mut Self, test: *const MinorGCTest) {
        (*this).test = test;
        RememberedSetExtractor::extract(
            &raw mut (*this).initial_remembered_slots,
            TestWithHeap::get_heap(test as *const TestWithHeap),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, SetVoid);
                EqHelper::compare_3::<
                    SetVoid,
                    *mut rt::c_void,
                    less<*mut rt::c_void>,
                    __tree_node<*mut rt::c_void, *mut rt::c_void>,
                >(
                    &raw mut gtest_ar,
                    c"initial_remembered_slots_".as_ptr(),
                    c"RememberedSetExtractor::Extract(test_.GetHeap())".as_ptr(),
                    &raw const (*this).initial_remembered_slots,
                    {
                        RememberedSetExtractor::extract(
                            t.p(),
                            TestWithHeap::get_heap((*this).test as *const TestWithHeap),
                        );
                        t.live()
                    },
                );
            }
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SetVoid::destroy(&raw mut (*this).initial_remembered_slots);
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for ExpectNoRememberedSlotsAdded {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectNoRememberedSlotsAdded) { ExpectNoRememberedSlotsAdded::destroy(this) }
}

pub trait MakeGarbageCollected<T>: Sized {
    unsafe fn make_garbage_collected(handle: *mut AllocationHandle) -> *mut T;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
impl<const N: usize> MinorGCTestForTypeMinorCollectionTest<SimpleGCed<N>> {
    pub unsafe fn test_body(this: *mut Self)
    where
        *mut AllocationHandle: MakeGarbageCollected<SimpleGCed<N>>,
    {
        <*mut AllocationHandle as MakeGarbageCollected<SimpleGCed<N>>>::make_garbage_collected(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &0,
                &MinorGCTest::destructed_objects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        297,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MinorGCTest::collect_minor(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &1,
                &MinorGCTest::destructed_objects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        299,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::object!(
                no_gc_scope = NoGarbageCollectionScope::construct(
                    &raw mut (*heap::Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base.base)))
                        .base_heap_base
                        .base_heap_handle
                )
            );
            let mut prev: *mut SimpleGCed<N> = std::ptr::null_mut::<SimpleGCed<N>>();
            for _ in 0..64usize {
                let ptr = <*mut AllocationHandle as MakeGarbageCollected<SimpleGCed<N>>>::make_garbage_collected(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base),
                );
                <BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(
                    &raw mut (*ptr).next,
                    prev as *mut SimpleGCedBase,
                );
                prev = ptr;
            }
        }
        MinorGCTest::collect_minor(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"65u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &65,
                &MinorGCTest::destructed_objects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static GTEST_MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_minor_gc_test_for_type_minor_collection_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeMinorCollectionTest<Small>,
            MinorGCTestForTypeMinorCollectionTest<Large>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 293);
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"MinorCollection".as_ptr(),
            0,
            {
                generate_names::<Small, Large>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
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
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub trait Construct<const N: usize>: Sized {
    unsafe fn construct(this: *mut Self, raw: *mut SimpleGCed<N>, loc: SourceLocation);
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
impl<const N: usize> MinorGCTestForTypeStickyBitsTest<SimpleGCed<N>> {
    pub unsafe fn test_body(this: *mut Self)
    where
        BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>: rt::Destroy + Construct<N>,
        *mut AllocationHandle: MakeGarbageCollected<SimpleGCed<N>>,
        SimpleGCed<N>: TestBodyValue,
    {
        rt::object!(
            BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>,
            p1 = <BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy> as Construct<N>>::construct(
                <*mut AllocationHandle as MakeGarbageCollected<SimpleGCed<N>>>::make_garbage_collected(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)
                ),
                SourceLocation::current(source_location { __ptr: <SimpleGCed<N> as TestBodyValue>::value().p() })
            )
        );
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                        HeapObjectHeader::from_object_mut(
                            BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::get(p1) as *mut rt::c_void
                        )
                    )),
                    expected_result: false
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
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        321,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(p1.Get()).IsYoung()".as_ptr(),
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
        MinorGCTest::collect_major(this as *mut MinorGCTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                        HeapObjectHeader::from_object_mut(
                            BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::get(p1) as *mut rt::c_void
                        )
                    )),
                    expected_result: false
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
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        323,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(p1.Get()).IsYoung()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &0,
                &MinorGCTest::destructed_objects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        324,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static GTEST_MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_minor_gc_test_for_type_sticky_bits_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeStickyBitsTest<Small>,
            MinorGCTestForTypeStickyBitsTest<Large>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 316);
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"StickyBits".as_ptr(),
            0,
            {
                generate_names::<Small, Large>(t_3.p());
                t_3.live()
            },
        )
    };
}

pub trait TestBodyValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeStickyBitsTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOldObjectIsNotVisitedTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
impl<const N: usize> MinorGCTestForTypeOldObjectIsNotVisitedTest<SimpleGCed<N>> {
    pub unsafe fn test_body(this: *mut Self)
    where
        BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>: rt::Destroy + Construct<N>,
        *mut AllocationHandle: MakeGarbageCollected<SimpleGCed<N>>,
        SimpleGCed<N>: TestBodyValue_2,
    {
        rt::object!(
            BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>,
            p = <BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy> as Construct<N>>::construct(
                <*mut AllocationHandle as MakeGarbageCollected<SimpleGCed<N>>>::make_garbage_collected(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)
                ),
                SourceLocation::current(source_location { __ptr: <SimpleGCed<N> as TestBodyValue_2>::value().p() })
            )
        );
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &0,
                &MinorGCTest::destructed_objects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        332,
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
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                        HeapObjectHeader::from_object_mut(
                            BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::get(p) as *mut rt::c_void
                        )
                    )),
                    expected_result: false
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
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        333,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(p.Get()).IsYoung()".as_ptr(),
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
        // Check that the old deleted object won't be visited during minor GC.
        let raw = BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::release(p);
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &0,
                &MinorGCTest::destructed_objects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        338,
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
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                        HeapObjectHeader::from_object_mut(raw as *mut rt::c_void)
                    )),
                    expected_result: false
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
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        339,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(raw).IsYoung()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_free::<
                        { AccessMode::NonAtomic as u8 },
                    >(
                        HeapObjectHeader::from_object_mut(raw as *mut rt::c_void)
                    )),
                    expected_result: false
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
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        340,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(raw).IsFree()".as_ptr(),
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
        // Check that the old deleted object will be revisited in major GC.
        MinorGCTest::collect_major(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &1,
                &MinorGCTest::destructed_objects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static GTEST_MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_minor_gc_test_for_type_old_object_is_not_visited_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeOldObjectIsNotVisitedTest<Small>,
            MinorGCTestForTypeOldObjectIsNotVisitedTest<Large>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 327);
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"OldObjectIsNotVisited".as_ptr(),
            0,
            {
                generate_names::<Small, Large>(t_3.p());
                t_3.live()
            },
        )
    };
}

pub trait TestBodyValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "unittests")]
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
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub unsafe fn inter_generational_pointer_test<const N: usize, const M: usize>(test: *mut MinorGCTest, heap: *mut Heap)
where
    BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>: rt::Destroy + Construct<N>,
    *mut AllocationHandle: MakeGarbageCollected<SimpleGCed<N>> + MakeGarbageCollected<SimpleGCed<M>>,
    SimpleGCed<N>: InterGenerationalPointerTestValue<SimpleGCed<M>>,
{
    rt::object!(
        BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>,
        old = <BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy> as Construct<N>>::construct(
            <*mut AllocationHandle as MakeGarbageCollected<SimpleGCed<N>>>::make_garbage_collected(
                Heap::get_allocation_handle(heap)
            ),
            SourceLocation::current(source_location {
                __ptr: <SimpleGCed<N> as InterGenerationalPointerTestValue<SimpleGCed<M>>>::value().p()
            })
        )
    );
    MinorGCTest::collect_minor(test);
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                    HeapObjectHeader::from_object_mut(
                        BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::get(old) as *mut rt::c_void
                    )
                )),
                expected_result: false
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
                    string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                    352,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"HeapObjectHeader::FromObject(old.Get()).IsYoung()".as_ptr(),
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
    let mut young: *mut SimpleGCed<M> = std::ptr::null_mut::<SimpleGCed<M>>();
    {
        rt::object!(
            no_gc_scope = NoGarbageCollectionScope::construct(
                &raw mut (*heap::Heap::from_mut(heap)).base_heap_base.base_heap_handle
            )
        );
        // Allocate young objects.
        for _ in 0..64usize {
            let ptr = <*mut AllocationHandle as MakeGarbageCollected<SimpleGCed<M>>>::make_garbage_collected(
                Heap::get_allocation_handle(heap),
            );
            <BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(
                &raw mut (*ptr).next,
                young as *mut SimpleGCedBase,
            );
            young = ptr;
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                            HeapObjectHeader::from_object_mut(young as *mut rt::c_void)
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
                            string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                            364,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"HeapObjectHeader::FromObject(young).IsYoung()".as_ptr(),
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
            let offset = CagedHeap::offset_from_address(young as *const rt::c_void);
            // Age may be young or unknown.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_age_table_age(
                    &raw mut gtest_ar,
                    c"AgeTable::Age::kOld".as_ptr(),
                    c"CagedHeapLocalData::Get().age_table.GetAge(offset)".as_ptr(),
                    &AgeTableAge::Old,
                    &AgeTable::get_age(&raw const (*CagedHeapLocalData::get()).age_table, offset),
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            368,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
    let remembered_set_size_before_barrier: usize = {
        rt::temp!(t, SetVoid);
        RememberedSetExtractor::extract(t.p(), TestWithHeap::get_heap(test as *const TestWithHeap));
        SetVoid::size(t.live())
    };
    // Issue generational barrier.
    <BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(
        &raw mut (*BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::arrow(old)).next,
        young as *mut SimpleGCedBase,
    );
    let remembered_set_size_after_barrier: usize = {
        rt::temp!(t, SetVoid);
        RememberedSetExtractor::extract(t.p(), TestWithHeap::get_heap(test as *const TestWithHeap));
        SetVoid::size(t.live())
    };
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"remembered_set_size_before_barrier + 1u".as_ptr(),
            c"remembered_set_size_after_barrier".as_ptr(),
            &remembered_set_size_before_barrier.wrapping_add(1),
            &raw const remembered_set_size_after_barrier,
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
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    382,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Check that the remembered set is visited.
    MinorGCTest::collect_minor(test);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<u32, usize>(
            &raw mut gtest_ar,
            c"0u".as_ptr(),
            c"MinorGCTest::DestructedObjects()".as_ptr(),
            &0,
            &MinorGCTest::destructed_objects(),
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
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    387,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = {
                rt::temp!(t, SetVoid);
                RememberedSetExtractor::extract(t.p(), TestWithHeap::get_heap(test as *const TestWithHeap));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SetVoid::empty(t.live())),
                    expected_result: true,
                }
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
                    string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                    388,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"RememberedSetExtractor::Extract(test->GetHeap()).empty()".as_ptr(),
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
    for _ in 0..64usize {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_free::<
                        { AccessMode::NonAtomic as u8 },
                    >(
                        HeapObjectHeader::from_object_mut(young as *mut rt::c_void)
                    )),
                    expected_result: false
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
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        391,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(young).IsFree()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                        HeapObjectHeader::from_object_mut(young as *mut rt::c_void)
                    )),
                    expected_result: false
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
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        392,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(young).IsYoung()".as_ptr(),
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
        young =
            <BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const (*young).next)
                as *mut SimpleGCed<M>;
    }
    BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::release(old);
    MinorGCTest::collect_major(test);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<u32, usize>(
            &raw mut gtest_ar,
            c"65u".as_ptr(),
            c"MinorGCTest::DestructedObjects()".as_ptr(),
            &65,
            &MinorGCTest::destructed_objects(),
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
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    398,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub trait InterGenerationalPointerTestValue<Type2>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub static GTEST_MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_minor_gc_test_for_type_inter_generational_pointer_for_same_page_types_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Small>,
            MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Large>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 401);
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"InterGenerationalPointerForSamePageTypes".as_ptr(),
            0,
            {
                generate_names::<Small, Large>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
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
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub static GTEST_MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_REGISTERED: rt::Global<
    bool,
> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_minor_gc_test_for_type_inter_generational_pointer_for_different_page_types_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Small>,
            MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Large>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 406);
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"InterGenerationalPointerForDifferentPageTypes".as_ptr(),
            0,
            {
                generate_names::<Small, Large>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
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
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
impl<const N: usize> MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<SimpleGCed<N>> {
    pub unsafe fn test_body(this: *mut Self)
    where
        *mut AllocationHandle: MakeGarbageCollected<SimpleGCed<N>>,
    {
        let mut stack_object = TestBodyStackAllocated::<SimpleGCed<N>>::new();
        // Try issuing generational barrier for on-stack object.
        stack_object.ptr = <*mut AllocationHandle as MakeGarbageCollected<SimpleGCed<N>>>::make_garbage_collected(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base),
        );
        let mut params = WriteBarrierParams::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<WriteBarrierType, WriteBarrierType>(&raw mut gtest_ar, c"subtle::HeapConsistency::WriteBarrierType::kNone".as_ptr(), c"subtle::HeapConsistency::GetWriteBarrierType( reinterpret_cast<void*>(&stack_object.ptr), stack_object.ptr, params)".as_ptr(), &WriteBarrierType::None, &HeapConsistency::get_write_barrier_type_void_void(&raw mut stack_object.ptr as *const rt::c_void, stack_object.ptr as *const rt::c_void, &raw mut params));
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        428,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static GTEST_MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_minor_gc_test_for_type_omit_generational_barrier_for_on_stack_object_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Small>,
            MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Large>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 412);
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"OmitGenerationalBarrierForOnStackObject".as_ptr(),
            0,
            {
                generate_names::<Small, Large>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyStackAllocated<gtest_TypeParam_> {
    pub ptr: *mut gtest_TypeParam_,
}

#[cfg(feature = "unittests")]
impl<const N: usize> TestBodyStackAllocated<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: std::ptr::null_mut::<SimpleGCed<N>>() } }
}

#[cfg(feature = "unittests")]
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
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
impl<const N: usize> MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<SimpleGCed<N>> {
    pub unsafe fn test_body(this: *mut Self)
    where
        BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>: rt::Destroy + Construct<N>,
        *mut AllocationHandle: MakeGarbageCollected<SimpleGCed<N>>,
        SimpleGCed<N>: TestBodyValue_3,
    {
        rt::object!(
            BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>,
            old = <BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy> as Construct<N>>::construct(
                <*mut AllocationHandle as MakeGarbageCollected<SimpleGCed<N>>>::make_garbage_collected(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)
                ),
                SourceLocation::current(source_location { __ptr: <SimpleGCed<N> as TestBodyValue_3>::value().p() })
            )
        );
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                        HeapObjectHeader::from_object_mut(
                            BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::get(old) as *mut rt::c_void
                        )
                    )),
                    expected_result: false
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
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        438,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(old.Get()).IsYoung()".as_ptr(),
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
            rt::object!(unused_ = ExpectNoRememberedSlotsAdded::construct(&raw const (*this).base.base));
            // Try issuing generational barrier for nullptr.
            <BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(
                &raw mut (*BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::arrow(old)).next,
                std::ptr::null_mut::<SimpleGCedBase>(),
            );
        }
        {
            rt::object!(unused_ = ExpectNoRememberedSlotsAdded::construct(&raw const (*this).base.base));
            // Try issuing generational barrier for sentinel.
            <BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_sentinel_pointer(
                &raw mut (*BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::arrow(old)).next,
                SENTINEL_POINTER,
            );
        }
    }
}

#[cfg(feature = "unittests")]
pub static GTEST_MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_minor_gc_test_for_type_omit_generational_barrier_for_sentinels_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Small>,
            MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Large>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 431);
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"OmitGenerationalBarrierForSentinels".as_ptr(),
            0,
            {
                generate_names::<Small, Large>(t_3.p());
                t_3.live()
            },
        )
    };
}

pub trait TestBodyValue_3: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "unittests")]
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
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub unsafe fn test_remembered_set_invalidation<const N: usize, const M: usize>(test: *mut MinorGCTest)
where
    BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>: rt::Destroy + Construct<N>,
    *mut AllocationHandle: MakeGarbageCollected<SimpleGCed<N>> + MakeGarbageCollected<SimpleGCed<M>>,
    SimpleGCed<N>: TestRememberedSetInvalidationValue<SimpleGCed<M>>,
{
    rt::object!(
        BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>,
        old = <BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy> as Construct<N>>::construct(
            <*mut AllocationHandle as MakeGarbageCollected<SimpleGCed<N>>>::make_garbage_collected(
                TestWithHeap::get_allocation_handle(test as *const TestWithHeap)
            ),
            SourceLocation::current(source_location {
                __ptr: <SimpleGCed<N> as TestRememberedSetInvalidationValue<SimpleGCed<M>>>::value().p()
            })
        )
    );
    MinorGCTest::collect_minor(test);
    let young = <*mut AllocationHandle as MakeGarbageCollected<SimpleGCed<M>>>::make_garbage_collected(
        TestWithHeap::get_allocation_handle(test as *const TestWithHeap),
    );
    {
        rt::object!(
            unused_ = ExpectRememberedSlotsAdded::construct(
                test,
                initializer_list::of(&[
                    <BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get_slot_for_testing(
                        &raw const (*BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::arrow(old)).next
                    ) as *mut rt::c_void
                ])
            )
        );
        // Issue the generational barrier.
        <BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(
            &raw mut (*BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::arrow(old)).next,
            young as *mut SimpleGCedBase,
        );
    }
    {
        rt::object!(
            unused_ = ExpectRememberedSlotsRemoved::construct(
                test,
                initializer_list::of(&[
                    <BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get_slot_for_testing(
                        &raw const (*BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::arrow(old)).next
                    ) as *mut rt::c_void
                ])
            )
        );
        // Release the persistent and free the old object.
        let old_raw = BasicPersistent::<SimpleGCed<N>, StrongPersistentPolicy>::release(old);
        free_unreferenced_object::<SimpleGCed<N>>(TestWithHeap::get_heap_handle(test as *const TestWithHeap), old_raw);
    }
    // Visiting remembered slots must not fail.
    MinorGCTest::collect_minor(test);
}

pub trait TestRememberedSetInvalidationValue<To>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub static GTEST_MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_minor_gc_test_for_type_remembered_set_invalidation_on_promptly_free_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Small>,
            MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Large>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 477);
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"RememberedSetInvalidationOnPromptlyFree".as_ptr(),
            0,
            {
                generate_names::<Small, Large>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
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
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRememberedSetInvalidationOnShrinkTest {
    pub base: MinorGCTest,
}

#[cfg(feature = "unittests")]
impl MinorGCTestRememberedSetInvalidationOnShrinkTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Create an object with additional BYTES_TO_ALLOCATE bytes.
        rt::object!(
            old = BasicPersistent::<Small, StrongPersistentPolicy>::construct_64(
                make_garbage_collected_with_additional_bytes_2::<Small>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    AdditionalBytes::new(BYTES_TO_ALLOCATE as u32)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_417_VALUE.p() })
            )
        );
        let get_member = move |i: usize| {
            (BasicPersistent::<Small, StrongPersistentPolicy>::get(old) as *mut u8)
                .add(size_of::<Small>())
                .add(i.wrapping_mul(size_of::<BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>()))
                as *mut BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>
        };
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        let young = make_garbage_collected::<Small, AllocationDispatcher<Small, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let remembered_set_size_before_barrier: usize = {
            rt::temp!(t, SetVoid);
            RememberedSetExtractor::extract(t.p(), TestWithHeap::get_heap(&raw const (*this).base.base));
            SetVoid::size(t.live())
        };
        // Issue the generational barriers.
        for i in FIRST_MEMBER_TO_INVALIDATE..LAST_MEMBER_TO_INVALIDATE {
            // Construct the member.
            rt::new_at(get_member(i), <BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new());
            // Issue the barrier.
            <BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(get_member(i), young);
        }
        let remembered_set_size_after_barrier: usize = {
            rt::temp!(t, SetVoid);
            RememberedSetExtractor::extract(t.p(), TestWithHeap::get_heap(&raw const (*this).base.base));
            SetVoid::size(t.live())
        };
        // Check that barriers hit (LAST_MEMBER_TO_INVALIDATE -
        // FIRST_MEMBER_TO_INVALIDATE) times.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"remembered_set_size_before_barrier + (kLastMemberToInvalidate - kFirstMemberToInvalidate)".as_ptr(),
                c"remembered_set_size_after_barrier".as_ptr(),
                &remembered_set_size_before_barrier.wrapping_add(64 - 64 / 2),
                &raw const remembered_set_size_after_barrier,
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        524,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Shrink the buffer for old object.
        resize::<Small>(
            BasicPersistent::<Small, StrongPersistentPolicy>::deref(old),
            AdditionalBytes::new(
                (64 * size_of::<BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>() / 2) as u32,
            ),
        );
        let remembered_set_after_shrink: usize = {
            rt::temp!(t, SetVoid);
            RememberedSetExtractor::extract(t.p(), TestWithHeap::get_heap(&raw const (*this).base.base));
            SetVoid::size(t.live())
        };
        // Check that the reference was invalidated.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"remembered_set_size_before_barrier".as_ptr(),
                c"remembered_set_after_shrink".as_ptr(),
                &raw const remembered_set_size_before_barrier,
                &raw const remembered_set_after_shrink,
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        533,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Visiting remembered slots must not fail.
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RememberedSetInvalidationOnShrink".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 484)).0, get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 484), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 484), UniquePtrMinorGCTestRememberedSetInvalidationOnShrinkTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MinorGCTestRememberedSetInvalidationOnShrinkTest>, UniquePtrMinorGCTestRememberedSetInvalidationOnShrinkTest>(TestFactoryImpl::<MinorGCTestRememberedSetInvalidationOnShrinkTest>::new_minor_gc_test_remembered_set_invalidation_on_shrink_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
pub const BYTES_TO_ALLOCATE: usize = 64 * size_of::<BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>();

pub const FIRST_MEMBER_TO_INVALIDATE: usize = 64 / 2;

pub const LAST_MEMBER_TO_INVALIDATE: usize = 64;

#[cfg(feature = "unittests")]
impl MinorGCTestRememberedSetInvalidationOnShrinkTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) = rt::table!(MINOR_GC_TEST_REMEMBERED_SET_INVALIDATION_ON_SHRINK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_REMEMBERED_SET_INVALIDATION_ON_SHRINK_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestRememberedSetInvalidationOnShrinkTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestRememberedSetInvalidationOnShrinkTestVtable {
        destroy: MinorGCTestRememberedSetInvalidationOnShrinkTest::destroy,
        delete: |p0| unsafe {
            MinorGCTestRememberedSetInvalidationOnShrinkTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestRememberedSetInvalidationOnShrinkTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedObject<Value> {
    pub a: i32,
    pub ref_: BasicMember<Value, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub inner: InlinedObjectInner<Value>,
    pub _of: std::marker::PhantomData<Value>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedObjectInner<Value> {
    pub d: f64,
    pub ref_: BasicMember<Value, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub _of: std::marker::PhantomData<Value>,
}

#[cfg(feature = "unittests")]
impl<const N: usize> InlinedObjectInner<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            d: -1.0,
            ref_: <BasicMember<SimpleGCed<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, handle: *mut AllocationHandle)
    where
        *mut AllocationHandle: MakeGarbageCollected<SimpleGCed<N>>,
    {
        (*this).d = -1.0;
        <BasicMember<SimpleGCed<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(
            &raw mut (*this).ref_,
            <*mut AllocationHandle as MakeGarbageCollected<SimpleGCed<N>>>::make_garbage_collected(handle),
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor)
    where
        TraceTraitImpl<SimpleGCed<N>>: GetTraceDescriptor,
    {
        Visitor::trace::<SimpleGCed<N>>(v, &raw const (*this).ref_);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> InlinedObject<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            a: -1,
            ref_: <BasicMember<SimpleGCed<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new(),
            inner: InlinedObjectInner::<SimpleGCed<N>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, handle: *mut AllocationHandle)
    where
        *mut AllocationHandle: MakeGarbageCollected<SimpleGCed<N>>,
    {
        (*this).a = -1;
        <BasicMember<SimpleGCed<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(
            &raw mut (*this).ref_,
            <*mut AllocationHandle as MakeGarbageCollected<SimpleGCed<N>>>::make_garbage_collected(handle),
        );
        InlinedObjectInner::<SimpleGCed<N>>::construct(&raw mut (*this).inner, handle);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor)
    where
        TraceTraitImpl<SimpleGCed<N>>: GetTraceDescriptor,
    {
        Visitor::trace::<SimpleGCed<N>>(v, &raw const (*this).ref_);
        Visitor::trace_object::<InlinedObjectInner<SimpleGCed<N>>, TraceTraitBase<InlinedObjectInner<SimpleGCed<N>>>>(
            v,
            &raw const (*this).inner,
        );
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> Trace for InlinedObjectInner<SimpleGCed<N>>
where
    TraceTraitImpl<SimpleGCed<N>>: GetTraceDescriptor,
{
    #[inline(always)]
    unsafe fn trace(this: *const Self, v: *mut Visitor) { InlinedObjectInner::<SimpleGCed<N>>::trace(this, v) }
}

#[cfg(feature = "unittests")]
impl<const N: usize> Trace for InlinedObject<SimpleGCed<N>>
where
    TraceTraitImpl<SimpleGCed<N>>: GetTraceDescriptor,
{
    #[inline(always)]
    unsafe fn trace(this: *const Self, v: *mut Visitor) { InlinedObject::<SimpleGCed<N>>::trace(this, v) }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInlinedArray<Value> {
    pub objects: [InlinedObject<Value>; NUM_OBJECTS],
    pub heap_handle: *mut HeapHandle,
    pub alloc_handle: *mut AllocationHandle,
    pub _of: std::marker::PhantomData<Value>,
}

#[cfg(feature = "unittests")]
impl<const N: usize> GCedWithInlinedArray<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap_handle: *mut HeapHandle, alloc_handle: *mut AllocationHandle) {
        rt::construct_array(
            &raw mut (*this).objects as *mut InlinedObject<SimpleGCed<N>>,
            rt::len(&raw const (*this).objects),
            |e_1| *e_1 = InlinedObject::<SimpleGCed<N>>::new(),
        );
        (*this).heap_handle = heap_handle;
        (*this).alloc_handle = alloc_handle;
    }

    #[inline]
    pub unsafe fn set_in_place_range(this: *mut Self, mut from: usize, to: usize)
    where
        *mut AllocationHandle: MakeGarbageCollected<SimpleGCed<N>>,
    {
        while from != to {
            InlinedObject::<SimpleGCed<N>>::construct(
                (&raw mut (*this).objects as *mut InlinedObject<SimpleGCed<N>>).add(from),
                (*this).alloc_handle,
            );
            from = from.wrapping_add(1);
        }
        Self::generational_barrier_for_source_object(
            this,
            (&raw mut (*this).objects as *mut InlinedObject<SimpleGCed<N>>).add(from) as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor)
    where
        TraceTraitImpl<SimpleGCed<N>>: GetTraceDescriptor,
    {
        for object in rt::each_in(&raw const (*this).objects) {
            Visitor::trace_object::<InlinedObject<SimpleGCed<N>>, TraceTraitBase<InlinedObject<SimpleGCed<N>>>>(
                v, object,
            );
        }
    }

    #[inline]
    pub unsafe fn generational_barrier_for_source_object(this: *mut Self, object: *mut rt::c_void) {
        let mut params = WriteBarrierParams::new();
        let barrier_type =
            HeapConsistency::get_write_barrier_type_void_with_callback(object, &raw mut params, move || {
                (*this).heap_handle
            });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<WriteBarrierType, WriteBarrierType>(
                &raw mut gtest_ar,
                c"HeapConsistency::WriteBarrierType::kGenerational".as_ptr(),
                c"barrier_type".as_ptr(),
                &WriteBarrierType::Generational,
                &raw const barrier_type,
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        605,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        HeapConsistency::generational_barrier_for_source_object(&raw const params, object);
    }
}

#[cfg(feature = "unittests")]
pub trait ConstructGCedWithInlinedArray<const N: usize>: Sized {
    unsafe fn construct(this: *mut Self, raw: *mut GCedWithInlinedArray<SimpleGCed<N>>, loc: SourceLocation);
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
impl<const N: usize> MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<SimpleGCed<N>> {
    pub unsafe fn test_body(this: *mut Self)
    where
        BasicPersistent<GCedWithInlinedArray<SimpleGCed<N>>, StrongPersistentPolicy>:
            rt::Destroy + ConstructGCedWithInlinedArray<N>,
        GCInfoTrait<GCedWithInlinedArray<SimpleGCed<N>>>: GcInfo,
        SimpleGCed<N>: TestBodyValue_4,
        *mut AllocationHandle: MakeGarbageCollected<SimpleGCed<N>>,
    {
        rt::object!(BasicPersistent<GCedWithInlinedArray<SimpleGCed<N>>, StrongPersistentPolicy>, array = <BasicPersistent<GCedWithInlinedArray<SimpleGCed<N>>, StrongPersistentPolicy> as ConstructGCedWithInlinedArray<N>>::construct(make_garbage_collected_5::<*mut HeapHandle, *mut AllocationHandle, GCedWithInlinedArray<SimpleGCed<N>>, *mut HeapHandle, *mut AllocationHandle>(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base), TestWithHeap::get_heap_handle(&raw const (*this).base.base.base), TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)), SourceLocation::current(source_location { __ptr: <SimpleGCed<N> as TestBodyValue_4>::value().p() })));
        MinorGCTest::collect_minor(&raw mut (*this).base.base);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_heap_object_old(BasicPersistent::<
                        GCedWithInlinedArray<SimpleGCed<N>>,
                        StrongPersistentPolicy,
                    >::get(array)
                        as *mut rt::c_void)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        625,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectOld(array.Get())".as_ptr(),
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
        let remembered_objects = MinorGCTest::remembered_source_objects(&raw const (*this).base.base);
        {
            rt::object!(unused_ = ExpectNoRememberedSlotsAdded::construct(&raw const (*this).base.base));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"0u".as_ptr(), c"remembered_objects.count( &HeapObjectHeader::FromObject(array->objects))".as_ptr(), &0, &SetHeapObjectHeader::count::<__lazy_synth_three_way_comparator_2<less<*mut HeapObjectHeader>, *mut HeapObjectHeader>>(remembered_objects, &HeapObjectHeader::from_object_mut(&raw mut (*BasicPersistent::<GCedWithInlinedArray<SimpleGCed<N>>, StrongPersistentPolicy>::arrow(array)).objects as *mut rt::c_void)));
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            631,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            GCedWithInlinedArray::<SimpleGCed<N>>::set_in_place_range(
                BasicPersistent::<GCedWithInlinedArray<SimpleGCed<N>>, StrongPersistentPolicy>::arrow(array),
                2,
                4,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"1u".as_ptr(), c"remembered_objects.count( &HeapObjectHeader::FromObject(array->objects))".as_ptr(), &1, &SetHeapObjectHeader::count::<__lazy_synth_three_way_comparator_2<less<*mut HeapObjectHeader>, *mut HeapObjectHeader>>(remembered_objects, &HeapObjectHeader::from_object_mut(&raw mut (*BasicPersistent::<GCedWithInlinedArray<SimpleGCed<N>>, StrongPersistentPolicy>::arrow(array)).objects as *mut rt::c_void)));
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            636,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        run_gc_and_expect_objects_promoted::<N>(
            &raw mut (*this).base.base,
            <BasicMember<SimpleGCed<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(
                &raw const (*BasicPersistent::<GCedWithInlinedArray<SimpleGCed<N>>, StrongPersistentPolicy>::arrow(
                    array,
                ))
                .objects[2]
                    .ref_,
            ),
            <BasicMember<SimpleGCed<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(
                &raw const (*BasicPersistent::<GCedWithInlinedArray<SimpleGCed<N>>, StrongPersistentPolicy>::arrow(
                    array,
                ))
                .objects[2]
                    .inner
                    .ref_,
            ),
            <BasicMember<SimpleGCed<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(
                &raw const (*BasicPersistent::<GCedWithInlinedArray<SimpleGCed<N>>, StrongPersistentPolicy>::arrow(
                    array,
                ))
                .objects[3]
                    .ref_,
            ),
            <BasicMember<SimpleGCed<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(
                &raw const (*BasicPersistent::<GCedWithInlinedArray<SimpleGCed<N>>, StrongPersistentPolicy>::arrow(
                    array,
                ))
                .objects[3]
                    .inner
                    .ref_,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"remembered_objects.size()".as_ptr(),
                &0,
                &SetHeapObjectHeader::size(remembered_objects),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        643,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static GTEST_MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_minor_gc_test_for_type_generational_barrier_deferred_tracing_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Small>,
            MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Large>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 615);
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"GenerationalBarrierDeferredTracing".as_ptr(),
            0,
            {
                generate_names::<Small, Large>(t_3.p());
                t_3.live()
            },
        )
    };
}

pub trait TestBodyValue_4: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "unittests")]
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
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCustomWeakCallback {
    pub _empty: u8,
}

impl GCedWithCustomWeakCallback {
    #[inline]
    pub unsafe fn custom_weak_callback_method(this: *mut Self, broker: LivenessBroker) {
        *CUSTOM_CALLBACK_CALLED.p() = (*CUSTOM_CALLBACK_CALLED.p()).wrapping_add(1);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::register_weak_callback_method_g_ced_with_custom_weak_callback_2(visitor, this);
    }
}

rt::forward!(GCedWithCustomWeakCallback as CustomWeakCallbackMethod: custom_weak_callback_method(this: *mut Self, broker: LivenessBroker) = Self::custom_weak_callback_method);

pub static CUSTOM_CALLBACK_CALLED: rt::Global<usize> = rt::Global::new(0);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestReexecuteCustomCallbackTest {
    pub base: MinorGCTest,
}

#[cfg(feature = "unittests")]
impl MinorGCTestReexecuteCustomCallbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Create an object with additional BYTES_TO_ALLOCATE bytes.
        rt::object!(old = BasicPersistent::<GCedWithCustomWeakCallback, StrongPersistentPolicy>::construct_g_ced_with_custom_weak_callback(make_garbage_collected_allocation_handle::<GCedWithCustomWeakCallback, AllocationDispatcher<GCedWithCustomWeakCallback, { CanContainMixins::No as i32 }>, 0>(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_426_VALUE.p() })));
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedWithCustomWeakCallback::custom_callback_called".as_ptr(),
                &1,
                CUSTOM_CALLBACK_CALLED.p(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        671,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"GCedWithCustomWeakCallback::custom_callback_called".as_ptr(),
                &2,
                CUSTOM_CALLBACK_CALLED.p(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        674,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"GCedWithCustomWeakCallback::custom_callback_called".as_ptr(),
                &3,
                CUSTOM_CALLBACK_CALLED.p(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        677,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MinorGCTest::collect_major(this as *mut MinorGCTest);
        // The callback must be called only once.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"GCedWithCustomWeakCallback::custom_callback_called".as_ptr(),
                &4,
                CUSTOM_CALLBACK_CALLED.p(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        681,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_REEXECUTE_CUSTOM_CALLBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_minor_gc_test_reexecute_custom_callback_test_test_info() {
    *MINOR_GC_TEST_REEXECUTE_CUSTOM_CALLBACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReexecuteCustomCallback".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 665)).0, get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 665), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 665), UniquePtrMinorGCTestReexecuteCustomCallbackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MinorGCTestReexecuteCustomCallbackTest>, UniquePtrMinorGCTestReexecuteCustomCallbackTest>(TestFactoryImpl::<MinorGCTestReexecuteCustomCallbackTest>::new_minor_gc_test_reexecute_custom_callback_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MinorGCTestReexecuteCustomCallbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) = rt::table!(MINOR_GC_TEST_REEXECUTE_CUSTOM_CALLBACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_REEXECUTE_CUSTOM_CALLBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestReexecuteCustomCallbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestReexecuteCustomCallbackTestVtable {
        destroy: MinorGCTestReexecuteCustomCallbackTest::destroy,
        delete: |p0| unsafe {
            MinorGCTestReexecuteCustomCallbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestReexecuteCustomCallbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestAgeTableIsResetTest {
    pub base: MinorGCTest,
}

#[cfg(feature = "unittests")]
impl MinorGCTestAgeTableIsResetTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            p1 = BasicPersistent::<SimpleGCed<16>, StrongPersistentPolicy>::construct_16(
                make_garbage_collected::<
                    SimpleGCed<16>,
                    AllocationDispatcher<SimpleGCed<16>, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_300_VALUE.p() })
            )
        );
        rt::object!(
            p2 = BasicPersistent::<Small, StrongPersistentPolicy>::construct_64(
                make_garbage_collected::<Small, AllocationDispatcher<Small, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_303_VALUE.p() })
            )
        );
        rt::object!(
            p3 = BasicPersistent::<Large, StrongPersistentPolicy>::construct_131072(
                make_garbage_collected_allocation_handle_2::<
                    Large,
                    AllocationDispatcher<Large, { CanContainMixins::No as i32 }>,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_197_VALUE.p() })
            )
        );
        let page1 = BasePage::from_payload_mut(
            BasicPersistent::<SimpleGCed<16>, StrongPersistentPolicy>::get(p1) as *mut rt::c_void
        );
        let page2 =
            BasePage::from_payload_mut(BasicPersistent::<Small, StrongPersistentPolicy>::get(p2) as *mut rt::c_void);
        let page3 =
            BasePage::from_payload_mut(BasicPersistent::<Large, StrongPersistentPolicy>::get(p3) as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BasePage::is_large(page1)),
                    expected_result: false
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        697,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"page1->is_large()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BasePage::is_large(page2)),
                    expected_result: false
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        698,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"page2->is_large()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BasePage::is_large(page3)),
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                        699,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"page3->is_large()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<BasePage>(
                &raw mut gtest_ar,
                c"page1".as_ptr(),
                c"page2".as_ptr(),
                &raw const page1,
                &raw const page2,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        701,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<BasePage>(
                &raw mut gtest_ar,
                c"page1".as_ptr(),
                c"page3".as_ptr(),
                &raw const page1,
                &raw const page3,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        702,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<BasePage>(
                &raw mut gtest_ar,
                c"page2".as_ptr(),
                c"page3".as_ptr(),
                &raw const page2,
                &raw const page3,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        703,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // First, expect all the pages to be young.
        expect_page_young(page1);
        expect_page_young(page2);
        expect_page_young(page3);
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        // Expect pages to be promoted after the minor GC.
        expect_page_old(page1);
        expect_page_old(page2);
        expect_page_old(page3);
        // Allocate another objects on the normal pages and a new large page.
        BasicPersistent::<SimpleGCed<16>, StrongPersistentPolicy>::assign_2(
            p1,
            make_garbage_collected::<
                SimpleGCed<16>,
                AllocationDispatcher<SimpleGCed<16>, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
        );
        BasicPersistent::<Small, StrongPersistentPolicy>::assign_2(
            p2,
            make_garbage_collected::<Small, AllocationDispatcher<Small, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            ),
        );
        BasicPersistent::<Large, StrongPersistentPolicy>::assign_2(
            p3,
            make_garbage_collected_allocation_handle_2::<
                Large,
                AllocationDispatcher<Large, { CanContainMixins::No as i32 }>,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
        );
        // Expect now the normal pages to be mixed.
        expect_page_mixed(page1);
        expect_page_mixed(page2);
        // The large page must remain old.
        expect_page_old(page3);
        MinorGCTest::collect_major(this as *mut MinorGCTest);
        // After major GC all the pages must also become old.
        expect_page_old(page1);
        expect_page_old(page2);
        expect_page_old(BasePage::from_payload_mut(
            BasicPersistent::<Large, StrongPersistentPolicy>::get(p3) as *mut rt::c_void
        ));
    }
}

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_AGE_TABLE_IS_RESET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_minor_gc_test_age_table_is_reset_test_test_info() {
    *MINOR_GC_TEST_AGE_TABLE_IS_RESET_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AgeTableIsReset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                684,
            ))
            .0,
            get_type_id_minor_gc_test(),
            SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                684,
            ),
            SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                684,
            ),
            UniquePtrMinorGCTestAgeTableIsResetTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MinorGCTestAgeTableIsResetTest>,
                    UniquePtrMinorGCTestAgeTableIsResetTest,
                >(
                    TestFactoryImpl::<MinorGCTestAgeTableIsResetTest>::new_minor_gc_test_age_table_is_reset_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl MinorGCTestAgeTableIsResetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) = rt::table!(MINOR_GC_TEST_AGE_TABLE_IS_RESET_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_AGE_TABLE_IS_RESET_TEST_VTABLE: rt::Const<
    (rt::VTable<MinorGCTestAgeTableIsResetTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestAgeTableIsResetTestVtable {
        destroy: MinorGCTestAgeTableIsResetTest::destroy,
        delete: |p0| unsafe {
            MinorGCTestAgeTableIsResetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestAgeTableIsResetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCOnConstruction<const TYPE: i32> {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
rt::forward!(GCOnConstruction<{ GCType::Major as i32 }> as New: new(test: *mut MinorGCTest, depth: usize) -> Self = GCOnConstruction::<{ GCType::Major as i32 }>::new_major);
#[cfg(feature = "unittests")]
rt::forward!(GCOnConstruction<{ GCType::Minor as i32 }> as New: new(test: *mut MinorGCTest, depth: usize) -> Self = GCOnConstruction::<{ GCType::Minor as i32 }>::new_minor);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InConstructionWithYoungRef<const TYPE: i32> {
    pub call_gc: GCOnConstruction<TYPE>,
    pub m: BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

#[cfg(feature = "unittests")]
impl<const TYPE: i32> InConstructionWithYoungRef<TYPE> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, test: *mut MinorGCTest)
    where
        GCOnConstruction<TYPE>: New,
    {
        _ = <GCOnConstruction<TYPE> as New>::new(test, 1);
        <BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(
            &raw mut (*this).m,
            make_garbage_collected::<Small, AllocationDispatcher<Small, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(test as *const TestWithHeap),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) { Visitor::trace::<Small>(v, &raw const (*this).m); }
}

#[cfg(feature = "unittests")]
pub trait New: Sized {
    unsafe fn new(test: *mut MinorGCTest, depth: usize) -> Self;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest {
    pub base: MinorGCTest,
}

#[cfg(feature = "unittests")]
impl MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected_ref_in_construction_with_young_ref::<Self, { GCType::Minor as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            this,
        );
        run_gc_and_expect_objects_promoted_with(
            this as *mut MinorGCTest,
            <BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const (*gced).m),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &SetHeapObjectHeader::size(MinorGCTest::remembered_in_construction_objects(this as *const MinorGCTest)),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        776,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITH_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_minor_gc_test_revisit_in_construction_objects_minor_minor_with_stack_test_test_info() {
    *MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITH_STACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RevisitInConstructionObjectsMinorMinorWithStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 767)).0, get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 767), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 767), UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest>, UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest>(TestFactoryImpl::<MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest>::new_minor_gc_test_revisit_in_construction_objects_minor_minor_with_stack_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITH_STACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITH_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTestVtable {
        destroy: MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest::destroy,
        delete: |p0| unsafe {
            MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest {
    pub base: MinorGCTest,
}

#[cfg(feature = "unittests")]
impl MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(gced = BasicPersistent::<InConstructionWithYoungRef<{ GCType::Minor as i32 }>, StrongPersistentPolicy>::construct_minor(make_garbage_collected_ref_in_construction_with_young_ref::<Self, { GCType::Minor as i32 }>(TestWithHeap::get_allocation_handle(&raw const (*this).base.base), this), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_302_VALUE.p() })));
        run_gc_and_expect_objects_promoted_without(
            this as *mut MinorGCTest,
            <BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(
                &raw const (*BasicPersistent::<
                    InConstructionWithYoungRef<{ GCType::Minor as i32 }>,
                    StrongPersistentPolicy,
                >::arrow(gced))
                .m,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &SetHeapObjectHeader::size(MinorGCTest::remembered_in_construction_objects(this as *const MinorGCTest)),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        789,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITHOUT_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_minor_gc_test_revisit_in_construction_objects_minor_minor_without_stack_test_test_info() {
    *MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITHOUT_STACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RevisitInConstructionObjectsMinorMinorWithoutStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 779)).0, get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 779), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 779), UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest>, UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest>(TestFactoryImpl::<MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest>::new_minor_gc_test_revisit_in_construction_objects_minor_minor_without_stack_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITHOUT_STACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITHOUT_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTestVtable {
        destroy: MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest::destroy,
        delete: |p0| unsafe {
            MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest {
    pub base: MinorGCTest,
}

#[cfg(feature = "unittests")]
impl MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected_ref_in_construction_with_young_ref::<Self, { GCType::Major as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            this,
        );
        run_gc_and_expect_objects_promoted_with(
            this as *mut MinorGCTest,
            <BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const (*gced).m),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &SetHeapObjectHeader::size(MinorGCTest::remembered_in_construction_objects(this as *const MinorGCTest)),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        801,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITH_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_minor_gc_test_revisit_in_construction_objects_major_minor_with_stack_test_test_info() {
    *MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITH_STACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RevisitInConstructionObjectsMajorMinorWithStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 792)).0, get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 792), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 792), UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest>, UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest>(TestFactoryImpl::<MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest>::new_minor_gc_test_revisit_in_construction_objects_major_minor_with_stack_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITH_STACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITH_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTestVtable {
        destroy: MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest::destroy,
        delete: |p0| unsafe {
            MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest {
    pub base: MinorGCTest,
}

#[cfg(feature = "unittests")]
impl MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(gced = BasicPersistent::<InConstructionWithYoungRef<{ GCType::Major as i32 }>, StrongPersistentPolicy>::construct_major(make_garbage_collected_ref_in_construction_with_young_ref::<Self, { GCType::Major as i32 }>(TestWithHeap::get_allocation_handle(&raw const (*this).base.base), this), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_107_VALUE.p() })));
        run_gc_and_expect_objects_promoted_without(
            this as *mut MinorGCTest,
            <BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(
                &raw const (*BasicPersistent::<
                    InConstructionWithYoungRef<{ GCType::Major as i32 }>,
                    StrongPersistentPolicy,
                >::arrow(gced))
                .m,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &SetHeapObjectHeader::size(MinorGCTest::remembered_in_construction_objects(this as *const MinorGCTest)),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        814,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITHOUT_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_minor_gc_test_revisit_in_construction_objects_major_minor_without_stack_test_test_info() {
    *MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITHOUT_STACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RevisitInConstructionObjectsMajorMinorWithoutStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 804)).0, get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 804), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 804), UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest>, UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest>(TestFactoryImpl::<MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest>::new_minor_gc_test_revisit_in_construction_objects_major_minor_without_stack_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITHOUT_STACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITHOUT_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTestVtable {
        destroy: MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest::destroy,
        delete: |p0| unsafe {
            MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest {
    pub base: MinorGCTest,
}

#[cfg(feature = "unittests")]
impl MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected_ref_in_construction_with_young_ref::<Self, { GCType::Minor as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            this,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &1,
                &SetHeapObjectHeader::size(MinorGCTest::remembered_in_construction_objects(this as *const MinorGCTest)),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        821,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MinorGCTest::collect_major(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &SetHeapObjectHeader::size(MinorGCTest::remembered_in_construction_objects(this as *const MinorGCTest)),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        825,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_PREVIOUS_IN_CONSTRUCTION_OBJECTS_ARE_DROPPED_AFTER_FULL_GC_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_minor_gc_test_previous_in_construction_objects_are_dropped_after_full_gc_test_test_info() {
    *MINOR_GC_TEST_PREVIOUS_IN_CONSTRUCTION_OBJECTS_ARE_DROPPED_AFTER_FULL_GC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PreviousInConstructionObjectsAreDroppedAfterFullGC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 817)).0, get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 817), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 817), UniquePtrMinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest>, UniquePtrMinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest>(TestFactoryImpl::<MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest>::new_minor_gc_test_previous_in_construction_objects_are_dropped_after_full_gc_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_PREVIOUS_IN_CONSTRUCTION_OBJECTS_ARE_DROPPED_AFTER_FULL_GC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_PREVIOUS_IN_CONSTRUCTION_OBJECTS_ARE_DROPPED_AFTER_FULL_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTestVtable {
        destroy: MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest::destroy,
        delete: |p0| unsafe {
            MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitNestedInConstructionObjectsTest {
    pub base: MinorGCTest,
}

#[cfg(feature = "unittests")]
impl MinorGCTestRevisitNestedInConstructionObjectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            gced = BasicPersistent::<NestedInConstructionWithYoungRef, StrongPersistentPolicy>::construct_minor(
                make_garbage_collected_5::<*mut Self, *mut i32, NestedInConstructionWithYoungRef, *mut Self, i32>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    this,
                    &mut 10
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_110_VALUE.p() })
            )
        );
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        let mut p = BasicPersistent::<NestedInConstructionWithYoungRef, StrongPersistentPolicy>::get(gced);
        while !p.is_null() {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(is_heap_object_old(p as *mut rt::c_void)),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                            875,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsHeapObjectOld(p)".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(is_heap_object_old(<BasicMember<
                            Small,
                            StrongMemberTag,
                            DijkstraWriteBarrierPolicy,
                        >>::to_small_ptr(
                            &raw const (*p).m
                        )
                            as *mut rt::c_void)),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                            876,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsHeapObjectOld(p->m)".as_ptr(),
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
            p = <BasicMember<NestedInConstructionWithYoungRef, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(
                &raw const (*p).next,
            );
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &SetHeapObjectHeader::size(MinorGCTest::remembered_in_construction_objects(this as *const MinorGCTest)),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        879,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_REVISIT_NESTED_IN_CONSTRUCTION_OBJECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_minor_gc_test_revisit_nested_in_construction_objects_test_test_info() {
    *MINOR_GC_TEST_REVISIT_NESTED_IN_CONSTRUCTION_OBJECTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RevisitNestedInConstructionObjects".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 865)).0, get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 865), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), 865), UniquePtrMinorGCTestRevisitNestedInConstructionObjectsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MinorGCTestRevisitNestedInConstructionObjectsTest>, UniquePtrMinorGCTestRevisitNestedInConstructionObjectsTest>(TestFactoryImpl::<MinorGCTestRevisitNestedInConstructionObjectsTest>::new_minor_gc_test_revisit_nested_in_construction_objects_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MinorGCTestRevisitNestedInConstructionObjectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) = rt::table!(MINOR_GC_TEST_REVISIT_NESTED_IN_CONSTRUCTION_OBJECTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static MINOR_GC_TEST_REVISIT_NESTED_IN_CONSTRUCTION_OBJECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestRevisitNestedInConstructionObjectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestRevisitNestedInConstructionObjectsTestVtable {
        destroy: MinorGCTestRevisitNestedInConstructionObjectsTest::destroy,
        delete: |p0| unsafe {
            MinorGCTestRevisitNestedInConstructionObjectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestRevisitNestedInConstructionObjectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
