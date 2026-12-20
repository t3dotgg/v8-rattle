// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/minor-gc-unittest.cc

use crate::include::cppgc::allocation::{
    AdditionalBytes, CanContainMixins, MakeGarbageCollected, MakeGarbageCollectedTraitInternalAllocationDispatcher,
    MakeGarbageCollectedTraitInternalAllocationDispatcher131072Large,
    MakeGarbageCollectedTraitInternalAllocationDispatcher16,
    MakeGarbageCollectedTraitInternalAllocationDispatcher64Small, make_garbage_collected, make_garbage_collected_5,
    make_garbage_collected_allocation_handle_3, make_garbage_collected_allocation_handle_5,
    make_garbage_collected_allocation_handle_7, make_garbage_collected_ref_in_construction_with_young_ref,
    make_garbage_collected_with_additional_bytes_2,
};
use crate::include::cppgc::explicit_management::{free_unreferenced_object, resize};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::heap_consistency::{HeapConsistency, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, AgeTableAge, CagedHeapLocalData};
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::internal::write_barrier::{WriteBarrierParams, WriteBarrierType};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    BasicMember, BasicMemberLarge, BasicMemberNestedInConstructionWithYoungRef, BasicMemberSimpleGCedBase,
    BasicMemberSmall,
};
use crate::include::cppgc::persistent::{
    BasicPersistent, BasicPersistent131072Large, BasicPersistent16, BasicPersistent64, BasicPersistentLarge,
    BasicPersistentMajor, BasicPersistentMinor, BasicPersistentSmall, Construct_2,
};
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::trace_trait::{GetTraceDescriptor, TraceTraitBase, TraceTraitImpl};
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::includes;
use crate::lib::functional::{LessVoid, less};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    AllocatorVoidPtrTreeNode, UniquePtrMinorGCTestAgeTableIsResetTest,
    UniquePtrMinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest,
    UniquePtrMinorGCTestReexecuteCustomCallbackTest, UniquePtrMinorGCTestRememberedSetInvalidationOnShrinkTest,
    UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest,
    UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest,
    UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest,
    UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest,
    UniquePtrMinorGCTestRevisitNestedInConstructionObjectsTest, allocator, make_unique,
};
use crate::lib::set::{SetHeapObjectHeader, SetVoid};
use crate::lib::source_location::{InterGenerationalPointerTestValue, TestRememberedSetInvalidationValue, source_location};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::__tree_node;
use crate::lib::utility::{LazySynthThreeWayComparatorHeapObjectHeader, __lazy_synth_three_way_comparator};
use crate::lib::vector::VectorStringAllocator;
use crate::opaque::StrongMemberTag;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode, SlotCallbackResult};
use crate::src::heap::cppgc_internal::{heap, remembered_set};
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, VisitLargePage, VisitNormalPage};
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::objects::string;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_107_VALUE, SOURCE_LOCATION_IMPL_110_VALUE, SOURCE_LOCATION_IMPL_197_VALUE,
    SOURCE_LOCATION_IMPL_291_VALUE, SOURCE_LOCATION_IMPL_300_VALUE, SOURCE_LOCATION_IMPL_302_VALUE,
    SOURCE_LOCATION_IMPL_303_VALUE, SOURCE_LOCATION_IMPL_304_VALUE, SOURCE_LOCATION_IMPL_377_VALUE,
    SOURCE_LOCATION_IMPL_401_VALUE, SOURCE_LOCATION_IMPL_417_VALUE, SOURCE_LOCATION_IMPL_426_VALUE,
    SOURCE_LOCATION_IMPL_44_VALUE, SOURCE_LOCATION_IMPL_489_VALUE, SOURCE_LOCATION_IMPL_500_VALUE,
    SOURCE_LOCATION_IMPL_515_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_age_table_age;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_minor_gc_test;
use crate::test_::unittests::heap::cppgc::allocation_unittest::Construct;
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Trace;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr, expect_eq_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, TypeParameterizedTest, generate_names,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::TypesLarge;
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::offset_of;

pub unsafe fn is_heap_object_young(obj: *mut rt::c_void) -> bool {
    HeapObjectHeader::is_young(HeapObjectHeader::from_object(obj))
}

pub unsafe fn is_heap_object_old(obj: *mut rt::c_void) -> bool { !is_heap_object_young(obj) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCedBase {
    pub vptr: *const rt::Table,
    pub next: BasicMemberSimpleGCedBase,
}

impl SimpleGCedBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const SIMPLE_G_CED_BASE_VTABLE.0.0.slots as *const rt::Table,
            next: BasicMemberSimpleGCedBase::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const SIMPLE_G_CED_BASE_VTABLE.0.0.slots as *const rt::Table;
        *DESTRUCTED_OBJECTS.p() = (*DESTRUCTED_OBJECTS.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) { Visitor::trace::<Self>(v, &raw const (*this).next); }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCedVtable<const SIZE: usize> {
    pub vptr: *const rt::Table,
    pub next: BasicMemberSimpleGCedBase,
    pub array: [i8; SIZE],
}

impl SimpleGCedVtable<131072> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        let made = SimpleGCedBase::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(SimpleGCedBase, next) + size_of::<BasicMemberSimpleGCedBase>(),
        );
        (*this).vptr = &raw const SIMPLE_G_CED_131072_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimpleGCedBase::destroy(this as *mut SimpleGCedBase); }
}

impl SimpleGCedVtable<16> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { vptr: std::ptr::null::<rt::Table>(), next: rt::zeroed!(BasicMemberSimpleGCedBase), array: [0; 16] };
        let made = SimpleGCedBase::new();
        rt::copy_bytes(
            &raw mut this as *mut u8,
            &raw const made as *const u8,
            offset_of!(SimpleGCedBase, next) + size_of::<BasicMemberSimpleGCedBase>(),
        );
        this.vptr = &raw const SIMPLE_G_CED_16_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimpleGCedBase::destroy(this as *mut SimpleGCedBase); }
}

impl SimpleGCedVtable<64> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { vptr: std::ptr::null::<rt::Table>(), next: rt::zeroed!(BasicMemberSimpleGCedBase), array: [0; 64] };
        let made = SimpleGCedBase::new();
        rt::copy_bytes(
            &raw mut this as *mut u8,
            &raw const made as *const u8,
            offset_of!(SimpleGCedBase, next) + size_of::<BasicMemberSimpleGCedBase>(),
        );
        this.vptr = &raw const SIMPLE_G_CED_64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimpleGCedBase::destroy(this as *mut SimpleGCedBase); }
}

impl Construct for SimpleGCedVtable<131072> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SimpleGCedVtable::<131072>::construct(this) }
}

impl string::New for SimpleGCedVtable<16> {
    #[inline(always)]
    unsafe fn new() -> Self { SimpleGCedVtable::<16>::new() }
}

impl string::New for SimpleGCedVtable<64> {
    #[inline(always)]
    unsafe fn new() -> Self { SimpleGCedVtable::<64>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCedVtable_2<const SIZE: usize> {
    pub destroy: unsafe fn(*mut SimpleGCedVtable<SIZE>),
    pub delete: unsafe fn(*mut SimpleGCedVtable<SIZE>),
    pub trace: unsafe fn(*const SimpleGCedVtable<SIZE>, *mut Visitor),
}

pub static SIMPLE_G_CED_131072_VTABLE: rt::Const<(rt::VTable<SimpleGCedVtable_2<131072>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimpleGCedVtable_2::<131072> {
            destroy: SimpleGCedVtable::<131072>::destroy,
            delete: |p0| unsafe {
                SimpleGCedVtable::<131072>::destroy(p0);
                GarbageCollected::<SimpleGCedBase>::operator_delete(p0 as *mut rt::c_void);
            },
            trace: |p0, p1| unsafe { SimpleGCedBase::trace(p0 as *const SimpleGCedBase, p1) },
        },
    },));

pub static SIMPLE_G_CED_16_VTABLE: rt::Const<(rt::VTable<SimpleGCedVtable_2<16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimpleGCedVtable_2::<16> {
        destroy: SimpleGCedVtable::<16>::destroy,
        delete: |p0| unsafe {
            SimpleGCedVtable::<16>::destroy(p0);
            GarbageCollected::<SimpleGCedBase>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: |p0, p1| unsafe { SimpleGCedBase::trace(p0 as *const SimpleGCedBase, p1) },
    },
},));

pub static SIMPLE_G_CED_64_VTABLE: rt::Const<(rt::VTable<SimpleGCedVtable_2<64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimpleGCedVtable_2::<64> {
        destroy: SimpleGCedVtable::<64>::destroy,
        delete: |p0| unsafe {
            SimpleGCedVtable::<64>::destroy(p0);
            GarbageCollected::<SimpleGCedBase>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: |p0, p1| unsafe { SimpleGCedBase::trace(p0 as *const SimpleGCedBase, p1) },
    },
},));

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
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size: 52,
                        _of: std::marker::PhantomData,
                    },
                    65,
                    <basic_string<i8>>::to_string_view({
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
        EqHelper::compare::<AgeTableAge, AgeTableAge>(&raw mut gtest_ar, c"AgeTable::Age::kYoung".as_ptr(), c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))".as_ptr(), &AgeTableAge::Young, &AgeTable::get_age_for_range(age_table, CagedHeap::offset_from_address(BasePage::payload_start(page) as *const rt::c_void), CagedHeap::offset_from_address(BasePage::payload_end(page) as *const rt::c_void)));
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
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size: 52,
                        _of: std::marker::PhantomData,
                    },
                    74,
                    <basic_string<i8>>::to_string_view({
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
        EqHelper::compare::<AgeTableAge, AgeTableAge>(&raw mut gtest_ar, c"AgeTable::Age::kMixed".as_ptr(), c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))".as_ptr(), &AgeTableAge::Mixed, &AgeTable::get_age_for_range(age_table, CagedHeap::offset_from_address(BasePage::payload_start(page) as *const rt::c_void), CagedHeap::offset_from_address(BasePage::payload_end(page) as *const rt::c_void)));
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
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size: 52,
                        _of: std::marker::PhantomData,
                    },
                    83,
                    <basic_string<i8>>::to_string_view({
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
        EqHelper::compare::<AgeTableAge, AgeTableAge>(&raw mut gtest_ar, c"AgeTable::Age::kOld".as_ptr(), c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))".as_ptr(), &AgeTableAge::Old, &AgeTable::get_age_for_range(age_table, CagedHeap::offset_from_address(BasePage::payload_start(page) as *const rt::c_void), CagedHeap::offset_from_address(BasePage::payload_end(page) as *const rt::c_void)));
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

    #[inline]
    pub unsafe fn extract(ret: *mut SetVoid, heap: *mut Heap) {
        rt::object!(extractor = Self::construct());
        HeapVisitor::<Self>::traverse(
            extractor as *mut HeapVisitor<Self>,
            HeapBase::raw_heap(heap::Heap::from(heap) as *mut HeapBase),
        );
        SetVoid::construct_move(ret, &raw mut (*extractor).slots);
    }

    #[inline]
    pub unsafe fn visit_page(this: *mut Self, page: *mut BasePage) {
        let slot_set = BasePage::slot_set(page);
        if slot_set.is_null() {
            return;
        }
        let page_start = page as usize;
        let buckets_size = BasicSlotSet::<4>::buckets_for_size(BasePage::allocated_size(page));
        BasicSlotSet::<4>::iterate::<
            VisitPageClosure,
            { BasicSlotSetAccessMode::ATOMIC as u8 },
            { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
        >(
            slot_set as *mut BasicSlotSet<4>,
            page_start,
            0,
            buckets_size,
            VisitPageClosure { this_: this },
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitPageClosure {
    pub this_: *mut RememberedSetExtractor,
}

impl VisitPageClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        SetVoid::insert_move_move_2::<
            __tree_node<*mut rt::c_void, *mut rt::c_void>,
            LessVoid,
            __lazy_synth_three_way_comparator<LessVoid, *mut rt::c_void>,
            AllocatorVoidPtrTreeNode,
        >(&raw mut (*(*this).this_).slots, &mut (slot as *mut rt::c_void));
        SlotCallbackResult::KEEP_SLOT
    }
}

impl RememberedSetExtractor {
    #[inline]
    pub unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        Self::visit_page(this, page as *mut BasePage);
        true
    }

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

impl remembered_set::Call for VisitPageClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult { VisitPageClosure::call(this, slot) }
}

impl VisitNormalPage for RememberedSetExtractor {
    #[inline(always)]
    unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        RememberedSetExtractor::visit_normal_page(this, page)
    }
}

impl VisitLargePage for RememberedSetExtractor {
    #[inline(always)]
    unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        RememberedSetExtractor::visit_large_page(this, page)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest {
    pub base: TestWithHeap,
}

impl MinorGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const MINOR_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Enable young generation flag and run GC. After the first run the heap
        // will enable minor GC.
        heap::Heap::enable_generational_gc(heap::Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)));
        Self::collect_major(this);
        *DESTRUCTED_OBJECTS.p() = 0;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MINOR_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
        HeapBase::terminate(heap::Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase);
        TestWithHeap::destroy(this as *mut TestWithHeap);
    }

    #[inline]
    pub unsafe fn destructed_objects() -> usize { *DESTRUCTED_OBJECTS.p() }

    #[inline]
    pub unsafe fn collect_minor(this: *mut Self) {
        heap::Heap::collect_garbage(
            heap::Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)),
            GCConfig::minor_precise_atomic_config(),
        );
    }

    #[inline]
    pub unsafe fn collect_minor_with_stack(this: *mut Self) {
        heap::Heap::collect_garbage(
            heap::Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)),
            GCConfig::minor_conservative_atomic_config(),
        );
    }

    #[inline]
    pub unsafe fn collect_major(this: *mut Self) {
        heap::Heap::collect_garbage(
            heap::Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)),
            GCConfig::precise_atomic_config(),
        );
    }

    #[inline]
    pub unsafe fn collect_major_with_stack(this: *mut Self) {
        heap::Heap::collect_garbage(
            heap::Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)),
            GCConfig::conservative_atomic_config(),
        );
    }

    #[inline]
    pub unsafe fn remembered_source_objects(this: *const Self) -> *const SetHeapObjectHeader {
        &raw const (*HeapBase::remembered_set(
            heap::Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase
        ))
        .remembered_source_objects
    }

    #[inline]
    pub unsafe fn remembered_in_construction_objects(this: *const Self) -> *const SetHeapObjectHeader {
        &raw const (*HeapBase::remembered_set(
            heap::Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase
        ))
        .remembered_in_construction_objects
        .previous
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeVtable<SmallOrLarge> {
    pub base: MinorGCTest,
    pub _of: std::marker::PhantomData<SmallOrLarge>,
}

impl MinorGCTestForTypeVtable<SimpleGCedVtable<131072>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) = &raw const MINOR_GC_TEST_FOR_TYPE_LARGE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
}

impl MinorGCTestForTypeVtable<SimpleGCedVtable<64>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) = &raw const MINOR_GC_TEST_FOR_TYPE_SMALL_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeVtable_2<SmallOrLarge> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeVtable<SmallOrLarge>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeVtable<SmallOrLarge>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeVtable<SmallOrLarge>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeVtable<SmallOrLarge>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeVtable<SmallOrLarge>),
    pub setup: unsafe fn(*mut MinorGCTestForTypeVtable<SmallOrLarge>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<SmallOrLarge>,
}

pub static MINOR_GC_TEST_FOR_TYPE_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeVtable_2<SimpleGCedVtable<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeVtable_2::<SimpleGCedVtable<131072>> {
        destroy: MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeVtable_2<SimpleGCedVtable<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeVtable_2::<SimpleGCedVtable<64>> {
        destroy: MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GCType {
    Minor,
    Major,
}

pub unsafe fn run_gc_and_expect_objects_promoted_with(test: *mut MinorGCTest, args: *mut SimpleGCedVtable<64>) {
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(is_heap_object_young(args as *mut rt::c_void)),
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
                        __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size: 52,
                        _of: std::marker::PhantomData,
                    },
                    201,
                    <basic_string<i8>>::to_string_view({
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
    MinorGCTest::collect_minor_with_stack(test);
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(is_heap_object_old(args as *mut rt::c_void)),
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
                        __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size: 52,
                        _of: std::marker::PhantomData,
                    },
                    215,
                    <basic_string<i8>>::to_string_view({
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

pub unsafe fn run_gc_and_expect_objects_promoted<const N: usize>(
    test: *mut MinorGCTest,
    args: *mut SimpleGCedVtable<N>,
    args_3: *mut SimpleGCedVtable<N>,
    args_4: *mut SimpleGCedVtable<N>,
    args_5: *mut SimpleGCedVtable<N>,
) {
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(
                    is_heap_object_young(args as *mut rt::c_void)
                        && (is_heap_object_young(args_3 as *mut rt::c_void)
                            && (is_heap_object_young(args_4 as *mut rt::c_void)
                                && is_heap_object_young(args_5 as *mut rt::c_void)))
                ),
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
                        __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size: 52,
                        _of: std::marker::PhantomData,
                    },
                    201,
                    <basic_string<i8>>::to_string_view({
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
                        && (is_heap_object_old(args_3 as *mut rt::c_void)
                            && (is_heap_object_old(args_4 as *mut rt::c_void)
                                && is_heap_object_old(args_5 as *mut rt::c_void)))
                ),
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
                        __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size: 52,
                        _of: std::marker::PhantomData,
                    },
                    215,
                    <basic_string<i8>>::to_string_view({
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

pub unsafe fn run_gc_and_expect_objects_promoted_without(test: *mut MinorGCTest, args: *mut SimpleGCedVtable<64>) {
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(is_heap_object_young(args as *mut rt::c_void)),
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
                        __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size: 52,
                        _of: std::marker::PhantomData,
                    },
                    201,
                    <basic_string<i8>>::to_string_view({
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
                assertion_result: AssertionResult::from_bool(is_heap_object_old(args as *mut rt::c_void)),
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
                        __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size: 52,
                        _of: std::marker::PhantomData,
                    },
                    215,
                    <basic_string<i8>>::to_string_view({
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectRememberedSlotsAdded {
    pub test: *const MinorGCTest,
    pub slots_expected_to_be_remembered: SetVoid,
    pub initial_slots: SetVoid,
}

impl ExpectRememberedSlotsAdded {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        test: *const MinorGCTest,
        slots_expected_to_be_remembered: initializer_list<*mut rt::c_void>,
    ) {
        (*this).test = test;
        SetVoid::construct_with_il_2(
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
                        SetVoid::begin(&raw mut (*this).initial_slots),
                        SetVoid::end(&raw mut (*this).initial_slots),
                        SetVoid::begin(&raw mut (*this).slots_expected_to_be_remembered),
                        SetVoid::end(&raw mut (*this).slots_expected_to_be_remembered)
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        228,
                        <basic_string<i8>>::to_string_view({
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
                            SetVoid::begin_const(&raw const current_slots),
                            SetVoid::end_const(&raw const current_slots),
                            SetVoid::begin(&raw mut (*this).slots_expected_to_be_remembered),
                            SetVoid::end(&raw mut (*this).slots_expected_to_be_remembered)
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
                                __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size: 52,
                                _of: std::marker::PhantomData,
                            },
                            237,
                            <basic_string<i8>>::to_string_view({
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

impl rt::Destroy for ExpectRememberedSlotsAdded {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectRememberedSlotsAdded) { ExpectRememberedSlotsAdded::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectRememberedSlotsRemoved {
    pub test: *const MinorGCTest,
    pub slots_expected_to_be_removed: SetVoid,
    pub initial_slots: SetVoid,
}

impl ExpectRememberedSlotsRemoved {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        test: *const MinorGCTest,
        slots_expected_to_be_removed: initializer_list<*mut rt::c_void>,
    ) {
        (*this).test = test;
        SetVoid::construct_with_il_2(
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
                        SetVoid::begin(&raw mut (*this).initial_slots),
                        SetVoid::end(&raw mut (*this).initial_slots),
                        SetVoid::begin(&raw mut (*this).slots_expected_to_be_removed),
                        SetVoid::end(&raw mut (*this).slots_expected_to_be_removed)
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        257,
                        <basic_string<i8>>::to_string_view({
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
                            SetVoid::begin_const(&raw const current_slots),
                            SetVoid::end_const(&raw const current_slots),
                            SetVoid::begin(&raw mut (*this).slots_expected_to_be_removed),
                            SetVoid::end(&raw mut (*this).slots_expected_to_be_removed)
                        )),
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
                                __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size: 52,
                                _of: std::marker::PhantomData,
                            },
                            266,
                            <basic_string<i8>>::to_string_view({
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

impl rt::Destroy for ExpectRememberedSlotsRemoved {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectRememberedSlotsRemoved) { ExpectRememberedSlotsRemoved::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectNoRememberedSlotsAdded {
    pub test: *const MinorGCTest,
    pub initial_remembered_slots: SetVoid,
}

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
                EqHelper::compare_set::<*mut rt::c_void, __tree_node<*mut rt::c_void, *mut rt::c_void>>(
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

impl rt::Destroy for ExpectNoRememberedSlotsAdded {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectNoRememberedSlotsAdded) { ExpectNoRememberedSlotsAdded::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_> {
    pub base: MinorGCTestForTypeVtable<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl MinorGCTestForTypeMinorCollectionTest<SimpleGCedVtable<131072>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_TEST_LARGE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected_allocation_handle_5::<
            SimpleGCedVtable<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072Large,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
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
                    &raw mut (*heap::Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base.base)))
                        .base_heap_base
                        .base_heap_handle
                )
            );
            let mut prev: *mut SimpleGCedVtable<131072> = std::ptr::null_mut::<SimpleGCedVtable<131072>>();
            for _ in 0..64usize {
                let ptr = make_garbage_collected_allocation_handle_5::<
                    SimpleGCedVtable<131072>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher131072Large,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
                BasicMemberSimpleGCedBase::assign_ptr(&raw mut (*ptr).next, prev as *mut SimpleGCedBase);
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
    }
}

impl MinorGCTestForTypeMinorCollectionTest<SimpleGCedVtable<64>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_TEST_SMALL_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected::<SimpleGCedVtable<64>, MakeGarbageCollectedTraitInternalAllocationDispatcher64Small, 0>(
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
                    &raw mut (*heap::Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base.base)))
                        .base_heap_base
                        .base_heap_handle
                )
            );
            let mut prev: *mut SimpleGCedVtable<64> = std::ptr::null_mut::<SimpleGCedVtable<64>>();
            for _ in 0..64usize {
                let ptr = make_garbage_collected::<
                    SimpleGCedVtable<64>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher64Small,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
                BasicMemberSimpleGCedBase::assign_ptr(&raw mut (*ptr).next, prev as *mut SimpleGCedBase);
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_minor_collection_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesLarge>::register_str::<
            MinorGCTestForTypeMinorCollectionTest<SimpleGCedVtable<64>>,
            MinorGCTestForTypeMinorCollectionTest<SimpleGCedVtable<131072>>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    293,
                );
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"MinorCollection".as_ptr(),
            0,
            {
                generate_names::<SimpleGCedVtable<64>, SimpleGCedVtable<131072>>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeMinorCollectionTest_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeMinorCollectionTest_2<SimpleGCedVtable<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeMinorCollectionTest_2::<SimpleGCedVtable<131072>> {
        destroy: MinorGCTestForTypeMinorCollectionTest::<SimpleGCedVtable<131072>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeMinorCollectionTest::<SimpleGCedVtable<131072>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeMinorCollectionTest::<SimpleGCedVtable<131072>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeMinorCollectionTest_2<SimpleGCedVtable<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeMinorCollectionTest_2::<SimpleGCedVtable<64>> {
        destroy: MinorGCTestForTypeMinorCollectionTest::<SimpleGCedVtable<64>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeMinorCollectionTest::<SimpleGCedVtable<64>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeMinorCollectionTest::<SimpleGCedVtable<64>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeStickyBitsTestVtable<gtest_TypeParam_> {
    pub base: MinorGCTestForTypeVtable<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl MinorGCTestForTypeStickyBitsTestVtable<SimpleGCedVtable<131072>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_TEST_LARGE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            p1 = BasicPersistent131072Large::construct_131072(
                make_garbage_collected_allocation_handle_5::<
                    SimpleGCedVtable<131072>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher131072Large,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_515_VALUE.p() })
            )
        );
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                        HeapObjectHeader::from_object(BasicPersistent131072Large::get(p1) as *mut rt::c_void)
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        321,
                        <basic_string<i8>>::to_string_view({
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
                        HeapObjectHeader::from_object(BasicPersistent131072Large::get(p1) as *mut rt::c_void)
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        323,
                        <basic_string<i8>>::to_string_view({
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
        expect_eq_3!(
            &0,
            &MinorGCTest::destructed_objects(),
            c"TestFixture::DestructedObjects()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
    }
}

impl MinorGCTestForTypeStickyBitsTestVtable<SimpleGCedVtable<64>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_TEST_SMALL_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            p1 = BasicPersistent64::construct_64(
                make_garbage_collected::<
                    SimpleGCedVtable<64>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher64Small,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_489_VALUE.p() })
            )
        );
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                        HeapObjectHeader::from_object(BasicPersistent64::get(p1) as *mut rt::c_void)
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        321,
                        <basic_string<i8>>::to_string_view({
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
                        HeapObjectHeader::from_object(BasicPersistent64::get(p1) as *mut rt::c_void)
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        323,
                        <basic_string<i8>>::to_string_view({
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
        expect_eq_3!(
            &0,
            &MinorGCTest::destructed_objects(),
            c"TestFixture::DestructedObjects()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_sticky_bits_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesLarge>::register_str::<
            MinorGCTestForTypeStickyBitsTestVtable<SimpleGCedVtable<64>>,
            MinorGCTestForTypeStickyBitsTestVtable<SimpleGCedVtable<131072>>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    316,
                );
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"StickyBits".as_ptr(),
            0,
            {
                generate_names::<SimpleGCedVtable<64>, SimpleGCedVtable<131072>>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeStickyBitsTestVtable_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeStickyBitsTestVtable<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeStickyBitsTestVtable<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeStickyBitsTestVtable<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeStickyBitsTestVtable<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeStickyBitsTestVtable<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut MinorGCTestForTypeStickyBitsTestVtable<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeStickyBitsTestVtable_2<SimpleGCedVtable<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeStickyBitsTestVtable_2::<SimpleGCedVtable<131072>> {
        destroy: MinorGCTestForTypeStickyBitsTestVtable::<SimpleGCedVtable<131072>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeStickyBitsTestVtable::<SimpleGCedVtable<131072>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeStickyBitsTestVtable::<SimpleGCedVtable<131072>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeStickyBitsTestVtable_2<SimpleGCedVtable<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeStickyBitsTestVtable_2::<SimpleGCedVtable<64>> {
        destroy: MinorGCTestForTypeStickyBitsTestVtable::<SimpleGCedVtable<64>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeStickyBitsTestVtable::<SimpleGCedVtable<64>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeStickyBitsTestVtable::<SimpleGCedVtable<64>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<gtest_TypeParam_> {
    pub base: MinorGCTestForTypeVtable<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<SimpleGCedVtable<131072>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_TEST_LARGE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            p = BasicPersistent131072Large::construct_131072(
                make_garbage_collected_allocation_handle_5::<
                    SimpleGCedVtable<131072>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher131072Large,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_44_VALUE.p() })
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
                        HeapObjectHeader::from_object(BasicPersistent131072Large::get(p) as *mut rt::c_void)
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        333,
                        <basic_string<i8>>::to_string_view({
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
        let raw = BasicPersistent131072Large::release(p);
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
                        HeapObjectHeader::from_object(raw as *mut rt::c_void)
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        339,
                        <basic_string<i8>>::to_string_view({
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
                    >(HeapObjectHeader::from_object(
                        raw as *mut rt::c_void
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        340,
                        <basic_string<i8>>::to_string_view({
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
    }
}

impl MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<SimpleGCedVtable<64>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_TEST_SMALL_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            p = BasicPersistent64::construct_64(
                make_garbage_collected::<
                    SimpleGCedVtable<64>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher64Small,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_401_VALUE.p() })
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
                        HeapObjectHeader::from_object(BasicPersistent64::get(p) as *mut rt::c_void)
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        333,
                        <basic_string<i8>>::to_string_view({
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
        let raw = BasicPersistent64::release(p);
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
                        HeapObjectHeader::from_object(raw as *mut rt::c_void)
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        339,
                        <basic_string<i8>>::to_string_view({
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
                    >(HeapObjectHeader::from_object(
                        raw as *mut rt::c_void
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        340,
                        <basic_string<i8>>::to_string_view({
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_old_object_is_not_visited_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesLarge>::register_str::<
            MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<SimpleGCedVtable<64>>,
            MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<SimpleGCedVtable<131072>>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    327,
                );
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"OldObjectIsNotVisited".as_ptr(),
            0,
            {
                generate_names::<SimpleGCedVtable<64>, SimpleGCedVtable<131072>>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOldObjectIsNotVisitedTestVtable_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOldObjectIsNotVisitedTestVtable_2<SimpleGCedVtable<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeOldObjectIsNotVisitedTestVtable_2::<SimpleGCedVtable<131072>> {
        destroy: MinorGCTestForTypeOldObjectIsNotVisitedTestVtable::<SimpleGCedVtable<131072>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeOldObjectIsNotVisitedTestVtable::<SimpleGCedVtable<131072>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeOldObjectIsNotVisitedTestVtable::<SimpleGCedVtable<131072>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOldObjectIsNotVisitedTestVtable_2<SimpleGCedVtable<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeOldObjectIsNotVisitedTestVtable_2::<SimpleGCedVtable<64>> {
        destroy: MinorGCTestForTypeOldObjectIsNotVisitedTestVtable::<SimpleGCedVtable<64>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeOldObjectIsNotVisitedTestVtable::<SimpleGCedVtable<64>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeOldObjectIsNotVisitedTestVtable::<SimpleGCedVtable<64>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub unsafe fn inter_generational_pointer_test<const N: usize, const M: usize>(test: *mut MinorGCTest, heap: *mut Heap)
where
    BasicPersistent<SimpleGCedVtable<N>, StrongPersistentPolicy>: rt::Destroy + Construct_2<N>,
    *mut AllocationHandle: MakeGarbageCollected<SimpleGCedVtable<N>> + MakeGarbageCollected<SimpleGCedVtable<M>>,
    SimpleGCedVtable<N>: InterGenerationalPointerTestValue<SimpleGCedVtable<M>>,
{
    rt::object!(
        BasicPersistent<SimpleGCedVtable<N>, StrongPersistentPolicy>,
        old = <BasicPersistent<SimpleGCedVtable<N>, StrongPersistentPolicy> as Construct_2<N>>::construct(
            <*mut AllocationHandle as MakeGarbageCollected<SimpleGCedVtable<N>>>::make_garbage_collected(
                Heap::get_allocation_handle(heap)
            ),
            SourceLocation::current(source_location {
                __ptr: <SimpleGCedVtable<N> as InterGenerationalPointerTestValue<SimpleGCedVtable<M>>>::value().p()
            })
        )
    );
    MinorGCTest::collect_minor(test);
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                    HeapObjectHeader::from_object(BasicPersistent::<SimpleGCedVtable<N>, StrongPersistentPolicy>::get(
                        old
                    ) as *mut rt::c_void)
                )),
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
                        __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size: 52,
                        _of: std::marker::PhantomData,
                    },
                    352,
                    <basic_string<i8>>::to_string_view({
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
    let mut young: *mut SimpleGCedVtable<M> = std::ptr::null_mut::<SimpleGCedVtable<M>>();
    {
        rt::object!(
            no_gc_scope =
                NoGarbageCollectionScope::construct(&raw mut (*heap::Heap::from(heap)).base_heap_base.base_heap_handle)
        );
        // Allocate young objects.
        for _ in 0..64usize {
            let ptr = <*mut AllocationHandle as MakeGarbageCollected<SimpleGCedVtable<M>>>::make_garbage_collected(
                Heap::get_allocation_handle(heap),
            );
            BasicMemberSimpleGCedBase::assign_ptr(&raw mut (*ptr).next, young as *mut SimpleGCedBase);
            young = ptr;
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                            HeapObjectHeader::from_object(young as *mut rt::c_void)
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
                                __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size: 52,
                                _of: std::marker::PhantomData,
                            },
                            364,
                            <basic_string<i8>>::to_string_view({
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
    BasicMemberSimpleGCedBase::assign_ptr(
        &raw mut (*BasicPersistent::<SimpleGCedVtable<N>, StrongPersistentPolicy>::arrow(old)).next,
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
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size: 52,
                        _of: std::marker::PhantomData,
                    },
                    388,
                    <basic_string<i8>>::to_string_view({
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
                    >(HeapObjectHeader::from_object(
                        young as *mut rt::c_void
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        391,
                        <basic_string<i8>>::to_string_view({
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
                        HeapObjectHeader::from_object(young as *mut rt::c_void)
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        392,
                        <basic_string<i8>>::to_string_view({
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
        young = BasicMemberSimpleGCedBase::get(&raw const (*young).next) as *mut SimpleGCedVtable<M>;
    }
    BasicPersistent::<SimpleGCedVtable<N>, StrongPersistentPolicy>::release(old);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<gtest_TypeParam_> {
    pub base: MinorGCTestForTypeVtable<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<SimpleGCedVtable<131072>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_TEST_LARGE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        inter_generational_pointer_test::<131072, 131072>(
            &raw mut (*this).base.base,
            TestWithHeap::get_heap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
    }
}

impl MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<SimpleGCedVtable<64>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_TEST_SMALL_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        inter_generational_pointer_test::<64, 64>(
            &raw mut (*this).base.base,
            TestWithHeap::get_heap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_inter_generational_pointer_for_same_page_types_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesLarge>::register_str::<
            MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<SimpleGCedVtable<64>>,
            MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<SimpleGCedVtable<131072>>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    401,
                );
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"InterGenerationalPointerForSamePageTypes".as_ptr(),
            0,
            {
                generate_names::<SimpleGCedVtable<64>, SimpleGCedVtable<131072>>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<gtest_TypeParam_>),
    pub tear_down:
        unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<gtest_TypeParam_>),
    pub test_body:
        unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable_2<SimpleGCedVtable<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable_2::<SimpleGCedVtable<131072>> {
        destroy:
            MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable::<SimpleGCedVtable<131072>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable::<SimpleGCedVtable<131072>>::destroy(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body:
            MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable::<SimpleGCedVtable<131072>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable_2<SimpleGCedVtable<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable_2::<SimpleGCedVtable<64>> {
        destroy: MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable::<SimpleGCedVtable<64>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable::<SimpleGCedVtable<64>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body:
            MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable::<SimpleGCedVtable<64>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<gtest_TypeParam_> {
    pub base: MinorGCTestForTypeVtable<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<SimpleGCedVtable<131072>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_TEST_LARGE_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        inter_generational_pointer_test::<131072, 64>(
            &raw mut (*this).base.base,
            TestWithHeap::get_heap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
    }
}

impl MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<SimpleGCedVtable<64>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_TEST_SMALL_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        inter_generational_pointer_test::<64, 131072>(
            &raw mut (*this).base.base,
            TestWithHeap::get_heap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_REGISTERED: rt::Global<
    bool,
> = rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_inter_generational_pointer_for_different_page_types_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesLarge>::register_str::<
            MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<SimpleGCedVtable<64>>,
            MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<SimpleGCedVtable<131072>>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    406,
                );
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"InterGenerationalPointerForDifferentPageTypes".as_ptr(),
            0,
            {
                generate_names::<SimpleGCedVtable<64>, SimpleGCedVtable<131072>>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable_2<gtest_TypeParam_> {
    pub destroy:
        unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<gtest_TypeParam_>),
    pub delete:
        unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<gtest_TypeParam_>),
    pub set_up:
        unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<gtest_TypeParam_>),
    pub tear_down:
        unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<gtest_TypeParam_>),
    pub test_body:
        unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable_2<SimpleGCedVtable<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable_2::<SimpleGCedVtable<131072>> {
            destroy: MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable::<
                SimpleGCedVtable<131072>,
            >::destroy,
            delete: |p0| unsafe {
                MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable::<SimpleGCedVtable<131072>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable::<
                SimpleGCedVtable<131072>,
            >::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
},));

pub static MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable_2<SimpleGCedVtable<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable_2::<SimpleGCedVtable<64>> {
        destroy:
            MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable::<SimpleGCedVtable<64>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable::<SimpleGCedVtable<64>>::destroy(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body:
            MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable::<SimpleGCedVtable<64>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<gtest_TypeParam_> {
    pub base: MinorGCTestForTypeVtable<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<SimpleGCedVtable<131072>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_TEST_LARGE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let mut stack_object = TestBodyStackAllocated::<SimpleGCedVtable<131072>>::new();
        // Try issuing generational barrier for on-stack object.
        stack_object.ptr = make_garbage_collected_allocation_handle_5::<
            SimpleGCedVtable<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072Large,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
    }
}

impl MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<SimpleGCedVtable<64>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_TEST_SMALL_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let mut stack_object = TestBodyStackAllocated::<SimpleGCedVtable<64>>::new();
        // Try issuing generational barrier for on-stack object.
        stack_object.ptr = make_garbage_collected::<
            SimpleGCedVtable<64>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher64Small,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_omit_generational_barrier_for_on_stack_object_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesLarge>::register_str::<
            MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<SimpleGCedVtable<64>>,
            MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<SimpleGCedVtable<131072>>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    412,
                );
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"OmitGenerationalBarrierForOnStackObject".as_ptr(),
            0,
            {
                generate_names::<SimpleGCedVtable<64>, SimpleGCedVtable<131072>>(t_3.p());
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

impl<const N: usize> TestBodyStackAllocated<SimpleGCedVtable<N>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: std::ptr::null_mut::<SimpleGCedVtable<N>>() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest_2<gtest_TypeParam_> {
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

pub static MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest_2<SimpleGCedVtable<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest_2::<SimpleGCedVtable<131072>> {
        destroy: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::<SimpleGCedVtable<131072>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::<SimpleGCedVtable<131072>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::<SimpleGCedVtable<131072>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest_2<SimpleGCedVtable<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest_2::<SimpleGCedVtable<64>> {
        destroy: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::<SimpleGCedVtable<64>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::<SimpleGCedVtable<64>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::<SimpleGCedVtable<64>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<gtest_TypeParam_> {
    pub base: MinorGCTestForTypeVtable<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<SimpleGCedVtable<131072>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_TEST_LARGE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            old = BasicPersistent131072Large::construct_131072(
                make_garbage_collected_allocation_handle_5::<
                    SimpleGCedVtable<131072>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher131072Large,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_304_VALUE.p() })
            )
        );
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                        HeapObjectHeader::from_object(BasicPersistent131072Large::get(old) as *mut rt::c_void)
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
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
            BasicMemberSimpleGCedBase::assign_ptr(
                &raw mut (*BasicPersistent131072Large::arrow(old)).next,
                std::ptr::null_mut::<SimpleGCedBase>(),
            );
        }
        {
            rt::object!(unused_ = ExpectNoRememberedSlotsAdded::construct(&raw const (*this).base.base));
            // Try issuing generational barrier for sentinel.
            BasicMemberSimpleGCedBase::assign_sentinel_pointer(
                &raw mut (*BasicPersistent131072Large::arrow(old)).next,
                SENTINEL_POINTER,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
    }
}

impl MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<SimpleGCedVtable<64>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_TEST_SMALL_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            old = BasicPersistent64::construct_64(
                make_garbage_collected::<
                    SimpleGCedVtable<64>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher64Small,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_291_VALUE.p() })
            )
        );
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_young(
                        HeapObjectHeader::from_object(BasicPersistent64::get(old) as *mut rt::c_void)
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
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
            BasicMemberSimpleGCedBase::assign_ptr(
                &raw mut (*BasicPersistent64::arrow(old)).next,
                std::ptr::null_mut::<SimpleGCedBase>(),
            );
        }
        {
            rt::object!(unused_ = ExpectNoRememberedSlotsAdded::construct(&raw const (*this).base.base));
            // Try issuing generational barrier for sentinel.
            BasicMemberSimpleGCedBase::assign_sentinel_pointer(
                &raw mut (*BasicPersistent64::arrow(old)).next,
                SENTINEL_POINTER,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_omit_generational_barrier_for_sentinels_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesLarge>::register_str::<
            MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<SimpleGCedVtable<64>>,
            MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<SimpleGCedVtable<131072>>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    431,
                );
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"OmitGenerationalBarrierForSentinels".as_ptr(),
            0,
            {
                generate_names::<SimpleGCedVtable<64>, SimpleGCedVtable<131072>>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest_2<gtest_TypeParam_> {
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

pub static MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest_2<SimpleGCedVtable<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest_2::<SimpleGCedVtable<131072>> {
        destroy: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::<SimpleGCedVtable<131072>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::<SimpleGCedVtable<131072>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::<SimpleGCedVtable<131072>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest_2<SimpleGCedVtable<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest_2::<SimpleGCedVtable<64>> {
        destroy: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::<SimpleGCedVtable<64>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::<SimpleGCedVtable<64>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::<SimpleGCedVtable<64>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub unsafe fn test_remembered_set_invalidation<const N: usize, const M: usize>(test: *mut MinorGCTest)
where
    BasicPersistent<SimpleGCedVtable<N>, StrongPersistentPolicy>: rt::Destroy + Construct_2<N>,
    *mut AllocationHandle: MakeGarbageCollected<SimpleGCedVtable<N>> + MakeGarbageCollected<SimpleGCedVtable<M>>,
    SimpleGCedVtable<N>: TestRememberedSetInvalidationValue<SimpleGCedVtable<M>>,
{
    rt::object!(
        BasicPersistent<SimpleGCedVtable<N>, StrongPersistentPolicy>,
        old = <BasicPersistent<SimpleGCedVtable<N>, StrongPersistentPolicy> as Construct_2<N>>::construct(
            <*mut AllocationHandle as MakeGarbageCollected<SimpleGCedVtable<N>>>::make_garbage_collected(
                TestWithHeap::get_allocation_handle(test as *const TestWithHeap)
            ),
            SourceLocation::current(source_location {
                __ptr: <SimpleGCedVtable<N> as TestRememberedSetInvalidationValue<SimpleGCedVtable<M>>>::value().p()
            })
        )
    );
    MinorGCTest::collect_minor(test);
    let young = <*mut AllocationHandle as MakeGarbageCollected<SimpleGCedVtable<M>>>::make_garbage_collected(
        TestWithHeap::get_allocation_handle(test as *const TestWithHeap),
    );
    {
        rt::object!(
            unused_ = ExpectRememberedSlotsAdded::construct(
                test,
                initializer_list::<*mut rt::c_void> {
                    __begin: &[BasicMemberSimpleGCedBase::get_slot_for_testing(
                        &raw const (*BasicPersistent::<SimpleGCedVtable<N>, StrongPersistentPolicy>::arrow(old)).next
                    ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                        as *const *mut rt::c_void,
                    __size: 1
                }
            )
        );
        // Issue the generational barrier.
        BasicMemberSimpleGCedBase::assign_ptr(
            &raw mut (*BasicPersistent::<SimpleGCedVtable<N>, StrongPersistentPolicy>::arrow(old)).next,
            young as *mut SimpleGCedBase,
        );
    }
    {
        rt::object!(
            unused_ = ExpectRememberedSlotsRemoved::construct(
                test,
                initializer_list::<*mut rt::c_void> {
                    __begin: &[BasicMemberSimpleGCedBase::get_slot_for_testing(
                        &raw const (*BasicPersistent::<SimpleGCedVtable<N>, StrongPersistentPolicy>::arrow(old)).next
                    ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                        as *const *mut rt::c_void,
                    __size: 1
                }
            )
        );
        // Release the persistent and free the old object.
        let old_raw = BasicPersistent::<SimpleGCedVtable<N>, StrongPersistentPolicy>::release(old);
        free_unreferenced_object::<SimpleGCedVtable<N>>(
            TestWithHeap::get_heap_handle(test as *const TestWithHeap),
            old_raw,
        );
    }
    // Visiting remembered slots must not fail.
    MinorGCTest::collect_minor(test);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<gtest_TypeParam_> {
    pub base: MinorGCTestForTypeVtable<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<SimpleGCedVtable<131072>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_TEST_LARGE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        test_remembered_set_invalidation::<131072, 131072>(&raw mut (*this).base.base);
        test_remembered_set_invalidation::<131072, 64>(&raw mut (*this).base.base);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
    }
}

impl MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<SimpleGCedVtable<64>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_TEST_SMALL_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        test_remembered_set_invalidation::<64, 64>(&raw mut (*this).base.base);
        test_remembered_set_invalidation::<64, 131072>(&raw mut (*this).base.base);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_remembered_set_invalidation_on_promptly_free_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesLarge>::register_str::<
            MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<SimpleGCedVtable<64>>,
            MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<SimpleGCedVtable<131072>>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    477,
                );
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"RememberedSetInvalidationOnPromptlyFree".as_ptr(),
            0,
            {
                generate_names::<SimpleGCedVtable<64>, SimpleGCedVtable<131072>>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<gtest_TypeParam_>),
    pub tear_down:
        unsafe fn(*mut MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<gtest_TypeParam_>),
    pub test_body:
        unsafe fn(*mut MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable_2<SimpleGCedVtable<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable_2::<SimpleGCedVtable<131072>> {
        destroy:
            MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable::<SimpleGCedVtable<131072>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable::<SimpleGCedVtable<131072>>::destroy(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body:
            MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable::<SimpleGCedVtable<131072>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable_2<SimpleGCedVtable<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable_2::<SimpleGCedVtable<64>> {
        destroy: MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable::<SimpleGCedVtable<64>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable::<SimpleGCedVtable<64>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body:
            MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable::<SimpleGCedVtable<64>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRememberedSetInvalidationOnShrinkTest {
    pub base: MinorGCTest,
}

impl MinorGCTestRememberedSetInvalidationOnShrinkTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Create an object with additional BYTES_TO_ALLOCATE bytes.
        rt::object!(
            old = BasicPersistent64::construct_64(
                make_garbage_collected_with_additional_bytes_2::<SimpleGCedVtable<64>>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    AdditionalBytes::new(BYTES_TO_ALLOCATE as u32)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_417_VALUE.p() })
            )
        );
        let get_member = MinorGCTestRememberedSetInvalidationOnShrinkTestTestBodyClosure { old };
        MinorGCTest::collect_minor(this as *mut MinorGCTest);
        let young = make_garbage_collected::<
            SimpleGCedVtable<64>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher64Small,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let remembered_set_size_before_barrier: usize = {
            rt::temp!(t, SetVoid);
            RememberedSetExtractor::extract(t.p(), TestWithHeap::get_heap(&raw const (*this).base.base));
            SetVoid::size(t.live())
        };
        // Issue the generational barriers.
        for i in FIRST_MEMBER_TO_INVALIDATE..LAST_MEMBER_TO_INVALIDATE {
            // Construct the member.
            rt::new_at(
                MinorGCTestRememberedSetInvalidationOnShrinkTestTestBodyClosure::call(&raw const get_member, i),
                BasicMemberSmall::new(),
            );
            // Issue the barrier.
            BasicMemberSmall::assign_ptr(
                MinorGCTestRememberedSetInvalidationOnShrinkTestTestBodyClosure::call(&raw const get_member, i),
                young,
            );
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
        resize::<SimpleGCedVtable<64>>(
            BasicPersistent64::deref(old),
            AdditionalBytes::new((64 * size_of::<BasicMemberSmall>() / 2) as u32),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMinorGCTestRememberedSetInvalidationOnShrinkTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RememberedSetInvalidationOnShrink".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    484,
                );
                t_2.live()
            },
            get_type_id_minor_gc_test(),
            SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                484,
            ),
            SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                484,
            ),
            UniquePtrMinorGCTestRememberedSetInvalidationOnShrinkTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MinorGCTestRememberedSetInvalidationOnShrinkTest>>(TestFactoryImplVtable::<MinorGCTestRememberedSetInvalidationOnShrinkTest>::new_minor_gc_test_remembered_set_invalidation_on_shrink_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const BYTES_TO_ALLOCATE: usize = 64 * size_of::<BasicMemberSmall>();

pub const FIRST_MEMBER_TO_INVALIDATE: usize = 64 / 2;

pub const LAST_MEMBER_TO_INVALIDATE: usize = 64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRememberedSetInvalidationOnShrinkTestTestBodyClosure {
    pub old: *mut BasicPersistent64,
}

impl MinorGCTestRememberedSetInvalidationOnShrinkTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) -> *mut BasicMemberSmall {
        (BasicPersistent64::get((*this).old) as *mut u8)
            .add(size_of::<SimpleGCedVtable<64>>())
            .add(i.wrapping_mul(size_of::<BasicMemberSmall>())) as *mut BasicMemberSmall
    }
}

impl MinorGCTestRememberedSetInvalidationOnShrinkTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_REMEMBERED_SET_INVALIDATION_ON_SHRINK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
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

impl<const N: usize> InlinedObjectInner<SimpleGCedVtable<N>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            d: -1.0,
            ref_: <BasicMember<SimpleGCedVtable<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, handle: *mut AllocationHandle)
    where
        *mut AllocationHandle: MakeGarbageCollected<SimpleGCedVtable<N>>,
    {
        (*this).d = -1.0;
        <BasicMember<SimpleGCedVtable<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(
            &raw mut (*this).ref_,
            <*mut AllocationHandle as MakeGarbageCollected<SimpleGCedVtable<N>>>::make_garbage_collected(handle),
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor)
    where
        TraceTraitImpl<SimpleGCedVtable<N>>: GetTraceDescriptor,
    {
        Visitor::trace::<SimpleGCedVtable<N>>(v, &raw const (*this).ref_);
    }
}

impl<const N: usize> InlinedObject<SimpleGCedVtable<N>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            a: -1,
            ref_: <BasicMember<SimpleGCedVtable<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new(),
            inner: InlinedObjectInner::<SimpleGCedVtable<N>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, handle: *mut AllocationHandle)
    where
        *mut AllocationHandle: MakeGarbageCollected<SimpleGCedVtable<N>>,
    {
        (*this).a = -1;
        <BasicMember<SimpleGCedVtable<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(
            &raw mut (*this).ref_,
            <*mut AllocationHandle as MakeGarbageCollected<SimpleGCedVtable<N>>>::make_garbage_collected(handle),
        );
        InlinedObjectInner::<SimpleGCedVtable<N>>::construct(&raw mut (*this).inner, handle);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor)
    where
        TraceTraitImpl<SimpleGCedVtable<N>>: GetTraceDescriptor,
    {
        Visitor::trace::<SimpleGCedVtable<N>>(v, &raw const (*this).ref_);
        Visitor::trace_object::<
            InlinedObjectInner<SimpleGCedVtable<N>>,
            TraceTraitBase<InlinedObjectInner<SimpleGCedVtable<N>>>,
        >(v, &raw const (*this).inner);
    }
}

impl<const N: usize> Trace for InlinedObjectInner<SimpleGCedVtable<N>>
where
    TraceTraitImpl<SimpleGCedVtable<N>>: GetTraceDescriptor,
{
    #[inline(always)]
    unsafe fn trace(this: *const Self, v: *mut Visitor) { InlinedObjectInner::<SimpleGCedVtable<N>>::trace(this, v) }
}

impl<const N: usize> Trace for InlinedObject<SimpleGCedVtable<N>>
where
    TraceTraitImpl<SimpleGCedVtable<N>>: GetTraceDescriptor,
{
    #[inline(always)]
    unsafe fn trace(this: *const Self, v: *mut Visitor) { InlinedObject::<SimpleGCedVtable<N>>::trace(this, v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInlinedArray<Value> {
    pub objects: [InlinedObject<Value>; NUM_OBJECTS],
    pub heap_handle: *mut HeapHandle,
    pub alloc_handle: *mut AllocationHandle,
    pub _of: std::marker::PhantomData<Value>,
}

pub const NUM_OBJECTS: usize = 16;

impl<const N: usize> GCedWithInlinedArray<SimpleGCedVtable<N>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap_handle: *mut HeapHandle, alloc_handle: *mut AllocationHandle) {
        rt::construct_array(
            &raw mut (*this).objects as *mut InlinedObject<SimpleGCedVtable<N>>,
            rt::len(&raw const (*this).objects),
            |e_1| *e_1 = InlinedObject::<SimpleGCedVtable<N>>::new(),
        );
        (*this).heap_handle = heap_handle;
        (*this).alloc_handle = alloc_handle;
    }

    #[inline]
    pub unsafe fn set_in_place_range(this: *mut Self, mut from: usize, to: usize)
    where
        *mut AllocationHandle: MakeGarbageCollected<SimpleGCedVtable<N>>,
    {
        while from != to {
            InlinedObject::<SimpleGCedVtable<N>>::construct(
                (&raw mut (*this).objects as *mut InlinedObject<SimpleGCedVtable<N>>).add(from),
                (*this).alloc_handle,
            );
            from = from.wrapping_add(1);
        }
        Self::generational_barrier_for_source_object(
            this,
            (&raw mut (*this).objects as *mut InlinedObject<SimpleGCedVtable<N>>).add(from) as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor)
    where
        TraceTraitImpl<SimpleGCedVtable<N>>: GetTraceDescriptor,
    {
        for object in rt::each_in(&raw const (*this).objects) {
            Visitor::trace_object::<
                InlinedObject<SimpleGCedVtable<N>>,
                TraceTraitBase<InlinedObject<SimpleGCedVtable<N>>>,
            >(v, object);
        }
    }

    #[inline]
    pub unsafe fn generational_barrier_for_source_object(this: *mut Self, object: *mut rt::c_void) {
        let mut params = WriteBarrierParams::new();
        let barrier_type = HeapConsistency::get_write_barrier_type_void_with_callback::<
            GenerationalBarrierForSourceObjectClosure<SimpleGCedVtable<N>>,
        >(
            object,
            &raw mut params,
            GenerationalBarrierForSourceObjectClosure::<SimpleGCedVtable<N>> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerationalBarrierForSourceObjectClosure<Value> {
    pub this_: *mut GCedWithInlinedArray<Value>,
    pub _of: std::marker::PhantomData<Value>,
}

impl<const N: usize> GenerationalBarrierForSourceObjectClosure<SimpleGCedVtable<N>> {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut HeapHandle { (*(*this).this_).heap_handle }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self) -> *mut HeapHandle;
}

impl<const N: usize> Call for GenerationalBarrierForSourceObjectClosure<SimpleGCedVtable<N>> {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> *mut HeapHandle {
        GenerationalBarrierForSourceObjectClosure::<SimpleGCedVtable<N>>::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<gtest_TypeParam_> {
    pub base: MinorGCTestForTypeVtable<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<SimpleGCedVtable<131072>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_TEST_LARGE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            array = BasicPersistentLarge::construct_large(
                make_garbage_collected_5::<
                    *mut HeapHandle,
                    *mut AllocationHandle,
                    GCedWithInlinedArray<SimpleGCedVtable<131072>>,
                    *mut HeapHandle,
                    *mut AllocationHandle,
                >(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base),
                    TestWithHeap::get_heap_handle(&raw const (*this).base.base.base),
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_500_VALUE.p() })
            )
        );
        MinorGCTest::collect_minor(&raw mut (*this).base.base);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_heap_object_old(
                        BasicPersistentLarge::get(array) as *mut rt::c_void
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        625,
                        <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"remembered_objects.count( &HeapObjectHeader::FromObject(array->objects))".as_ptr(),
                    &0,
                    &SetHeapObjectHeader::count::<LazySynthThreeWayComparatorHeapObjectHeader>(
                        remembered_objects,
                        &HeapObjectHeader::from_object(
                            &raw mut (*BasicPersistentLarge::arrow(array)).objects as *mut rt::c_void,
                        ),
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            631,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            GCedWithInlinedArray::<SimpleGCedVtable<131072>>::set_in_place_range(
                BasicPersistentLarge::arrow(array),
                2,
                4,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"remembered_objects.count( &HeapObjectHeader::FromObject(array->objects))".as_ptr(),
                    &1,
                    &SetHeapObjectHeader::count::<LazySynthThreeWayComparatorHeapObjectHeader>(
                        remembered_objects,
                        &HeapObjectHeader::from_object(
                            &raw mut (*BasicPersistentLarge::arrow(array)).objects as *mut rt::c_void,
                        ),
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            636,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        run_gc_and_expect_objects_promoted::<131072>(
            &raw mut (*this).base.base,
            BasicMemberLarge::get(&raw const (*BasicPersistentLarge::arrow(array)).objects[2].ref_),
            BasicMemberLarge::get(&raw const (*BasicPersistentLarge::arrow(array)).objects[2].inner.ref_),
            BasicMemberLarge::get(&raw const (*BasicPersistentLarge::arrow(array)).objects[3].ref_),
            BasicMemberLarge::get(&raw const (*BasicPersistentLarge::arrow(array)).objects[3].inner.ref_),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<131072>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<131072>>,
        );
    }
}

impl MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<SimpleGCedVtable<64>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::construct(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_TEST_SMALL_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            array = BasicPersistentSmall::construct_small(
                make_garbage_collected_5::<
                    *mut HeapHandle,
                    *mut AllocationHandle,
                    GCedWithInlinedArray<SimpleGCedVtable<64>>,
                    *mut HeapHandle,
                    *mut AllocationHandle,
                >(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base),
                    TestWithHeap::get_heap_handle(&raw const (*this).base.base.base),
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_377_VALUE.p() })
            )
        );
        MinorGCTest::collect_minor(&raw mut (*this).base.base);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_heap_object_old(
                        BasicPersistentSmall::get(array) as *mut rt::c_void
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
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        625,
                        <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"remembered_objects.count( &HeapObjectHeader::FromObject(array->objects))".as_ptr(),
                    &0,
                    &SetHeapObjectHeader::count::<LazySynthThreeWayComparatorHeapObjectHeader>(
                        remembered_objects,
                        &HeapObjectHeader::from_object(
                            &raw mut (*BasicPersistentSmall::arrow(array)).objects as *mut rt::c_void,
                        ),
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            631,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            GCedWithInlinedArray::<SimpleGCedVtable<64>>::set_in_place_range(BasicPersistentSmall::arrow(array), 2, 4);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"remembered_objects.count( &HeapObjectHeader::FromObject(array->objects))".as_ptr(),
                    &1,
                    &SetHeapObjectHeader::count::<LazySynthThreeWayComparatorHeapObjectHeader>(
                        remembered_objects,
                        &HeapObjectHeader::from_object(
                            &raw mut (*BasicPersistentSmall::arrow(array)).objects as *mut rt::c_void,
                        ),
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            636,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        run_gc_and_expect_objects_promoted::<64>(
            &raw mut (*this).base.base,
            BasicMemberSmall::get(&raw const (*BasicPersistentSmall::arrow(array)).objects[2].ref_),
            BasicMemberSmall::get(&raw const (*BasicPersistentSmall::arrow(array)).objects[2].inner.ref_),
            BasicMemberSmall::get(&raw const (*BasicPersistentSmall::arrow(array)).objects[3].ref_),
            BasicMemberSmall::get(&raw const (*BasicPersistentSmall::arrow(array)).objects[3].inner.ref_),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForTypeVtable::<SimpleGCedVtable<64>>::destroy(
            this as *mut MinorGCTestForTypeVtable<SimpleGCedVtable<64>>,
        );
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_generational_barrier_deferred_tracing_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesLarge>::register_str::<
            MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<SimpleGCedVtable<64>>,
            MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<SimpleGCedVtable<131072>>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    615,
                );
                t_2.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"GenerationalBarrierDeferredTracing".as_ptr(),
            0,
            {
                generate_names::<SimpleGCedVtable<64>, SimpleGCedVtable<131072>>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable_2<SimpleGCedVtable<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable_2::<SimpleGCedVtable<131072>> {
        destroy: MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable::<SimpleGCedVtable<131072>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable::<SimpleGCedVtable<131072>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body:
            MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable::<SimpleGCedVtable<131072>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable_2<SimpleGCedVtable<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable_2::<SimpleGCedVtable<64>> {
        destroy: MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable::<SimpleGCedVtable<64>>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable::<SimpleGCedVtable<64>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable::<SimpleGCedVtable<64>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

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

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::register_weak_callback_method_g_ced_with_custom_weak_callback_2(visitor, this);
    }
}

pub trait CustomWeakCallbackMethod: Sized {
    unsafe fn custom_weak_callback_method(this: *mut Self, broker: LivenessBroker);
}

impl CustomWeakCallbackMethod for GCedWithCustomWeakCallback {
    #[inline(always)]
    unsafe fn custom_weak_callback_method(this: *mut Self, broker: LivenessBroker) {
        GCedWithCustomWeakCallback::custom_weak_callback_method(this, broker)
    }
}

pub static CUSTOM_CALLBACK_CALLED: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestReexecuteCustomCallbackTest {
    pub base: MinorGCTest,
}

impl MinorGCTestReexecuteCustomCallbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Create an object with additional BYTES_TO_ALLOCATE bytes.
        rt::object!(old = BasicPersistent::<GCedWithCustomWeakCallback, StrongPersistentPolicy>::construct_g_ced_with_custom_weak_callback(make_garbage_collected_allocation_handle_3::<GCedWithCustomWeakCallback, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithCustomWeakCallback, { CanContainMixins::No as i32 }>, 0>(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_426_VALUE.p() })));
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

pub static MINOR_GC_TEST_REEXECUTE_CUSTOM_CALLBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_reexecute_custom_callback_test_test_info() {
    *MINOR_GC_TEST_REEXECUTE_CUSTOM_CALLBACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMinorGCTestReexecuteCustomCallbackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReexecuteCustomCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    665,
                );
                t_2.live()
            },
            get_type_id_minor_gc_test(),
            SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                665,
            ),
            SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                665,
            ),
            UniquePtrMinorGCTestReexecuteCustomCallbackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MinorGCTestReexecuteCustomCallbackTest>>(TestFactoryImplVtable::<MinorGCTestReexecuteCustomCallbackTest>::new_minor_gc_test_reexecute_custom_callback_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTestReexecuteCustomCallbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_REEXECUTE_CUSTOM_CALLBACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestAgeTableIsResetTest {
    pub base: MinorGCTest,
}

impl MinorGCTestAgeTableIsResetTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            p1 = BasicPersistent16::construct_16(
                make_garbage_collected::<
                    SimpleGCedVtable<16>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher16,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_300_VALUE.p() })
            )
        );
        rt::object!(
            p2 = BasicPersistent64::construct_64(
                make_garbage_collected::<
                    SimpleGCedVtable<64>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher64Small,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_303_VALUE.p() })
            )
        );
        rt::object!(
            p3 = BasicPersistent131072Large::construct_131072(
                make_garbage_collected_allocation_handle_5::<
                    SimpleGCedVtable<131072>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher131072Large,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_197_VALUE.p() })
            )
        );
        let page1 = BasePage::from_payload(BasicPersistent16::get(p1) as *mut rt::c_void);
        let page2 = BasePage::from_payload(BasicPersistent64::get(p2) as *mut rt::c_void);
        let page3 = BasePage::from_payload(BasicPersistent131072Large::get(p3) as *mut rt::c_void);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        697,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        698,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        699,
                        <basic_string<i8>>::to_string_view({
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
            cmp_helper_ne_ptr::<BasePage>(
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
            cmp_helper_ne_ptr::<BasePage>(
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
            cmp_helper_ne_ptr::<BasePage>(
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
        BasicPersistent16::assign_2(
            p1,
            make_garbage_collected::<SimpleGCedVtable<16>, MakeGarbageCollectedTraitInternalAllocationDispatcher16, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            ),
        );
        BasicPersistent64::assign_2(
            p2,
            make_garbage_collected::<
                SimpleGCedVtable<64>,
                MakeGarbageCollectedTraitInternalAllocationDispatcher64Small,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
        );
        BasicPersistent131072Large::assign_2(
            p3,
            make_garbage_collected_allocation_handle_5::<
                SimpleGCedVtable<131072>,
                MakeGarbageCollectedTraitInternalAllocationDispatcher131072Large,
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
        expect_page_old(BasePage::from_payload(BasicPersistent131072Large::get(p3) as *mut rt::c_void));
    }
}

pub static MINOR_GC_TEST_AGE_TABLE_IS_RESET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_age_table_is_reset_test_test_info() {
    *MINOR_GC_TEST_AGE_TABLE_IS_RESET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMinorGCTestAgeTableIsResetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AgeTableIsReset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    684,
                );
                t_2.live()
            },
            get_type_id_minor_gc_test(),
            SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                684,
            ),
            SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                684,
            ),
            UniquePtrMinorGCTestAgeTableIsResetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MinorGCTestAgeTableIsResetTest>>(
                    TestFactoryImplVtable::<MinorGCTestAgeTableIsResetTest>::new_minor_gc_test_age_table_is_reset_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTestAgeTableIsResetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_AGE_TABLE_IS_RESET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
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

impl GCOnConstruction<{ GCType::Major as i32 }> {
    #[inline]
    pub unsafe fn new(test: *mut MinorGCTest, depth: usize) -> Self {
        let this = Self { _empty: 0 };
        MinorGCTest::collect_major_with_stack(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"depth".as_ptr(),
                c"test.RememberedInConstructionObjects().size()".as_ptr(),
                &raw const depth,
                &SetHeapObjectHeader::size(MinorGCTest::remembered_in_construction_objects(test)),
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
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        this
    }
}

impl GCOnConstruction<{ GCType::Minor as i32 }> {
    #[inline]
    pub unsafe fn new(test: *mut MinorGCTest, depth: usize) -> Self {
        let this = Self { _empty: 0 };
        MinorGCTest::collect_minor_with_stack(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"depth".as_ptr(),
                c"test.RememberedInConstructionObjects().size()".as_ptr(),
                &raw const depth,
                &SetHeapObjectHeader::size(MinorGCTest::remembered_in_construction_objects(test)),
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
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        this
    }
}

pub trait New: Sized {
    unsafe fn new(test: *mut MinorGCTest, depth: usize) -> Self;
}

impl New for GCOnConstruction<{ GCType::Major as i32 }> {
    #[inline(always)]
    unsafe fn new(test: *mut MinorGCTest, depth: usize) -> Self {
        GCOnConstruction::<{ GCType::Major as i32 }>::new(test, depth)
    }
}

impl New for GCOnConstruction<{ GCType::Minor as i32 }> {
    #[inline(always)]
    unsafe fn new(test: *mut MinorGCTest, depth: usize) -> Self {
        GCOnConstruction::<{ GCType::Minor as i32 }>::new(test, depth)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InConstructionWithYoungRef<const TYPE: i32> {
    pub call_gc: GCOnConstruction<TYPE>,
    pub m: BasicMemberSmall,
}

impl<const TYPE: i32> InConstructionWithYoungRef<TYPE> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, test: *mut MinorGCTest)
    where
        GCOnConstruction<TYPE>: New,
    {
        _ = <GCOnConstruction<TYPE> as New>::new(test, 1);
        BasicMemberSmall::construct(
            &raw mut (*this).m,
            make_garbage_collected::<
                SimpleGCedVtable<64>,
                MakeGarbageCollectedTraitInternalAllocationDispatcher64Small,
                0,
            >(TestWithHeap::get_allocation_handle(test as *const TestWithHeap)),
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        Visitor::trace::<SimpleGCedVtable<64>>(v, &raw const (*this).m);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest {
    pub base: MinorGCTest,
}

impl MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected_ref_in_construction_with_young_ref::<Self, { GCType::Minor as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            this,
        );
        run_gc_and_expect_objects_promoted_with(this as *mut MinorGCTest, BasicMemberSmall::get(&raw const (*gced).m));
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

pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITH_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_revisit_in_construction_objects_minor_minor_with_stack_test_test_info() {
    *MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITH_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RevisitInConstructionObjectsMinorMinorWithStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    767,
                );
                t_2.live()
            },
            get_type_id_minor_gc_test(),
            SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                767,
            ),
            SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                767,
            ),
            UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest>>(TestFactoryImplVtable::<MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest>::new_minor_gc_test_revisit_in_construction_objects_minor_minor_with_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITH_STACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest {
    pub base: MinorGCTest,
}

impl MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            gced = BasicPersistentMinor::construct_minor(
                make_garbage_collected_ref_in_construction_with_young_ref::<Self, { GCType::Minor as i32 }>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    this
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_302_VALUE.p() })
            )
        );
        run_gc_and_expect_objects_promoted_without(
            this as *mut MinorGCTest,
            BasicMemberSmall::get(&raw const (*BasicPersistentMinor::arrow(gced)).m),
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

pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITHOUT_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_revisit_in_construction_objects_minor_minor_without_stack_test_test_info() {
    *MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITHOUT_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RevisitInConstructionObjectsMinorMinorWithoutStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    779,
                );
                t_2.live()
            },
            get_type_id_minor_gc_test(),
            SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                779,
            ),
            SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                779,
            ),
            UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest>>(TestFactoryImplVtable::<MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest>::new_minor_gc_test_revisit_in_construction_objects_minor_minor_without_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITHOUT_STACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest {
    pub base: MinorGCTest,
}

impl MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected_ref_in_construction_with_young_ref::<Self, { GCType::Major as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            this,
        );
        run_gc_and_expect_objects_promoted_with(this as *mut MinorGCTest, BasicMemberSmall::get(&raw const (*gced).m));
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

pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITH_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_revisit_in_construction_objects_major_minor_with_stack_test_test_info() {
    *MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITH_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RevisitInConstructionObjectsMajorMinorWithStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            get_type_id_minor_gc_test(),
            SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                792,
            ),
            UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest>>(TestFactoryImplVtable::<MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest>::new_minor_gc_test_revisit_in_construction_objects_major_minor_with_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITH_STACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest {
    pub base: MinorGCTest,
}

impl MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            gced = BasicPersistentMajor::construct_major(
                make_garbage_collected_ref_in_construction_with_young_ref::<Self, { GCType::Major as i32 }>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    this
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_107_VALUE.p() })
            )
        );
        run_gc_and_expect_objects_promoted_without(
            this as *mut MinorGCTest,
            BasicMemberSmall::get(&raw const (*BasicPersistentMajor::arrow(gced)).m),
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

pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITHOUT_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_revisit_in_construction_objects_major_minor_without_stack_test_test_info() {
    *MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITHOUT_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RevisitInConstructionObjectsMajorMinorWithoutStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    804,
                );
                t_2.live()
            },
            get_type_id_minor_gc_test(),
            SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                804,
            ),
            SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                804,
            ),
            UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest>>(TestFactoryImplVtable::<MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest>::new_minor_gc_test_revisit_in_construction_objects_major_minor_without_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITHOUT_STACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest {
    pub base: MinorGCTest,
}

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

pub static MINOR_GC_TEST_PREVIOUS_IN_CONSTRUCTION_OBJECTS_ARE_DROPPED_AFTER_FULL_GC_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_previous_in_construction_objects_are_dropped_after_full_gc_test_test_info() {
    *MINOR_GC_TEST_PREVIOUS_IN_CONSTRUCTION_OBJECTS_ARE_DROPPED_AFTER_FULL_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PreviousInConstructionObjectsAreDroppedAfterFullGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    817,
                );
                t_2.live()
            },
            get_type_id_minor_gc_test(),
            SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                817,
            ),
            UniquePtrMinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest>>(TestFactoryImplVtable::<MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest>::new_minor_gc_test_previous_in_construction_objects_are_dropped_after_full_gc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_PREVIOUS_IN_CONSTRUCTION_OBJECTS_ARE_DROPPED_AFTER_FULL_GC_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedInConstructionWithYoungRef {
    pub current_depth: usize,
    pub max_depth: usize,
    pub next: BasicMemberNestedInConstructionWithYoungRef,
    pub call_gc: GCOnConstruction<{ GCType::Minor as i32 }>,
    pub m: BasicMemberSmall,
}

impl NestedInConstructionWithYoungRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, test: *mut MinorGCTest, depth: usize) {
        Self::construct_with_max_depth(this, test, 1, depth);
    }

    #[inline]
    pub unsafe fn construct_with_max_depth(
        this: *mut Self,
        test: *mut MinorGCTest,
        current_depth: usize,
        mut max_depth: usize,
    ) {
        (*this).current_depth = current_depth;
        (*this).max_depth = max_depth;
        {
            let mut t = rt::room!(usize);
            BasicMemberNestedInConstructionWithYoungRef::construct(
                &raw mut (*this).next,
                if current_depth != max_depth {
                    make_garbage_collected_allocation_handle_7::<MinorGCTest, usize, usize, Self, usize, *mut usize>(
                        TestWithHeap::get_allocation_handle(test as *const TestWithHeap),
                        test,
                        {
                            t = current_depth.wrapping_add(1);
                            &raw mut t
                        },
                        &raw mut max_depth,
                    )
                } else {
                    std::ptr::null_mut::<Self>()
                },
            );
        }
        _ = GCOnConstruction::<{ GCType::Minor as i32 }>::new(test, current_depth);
        BasicMemberSmall::construct(
            &raw mut (*this).m,
            make_garbage_collected::<
                SimpleGCedVtable<64>,
                MakeGarbageCollectedTraitInternalAllocationDispatcher64Small,
                0,
            >(TestWithHeap::get_allocation_handle(test as *const TestWithHeap)),
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        Visitor::trace::<Self>(v, &raw const (*this).next);
        Visitor::trace::<SimpleGCedVtable<64>>(v, &raw const (*this).m);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitNestedInConstructionObjectsTest {
    pub base: MinorGCTest,
}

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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size: 52,
                                _of: std::marker::PhantomData,
                            },
                            875,
                            <basic_string<i8>>::to_string_view({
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
                        assertion_result: AssertionResult::from_bool(is_heap_object_old(
                            BasicMemberSmall::to_small_ptr(&raw const (*p).m) as *mut rt::c_void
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
                                __data: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size: 52,
                                _of: std::marker::PhantomData,
                            },
                            876,
                            <basic_string<i8>>::to_string_view({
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
            p = BasicMemberNestedInConstructionWithYoungRef::get(&raw const (*p).next);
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

pub static MINOR_GC_TEST_REVISIT_NESTED_IN_CONSTRUCTION_OBJECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_revisit_nested_in_construction_objects_test_test_info() {
    *MINOR_GC_TEST_REVISIT_NESTED_IN_CONSTRUCTION_OBJECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMinorGCTestRevisitNestedInConstructionObjectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RevisitNestedInConstructionObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    865,
                );
                t_2.live()
            },
            get_type_id_minor_gc_test(),
            SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                865,
            ),
            SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                865,
            ),
            UniquePtrMinorGCTestRevisitNestedInConstructionObjectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MinorGCTestRevisitNestedInConstructionObjectsTest>>(TestFactoryImplVtable::<MinorGCTestRevisitNestedInConstructionObjectsTest>::new_minor_gc_test_revisit_nested_in_construction_objects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTestRevisitNestedInConstructionObjectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MINOR_GC_TEST_REVISIT_NESTED_IN_CONSTRUCTION_OBJECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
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
