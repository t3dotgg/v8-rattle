// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/minor-gc-unittest.cc

use crate::include::cppgc::allocation::AdditionalBytes;
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::heap_consistency::{HeapConsistency, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, CagedHeapLocalData, age_table_age};
use crate::include::cppgc::internal::write_barrier::{WriteBarrier_Params, write_barrier_type};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::sentinel_pointer::kSentinelPointer;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::includes::includes_e7be;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__functional::operations::less_void_ptr;
use crate::src::copies::lib::initializer_list::initializer_list_void_ptr;
use crate::src::copies::lib::set::{set_HeapObjectHeader_ptr, set_void_ptr};
use crate::src::heap::base::basic_slot_set::{BasicSlotSet_4, KEEP_SLOT, SlotCallbackResult};
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_2040, MakeGarbageCollected_38d8, MakeGarbageCollected_4f4f, MakeGarbageCollected_5372,
    MakeGarbageCollected_545e, MakeGarbageCollected_71fd, MakeGarbageCollected_784b, MakeGarbageCollected_8ca9,
    MakeGarbageCollected_Large, MakeGarbageCollected_SimpleGCed_16, MakeGarbageCollected_Small,
    MakeGarbageCollected_Small_AdditionalBytes, MakeGarbageCollected_aebf,
    cppgc_MakeGarbageCollected_GCedWithCustomWeakCallback_AllocationHandle_ref_336_76e1f,
};
use crate::test_::unittests::copies::include::cppgc::explicit_management::{
    FreeUnreferencedObject_Large, FreeUnreferencedObject_Small, Resize_Small,
};
use crate::test_::unittests::copies::include::cppgc::garbage_collected::GarbageCollected_SimpleGCedBase;
use crate::test_::unittests::copies::include::cppgc::member::{
    BasicMember_5294, BasicMember_Large_757b, BasicMember_SimpleGCedBase_9e4f, BasicMember_Small_7548,
};
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_3387, BasicPersistent_462b, BasicPersistent_7fe2, BasicPersistent_Large_StrongPersistentPolicy,
    BasicPersistent_SimpleGCed_16_0d75, BasicPersistent_Small_StrongPersistentPolicy, BasicPersistent_aa38,
    BasicPersistent_b189, BasicPersistent_f07d,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4c5b_a4c5b, __Cr_unique_ptr_4d13_67d4afacdd7c4d13, __Cr_unique_ptr_c675_0c675, make_unique_0848,
    make_unique_3739, make_unique_4afa, make_unique_5877, make_unique_5b9f, make_unique_7e67, make_unique_7e75,
    make_unique_b4cb, make_unique_d1d7, unique_ptr_46b9, unique_ptr_6821, unique_ptr_69e8, unique_ptr_b6b2,
    unique_ptr_ee66, unique_ptr_eee7,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_01d94, __Cr_source_location___impl_value_081ae,
    __Cr_source_location___impl_value_0c192, __Cr_source_location___impl_value_101c8,
    __Cr_source_location___impl_value_1a428, __Cr_source_location___impl_value_2b010,
    __Cr_source_location___impl_value_3217b, __Cr_source_location___impl_value_38230,
    __Cr_source_location___impl_value_62c43, __Cr_source_location___impl_value_75b43,
    __Cr_source_location___impl_value_84125, __Cr_source_location___impl_value_86d2f,
    __Cr_source_location___impl_value_975c1, __Cr_source_location___impl_value_a16f4,
    __Cr_source_location___impl_value_a2f74, __Cr_source_location___impl_value_a74c7,
    __Cr_source_location___impl_value_a7a07, __Cr_source_location___impl_value_b2228,
    __Cr_source_location___impl_value_ba1c5, __Cr_source_location___impl_value_bc49f,
    __Cr_source_location___impl_value_ca08c, __Cr_source_location___impl_value_ca796,
    __Cr_source_location___impl_value_cf180, __Cr_source_location___impl_value_e35da,
};
use crate::test_::unittests::copies::src::heap::cppgc_internal::heap_visitor::HeapVisitor_RememberedSetExtractor;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperNE_Age_Age, CmpHelperNE_BasePage_ptr_BasePage_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GenerateNames_61a0, GetTypeId_MinorGCTest, SuiteApiResolver_MinorGCTest, TypeParameterizedTest_1226,
    TypeParameterizedTest_2b98, TypeParameterizedTest_478b, TypeParameterizedTest_5048, TypeParameterizedTest_5b0c,
    TypeParameterizedTest_646c, TypeParameterizedTest_6885, TypeParameterizedTest_9778, TypeParameterizedTest_f90a,
};
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub unsafe fn IsHeapObjectYoung(obj: *mut rt::c_void) -> bool {
    HeapObjectHeader::IsYoung_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(obj))
}

pub unsafe fn IsHeapObjectOld(obj: *mut rt::c_void) -> bool { !IsHeapObjectYoung(obj) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCedBase_vtable {
    pub destroy: unsafe fn(*mut SimpleGCedBase),
    pub delete: unsafe fn(*mut SimpleGCedBase),
    pub Trace: unsafe fn(*const SimpleGCedBase, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCedBase {
    pub vptr: *const rt::Table,
    pub next: BasicMember_SimpleGCedBase_9e4f,
}

pub static SimpleGCedBase_VTABLE: rt::Const<(rt::VTable<SimpleGCedBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimpleGCedBase_vtable {
        destroy: SimpleGCedBase::dtor,
        delete: |p0| unsafe {
            SimpleGCedBase::dtor(p0);
            GarbageCollected_SimpleGCedBase::op_delete(p0 as *mut rt::c_void);
        },
        Trace: SimpleGCedBase::Trace,
    },
},));

impl SimpleGCedBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const SimpleGCedBase_VTABLE.0.0.slots as *const rt::Table,
            next: BasicMember_SimpleGCedBase_9e4f::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const SimpleGCedBase_VTABLE.0.0.slots as *const rt::Table;
        *SimpleGCedBase_destructed_objects.p() = (*SimpleGCedBase_destructed_objects.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_SimpleGCedBase(v, &raw const (*this).next);
    }
}

pub static SimpleGCedBase_destructed_objects: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Large_vtable {
    pub destroy: unsafe fn(*mut Large),
    pub delete: unsafe fn(*mut Large),
    pub Trace: unsafe fn(*const Large, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Large {
    pub vptr: *const rt::Table,
    pub next: BasicMember_SimpleGCedBase_9e4f,
    pub array: [i8; 131072],
}

pub static Large_VTABLE: rt::Const<(rt::VTable<Large_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Large_vtable {
        destroy: Large::dtor,
        delete: |p0| unsafe {
            Large::dtor(p0);
            GarbageCollected_SimpleGCedBase::op_delete(p0 as *mut rt::c_void);
        },
        Trace: |p0, p1| unsafe { SimpleGCedBase::Trace(p0 as *const SimpleGCedBase, p1) },
    },
},));

impl Large {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let made_1 = SimpleGCedBase::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 12usize);
        (*this).vptr = &raw const Large_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimpleGCedBase::dtor(this as *mut SimpleGCedBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCed_16_vtable {
    pub destroy: unsafe fn(*mut SimpleGCed_16),
    pub delete: unsafe fn(*mut SimpleGCed_16),
    pub Trace: unsafe fn(*const SimpleGCed_16, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCed_16 {
    pub vptr: *const rt::Table,
    pub next: BasicMember_SimpleGCedBase_9e4f,
    pub array: [i8; 16],
}

pub static SimpleGCed_16_VTABLE: rt::Const<(rt::VTable<SimpleGCed_16_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimpleGCed_16_vtable {
        destroy: SimpleGCed_16::dtor,
        delete: |p0| unsafe {
            SimpleGCed_16::dtor(p0);
            GarbageCollected_SimpleGCedBase::op_delete(p0 as *mut rt::c_void);
        },
        Trace: |p0, p1| unsafe { SimpleGCedBase::Trace(p0 as *const SimpleGCedBase, p1) },
    },
},));

impl SimpleGCed_16 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            next: rt::zeroed!(BasicMember_SimpleGCedBase_9e4f),
            array: [0; 16],
        };
        let made_1 = SimpleGCedBase::new();
        rt::copy_bytes(&raw mut this as *mut u8, &raw const made_1 as *const u8, 12usize);
        this.vptr = &raw const SimpleGCed_16_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimpleGCedBase::dtor(this as *mut SimpleGCedBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Small_vtable {
    pub destroy: unsafe fn(*mut Small),
    pub delete: unsafe fn(*mut Small),
    pub Trace: unsafe fn(*const Small, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Small {
    pub vptr: *const rt::Table,
    pub next: BasicMember_SimpleGCedBase_9e4f,
    pub array: [i8; 64],
}

pub static Small_VTABLE: rt::Const<(rt::VTable<Small_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Small_vtable {
        destroy: Small::dtor,
        delete: |p0| unsafe {
            Small::dtor(p0);
            GarbageCollected_SimpleGCedBase::op_delete(p0 as *mut rt::c_void);
        },
        Trace: |p0, p1| unsafe { SimpleGCedBase::Trace(p0 as *const SimpleGCedBase, p1) },
    },
},));

impl Small {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            next: rt::zeroed!(BasicMember_SimpleGCedBase_9e4f),
            array: [0; 64],
        };
        let made_1 = SimpleGCedBase::new();
        rt::copy_bytes(&raw mut this as *mut u8, &raw const made_1 as *const u8, 12usize);
        this.vptr = &raw const Small_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimpleGCedBase::dtor(this as *mut SimpleGCedBase); }
}

pub unsafe fn ExpectPageYoung(page: *mut BasePage) {
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(BasePage::contains_young_objects(page)),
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
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    65,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"page.contains_young_objects()".as_ptr(),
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
    let age_table: *mut AgeTable = &raw mut (*CagedHeapLocalData::Get()).age_table;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_Age_Age(&raw mut gtest_ar, c"AgeTable::Age::kYoung".as_ptr(), c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))".as_ptr(), &age_table_age::kYoung, &AgeTable::GetAgeForRange(age_table, CagedHeap::OffsetFromAddress_usize(BasePage::PayloadStart(page) as *const rt::c_void), CagedHeap::OffsetFromAddress_usize(BasePage::PayloadEnd(page) as *const rt::c_void)));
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
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    70,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
}

pub unsafe fn ExpectPageMixed(page: *mut BasePage) {
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(BasePage::contains_young_objects(page)),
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
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    74,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"page.contains_young_objects()".as_ptr(),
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
    let age_table: *mut AgeTable = &raw mut (*CagedHeapLocalData::Get()).age_table;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_Age_Age(&raw mut gtest_ar, c"AgeTable::Age::kMixed".as_ptr(), c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))".as_ptr(), &age_table_age::kMixed, &AgeTable::GetAgeForRange(age_table, CagedHeap::OffsetFromAddress_usize(BasePage::PayloadStart(page) as *const rt::c_void), CagedHeap::OffsetFromAddress_usize(BasePage::PayloadEnd(page) as *const rt::c_void)));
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
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    79,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
}

pub unsafe fn ExpectPageOld(page: *mut BasePage) {
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(BasePage::contains_young_objects(page)),
            expected_result: false,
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
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    83,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"page.contains_young_objects()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    let age_table: *mut AgeTable = &raw mut (*CagedHeapLocalData::Get()).age_table;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_Age_Age(&raw mut gtest_ar, c"AgeTable::Age::kOld".as_ptr(), c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))".as_ptr(), &age_table_age::kOld, &AgeTable::GetAgeForRange(age_table, CagedHeap::OffsetFromAddress_usize(BasePage::PayloadStart(page) as *const rt::c_void), CagedHeap::OffsetFromAddress_usize(BasePage::PayloadEnd(page) as *const rt::c_void)));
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
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    88,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetExtractor {
    pub slots_: set_void_ptr,
}

impl rt::Destroy for RememberedSetExtractor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RememberedSetExtractor) { RememberedSetExtractor::dtor(this) }
}

impl RememberedSetExtractor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { set_void_ptr::ctor(&raw mut (*this).slots_); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { set_void_ptr::dtor(&raw mut (*this).slots_); }

    #[inline]
    pub unsafe fn Extract(ret: *mut set_void_ptr, heap: *mut Heap) {
        let mut extractor = rt::room!(Self);
        Self::ctor(&raw mut extractor);
        let _extractor = rt::guard(&raw mut extractor);
        HeapVisitor_RememberedSetExtractor::Traverse(
            &raw mut extractor as *mut HeapVisitor_RememberedSetExtractor,
            HeapBase::raw_heap(
                crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap) as *mut HeapBase
            ),
        );
        set_void_ptr::ctor_set_void_ptr_ref(ret, &raw mut extractor.slots_);
    }

    #[inline]
    pub unsafe fn VisitPage(this: *mut Self, page: *mut BasePage) {
        let slot_set = BasePage::slot_set(page);
        if slot_set.is_null() {
            return;
        }
        let page_start = page as usize;
        let buckets_size = BasicSlotSet_4::BucketsForSize(BasePage::AllocatedSize(page));
        BasicSlotSet_4::base_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_266_f6022(
            slot_set as *mut BasicSlotSet_4,
            page_start,
            0,
            buckets_size,
            RememberedSetExtractor_VisitPage_Lambda { this_: this },
            BasicSlotSet_4::FREE_EMPTY_BUCKETS,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetExtractor_VisitPage_Lambda {
    pub this_: *mut RememberedSetExtractor,
}

impl RememberedSetExtractor_VisitPage_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        set_void_ptr::__Cr_insert_void_ptr_ref_f03fd(&raw mut (*(*this).this_).slots_, &mut (slot as *mut rt::c_void));
        KEEP_SLOT
    }
}

impl RememberedSetExtractor {
    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, page: *mut NormalPage) -> bool {
        Self::VisitPage(this, page as *mut BasePage);
        true
    }

    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, page: *mut LargePage) -> bool {
        Self::VisitPage(this, page as *mut BasePage);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_vtable {
    pub destroy: unsafe fn(*mut MinorGCTest),
    pub delete: unsafe fn(*mut MinorGCTest),
    pub SetUp: unsafe fn(*mut MinorGCTest),
    pub TearDown: unsafe fn(*mut MinorGCTest),
    pub TestBody: unsafe fn(*mut MinorGCTest),
    pub Setup: unsafe fn(*mut MinorGCTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTest_VTABLE: rt::Const<(rt::VTable<MinorGCTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTest_vtable {
        destroy: MinorGCTest::dtor,
        delete: |p0| unsafe {
            MinorGCTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const MinorGCTest_VTABLE.0.0.slots as *const rt::Table;
        // Enable young generation flag and run GC. After the first run the heap
        // will enable minor GC.
        crate::src::heap::cppgc_internal::heap::Heap::EnableGenerationalGC(
            crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                this as *const TestWithHeap,
            )),
        );
        Self::CollectMajor(this);
        *SimpleGCedBase_destructed_objects.p() = 0;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MinorGCTest_VTABLE.0.0.slots as *const rt::Table;
        HeapBase::Terminate(crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(
            TestWithHeap::GetHeap(this as *const TestWithHeap),
        ) as *mut HeapBase);
        TestWithHeap::dtor(this as *mut TestWithHeap);
    }

    #[inline]
    pub unsafe fn DestructedObjects() -> usize { *SimpleGCedBase_destructed_objects.p() }

    #[inline]
    pub unsafe fn CollectMinor(this: *mut Self) {
        crate::src::heap::cppgc_internal::heap::Heap::CollectGarbage(
            crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                this as *const TestWithHeap,
            )),
            GCConfig::MinorPreciseAtomicConfig(),
        );
    }

    #[inline]
    pub unsafe fn CollectMinorWithStack(this: *mut Self) {
        crate::src::heap::cppgc_internal::heap::Heap::CollectGarbage(
            crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                this as *const TestWithHeap,
            )),
            GCConfig::MinorConservativeAtomicConfig(),
        );
    }

    #[inline]
    pub unsafe fn CollectMajor(this: *mut Self) {
        crate::src::heap::cppgc_internal::heap::Heap::CollectGarbage(
            crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                this as *const TestWithHeap,
            )),
            GCConfig::PreciseAtomicConfig(),
        );
    }

    #[inline]
    pub unsafe fn CollectMajorWithStack(this: *mut Self) {
        crate::src::heap::cppgc_internal::heap::Heap::CollectGarbage(
            crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                this as *const TestWithHeap,
            )),
            GCConfig::ConservativeAtomicConfig(),
        );
    }

    #[inline]
    pub unsafe fn RememberedSourceObjects(this: *const Self) -> *const set_HeapObjectHeader_ptr {
        &raw const (*HeapBase::remembered_set(
            crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                this as *const TestWithHeap,
            )) as *mut HeapBase,
        ))
        .remembered_source_objects_
    }

    #[inline]
    pub unsafe fn RememberedInConstructionObjects(this: *const Self) -> *const set_HeapObjectHeader_ptr {
        &raw const (*HeapBase::remembered_set(
            crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                this as *const TestWithHeap,
            )) as *mut HeapBase,
        ))
        .remembered_in_construction_objects_
        .previous
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_Large {
    pub base: MinorGCTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_Large_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_Large),
    pub delete: unsafe fn(*mut MinorGCTestForType_Large),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_Large),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_Large),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_Large),
    pub Setup: unsafe fn(*mut MinorGCTestForType_Large) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_Large_VTABLE: rt::Const<(rt::VTable<MinorGCTestForType_Large_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MinorGCTestForType_Large_vtable {
            destroy: MinorGCTestForType_Large::dtor,
            delete: |p0| unsafe {
                MinorGCTestForType_Large::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MinorGCTestForType_Large {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTest::ctor(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) = &raw const MinorGCTestForType_Large_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_Small {
    pub base: MinorGCTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_Small_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_Small),
    pub delete: unsafe fn(*mut MinorGCTestForType_Small),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_Small),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_Small),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_Small),
    pub Setup: unsafe fn(*mut MinorGCTestForType_Small) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_Small_VTABLE: rt::Const<(rt::VTable<MinorGCTestForType_Small_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MinorGCTestForType_Small_vtable {
            destroy: MinorGCTestForType_Small::dtor,
            delete: |p0| unsafe {
                MinorGCTestForType_Small::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MinorGCTestForType_Small {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTest::ctor(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) = &raw const MinorGCTestForType_Small_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}

pub unsafe fn RunGCAndExpectObjectsPromoted_0_1_Small(test: *mut MinorGCTest, args: *mut Small) {
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(IsHeapObjectYoung(args as *mut rt::c_void)),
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
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    201,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectYoung(args) && ...)".as_ptr(),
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
    MinorGCTest::CollectMinorWithStack(test);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(IsHeapObjectOld(args as *mut rt::c_void)),
            expected_result: true,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, string);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    215,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectOld(args) && ...)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
}

pub unsafe fn RunGCAndExpectObjectsPromoted_0_0_Large_Large_Large_Large(
    test: *mut MinorGCTest,
    args: *mut Large,
    args_3: *mut Large,
    args_4: *mut Large,
    args_5: *mut Large,
) {
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(
                IsHeapObjectYoung(args as *mut rt::c_void)
                    && (IsHeapObjectYoung(args_3 as *mut rt::c_void)
                        && (IsHeapObjectYoung(args_4 as *mut rt::c_void)
                            && IsHeapObjectYoung(args_5 as *mut rt::c_void))),
            ),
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
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    201,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectYoung(args) && ...)".as_ptr(),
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
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(
                IsHeapObjectOld(args as *mut rt::c_void)
                    && (IsHeapObjectOld(args_3 as *mut rt::c_void)
                        && (IsHeapObjectOld(args_4 as *mut rt::c_void) && IsHeapObjectOld(args_5 as *mut rt::c_void))),
            ),
            expected_result: true,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, string);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    215,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectOld(args) && ...)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
}

pub unsafe fn RunGCAndExpectObjectsPromoted_0_0_Small_Small_Small_Small(
    test: *mut MinorGCTest,
    args: *mut Small,
    args_3: *mut Small,
    args_4: *mut Small,
    args_5: *mut Small,
) {
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(
                IsHeapObjectYoung(args as *mut rt::c_void)
                    && (IsHeapObjectYoung(args_3 as *mut rt::c_void)
                        && (IsHeapObjectYoung(args_4 as *mut rt::c_void)
                            && IsHeapObjectYoung(args_5 as *mut rt::c_void))),
            ),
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
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    201,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectYoung(args) && ...)".as_ptr(),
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
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(
                IsHeapObjectOld(args as *mut rt::c_void)
                    && (IsHeapObjectOld(args_3 as *mut rt::c_void)
                        && (IsHeapObjectOld(args_4 as *mut rt::c_void) && IsHeapObjectOld(args_5 as *mut rt::c_void))),
            ),
            expected_result: true,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, string);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    215,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectOld(args) && ...)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
}

pub unsafe fn RunGCAndExpectObjectsPromoted_0_0_Small(test: *mut MinorGCTest, args: *mut Small) {
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(IsHeapObjectYoung(args as *mut rt::c_void)),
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
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    201,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectYoung(args) && ...)".as_ptr(),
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
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(IsHeapObjectOld(args as *mut rt::c_void)),
            expected_result: true,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, string);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    215,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectOld(args) && ...)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectRememberedSlotsAdded {
    pub test_: *const MinorGCTest,
    pub slots_expected_to_be_remembered_: set_void_ptr,
    pub initial_slots_: set_void_ptr,
}

impl rt::Destroy for ExpectRememberedSlotsAdded {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectRememberedSlotsAdded) { ExpectRememberedSlotsAdded::dtor(this) }
}

impl ExpectRememberedSlotsAdded {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        test: *const MinorGCTest,
        slots_expected_to_be_remembered: initializer_list_void_ptr,
    ) {
        (*this).test_ = test;
        set_void_ptr::ctor_initializer_list_void_ptr(
            &raw mut (*this).slots_expected_to_be_remembered_,
            slots_expected_to_be_remembered,
            rt::zeroed!(less_void_ptr),
        );
        RememberedSetExtractor::Extract(
            &raw mut (*this).initial_slots_,
            TestWithHeap::GetHeap(test as *const TestWithHeap),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(includes_e7be(
                    set_void_ptr::begin(&raw mut (*this).initial_slots_),
                    set_void_ptr::end(&raw mut (*this).initial_slots_),
                    set_void_ptr::begin(&raw mut (*this).slots_expected_to_be_remembered_),
                    set_void_ptr::end(&raw mut (*this).slots_expected_to_be_remembered_),
                )),
                expected_result: false,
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        228,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"std::includes(initial_slots_.begin(), initial_slots_.end(), slots_expected_to_be_remembered_.begin(), slots_expected_to_be_remembered_.end())".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut current_slots = rt::room!(set_void_ptr);
            RememberedSetExtractor::Extract(
                &raw mut current_slots,
                TestWithHeap::GetHeap((*this).test_ as *const TestWithHeap),
            );
            let _current_slots = rt::guard(&raw mut current_slots);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"initial_slots_.size() + slots_expected_to_be_remembered_.size()".as_ptr(),
                    c"current_slots.size()".as_ptr(),
                    &set_void_ptr::size(&raw const (*this).initial_slots_)
                        .wrapping_add(set_void_ptr::size(&raw const (*this).slots_expected_to_be_remembered_)),
                    &set_void_ptr::size(&raw const current_slots),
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            234,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(includes_e7be(
                        set_void_ptr::begin_const(&raw const current_slots),
                        set_void_ptr::end_const(&raw const current_slots),
                        set_void_ptr::begin(&raw mut (*this).slots_expected_to_be_remembered_),
                        set_void_ptr::end(&raw mut (*this).slots_expected_to_be_remembered_),
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                            },
                            237,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"std::includes(current_slots.begin(), current_slots.end(), slots_expected_to_be_remembered_.begin(), slots_expected_to_be_remembered_.end())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        set_void_ptr::dtor(&raw mut (*this).initial_slots_);
        set_void_ptr::dtor(&raw mut (*this).slots_expected_to_be_remembered_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectRememberedSlotsRemoved {
    pub test_: *const MinorGCTest,
    pub slots_expected_to_be_removed_: set_void_ptr,
    pub initial_slots_: set_void_ptr,
}

impl rt::Destroy for ExpectRememberedSlotsRemoved {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectRememberedSlotsRemoved) { ExpectRememberedSlotsRemoved::dtor(this) }
}

impl ExpectRememberedSlotsRemoved {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        test: *const MinorGCTest,
        slots_expected_to_be_removed: initializer_list_void_ptr,
    ) {
        (*this).test_ = test;
        set_void_ptr::ctor_initializer_list_void_ptr(
            &raw mut (*this).slots_expected_to_be_removed_,
            slots_expected_to_be_removed,
            rt::zeroed!(less_void_ptr),
        );
        RememberedSetExtractor::Extract(
            &raw mut (*this).initial_slots_,
            TestWithHeap::GetHeap(test as *const TestWithHeap),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(includes_e7be(
                    set_void_ptr::begin(&raw mut (*this).initial_slots_),
                    set_void_ptr::end(&raw mut (*this).initial_slots_),
                    set_void_ptr::begin(&raw mut (*this).slots_expected_to_be_removed_),
                    set_void_ptr::end(&raw mut (*this).slots_expected_to_be_removed_),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        257,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"std::includes(initial_slots_.begin(), initial_slots_.end(), slots_expected_to_be_removed_.begin(), slots_expected_to_be_removed_.end())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut current_slots = rt::room!(set_void_ptr);
            RememberedSetExtractor::Extract(
                &raw mut current_slots,
                TestWithHeap::GetHeap((*this).test_ as *const TestWithHeap),
            );
            let _current_slots = rt::guard(&raw mut current_slots);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"initial_slots_.size() - slots_expected_to_be_removed_.size()".as_ptr(),
                    c"current_slots.size()".as_ptr(),
                    &set_void_ptr::size(&raw const (*this).initial_slots_)
                        .wrapping_sub(set_void_ptr::size(&raw const (*this).slots_expected_to_be_removed_)),
                    &set_void_ptr::size(&raw const current_slots),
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            263,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(includes_e7be(
                        set_void_ptr::begin_const(&raw const current_slots),
                        set_void_ptr::end_const(&raw const current_slots),
                        set_void_ptr::begin(&raw mut (*this).slots_expected_to_be_removed_),
                        set_void_ptr::end(&raw mut (*this).slots_expected_to_be_removed_),
                    )),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                            },
                            266,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"std::includes(current_slots.begin(), current_slots.end(), slots_expected_to_be_removed_.begin(), slots_expected_to_be_removed_.end())".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        set_void_ptr::dtor(&raw mut (*this).initial_slots_);
        set_void_ptr::dtor(&raw mut (*this).slots_expected_to_be_removed_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectNoRememberedSlotsAdded {
    pub test_: *const MinorGCTest,
    pub initial_remembered_slots_: set_void_ptr,
}

impl rt::Destroy for ExpectNoRememberedSlotsAdded {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectNoRememberedSlotsAdded) { ExpectNoRememberedSlotsAdded::dtor(this) }
}

impl ExpectNoRememberedSlotsAdded {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, test: *const MinorGCTest) {
        (*this).test_ = test;
        RememberedSetExtractor::Extract(
            &raw mut (*this).initial_remembered_slots_,
            TestWithHeap::GetHeap(test as *const TestWithHeap),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1, set_void_ptr);
                EqHelper::Compare_set_void_ptr_set_void_ptr(
                    &raw mut gtest_ar,
                    c"initial_remembered_slots_".as_ptr(),
                    c"RememberedSetExtractor::Extract(test_.GetHeap())".as_ptr(),
                    &raw const (*this).initial_remembered_slots_,
                    {
                        RememberedSetExtractor::Extract(
                            t_1.p(),
                            TestWithHeap::GetHeap((*this).test_ as *const TestWithHeap),
                        );
                        t_1.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        set_void_ptr::dtor(&raw mut (*this).initial_remembered_slots_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_MinorCollection_Test_Large {
    pub base: MinorGCTestForType_Large,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_MinorCollection_Test_Large_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test_Large),
    pub delete: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test_Large),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test_Large),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test_Large),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test_Large),
    pub Setup: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test_Large) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_MinorCollection_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_MinorCollection_Test_Large_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_MinorCollection_Test_Large_vtable {
        destroy: MinorGCTestForType_MinorCollection_Test_Large::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_MinorCollection_Test_Large::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_MinorCollection_Test_Large::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_MinorCollection_Test_Large {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Large::ctor(this as *mut MinorGCTestForType_Large);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_MinorCollection_Test_Large_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &0,
                &MinorGCTest::DestructedObjects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        297,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        MinorGCTest::CollectMinor(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &1,
                &MinorGCTest::DestructedObjects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        299,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut no_gc_scope = rt::room!(NoGarbageCollectionScope);
            NoGarbageCollectionScope::ctor(
                &raw mut no_gc_scope,
                &raw mut (*crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(
                    TestWithHeap::GetHeap(&raw const (*this).base.base.base),
                ))
                .base_HeapBase
                .base_HeapHandle,
            );
            let _no_gc_scope = rt::guard(&raw mut no_gc_scope);
            let mut prev: *mut Large = std::ptr::null_mut::<Large>();
            for _ in 0..64usize {
                let ptr =
                    MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
                BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
                    &raw mut (*ptr).next,
                    prev as *mut SimpleGCedBase,
                );
                prev = ptr;
            }
        }
        MinorGCTest::CollectMinor(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"65u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &65,
                &MinorGCTest::DestructedObjects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Large::dtor(this as *mut MinorGCTestForType_Large); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_MinorCollection_Test_Small {
    pub base: MinorGCTestForType_Small,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_MinorCollection_Test_Small_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test_Small),
    pub delete: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test_Small),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test_Small),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test_Small),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test_Small),
    pub Setup: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test_Small) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_MinorCollection_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_MinorCollection_Test_Small_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_MinorCollection_Test_Small_vtable {
        destroy: MinorGCTestForType_MinorCollection_Test_Small::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_MinorCollection_Test_Small::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_MinorCollection_Test_Small::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_MinorCollection_Test_Small {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Small::ctor(this as *mut MinorGCTestForType_Small);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_MinorCollection_Test_Small_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &0,
                &MinorGCTest::DestructedObjects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        297,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        MinorGCTest::CollectMinor(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &1,
                &MinorGCTest::DestructedObjects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        299,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut no_gc_scope = rt::room!(NoGarbageCollectionScope);
            NoGarbageCollectionScope::ctor(
                &raw mut no_gc_scope,
                &raw mut (*crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(
                    TestWithHeap::GetHeap(&raw const (*this).base.base.base),
                ))
                .base_HeapBase
                .base_HeapHandle,
            );
            let _no_gc_scope = rt::guard(&raw mut no_gc_scope);
            let mut prev: *mut Small = std::ptr::null_mut::<Small>();
            for _ in 0..64usize {
                let ptr =
                    MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
                BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
                    &raw mut (*ptr).next,
                    prev as *mut SimpleGCedBase,
                );
                prev = ptr;
            }
        }
        MinorGCTest::CollectMinor(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"65u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &65,
                &MinorGCTest::DestructedObjects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Small::dtor(this as *mut MinorGCTestForType_Small); }
}

pub static gtest_MinorGCTestForType_MinorCollection_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_MinorCollection_registered_() {
    *gtest_MinorGCTestForType_MinorCollection_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_5b0c::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    293,
                );
                t_1.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"MinorCollection".as_ptr(),
            0,
            {
                GenerateNames_61a0(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_StickyBits_Test_Large {
    pub base: MinorGCTestForType_Large,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_StickyBits_Test_Large_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_StickyBits_Test_Large),
    pub delete: unsafe fn(*mut MinorGCTestForType_StickyBits_Test_Large),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_StickyBits_Test_Large),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_StickyBits_Test_Large),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_StickyBits_Test_Large),
    pub Setup: unsafe fn(*mut MinorGCTestForType_StickyBits_Test_Large) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_StickyBits_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_StickyBits_Test_Large_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_StickyBits_Test_Large_vtable {
        destroy: MinorGCTestForType_StickyBits_Test_Large::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_StickyBits_Test_Large::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_StickyBits_Test_Large::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_StickyBits_Test_Large {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Large::ctor(this as *mut MinorGCTestForType_Large);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_StickyBits_Test_Large_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut p1 = rt::room!(BasicPersistent_Large_StrongPersistentPolicy);
        BasicPersistent_Large_StrongPersistentPolicy::ctor(
            &raw mut p1,
            MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a2f74.p() }),
        );
        let _p1 = rt::guard(&raw mut p1);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent_Large_StrongPersistentPolicy::Get(&raw const p1) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        321,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(p1.Get()).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        MinorGCTest::CollectMajor(this as *mut MinorGCTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent_Large_StrongPersistentPolicy::Get(&raw const p1) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        323,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(p1.Get()).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &0,
                &MinorGCTest::DestructedObjects(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        324,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Large::dtor(this as *mut MinorGCTestForType_Large); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_StickyBits_Test_Small {
    pub base: MinorGCTestForType_Small,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_StickyBits_Test_Small_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_StickyBits_Test_Small),
    pub delete: unsafe fn(*mut MinorGCTestForType_StickyBits_Test_Small),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_StickyBits_Test_Small),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_StickyBits_Test_Small),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_StickyBits_Test_Small),
    pub Setup: unsafe fn(*mut MinorGCTestForType_StickyBits_Test_Small) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_StickyBits_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_StickyBits_Test_Small_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_StickyBits_Test_Small_vtable {
        destroy: MinorGCTestForType_StickyBits_Test_Small::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_StickyBits_Test_Small::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_StickyBits_Test_Small::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_StickyBits_Test_Small {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Small::ctor(this as *mut MinorGCTestForType_Small);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_StickyBits_Test_Small_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut p1 = rt::room!(BasicPersistent_Small_StrongPersistentPolicy);
        BasicPersistent_Small_StrongPersistentPolicy::ctor(
            &raw mut p1,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e35da.p() }),
        );
        let _p1 = rt::guard(&raw mut p1);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent_Small_StrongPersistentPolicy::Get(&raw const p1) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        321,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(p1.Get()).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        MinorGCTest::CollectMajor(this as *mut MinorGCTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent_Small_StrongPersistentPolicy::Get(&raw const p1) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        323,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(p1.Get()).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &0,
                &MinorGCTest::DestructedObjects(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        324,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Small::dtor(this as *mut MinorGCTestForType_Small); }
}

pub static gtest_MinorGCTestForType_StickyBits_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_StickyBits_registered_() {
    *gtest_MinorGCTestForType_StickyBits_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_f90a::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    316,
                );
                t_1.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"StickyBits".as_ptr(),
            0,
            {
                GenerateNames_61a0(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OldObjectIsNotVisited_Test_Large {
    pub base: MinorGCTestForType_Large,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OldObjectIsNotVisited_Test_Large_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test_Large),
    pub delete: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test_Large),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test_Large),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test_Large),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test_Large),
    pub Setup:
        unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test_Large) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_OldObjectIsNotVisited_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_OldObjectIsNotVisited_Test_Large_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_OldObjectIsNotVisited_Test_Large_vtable {
        destroy: MinorGCTestForType_OldObjectIsNotVisited_Test_Large::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_OldObjectIsNotVisited_Test_Large::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_OldObjectIsNotVisited_Test_Large::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_OldObjectIsNotVisited_Test_Large {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Large::ctor(this as *mut MinorGCTestForType_Large);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_OldObjectIsNotVisited_Test_Large_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut p = rt::room!(BasicPersistent_Large_StrongPersistentPolicy);
        BasicPersistent_Large_StrongPersistentPolicy::ctor(
            &raw mut p,
            MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0c192.p() }),
        );
        let _p = rt::guard(&raw mut p);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &0,
                &MinorGCTest::DestructedObjects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        332,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent_Large_StrongPersistentPolicy::Get(&raw const p) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        333,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(p.Get()).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Check that the old deleted object won't be visited during minor GC.
        let raw = BasicPersistent_Large_StrongPersistentPolicy::Release(&raw mut p);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &0,
                &MinorGCTest::DestructedObjects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        338,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(raw as *mut rt::c_void),
                )),
                expected_result: false,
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        339,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(raw).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsFree_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(raw as *mut rt::c_void),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        340,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(raw).IsFree()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        // Check that the old deleted object will be revisited in major GC.
        MinorGCTest::CollectMajor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &1,
                &MinorGCTest::DestructedObjects(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Large::dtor(this as *mut MinorGCTestForType_Large); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OldObjectIsNotVisited_Test_Small {
    pub base: MinorGCTestForType_Small,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OldObjectIsNotVisited_Test_Small_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test_Small),
    pub delete: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test_Small),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test_Small),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test_Small),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test_Small),
    pub Setup:
        unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test_Small) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_OldObjectIsNotVisited_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_OldObjectIsNotVisited_Test_Small_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_OldObjectIsNotVisited_Test_Small_vtable {
        destroy: MinorGCTestForType_OldObjectIsNotVisited_Test_Small::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_OldObjectIsNotVisited_Test_Small::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_OldObjectIsNotVisited_Test_Small::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_OldObjectIsNotVisited_Test_Small {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Small::ctor(this as *mut MinorGCTestForType_Small);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_OldObjectIsNotVisited_Test_Small_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut p = rt::room!(BasicPersistent_Small_StrongPersistentPolicy);
        BasicPersistent_Small_StrongPersistentPolicy::ctor(
            &raw mut p,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3217b.p() }),
        );
        let _p = rt::guard(&raw mut p);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &0,
                &MinorGCTest::DestructedObjects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        332,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent_Small_StrongPersistentPolicy::Get(&raw const p) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        333,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(p.Get()).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Check that the old deleted object won't be visited during minor GC.
        let raw = BasicPersistent_Small_StrongPersistentPolicy::Release(&raw mut p);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &0,
                &MinorGCTest::DestructedObjects(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        338,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(raw as *mut rt::c_void),
                )),
                expected_result: false,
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        339,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(raw).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsFree_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(raw as *mut rt::c_void),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        340,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(raw).IsFree()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        // Check that the old deleted object will be revisited in major GC.
        MinorGCTest::CollectMajor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"TestFixture::DestructedObjects()".as_ptr(),
                &1,
                &MinorGCTest::DestructedObjects(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Small::dtor(this as *mut MinorGCTestForType_Small); }
}

pub static gtest_MinorGCTestForType_OldObjectIsNotVisited_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_OldObjectIsNotVisited_registered_() {
    *gtest_MinorGCTestForType_OldObjectIsNotVisited_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_5048::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    327,
                );
                t_1.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"OldObjectIsNotVisited".as_ptr(),
            0,
            {
                GenerateNames_61a0(t_3.p());
                t_3.live()
            },
        )
    };
}

pub unsafe fn InterGenerationalPointerTest_Large_Large(test: *mut MinorGCTest, heap: *mut Heap) {
    let mut old = rt::room!(BasicPersistent_Large_StrongPersistentPolicy);
    BasicPersistent_Large_StrongPersistentPolicy::ctor(
        &raw mut old,
        MakeGarbageCollected_Large(Heap::GetAllocationHandle(heap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2b010.p() }),
    );
    let _old = rt::guard(&raw mut old);
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    BasicPersistent_Large_StrongPersistentPolicy::Get(&raw const old) as *mut rt::c_void,
                ),
            )),
            expected_result: false,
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
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    352,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"HeapObjectHeader::FromObject(old.Get()).IsYoung()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    let mut young: *mut Large = std::ptr::null_mut::<Large>();
    {
        let mut no_gc_scope = rt::room!(NoGarbageCollectionScope);
        NoGarbageCollectionScope::ctor(
            &raw mut no_gc_scope,
            &raw mut (*crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap))
                .base_HeapBase
                .base_HeapHandle,
        );
        let _no_gc_scope = rt::guard(&raw mut no_gc_scope);
        // Allocate young objects.
        for _ in 0..64usize {
            let ptr = MakeGarbageCollected_Large(Heap::GetAllocationHandle(heap));
            BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
                &raw mut (*ptr).next,
                young as *mut SimpleGCedBase,
            );
            young = ptr;
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                        HeapObjectHeader::internal_FromObject_void_ptr_e86a1(young as *mut rt::c_void),
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                            },
                            364,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"HeapObjectHeader::FromObject(young).IsYoung()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            let offset = CagedHeap::OffsetFromAddress_usize(young as *const rt::c_void);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_Age_Age(
                    &raw mut gtest_ar,
                    c"AgeTable::Age::kOld".as_ptr(),
                    c"CagedHeapLocalData::Get().age_table.GetAge(offset)".as_ptr(),
                    &age_table_age::kOld,
                    &AgeTable::GetAge(&raw const (*CagedHeapLocalData::Get()).age_table, offset),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            368,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
    }
    let remembered_set_size_before_barrier: usize = {
        rt::temp!(t_12, set_void_ptr);
        RememberedSetExtractor::Extract(t_12.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
        set_void_ptr::size(t_12.live())
    };
    // Issue generational barrier.
    BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
        &raw mut (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(&raw const old)).next,
        young as *mut SimpleGCedBase,
    );
    let remembered_set_size_after_barrier: usize = {
        rt::temp!(t_13, set_void_ptr);
        RememberedSetExtractor::Extract(t_13.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
        set_void_ptr::size(t_13.live())
    };
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"remembered_set_size_before_barrier + 1u".as_ptr(),
            c"remembered_set_size_after_barrier".as_ptr(),
            &remembered_set_size_before_barrier.wrapping_add(1),
            &raw const remembered_set_size_after_barrier,
        );
        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_14, Message);
                rt::temp!(t_16, AssertHelper);
                Message::ctor(t_14.p());
                let a_15 = t_14.live() as *const Message;
                AssertHelper::ctor(
                    t_16.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    382,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_16.live(), a_15);
            }
        }
    }
    // Check that the remembered set is visited.
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"0u".as_ptr(),
            c"MinorGCTest::DestructedObjects()".as_ptr(),
            &0,
            &MinorGCTest::DestructedObjects(),
        );
        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    387,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    {
        let mut gtest_are_: AssertionResultExpectation = {
            rt::temp!(t_20, set_void_ptr);
            RememberedSetExtractor::Extract(t_20.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
            AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(set_void_ptr::empty(t_20.live())),
                expected_result: true,
            }
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, string);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    388,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"RememberedSetExtractor::Extract(test->GetHeap()).empty()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
        }
    }
    for _ in 0..64usize {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsFree_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(young as *mut rt::c_void),
                )),
                expected_result: false,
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(young).IsFree()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(young as *mut rt::c_void),
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        392,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(young).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        young = BasicMember_SimpleGCedBase_9e4f::Get(&raw const (*young).next) as *mut Large;
    }
    BasicPersistent_Large_StrongPersistentPolicy::Release(&raw mut old);
    MinorGCTest::CollectMajor(test);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"65u".as_ptr(),
            c"MinorGCTest::DestructedObjects()".as_ptr(),
            &65,
            &MinorGCTest::DestructedObjects(),
        );
        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_33, Message);
                rt::temp!(t_35, AssertHelper);
                Message::ctor(t_33.p());
                let a_34 = t_33.live() as *const Message;
                AssertHelper::ctor(
                    t_35.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    398,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_35.live(), a_34);
            }
        }
    }
}

pub unsafe fn InterGenerationalPointerTest_Large_Small(test: *mut MinorGCTest, heap: *mut Heap) {
    let mut old = rt::room!(BasicPersistent_Large_StrongPersistentPolicy);
    BasicPersistent_Large_StrongPersistentPolicy::ctor(
        &raw mut old,
        MakeGarbageCollected_Large(Heap::GetAllocationHandle(heap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1a428.p() }),
    );
    let _old = rt::guard(&raw mut old);
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    BasicPersistent_Large_StrongPersistentPolicy::Get(&raw const old) as *mut rt::c_void,
                ),
            )),
            expected_result: false,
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
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    352,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"HeapObjectHeader::FromObject(old.Get()).IsYoung()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    let mut young: *mut Small = std::ptr::null_mut::<Small>();
    {
        let mut no_gc_scope = rt::room!(NoGarbageCollectionScope);
        NoGarbageCollectionScope::ctor(
            &raw mut no_gc_scope,
            &raw mut (*crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap))
                .base_HeapBase
                .base_HeapHandle,
        );
        let _no_gc_scope = rt::guard(&raw mut no_gc_scope);
        // Allocate young objects.
        for _ in 0..64usize {
            let ptr = MakeGarbageCollected_Small(Heap::GetAllocationHandle(heap));
            BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
                &raw mut (*ptr).next,
                young as *mut SimpleGCedBase,
            );
            young = ptr;
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                        HeapObjectHeader::internal_FromObject_void_ptr_e86a1(young as *mut rt::c_void),
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                            },
                            364,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"HeapObjectHeader::FromObject(young).IsYoung()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            let offset = CagedHeap::OffsetFromAddress_usize(young as *const rt::c_void);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_Age_Age(
                    &raw mut gtest_ar,
                    c"AgeTable::Age::kOld".as_ptr(),
                    c"CagedHeapLocalData::Get().age_table.GetAge(offset)".as_ptr(),
                    &age_table_age::kOld,
                    &AgeTable::GetAge(&raw const (*CagedHeapLocalData::Get()).age_table, offset),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            368,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
    }
    let remembered_set_size_before_barrier: usize = {
        rt::temp!(t_12, set_void_ptr);
        RememberedSetExtractor::Extract(t_12.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
        set_void_ptr::size(t_12.live())
    };
    // Issue generational barrier.
    BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
        &raw mut (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(&raw const old)).next,
        young as *mut SimpleGCedBase,
    );
    let remembered_set_size_after_barrier: usize = {
        rt::temp!(t_13, set_void_ptr);
        RememberedSetExtractor::Extract(t_13.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
        set_void_ptr::size(t_13.live())
    };
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"remembered_set_size_before_barrier + 1u".as_ptr(),
            c"remembered_set_size_after_barrier".as_ptr(),
            &remembered_set_size_before_barrier.wrapping_add(1),
            &raw const remembered_set_size_after_barrier,
        );
        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_14, Message);
                rt::temp!(t_16, AssertHelper);
                Message::ctor(t_14.p());
                let a_15 = t_14.live() as *const Message;
                AssertHelper::ctor(
                    t_16.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    382,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_16.live(), a_15);
            }
        }
    }
    // Check that the remembered set is visited.
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"0u".as_ptr(),
            c"MinorGCTest::DestructedObjects()".as_ptr(),
            &0,
            &MinorGCTest::DestructedObjects(),
        );
        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    387,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    {
        let mut gtest_are_: AssertionResultExpectation = {
            rt::temp!(t_20, set_void_ptr);
            RememberedSetExtractor::Extract(t_20.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
            AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(set_void_ptr::empty(t_20.live())),
                expected_result: true,
            }
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, string);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    388,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"RememberedSetExtractor::Extract(test->GetHeap()).empty()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
        }
    }
    for _ in 0..64usize {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsFree_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(young as *mut rt::c_void),
                )),
                expected_result: false,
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(young).IsFree()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(young as *mut rt::c_void),
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        392,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(young).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        young = BasicMember_SimpleGCedBase_9e4f::Get(&raw const (*young).next) as *mut Small;
    }
    BasicPersistent_Large_StrongPersistentPolicy::Release(&raw mut old);
    MinorGCTest::CollectMajor(test);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"65u".as_ptr(),
            c"MinorGCTest::DestructedObjects()".as_ptr(),
            &65,
            &MinorGCTest::DestructedObjects(),
        );
        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_33, Message);
                rt::temp!(t_35, AssertHelper);
                Message::ctor(t_33.p());
                let a_34 = t_33.live() as *const Message;
                AssertHelper::ctor(
                    t_35.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    398,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_35.live(), a_34);
            }
        }
    }
}

pub unsafe fn InterGenerationalPointerTest_Small_Large(test: *mut MinorGCTest, heap: *mut Heap) {
    let mut old = rt::room!(BasicPersistent_Small_StrongPersistentPolicy);
    BasicPersistent_Small_StrongPersistentPolicy::ctor(
        &raw mut old,
        MakeGarbageCollected_Small(Heap::GetAllocationHandle(heap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_01d94.p() }),
    );
    let _old = rt::guard(&raw mut old);
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    BasicPersistent_Small_StrongPersistentPolicy::Get(&raw const old) as *mut rt::c_void,
                ),
            )),
            expected_result: false,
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
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    352,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"HeapObjectHeader::FromObject(old.Get()).IsYoung()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    let mut young: *mut Large = std::ptr::null_mut::<Large>();
    {
        let mut no_gc_scope = rt::room!(NoGarbageCollectionScope);
        NoGarbageCollectionScope::ctor(
            &raw mut no_gc_scope,
            &raw mut (*crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap))
                .base_HeapBase
                .base_HeapHandle,
        );
        let _no_gc_scope = rt::guard(&raw mut no_gc_scope);
        // Allocate young objects.
        for _ in 0..64usize {
            let ptr = MakeGarbageCollected_Large(Heap::GetAllocationHandle(heap));
            BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
                &raw mut (*ptr).next,
                young as *mut SimpleGCedBase,
            );
            young = ptr;
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                        HeapObjectHeader::internal_FromObject_void_ptr_e86a1(young as *mut rt::c_void),
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                            },
                            364,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"HeapObjectHeader::FromObject(young).IsYoung()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            let offset = CagedHeap::OffsetFromAddress_usize(young as *const rt::c_void);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_Age_Age(
                    &raw mut gtest_ar,
                    c"AgeTable::Age::kOld".as_ptr(),
                    c"CagedHeapLocalData::Get().age_table.GetAge(offset)".as_ptr(),
                    &age_table_age::kOld,
                    &AgeTable::GetAge(&raw const (*CagedHeapLocalData::Get()).age_table, offset),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            368,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
    }
    let remembered_set_size_before_barrier: usize = {
        rt::temp!(t_12, set_void_ptr);
        RememberedSetExtractor::Extract(t_12.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
        set_void_ptr::size(t_12.live())
    };
    // Issue generational barrier.
    BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
        &raw mut (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(&raw const old)).next,
        young as *mut SimpleGCedBase,
    );
    let remembered_set_size_after_barrier: usize = {
        rt::temp!(t_13, set_void_ptr);
        RememberedSetExtractor::Extract(t_13.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
        set_void_ptr::size(t_13.live())
    };
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"remembered_set_size_before_barrier + 1u".as_ptr(),
            c"remembered_set_size_after_barrier".as_ptr(),
            &remembered_set_size_before_barrier.wrapping_add(1),
            &raw const remembered_set_size_after_barrier,
        );
        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_14, Message);
                rt::temp!(t_16, AssertHelper);
                Message::ctor(t_14.p());
                let a_15 = t_14.live() as *const Message;
                AssertHelper::ctor(
                    t_16.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    382,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_16.live(), a_15);
            }
        }
    }
    // Check that the remembered set is visited.
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"0u".as_ptr(),
            c"MinorGCTest::DestructedObjects()".as_ptr(),
            &0,
            &MinorGCTest::DestructedObjects(),
        );
        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    387,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    {
        let mut gtest_are_: AssertionResultExpectation = {
            rt::temp!(t_20, set_void_ptr);
            RememberedSetExtractor::Extract(t_20.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
            AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(set_void_ptr::empty(t_20.live())),
                expected_result: true,
            }
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, string);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    388,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"RememberedSetExtractor::Extract(test->GetHeap()).empty()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
        }
    }
    for _ in 0..64usize {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsFree_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(young as *mut rt::c_void),
                )),
                expected_result: false,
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(young).IsFree()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(young as *mut rt::c_void),
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        392,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(young).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        young = BasicMember_SimpleGCedBase_9e4f::Get(&raw const (*young).next) as *mut Large;
    }
    BasicPersistent_Small_StrongPersistentPolicy::Release(&raw mut old);
    MinorGCTest::CollectMajor(test);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"65u".as_ptr(),
            c"MinorGCTest::DestructedObjects()".as_ptr(),
            &65,
            &MinorGCTest::DestructedObjects(),
        );
        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_33, Message);
                rt::temp!(t_35, AssertHelper);
                Message::ctor(t_33.p());
                let a_34 = t_33.live() as *const Message;
                AssertHelper::ctor(
                    t_35.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    398,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_35.live(), a_34);
            }
        }
    }
}

pub unsafe fn InterGenerationalPointerTest_Small_Small(test: *mut MinorGCTest, heap: *mut Heap) {
    let mut old = rt::room!(BasicPersistent_Small_StrongPersistentPolicy);
    BasicPersistent_Small_StrongPersistentPolicy::ctor(
        &raw mut old,
        MakeGarbageCollected_Small(Heap::GetAllocationHandle(heap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_38230.p() }),
    );
    let _old = rt::guard(&raw mut old);
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    BasicPersistent_Small_StrongPersistentPolicy::Get(&raw const old) as *mut rt::c_void,
                ),
            )),
            expected_result: false,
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
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    352,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"HeapObjectHeader::FromObject(old.Get()).IsYoung()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    let mut young: *mut Small = std::ptr::null_mut::<Small>();
    {
        let mut no_gc_scope = rt::room!(NoGarbageCollectionScope);
        NoGarbageCollectionScope::ctor(
            &raw mut no_gc_scope,
            &raw mut (*crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap))
                .base_HeapBase
                .base_HeapHandle,
        );
        let _no_gc_scope = rt::guard(&raw mut no_gc_scope);
        // Allocate young objects.
        for _ in 0..64usize {
            let ptr = MakeGarbageCollected_Small(Heap::GetAllocationHandle(heap));
            BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
                &raw mut (*ptr).next,
                young as *mut SimpleGCedBase,
            );
            young = ptr;
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                        HeapObjectHeader::internal_FromObject_void_ptr_e86a1(young as *mut rt::c_void),
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                            },
                            364,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"HeapObjectHeader::FromObject(young).IsYoung()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            let offset = CagedHeap::OffsetFromAddress_usize(young as *const rt::c_void);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_Age_Age(
                    &raw mut gtest_ar,
                    c"AgeTable::Age::kOld".as_ptr(),
                    c"CagedHeapLocalData::Get().age_table.GetAge(offset)".as_ptr(),
                    &age_table_age::kOld,
                    &AgeTable::GetAge(&raw const (*CagedHeapLocalData::Get()).age_table, offset),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            368,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
    }
    let remembered_set_size_before_barrier: usize = {
        rt::temp!(t_12, set_void_ptr);
        RememberedSetExtractor::Extract(t_12.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
        set_void_ptr::size(t_12.live())
    };
    // Issue generational barrier.
    BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
        &raw mut (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(&raw const old)).next,
        young as *mut SimpleGCedBase,
    );
    let remembered_set_size_after_barrier: usize = {
        rt::temp!(t_13, set_void_ptr);
        RememberedSetExtractor::Extract(t_13.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
        set_void_ptr::size(t_13.live())
    };
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"remembered_set_size_before_barrier + 1u".as_ptr(),
            c"remembered_set_size_after_barrier".as_ptr(),
            &remembered_set_size_before_barrier.wrapping_add(1),
            &raw const remembered_set_size_after_barrier,
        );
        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_14, Message);
                rt::temp!(t_16, AssertHelper);
                Message::ctor(t_14.p());
                let a_15 = t_14.live() as *const Message;
                AssertHelper::ctor(
                    t_16.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    382,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_16.live(), a_15);
            }
        }
    }
    // Check that the remembered set is visited.
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"0u".as_ptr(),
            c"MinorGCTest::DestructedObjects()".as_ptr(),
            &0,
            &MinorGCTest::DestructedObjects(),
        );
        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    387,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    {
        let mut gtest_are_: AssertionResultExpectation = {
            rt::temp!(t_20, set_void_ptr);
            RememberedSetExtractor::Extract(t_20.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
            AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(set_void_ptr::empty(t_20.live())),
                expected_result: true,
            }
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, string);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                    },
                    388,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"RememberedSetExtractor::Extract(test->GetHeap()).empty()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
        }
    }
    for _ in 0..64usize {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsFree_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(young as *mut rt::c_void),
                )),
                expected_result: false,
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(young).IsFree()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(young as *mut rt::c_void),
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        392,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(young).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        young = BasicMember_SimpleGCedBase_9e4f::Get(&raw const (*young).next) as *mut Small;
    }
    BasicPersistent_Small_StrongPersistentPolicy::Release(&raw mut old);
    MinorGCTest::CollectMajor(test);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"65u".as_ptr(),
            c"MinorGCTest::DestructedObjects()".as_ptr(),
            &65,
            &MinorGCTest::DestructedObjects(),
        );
        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_33, Message);
                rt::temp!(t_35, AssertHelper);
                Message::ctor(t_33.p());
                let a_34 = t_33.live() as *const Message;
                AssertHelper::ctor(
                    t_35.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    398,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_35.live(), a_34);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large {
    pub base: MinorGCTestForType_Large,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large),
    pub delete: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large_vtable {
        destroy: MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Large::ctor(this as *mut MinorGCTestForType_Large);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InterGenerationalPointerTest_Large_Large(
            &raw mut (*this).base.base,
            TestWithHeap::GetHeap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Large::dtor(this as *mut MinorGCTestForType_Large); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small {
    pub base: MinorGCTestForType_Small,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small),
    pub delete: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small_vtable {
        destroy: MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Small::ctor(this as *mut MinorGCTestForType_Small);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InterGenerationalPointerTest_Small_Small(
            &raw mut (*this).base.base,
            TestWithHeap::GetHeap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Small::dtor(this as *mut MinorGCTestForType_Small); }
}

pub static gtest_MinorGCTestForType_InterGenerationalPointerForSamePageTypes_registered_: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_InterGenerationalPointerForSamePageTypes_registered_() {
    *gtest_MinorGCTestForType_InterGenerationalPointerForSamePageTypes_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_1226::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    401,
                );
                t_1.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"InterGenerationalPointerForSamePageTypes".as_ptr(),
            0,
            {
                GenerateNames_61a0(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large {
    pub base: MinorGCTestForType_Large,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large),
    pub delete: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large_vtable {
        destroy: MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Large::ctor(this as *mut MinorGCTestForType_Large);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InterGenerationalPointerTest_Large_Small(
            &raw mut (*this).base.base,
            TestWithHeap::GetHeap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Large::dtor(this as *mut MinorGCTestForType_Large); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small {
    pub base: MinorGCTestForType_Small,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small),
    pub delete: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small_vtable {
        destroy: MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Small::ctor(this as *mut MinorGCTestForType_Small);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InterGenerationalPointerTest_Small_Large(
            &raw mut (*this).base.base,
            TestWithHeap::GetHeap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Small::dtor(this as *mut MinorGCTestForType_Small); }
}

pub static gtest_MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_registered_: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_registered_() {
    *gtest_MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_2b98::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    406,
                );
                t_1.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"InterGenerationalPointerForDifferentPageTypes".as_ptr(),
            0,
            {
                GenerateNames_61a0(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large {
    pub base: MinorGCTestForType_Large,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large),
    pub delete: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large_vtable {
        destroy: MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Large::ctor(this as *mut MinorGCTestForType_Large);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut stack_object =
            MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large_TestBody_StackAllocated::new();
        // Try issuing generational barrier for on-stack object.
        stack_object.ptr =
            MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
        let mut params = WriteBarrier_Params::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_af291(&raw mut gtest_ar, c"subtle::HeapConsistency::WriteBarrierType::kNone".as_ptr(), c"subtle::HeapConsistency::GetWriteBarrierType( reinterpret_cast<void*>(&stack_object.ptr), stack_object.ptr, params)".as_ptr(), &write_barrier_type::kNone, &HeapConsistency::GetWriteBarrierType_void_ptr(&raw mut stack_object.ptr as *const rt::c_void, stack_object.ptr as *const rt::c_void, &raw mut params));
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        428,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Large::dtor(this as *mut MinorGCTestForType_Large); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small {
    pub base: MinorGCTestForType_Small,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small),
    pub delete: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small_vtable {
        destroy: MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Small::ctor(this as *mut MinorGCTestForType_Small);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut stack_object =
            MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small_TestBody_StackAllocated::new();
        // Try issuing generational barrier for on-stack object.
        stack_object.ptr =
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
        let mut params = WriteBarrier_Params::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_af291(&raw mut gtest_ar, c"subtle::HeapConsistency::WriteBarrierType::kNone".as_ptr(), c"subtle::HeapConsistency::GetWriteBarrierType( reinterpret_cast<void*>(&stack_object.ptr), stack_object.ptr, params)".as_ptr(), &write_barrier_type::kNone, &HeapConsistency::GetWriteBarrierType_void_ptr(&raw mut stack_object.ptr as *const rt::c_void, stack_object.ptr as *const rt::c_void, &raw mut params));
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        428,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Small::dtor(this as *mut MinorGCTestForType_Small); }
}

pub static gtest_MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_registered_: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_registered_() {
    *gtest_MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_646c::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    412,
                );
                t_1.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"OmitGenerationalBarrierForOnStackObject".as_ptr(),
            0,
            {
                GenerateNames_61a0(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small_TestBody_StackAllocated {
    pub ptr: *mut Small,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large_TestBody_StackAllocated {
    pub ptr: *mut Large,
}

impl MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large_TestBody_StackAllocated {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: std::ptr::null_mut::<Large>() } }
}

impl MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small_TestBody_StackAllocated {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: std::ptr::null_mut::<Small>() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large {
    pub base: MinorGCTestForType_Large,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large),
    pub delete: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large_vtable {
        destroy: MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Large::ctor(this as *mut MinorGCTestForType_Large);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut old = rt::room!(BasicPersistent_Large_StrongPersistentPolicy);
        BasicPersistent_Large_StrongPersistentPolicy::ctor(
            &raw mut old,
            MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_975c1.p() }),
        );
        let _old = rt::guard(&raw mut old);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent_Large_StrongPersistentPolicy::Get(&raw const old) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        438,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(old.Get()).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut unused_ = rt::room!(ExpectNoRememberedSlotsAdded);
            ExpectNoRememberedSlotsAdded::ctor(&raw mut unused_, &raw const (*this).base.base);
            let __ = rt::guard(&raw mut unused_);
            // Try issuing generational barrier for nullptr.
            BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
                &raw mut (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(&raw const old)).next,
                std::ptr::null_mut::<SimpleGCedBase>(),
            );
        }
        {
            let mut unused_ = rt::room!(ExpectNoRememberedSlotsAdded);
            ExpectNoRememberedSlotsAdded::ctor(&raw mut unused_, &raw const (*this).base.base);
            let ___2 = rt::guard(&raw mut unused_);
            // Try issuing generational barrier for sentinel.
            BasicMember_SimpleGCedBase_9e4f::op_assign(
                &raw mut (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(&raw const old)).next,
                kSentinelPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Large::dtor(this as *mut MinorGCTestForType_Large); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small {
    pub base: MinorGCTestForType_Small,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small),
    pub delete: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small_vtable {
        destroy: MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Small::ctor(this as *mut MinorGCTestForType_Small);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut old = rt::room!(BasicPersistent_Small_StrongPersistentPolicy);
        BasicPersistent_Small_StrongPersistentPolicy::ctor(
            &raw mut old,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_75b43.p() }),
        );
        let _old = rt::guard(&raw mut old);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent_Small_StrongPersistentPolicy::Get(&raw const old) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        438,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(old.Get()).IsYoung()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut unused_ = rt::room!(ExpectNoRememberedSlotsAdded);
            ExpectNoRememberedSlotsAdded::ctor(&raw mut unused_, &raw const (*this).base.base);
            let __ = rt::guard(&raw mut unused_);
            // Try issuing generational barrier for nullptr.
            BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
                &raw mut (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(&raw const old)).next,
                std::ptr::null_mut::<SimpleGCedBase>(),
            );
        }
        {
            let mut unused_ = rt::room!(ExpectNoRememberedSlotsAdded);
            ExpectNoRememberedSlotsAdded::ctor(&raw mut unused_, &raw const (*this).base.base);
            let ___2 = rt::guard(&raw mut unused_);
            // Try issuing generational barrier for sentinel.
            BasicMember_SimpleGCedBase_9e4f::op_assign(
                &raw mut (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(&raw const old)).next,
                kSentinelPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Small::dtor(this as *mut MinorGCTestForType_Small); }
}

pub static gtest_MinorGCTestForType_OmitGenerationalBarrierForSentinels_registered_: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_OmitGenerationalBarrierForSentinels_registered_() {
    *gtest_MinorGCTestForType_OmitGenerationalBarrierForSentinels_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_6885::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    431,
                );
                t_1.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"OmitGenerationalBarrierForSentinels".as_ptr(),
            0,
            {
                GenerateNames_61a0(t_3.p());
                t_3.live()
            },
        )
    };
}

pub unsafe fn TestRememberedSetInvalidation_Large_Large(test: *mut MinorGCTest) {
    let mut old = rt::room!(BasicPersistent_Large_StrongPersistentPolicy);
    BasicPersistent_Large_StrongPersistentPolicy::ctor(
        &raw mut old,
        MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a74c7.p() }),
    );
    let _old = rt::guard(&raw mut old);
    MinorGCTest::CollectMinor(test);
    let young = MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap));
    {
        let mut unused_ = rt::room!(ExpectRememberedSlotsAdded);
        ExpectRememberedSlotsAdded::ctor(
            &raw mut unused_,
            test,
            initializer_list_void_ptr {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(&raw const old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let __ = rt::guard(&raw mut unused_);
        // Issue the generational barrier.
        BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
            &raw mut (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(&raw const old)).next,
            young as *mut SimpleGCedBase,
        );
    }
    {
        let mut unused_ = rt::room!(ExpectRememberedSlotsRemoved);
        ExpectRememberedSlotsRemoved::ctor(
            &raw mut unused_,
            test,
            initializer_list_void_ptr {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(&raw const old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let ___2 = rt::guard(&raw mut unused_);
        // Release the persistent and free the old object.
        let old_raw = BasicPersistent_Large_StrongPersistentPolicy::Release(&raw mut old);
        FreeUnreferencedObject_Large(TestWithHeap::GetHeapHandle(test as *const TestWithHeap), old_raw);
    }
    // Visiting remembered slots must not fail.
    MinorGCTest::CollectMinor(test);
}

pub unsafe fn TestRememberedSetInvalidation_Large_Small(test: *mut MinorGCTest) {
    let mut old = rt::room!(BasicPersistent_Large_StrongPersistentPolicy);
    BasicPersistent_Large_StrongPersistentPolicy::ctor(
        &raw mut old,
        MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_86d2f.p() }),
    );
    let _old = rt::guard(&raw mut old);
    MinorGCTest::CollectMinor(test);
    let young = MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap));
    {
        let mut unused_ = rt::room!(ExpectRememberedSlotsAdded);
        ExpectRememberedSlotsAdded::ctor(
            &raw mut unused_,
            test,
            initializer_list_void_ptr {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(&raw const old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let __ = rt::guard(&raw mut unused_);
        // Issue the generational barrier.
        BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
            &raw mut (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(&raw const old)).next,
            young as *mut SimpleGCedBase,
        );
    }
    {
        let mut unused_ = rt::room!(ExpectRememberedSlotsRemoved);
        ExpectRememberedSlotsRemoved::ctor(
            &raw mut unused_,
            test,
            initializer_list_void_ptr {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(&raw const old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let ___2 = rt::guard(&raw mut unused_);
        // Release the persistent and free the old object.
        let old_raw = BasicPersistent_Large_StrongPersistentPolicy::Release(&raw mut old);
        FreeUnreferencedObject_Large(TestWithHeap::GetHeapHandle(test as *const TestWithHeap), old_raw);
    }
    // Visiting remembered slots must not fail.
    MinorGCTest::CollectMinor(test);
}

pub unsafe fn TestRememberedSetInvalidation_Small_Large(test: *mut MinorGCTest) {
    let mut old = rt::room!(BasicPersistent_Small_StrongPersistentPolicy);
    BasicPersistent_Small_StrongPersistentPolicy::ctor(
        &raw mut old,
        MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bc49f.p() }),
    );
    let _old = rt::guard(&raw mut old);
    MinorGCTest::CollectMinor(test);
    let young = MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap));
    {
        let mut unused_ = rt::room!(ExpectRememberedSlotsAdded);
        ExpectRememberedSlotsAdded::ctor(
            &raw mut unused_,
            test,
            initializer_list_void_ptr {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(&raw const old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let __ = rt::guard(&raw mut unused_);
        // Issue the generational barrier.
        BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
            &raw mut (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(&raw const old)).next,
            young as *mut SimpleGCedBase,
        );
    }
    {
        let mut unused_ = rt::room!(ExpectRememberedSlotsRemoved);
        ExpectRememberedSlotsRemoved::ctor(
            &raw mut unused_,
            test,
            initializer_list_void_ptr {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(&raw const old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let ___2 = rt::guard(&raw mut unused_);
        // Release the persistent and free the old object.
        let old_raw = BasicPersistent_Small_StrongPersistentPolicy::Release(&raw mut old);
        FreeUnreferencedObject_Small(TestWithHeap::GetHeapHandle(test as *const TestWithHeap), old_raw);
    }
    // Visiting remembered slots must not fail.
    MinorGCTest::CollectMinor(test);
}

pub unsafe fn TestRememberedSetInvalidation_Small_Small(test: *mut MinorGCTest) {
    let mut old = rt::room!(BasicPersistent_Small_StrongPersistentPolicy);
    BasicPersistent_Small_StrongPersistentPolicy::ctor(
        &raw mut old,
        MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_84125.p() }),
    );
    let _old = rt::guard(&raw mut old);
    MinorGCTest::CollectMinor(test);
    let young = MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap));
    {
        let mut unused_ = rt::room!(ExpectRememberedSlotsAdded);
        ExpectRememberedSlotsAdded::ctor(
            &raw mut unused_,
            test,
            initializer_list_void_ptr {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(&raw const old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let __ = rt::guard(&raw mut unused_);
        // Issue the generational barrier.
        BasicMember_SimpleGCedBase_9e4f::op_assign_SimpleGCedBase_ptr(
            &raw mut (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(&raw const old)).next,
            young as *mut SimpleGCedBase,
        );
    }
    {
        let mut unused_ = rt::room!(ExpectRememberedSlotsRemoved);
        ExpectRememberedSlotsRemoved::ctor(
            &raw mut unused_,
            test,
            initializer_list_void_ptr {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(&raw const old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let ___2 = rt::guard(&raw mut unused_);
        // Release the persistent and free the old object.
        let old_raw = BasicPersistent_Small_StrongPersistentPolicy::Release(&raw mut old);
        FreeUnreferencedObject_Small(TestWithHeap::GetHeapHandle(test as *const TestWithHeap), old_raw);
    }
    // Visiting remembered slots must not fail.
    MinorGCTest::CollectMinor(test);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large {
    pub base: MinorGCTestForType_Large,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large),
    pub delete: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large_vtable {
        destroy: MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Large::ctor(this as *mut MinorGCTestForType_Large);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestRememberedSetInvalidation_Large_Large(&raw mut (*this).base.base);
        TestRememberedSetInvalidation_Large_Small(&raw mut (*this).base.base);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Large::dtor(this as *mut MinorGCTestForType_Large); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small {
    pub base: MinorGCTestForType_Small,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small),
    pub delete: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small_vtable {
        destroy: MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Small::ctor(this as *mut MinorGCTestForType_Small);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestRememberedSetInvalidation_Small_Small(&raw mut (*this).base.base);
        TestRememberedSetInvalidation_Small_Large(&raw mut (*this).base.base);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Small::dtor(this as *mut MinorGCTestForType_Small); }
}

pub static gtest_MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_registered_: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_registered_() {
    *gtest_MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_9778::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    477,
                );
                t_1.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"RememberedSetInvalidationOnPromptlyFree".as_ptr(),
            0,
            {
                GenerateNames_61a0(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RememberedSetInvalidationOnShrink_Test {
    pub base: MinorGCTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RememberedSetInvalidationOnShrink_Test_vtable {
    pub destroy: unsafe fn(*mut MinorGCTest_RememberedSetInvalidationOnShrink_Test),
    pub delete: unsafe fn(*mut MinorGCTest_RememberedSetInvalidationOnShrink_Test),
    pub SetUp: unsafe fn(*mut MinorGCTest_RememberedSetInvalidationOnShrink_Test),
    pub TearDown: unsafe fn(*mut MinorGCTest_RememberedSetInvalidationOnShrink_Test),
    pub TestBody: unsafe fn(*mut MinorGCTest_RememberedSetInvalidationOnShrink_Test),
    pub Setup:
        unsafe fn(*mut MinorGCTest_RememberedSetInvalidationOnShrink_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTest_RememberedSetInvalidationOnShrink_Test_VTABLE: rt::Const<(
    rt::VTable<MinorGCTest_RememberedSetInvalidationOnShrink_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTest_RememberedSetInvalidationOnShrink_Test_vtable {
        destroy: MinorGCTest_RememberedSetInvalidationOnShrink_Test::dtor,
        delete: |p0| unsafe {
            MinorGCTest_RememberedSetInvalidationOnShrink_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTest_RememberedSetInvalidationOnShrink_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTest_RememberedSetInvalidationOnShrink_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTest::ctor(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTest_RememberedSetInvalidationOnShrink_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Create an object with additional kBytesToAllocate bytes.
        let mut old = rt::room!(BasicPersistent_Small_StrongPersistentPolicy);
        BasicPersistent_Small_StrongPersistentPolicy::ctor(
            &raw mut old,
            MakeGarbageCollected_Small_AdditionalBytes(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                AdditionalBytes::new(
                    MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kBytesToAllocate as u32,
                ),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b2228.p() }),
        );
        let _old = rt::guard(&raw mut old);
        let get_member = MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_Lambda { old: &raw mut old };
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        let young = MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let remembered_set_size_before_barrier: usize = {
            rt::temp!(t_1, set_void_ptr);
            RememberedSetExtractor::Extract(t_1.p(), TestWithHeap::GetHeap(&raw const (*this).base.base));
            set_void_ptr::size(t_1.live())
        };
        // Issue the generational barriers.
        for i in MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kFirstMemberToInvalidate
            ..MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kLastMemberToInvalidate
        {
            // Construct the member.
            rt::new_at(
                MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_Lambda::call(&raw const get_member, i),
                BasicMember_Small_7548::new(),
            );
            // Issue the barrier.
            BasicMember_Small_7548::op_assign(
                MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_Lambda::call(&raw const get_member, i),
                young,
            );
        }
        let remembered_set_size_after_barrier: usize = {
            rt::temp!(t_3, set_void_ptr);
            RememberedSetExtractor::Extract(t_3.p(), TestWithHeap::GetHeap(&raw const (*this).base.base));
            set_void_ptr::size(t_3.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"remembered_set_size_before_barrier + (kLastMemberToInvalidate - kFirstMemberToInvalidate)".as_ptr(),
                c"remembered_set_size_after_barrier".as_ptr(),
                &remembered_set_size_before_barrier.wrapping_add(
                    MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kLastMemberToInvalidate
                        - MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kFirstMemberToInvalidate,
                ),
                &raw const remembered_set_size_after_barrier,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        524,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Shrink the buffer for old object.
        Resize_Small(
            BasicPersistent_Small_StrongPersistentPolicy::op_deref(&raw const old),
            AdditionalBytes::new(
                (MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kBytesToAllocate / 2) as u32,
            ),
        );
        let remembered_set_after_shrink: usize = {
            rt::temp!(t_7, set_void_ptr);
            RememberedSetExtractor::Extract(t_7.p(), TestWithHeap::GetHeap(&raw const (*this).base.base));
            set_void_ptr::size(t_7.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"remembered_set_size_before_barrier".as_ptr(),
                c"remembered_set_after_shrink".as_ptr(),
                &raw const remembered_set_size_before_barrier,
                &raw const remembered_set_after_shrink,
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        533,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        // Visiting remembered slots must not fail.
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
    }
}

pub static MinorGCTest_RememberedSetInvalidationOnShrink_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MinorGCTest_RememberedSetInvalidationOnShrink_Test_test_info_() {
    *MinorGCTest_RememberedSetInvalidationOnShrink_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4d13_67d4afacdd7c4d13);
        string::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RememberedSetInvalidationOnShrink".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    484,
                );
                t_2.live()
            },
            GetTypeId_MinorGCTest(),
            SuiteApiResolver_MinorGCTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                484,
            ),
            SuiteApiResolver_MinorGCTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                484,
            ),
            __Cr_unique_ptr_4d13_67d4afacdd7c4d13::release({
                *t_4.p() = make_unique_7e67();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTest_RememberedSetInvalidationOnShrink_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}

pub const MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kTrailingMembers: usize = 64;

pub const MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kBytesToAllocate: usize =
    MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kTrailingMembers * size_of::<BasicMember_Small_7548>();

pub const MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kFirstMemberToInvalidate: usize =
    MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kTrailingMembers / 2;

pub const MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kLastMemberToInvalidate: usize =
    MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kTrailingMembers;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_Lambda {
    pub old: *mut BasicPersistent_Small_StrongPersistentPolicy,
}

impl MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) -> *mut BasicMember_Small_7548 {
        (BasicPersistent_Small_StrongPersistentPolicy::Get((*this).old) as *mut u8)
            .add(size_of::<Small>())
            .add(i.wrapping_mul(size_of::<BasicMember_Small_7548>())) as *mut BasicMember_Small_7548
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedObject_Large {
    pub a_: i32,
    pub ref_: BasicMember_Large_757b,
    pub inner: InlinedObject_Large_Inner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedObject_Small {
    pub a_: i32,
    pub ref_: BasicMember_Small_7548,
    pub inner: InlinedObject_Small_Inner,
}

impl InlinedObject_Large {
    #[inline]
    pub unsafe fn op_new(p1: usize, location: *mut rt::c_void) -> *mut rt::c_void { location }
}

impl InlinedObject_Small {
    #[inline]
    pub unsafe fn op_new(p1: usize, location: *mut rt::c_void) -> *mut rt::c_void { location }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedObject_Large_Inner {
    pub d: f64,
    pub ref_: BasicMember_Large_757b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedObject_Small_Inner {
    pub d: f64,
    pub ref_: BasicMember_Small_7548,
}

impl InlinedObject_Large_Inner {
    #[inline]
    pub unsafe fn new() -> Self { Self { d: -1.0, ref_: BasicMember_Large_757b::new() } }
}

impl InlinedObject_Small_Inner {
    #[inline]
    pub unsafe fn new() -> Self { Self { d: -1.0, ref_: BasicMember_Small_7548::new() } }
}

impl InlinedObject_Large_Inner {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, handle: *mut AllocationHandle) {
        (*this).d = -1.0;
        BasicMember_Large_757b::ctor(&raw mut (*this).ref_, MakeGarbageCollected_Large(handle));
    }
}

impl InlinedObject_Small_Inner {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, handle: *mut AllocationHandle) {
        (*this).d = -1.0;
        BasicMember_Small_7548::ctor(&raw mut (*this).ref_, MakeGarbageCollected_Small(handle));
    }
}

impl InlinedObject_Large_Inner {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) { Visitor::Trace_Large(v, &raw const (*this).ref_); }
}

impl InlinedObject_Small_Inner {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) { Visitor::Trace_Small(v, &raw const (*this).ref_); }
}

impl InlinedObject_Large {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { a_: -1, ref_: BasicMember_Large_757b::new(), inner: InlinedObject_Large_Inner::new() }
    }
}

impl InlinedObject_Small {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { a_: -1, ref_: BasicMember_Small_7548::new(), inner: InlinedObject_Small_Inner::new() }
    }
}

impl InlinedObject_Large {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, handle: *mut AllocationHandle) {
        (*this).a_ = -1;
        BasicMember_Large_757b::ctor(&raw mut (*this).ref_, MakeGarbageCollected_Large(handle));
        InlinedObject_Large_Inner::ctor(&raw mut (*this).inner, handle);
    }
}

impl InlinedObject_Small {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, handle: *mut AllocationHandle) {
        (*this).a_ = -1;
        BasicMember_Small_7548::ctor(&raw mut (*this).ref_, MakeGarbageCollected_Small(handle));
        InlinedObject_Small_Inner::ctor(&raw mut (*this).inner, handle);
    }
}

impl InlinedObject_Large {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_Large(v, &raw const (*this).ref_);
        Visitor::cppgc_Trace_Inner_Inner_ref_172_4e959(v, &raw const (*this).inner);
    }
}

impl InlinedObject_Small {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_Small(v, &raw const (*this).ref_);
        Visitor::cppgc_Trace_Inner_Inner_ref_172_3880b(v, &raw const (*this).inner);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInlinedArray_Large {
    pub objects: [InlinedObject_Large; 16],
    pub heap_handle_: *mut HeapHandle,
    pub alloc_handle_: *mut AllocationHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInlinedArray_Small {
    pub objects: [InlinedObject_Small; 16],
    pub heap_handle_: *mut HeapHandle,
    pub alloc_handle_: *mut AllocationHandle,
}

impl GCedWithInlinedArray_Large {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap_handle: *mut HeapHandle, alloc_handle: *mut AllocationHandle) {
        rt::construct_array(&raw mut (*this).objects as *mut InlinedObject_Large, 16usize, |e_1| {
            *e_1 = InlinedObject_Large::new()
        });
        (*this).heap_handle_ = heap_handle;
        (*this).alloc_handle_ = alloc_handle;
    }
}

impl GCedWithInlinedArray_Small {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap_handle: *mut HeapHandle, alloc_handle: *mut AllocationHandle) {
        rt::construct_array(&raw mut (*this).objects as *mut InlinedObject_Small, 16usize, |e_1| {
            *e_1 = InlinedObject_Small::new()
        });
        (*this).heap_handle_ = heap_handle;
        (*this).alloc_handle_ = alloc_handle;
    }
}

impl GCedWithInlinedArray_Large {
    #[inline]
    pub unsafe fn SetInPlaceRange(this: *mut Self, mut from: usize, to: usize) {
        while from != to {
            let p_1 = InlinedObject_Large::op_new(
                size_of::<InlinedObject_Large>(),
                (&raw mut (*this).objects as *mut InlinedObject_Large).add(from) as *mut rt::c_void,
            ) as *mut InlinedObject_Large;
            InlinedObject_Large::ctor(p_1, (*this).alloc_handle_);
            p_1;
            from = from.wrapping_add(1);
        }
        Self::GenerationalBarrierForSourceObject(
            this,
            (&raw mut (*this).objects as *mut InlinedObject_Large).add(from) as *mut rt::c_void,
        );
    }
}

impl GCedWithInlinedArray_Small {
    #[inline]
    pub unsafe fn SetInPlaceRange(this: *mut Self, mut from: usize, to: usize) {
        while from != to {
            let p_1 = InlinedObject_Small::op_new(
                size_of::<InlinedObject_Small>(),
                (&raw mut (*this).objects as *mut InlinedObject_Small).add(from) as *mut rt::c_void,
            ) as *mut InlinedObject_Small;
            InlinedObject_Small::ctor(p_1, (*this).alloc_handle_);
            p_1;
            from = from.wrapping_add(1);
        }
        Self::GenerationalBarrierForSourceObject(
            this,
            (&raw mut (*this).objects as *mut InlinedObject_Small).add(from) as *mut rt::c_void,
        );
    }
}

impl GCedWithInlinedArray_Large {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        for object in rt::each_in(&raw const (*this).objects) {
            Visitor::Trace_InlinedObject_Large(v, object);
        }
    }
}

impl GCedWithInlinedArray_Small {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        for object in rt::each_in(&raw const (*this).objects) {
            Visitor::Trace_InlinedObject_Small(v, object);
        }
    }
}

impl GCedWithInlinedArray_Large {
    #[inline]
    pub unsafe fn GenerationalBarrierForSourceObject(this: *mut Self, object: *mut rt::c_void) {
        let mut params = WriteBarrier_Params::new();
        let barrier_type = HeapConsistency::subtle_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_90_fe9cb(
            object,
            &raw mut params,
            GCedWithInlinedArray_Large_GenerationalBarrierForSourceObject_Lambda { this_: this },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_af291(
                &raw mut gtest_ar,
                c"HeapConsistency::WriteBarrierType::kGenerational".as_ptr(),
                c"barrier_type".as_ptr(),
                &write_barrier_type::kGenerational,
                &raw const barrier_type,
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        605,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        HeapConsistency::GenerationalBarrierForSourceObject(&raw const params, object);
    }
}

impl GCedWithInlinedArray_Small {
    #[inline]
    pub unsafe fn GenerationalBarrierForSourceObject(this: *mut Self, object: *mut rt::c_void) {
        let mut params = WriteBarrier_Params::new();
        let barrier_type = HeapConsistency::subtle_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_90_85a9e(
            object,
            &raw mut params,
            GCedWithInlinedArray_Small_GenerationalBarrierForSourceObject_Lambda { this_: this },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_af291(
                &raw mut gtest_ar,
                c"HeapConsistency::WriteBarrierType::kGenerational".as_ptr(),
                c"barrier_type".as_ptr(),
                &write_barrier_type::kGenerational,
                &raw const barrier_type,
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        605,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        HeapConsistency::GenerationalBarrierForSourceObject(&raw const params, object);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInlinedArray_Small_GenerationalBarrierForSourceObject_Lambda {
    pub this_: *mut GCedWithInlinedArray_Small,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInlinedArray_Large_GenerationalBarrierForSourceObject_Lambda {
    pub this_: *mut GCedWithInlinedArray_Large,
}

impl GCedWithInlinedArray_Large_GenerationalBarrierForSourceObject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut HeapHandle { (*(*this).this_).heap_handle_ }
}

impl GCedWithInlinedArray_Small_GenerationalBarrierForSourceObject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut HeapHandle { (*(*this).this_).heap_handle_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large {
    pub base: MinorGCTestForType_Large,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large),
    pub delete: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large_vtable {
        destroy: MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Large::ctor(this as *mut MinorGCTestForType_Large);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut array = rt::room!(BasicPersistent_f07d);
        BasicPersistent_f07d::ctor(
            &raw mut array,
            MakeGarbageCollected_2040(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base),
                TestWithHeap::GetHeapHandle(&raw const (*this).base.base.base),
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_081ae.p() }),
        );
        let _array = rt::guard(&raw mut array);
        MinorGCTest::CollectMinor(&raw mut (*this).base.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsHeapObjectOld(BasicPersistent_f07d::Get(
                    &raw const array,
                ) as *mut rt::c_void)),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        625,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectOld(array.Get())".as_ptr(),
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
        let remembered_objects: *const set_HeapObjectHeader_ptr =
            MinorGCTest::RememberedSourceObjects(&raw const (*this).base.base);
        {
            let mut unused_ = rt::room!(ExpectNoRememberedSlotsAdded);
            ExpectNoRememberedSlotsAdded::ctor(&raw mut unused_, &raw const (*this).base.base);
            let __ = rt::guard(&raw mut unused_);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"remembered_objects.count( &HeapObjectHeader::FromObject(array->objects))".as_ptr(),
                    &0,
                    &set_HeapObjectHeader_ptr::count(
                        remembered_objects,
                        &HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                            &raw mut (*BasicPersistent_f07d::op_arrow(&raw const array)).objects as *mut rt::c_void,
                        ),
                    ),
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            631,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            GCedWithInlinedArray_Large::SetInPlaceRange(BasicPersistent_f07d::op_arrow(&raw const array), 2, 4);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"remembered_objects.count( &HeapObjectHeader::FromObject(array->objects))".as_ptr(),
                    &1,
                    &set_HeapObjectHeader_ptr::count(
                        remembered_objects,
                        &HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                            &raw mut (*BasicPersistent_f07d::op_arrow(&raw const array)).objects as *mut rt::c_void,
                        ),
                    ),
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            636,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
        RunGCAndExpectObjectsPromoted_0_0_Large_Large_Large_Large(
            &raw mut (*this).base.base,
            BasicMember_Large_757b::Get(&raw const (*BasicPersistent_f07d::op_arrow(&raw const array)).objects[2].ref_),
            BasicMember_Large_757b::Get(
                &raw const (*BasicPersistent_f07d::op_arrow(&raw const array)).objects[2].inner.ref_,
            ),
            BasicMember_Large_757b::Get(&raw const (*BasicPersistent_f07d::op_arrow(&raw const array)).objects[3].ref_),
            BasicMember_Large_757b::Get(
                &raw const (*BasicPersistent_f07d::op_arrow(&raw const array)).objects[3].inner.ref_,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"remembered_objects.size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::size(remembered_objects),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        643,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Large::dtor(this as *mut MinorGCTestForType_Large); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small {
    pub base: MinorGCTestForType_Small,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small_vtable {
    pub destroy: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small),
    pub delete: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small_vtable {
        destroy: MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small::dtor,
        delete: |p0| unsafe {
            MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTestForType_Small::ctor(this as *mut MinorGCTestForType_Small);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut array = rt::room!(BasicPersistent_b189);
        BasicPersistent_b189::ctor(
            &raw mut array,
            MakeGarbageCollected_5372(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base),
                TestWithHeap::GetHeapHandle(&raw const (*this).base.base.base),
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cf180.p() }),
        );
        let _array = rt::guard(&raw mut array);
        MinorGCTest::CollectMinor(&raw mut (*this).base.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsHeapObjectOld(BasicPersistent_b189::Get(
                    &raw const array,
                ) as *mut rt::c_void)),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        625,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectOld(array.Get())".as_ptr(),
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
        let remembered_objects: *const set_HeapObjectHeader_ptr =
            MinorGCTest::RememberedSourceObjects(&raw const (*this).base.base);
        {
            let mut unused_ = rt::room!(ExpectNoRememberedSlotsAdded);
            ExpectNoRememberedSlotsAdded::ctor(&raw mut unused_, &raw const (*this).base.base);
            let __ = rt::guard(&raw mut unused_);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"remembered_objects.count( &HeapObjectHeader::FromObject(array->objects))".as_ptr(),
                    &0,
                    &set_HeapObjectHeader_ptr::count(
                        remembered_objects,
                        &HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                            &raw mut (*BasicPersistent_b189::op_arrow(&raw const array)).objects as *mut rt::c_void,
                        ),
                    ),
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            631,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            GCedWithInlinedArray_Small::SetInPlaceRange(BasicPersistent_b189::op_arrow(&raw const array), 2, 4);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"remembered_objects.count( &HeapObjectHeader::FromObject(array->objects))".as_ptr(),
                    &1,
                    &set_HeapObjectHeader_ptr::count(
                        remembered_objects,
                        &HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                            &raw mut (*BasicPersistent_b189::op_arrow(&raw const array)).objects as *mut rt::c_void,
                        ),
                    ),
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
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            636,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
        RunGCAndExpectObjectsPromoted_0_0_Small_Small_Small_Small(
            &raw mut (*this).base.base,
            BasicMember_Small_7548::Get(&raw const (*BasicPersistent_b189::op_arrow(&raw const array)).objects[2].ref_),
            BasicMember_Small_7548::Get(
                &raw const (*BasicPersistent_b189::op_arrow(&raw const array)).objects[2].inner.ref_,
            ),
            BasicMember_Small_7548::Get(&raw const (*BasicPersistent_b189::op_arrow(&raw const array)).objects[3].ref_),
            BasicMember_Small_7548::Get(
                &raw const (*BasicPersistent_b189::op_arrow(&raw const array)).objects[3].inner.ref_,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"remembered_objects.size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::size(remembered_objects),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        643,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTestForType_Small::dtor(this as *mut MinorGCTestForType_Small); }
}

pub static gtest_MinorGCTestForType_GenerationalBarrierDeferredTracing_registered_: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_GenerationalBarrierDeferredTracing_registered_() {
    *gtest_MinorGCTestForType_GenerationalBarrierDeferredTracing_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_478b::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    615,
                );
                t_1.live()
            },
            c"MinorGCTestForType".as_ptr(),
            c"GenerationalBarrierDeferredTracing".as_ptr(),
            0,
            {
                GenerateNames_61a0(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCustomWeakCallback {
    pub _empty: u8,
}

impl GCedWithCustomWeakCallback {
    #[inline]
    pub unsafe fn CustomWeakCallbackMethod(this: *mut Self, broker: LivenessBroker) {
        *GCedWithCustomWeakCallback_custom_callback_called.p() =
            (*GCedWithCustomWeakCallback_custom_callback_called.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::RegisterWeakCallbackMethod_c8d6(visitor, this);
    }
}

pub static GCedWithCustomWeakCallback_custom_callback_called: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_ReexecuteCustomCallback_Test {
    pub base: MinorGCTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_ReexecuteCustomCallback_Test_vtable {
    pub destroy: unsafe fn(*mut MinorGCTest_ReexecuteCustomCallback_Test),
    pub delete: unsafe fn(*mut MinorGCTest_ReexecuteCustomCallback_Test),
    pub SetUp: unsafe fn(*mut MinorGCTest_ReexecuteCustomCallback_Test),
    pub TearDown: unsafe fn(*mut MinorGCTest_ReexecuteCustomCallback_Test),
    pub TestBody: unsafe fn(*mut MinorGCTest_ReexecuteCustomCallback_Test),
    pub Setup: unsafe fn(*mut MinorGCTest_ReexecuteCustomCallback_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTest_ReexecuteCustomCallback_Test_VTABLE: rt::Const<(
    rt::VTable<MinorGCTest_ReexecuteCustomCallback_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTest_ReexecuteCustomCallback_Test_vtable {
        destroy: MinorGCTest_ReexecuteCustomCallback_Test::dtor,
        delete: |p0| unsafe {
            MinorGCTest_ReexecuteCustomCallback_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTest_ReexecuteCustomCallback_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTest_ReexecuteCustomCallback_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTest::ctor(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTest_ReexecuteCustomCallback_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Create an object with additional kBytesToAllocate bytes.
        let mut old = rt::room!(BasicPersistent_7fe2);
        BasicPersistent_7fe2::ctor(
            &raw mut old,
            cppgc_MakeGarbageCollected_GCedWithCustomWeakCallback_AllocationHandle_ref_336_76e1f(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ba1c5.p() }),
        );
        let _old = rt::guard(&raw mut old);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedWithCustomWeakCallback::custom_callback_called".as_ptr(),
                &1,
                GCedWithCustomWeakCallback_custom_callback_called.p(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        671,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"GCedWithCustomWeakCallback::custom_callback_called".as_ptr(),
                &2,
                GCedWithCustomWeakCallback_custom_callback_called.p(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        674,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"GCedWithCustomWeakCallback::custom_callback_called".as_ptr(),
                &3,
                GCedWithCustomWeakCallback_custom_callback_called.p(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        677,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        MinorGCTest::CollectMajor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"GCedWithCustomWeakCallback::custom_callback_called".as_ptr(),
                &4,
                GCedWithCustomWeakCallback_custom_callback_called.p(),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        681,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static MinorGCTest_ReexecuteCustomCallback_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MinorGCTest_ReexecuteCustomCallback_Test_test_info_() {
    *MinorGCTest_ReexecuteCustomCallback_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eee7);
        string::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReexecuteCustomCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    665,
                );
                t_2.live()
            },
            GetTypeId_MinorGCTest(),
            SuiteApiResolver_MinorGCTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                665,
            ),
            SuiteApiResolver_MinorGCTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                665,
            ),
            unique_ptr_eee7::release({
                *t_4.p() = make_unique_5b9f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTest_ReexecuteCustomCallback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_AgeTableIsReset_Test {
    pub base: MinorGCTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_AgeTableIsReset_Test_vtable {
    pub destroy: unsafe fn(*mut MinorGCTest_AgeTableIsReset_Test),
    pub delete: unsafe fn(*mut MinorGCTest_AgeTableIsReset_Test),
    pub SetUp: unsafe fn(*mut MinorGCTest_AgeTableIsReset_Test),
    pub TearDown: unsafe fn(*mut MinorGCTest_AgeTableIsReset_Test),
    pub TestBody: unsafe fn(*mut MinorGCTest_AgeTableIsReset_Test),
    pub Setup: unsafe fn(*mut MinorGCTest_AgeTableIsReset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTest_AgeTableIsReset_Test_VTABLE: rt::Const<(rt::VTable<MinorGCTest_AgeTableIsReset_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MinorGCTest_AgeTableIsReset_Test_vtable {
            destroy: MinorGCTest_AgeTableIsReset_Test::dtor,
            delete: |p0| unsafe {
                MinorGCTest_AgeTableIsReset_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MinorGCTest_AgeTableIsReset_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MinorGCTest_AgeTableIsReset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTest::ctor(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTest_AgeTableIsReset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut p1 = rt::room!(BasicPersistent_SimpleGCed_16_0d75);
        BasicPersistent_SimpleGCed_16_0d75::ctor(
            &raw mut p1,
            MakeGarbageCollected_SimpleGCed_16(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca08c.p() }),
        );
        let _p1 = rt::guard(&raw mut p1);
        let mut p2 = rt::room!(BasicPersistent_Small_StrongPersistentPolicy);
        BasicPersistent_Small_StrongPersistentPolicy::ctor(
            &raw mut p2,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a7a07.p() }),
        );
        let _p2 = rt::guard(&raw mut p2);
        let mut p3 = rt::room!(BasicPersistent_Large_StrongPersistentPolicy);
        BasicPersistent_Large_StrongPersistentPolicy::ctor(
            &raw mut p3,
            MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a16f4.p() }),
        );
        let _p3 = rt::guard(&raw mut p3);
        let page1 = BasePage::internal_FromPayload_void_ptr_18f29(
            BasicPersistent_SimpleGCed_16_0d75::Get(&raw const p1) as *mut rt::c_void,
        );
        let page2 = BasePage::internal_FromPayload_void_ptr_18f29(BasicPersistent_Small_StrongPersistentPolicy::Get(
            &raw const p2,
        ) as *mut rt::c_void);
        let page3 = BasePage::internal_FromPayload_void_ptr_18f29(BasicPersistent_Large_StrongPersistentPolicy::Get(
            &raw const p3,
        ) as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasePage::is_large(page1)),
                expected_result: false,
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        697,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"page1->is_large()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasePage::is_large(page2)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        698,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"page2->is_large()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasePage::is_large(page3)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                        },
                        699,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"page3->is_large()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_BasePage_ptr_BasePage_ptr(
                &raw mut gtest_ar,
                c"page1".as_ptr(),
                c"page2".as_ptr(),
                &raw const page1,
                &raw const page2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        701,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_BasePage_ptr_BasePage_ptr(
                &raw mut gtest_ar,
                c"page1".as_ptr(),
                c"page3".as_ptr(),
                &raw const page1,
                &raw const page3,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        702,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_BasePage_ptr_BasePage_ptr(
                &raw mut gtest_ar,
                c"page2".as_ptr(),
                c"page3".as_ptr(),
                &raw const page2,
                &raw const page3,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        703,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
        // First, expect all the pages to be young.
        ExpectPageYoung(page1);
        ExpectPageYoung(page2);
        ExpectPageYoung(page3);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        // Expect pages to be promoted after the minor GC.
        ExpectPageOld(page1);
        ExpectPageOld(page2);
        ExpectPageOld(page3);
        // Allocate another objects on the normal pages and a new large page.
        BasicPersistent_SimpleGCed_16_0d75::op_assign(
            &raw mut p1,
            MakeGarbageCollected_SimpleGCed_16(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
        );
        BasicPersistent_Small_StrongPersistentPolicy::op_assign(
            &raw mut p2,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
        );
        BasicPersistent_Large_StrongPersistentPolicy::op_assign(
            &raw mut p3,
            MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
        );
        // Expect now the normal pages to be mixed.
        ExpectPageMixed(page1);
        ExpectPageMixed(page2);
        // The large page must remain old.
        ExpectPageOld(page3);
        MinorGCTest::CollectMajor(this as *mut MinorGCTest);
        // After major GC all the pages must also become old.
        ExpectPageOld(page1);
        ExpectPageOld(page2);
        ExpectPageOld(BasePage::internal_FromPayload_void_ptr_18f29(
            BasicPersistent_Large_StrongPersistentPolicy::Get(&raw const p3) as *mut rt::c_void,
        ));
    }
}

pub static MinorGCTest_AgeTableIsReset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MinorGCTest_AgeTableIsReset_Test_test_info_() {
    *MinorGCTest_AgeTableIsReset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4c5b_a4c5b);
        string::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AgeTableIsReset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    684,
                );
                t_2.live()
            },
            GetTypeId_MinorGCTest(),
            SuiteApiResolver_MinorGCTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                684,
            ),
            SuiteApiResolver_MinorGCTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                684,
            ),
            __Cr_unique_ptr_4c5b_a4c5b::release({
                *t_4.p() = make_unique_4afa();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTest_AgeTableIsReset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCOnConstruction_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCOnConstruction_0 {
    pub _empty: u8,
}

impl GCOnConstruction_1 {
    #[inline]
    pub unsafe fn new(test: *mut MinorGCTest, depth: usize) -> Self {
        let this = Self { _empty: 0 };
        MinorGCTest::CollectMajorWithStack(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"depth".as_ptr(),
                c"test.RememberedInConstructionObjects().size()".as_ptr(),
                &raw const depth,
                &set_HeapObjectHeader_ptr::size(MinorGCTest::RememberedInConstructionObjects(test)),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        this
    }
}

impl GCOnConstruction_0 {
    #[inline]
    pub unsafe fn new(test: *mut MinorGCTest, depth: usize) -> Self {
        let this = Self { _empty: 0 };
        MinorGCTest::CollectMinorWithStack(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"depth".as_ptr(),
                c"test.RememberedInConstructionObjects().size()".as_ptr(),
                &raw const depth,
                &set_HeapObjectHeader_ptr::size(MinorGCTest::RememberedInConstructionObjects(test)),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InConstructionWithYoungRef_1 {
    pub call_gc: GCOnConstruction_1,
    pub m: BasicMember_Small_7548,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InConstructionWithYoungRef_0 {
    pub call_gc: GCOnConstruction_0,
    pub m: BasicMember_Small_7548,
}

impl InConstructionWithYoungRef_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, test: *mut MinorGCTest) {
        _ = GCOnConstruction_1::new(test, 1);
        BasicMember_Small_7548::ctor(
            &raw mut (*this).m,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap)),
        );
    }
}

impl InConstructionWithYoungRef_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, test: *mut MinorGCTest) {
        _ = GCOnConstruction_0::new(test, 1);
        BasicMember_Small_7548::ctor(
            &raw mut (*this).m,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap)),
        );
    }
}

impl InConstructionWithYoungRef_1 {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) { Visitor::Trace_Small(v, &raw const (*this).m); }
}

impl InConstructionWithYoungRef_0 {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) { Visitor::Trace_Small(v, &raw const (*this).m); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test {
    pub base: MinorGCTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test_vtable {
    pub destroy: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test),
    pub delete: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test),
    pub SetUp: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test),
    pub TearDown: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test),
    pub TestBody: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test),
    pub Setup: unsafe fn(
        *mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test_VTABLE: rt::Const<(
    rt::VTable<MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test_vtable {
        destroy: MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test::dtor,
        delete: |p0| unsafe {
            MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTest::ctor(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let gced = MakeGarbageCollected_38d8(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), this);
        RunGCAndExpectObjectsPromoted_0_1_Small(
            this as *mut MinorGCTest,
            BasicMember_Small_7548::Get(&raw const (*gced).m),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::size(MinorGCTest::RememberedInConstructionObjects(
                    this as *const MinorGCTest,
                )),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        776,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test_test_info_() {
    *MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b6b2);
        string::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RevisitInConstructionObjectsMinorMinorWithStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    767,
                );
                t_2.live()
            },
            GetTypeId_MinorGCTest(),
            SuiteApiResolver_MinorGCTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                767,
            ),
            SuiteApiResolver_MinorGCTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                767,
            ),
            unique_ptr_b6b2::release({
                *t_4.p() = make_unique_d1d7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test {
    pub base: MinorGCTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test_vtable {
    pub destroy: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test),
    pub delete: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test),
    pub SetUp: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test),
    pub TearDown: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test),
    pub TestBody: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test),
    pub Setup: unsafe fn(
        *mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test_VTABLE: rt::Const<(
    rt::VTable<MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test_vtable {
        destroy: MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test::dtor,
        delete: |p0| unsafe {
            MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTest::ctor(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut gced = rt::room!(BasicPersistent_aa38);
        BasicPersistent_aa38::ctor(
            &raw mut gced,
            MakeGarbageCollected_71fd(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), this),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_101c8.p() }),
        );
        let _gced = rt::guard(&raw mut gced);
        RunGCAndExpectObjectsPromoted_0_0_Small(
            this as *mut MinorGCTest,
            BasicMember_Small_7548::Get(&raw const (*BasicPersistent_aa38::op_arrow(&raw const gced)).m),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::size(MinorGCTest::RememberedInConstructionObjects(
                    this as *const MinorGCTest,
                )),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        789,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test_test_info_() {
    *MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c675_0c675);
        string::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RevisitInConstructionObjectsMinorMinorWithoutStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    779,
                );
                t_2.live()
            },
            GetTypeId_MinorGCTest(),
            SuiteApiResolver_MinorGCTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                779,
            ),
            SuiteApiResolver_MinorGCTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                779,
            ),
            __Cr_unique_ptr_c675_0c675::release({
                *t_4.p() = make_unique_5877();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test {
    pub base: MinorGCTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test_vtable {
    pub destroy: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test),
    pub delete: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test),
    pub SetUp: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test),
    pub TearDown: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test),
    pub TestBody: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test),
    pub Setup: unsafe fn(
        *mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test_VTABLE: rt::Const<(
    rt::VTable<MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test_vtable {
        destroy: MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test::dtor,
        delete: |p0| unsafe {
            MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTest::ctor(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let gced = MakeGarbageCollected_aebf(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), this);
        RunGCAndExpectObjectsPromoted_0_1_Small(
            this as *mut MinorGCTest,
            BasicMember_Small_7548::Get(&raw const (*gced).m),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::size(MinorGCTest::RememberedInConstructionObjects(
                    this as *const MinorGCTest,
                )),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        801,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test_test_info_() {
    *MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_69e8);
        string::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RevisitInConstructionObjectsMajorMinorWithStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            GetTypeId_MinorGCTest(),
            SuiteApiResolver_MinorGCTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver_MinorGCTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_69e8::release({
                *t_4.p() = make_unique_b4cb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test {
    pub base: MinorGCTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test_vtable {
    pub destroy: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test),
    pub delete: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test),
    pub SetUp: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test),
    pub TearDown: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test),
    pub TestBody: unsafe fn(*mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test),
    pub Setup: unsafe fn(
        *mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test_VTABLE: rt::Const<(
    rt::VTable<MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test_vtable {
        destroy: MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test::dtor,
        delete: |p0| unsafe {
            MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTest::ctor(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut gced = rt::room!(BasicPersistent_3387);
        BasicPersistent_3387::ctor(
            &raw mut gced,
            MakeGarbageCollected_4f4f(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), this),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca796.p() }),
        );
        let _gced = rt::guard(&raw mut gced);
        RunGCAndExpectObjectsPromoted_0_0_Small(
            this as *mut MinorGCTest,
            BasicMember_Small_7548::Get(&raw const (*BasicPersistent_3387::op_arrow(&raw const gced)).m),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::size(MinorGCTest::RememberedInConstructionObjects(
                    this as *const MinorGCTest,
                )),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        814,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test_test_info_() {
    *MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee66);
        string::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RevisitInConstructionObjectsMajorMinorWithoutStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    804,
                );
                t_2.live()
            },
            GetTypeId_MinorGCTest(),
            SuiteApiResolver_MinorGCTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                804,
            ),
            SuiteApiResolver_MinorGCTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                804,
            ),
            unique_ptr_ee66::release({
                *t_4.p() = make_unique_7e75();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test {
    pub base: MinorGCTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test_vtable {
    pub destroy: unsafe fn(*mut MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test),
    pub delete: unsafe fn(*mut MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test),
    pub SetUp: unsafe fn(*mut MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test),
    pub TearDown: unsafe fn(*mut MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test),
    pub TestBody: unsafe fn(*mut MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test),
    pub Setup: unsafe fn(
        *mut MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test_VTABLE: rt::Const<(
    rt::VTable<MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test_vtable {
        destroy: MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test::dtor,
        delete: |p0| unsafe {
            MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTest::ctor(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MakeGarbageCollected_784b(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), this);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &1,
                &set_HeapObjectHeader_ptr::size(MinorGCTest::RememberedInConstructionObjects(
                    this as *const MinorGCTest,
                )),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        821,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        MinorGCTest::CollectMajor(this as *mut MinorGCTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::size(MinorGCTest::RememberedInConstructionObjects(
                    this as *const MinorGCTest,
                )),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        825,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test_test_info_() {
    *MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6821);
        string::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PreviousInConstructionObjectsAreDroppedAfterFullGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    817,
                );
                t_2.live()
            },
            GetTypeId_MinorGCTest(),
            SuiteApiResolver_MinorGCTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver_MinorGCTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                817,
            ),
            unique_ptr_6821::release({
                *t_4.p() = make_unique_3739();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedInConstructionWithYoungRef_0 {
    pub current_depth: usize,
    pub max_depth: usize,
    pub next: BasicMember_5294,
    pub call_gc: GCOnConstruction_0,
    pub m: BasicMember_Small_7548,
}

impl NestedInConstructionWithYoungRef_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, test: *mut MinorGCTest, depth: usize) {
        Self::ctor_usize(this, test, 1, depth);
    }

    #[inline]
    pub unsafe fn ctor_usize(this: *mut Self, test: *mut MinorGCTest, current_depth: usize, mut max_depth: usize) {
        (*this).current_depth = current_depth;
        (*this).max_depth = max_depth;
        {
            let mut t_1 = rt::room!(usize);
            BasicMember_5294::ctor(
                &raw mut (*this).next,
                if current_depth != max_depth {
                    MakeGarbageCollected_545e(
                        TestWithHeap::GetAllocationHandle(test as *const TestWithHeap),
                        test,
                        {
                            t_1 = current_depth.wrapping_add(1);
                            &raw mut t_1
                        },
                        &raw mut max_depth,
                    )
                } else {
                    std::ptr::null_mut::<Self>()
                },
            );
        }
        _ = GCOnConstruction_0::new(test, current_depth);
        BasicMember_Small_7548::ctor(
            &raw mut (*this).m,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap)),
        );
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_1b1b(v, &raw const (*this).next);
        Visitor::Trace_Small(v, &raw const (*this).m);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RevisitNestedInConstructionObjects_Test {
    pub base: MinorGCTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RevisitNestedInConstructionObjects_Test_vtable {
    pub destroy: unsafe fn(*mut MinorGCTest_RevisitNestedInConstructionObjects_Test),
    pub delete: unsafe fn(*mut MinorGCTest_RevisitNestedInConstructionObjects_Test),
    pub SetUp: unsafe fn(*mut MinorGCTest_RevisitNestedInConstructionObjects_Test),
    pub TearDown: unsafe fn(*mut MinorGCTest_RevisitNestedInConstructionObjects_Test),
    pub TestBody: unsafe fn(*mut MinorGCTest_RevisitNestedInConstructionObjects_Test),
    pub Setup:
        unsafe fn(*mut MinorGCTest_RevisitNestedInConstructionObjects_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinorGCTest_RevisitNestedInConstructionObjects_Test_VTABLE: rt::Const<(
    rt::VTable<MinorGCTest_RevisitNestedInConstructionObjects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTest_RevisitNestedInConstructionObjects_Test_vtable {
        destroy: MinorGCTest_RevisitNestedInConstructionObjects_Test::dtor,
        delete: |p0| unsafe {
            MinorGCTest_RevisitNestedInConstructionObjects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTest_RevisitNestedInConstructionObjects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinorGCTest_RevisitNestedInConstructionObjects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MinorGCTest::ctor(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTest_RevisitNestedInConstructionObjects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut gced = rt::room!(BasicPersistent_462b);
        BasicPersistent_462b::ctor(
            &raw mut gced,
            MakeGarbageCollected_8ca9(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), this, &mut 10),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_62c43.p() }),
        );
        let _gced = rt::guard(&raw mut gced);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        let mut p = BasicPersistent_462b::Get(&raw const gced);
        while !p.is_null() {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsHeapObjectOld(p as *mut rt::c_void)),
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
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                            },
                            875,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsHeapObjectOld(p)".as_ptr(),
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
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsHeapObjectOld(
                        BasicMember_Small_7548::to_Small_ptr(&raw const (*p).m) as *mut rt::c_void,
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                            },
                            876,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsHeapObjectOld(p->m)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            p = BasicMember_5294::Get(&raw const (*p).next);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::size(MinorGCTest::RememberedInConstructionObjects(
                    this as *const MinorGCTest,
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        879,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static MinorGCTest_RevisitNestedInConstructionObjects_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MinorGCTest_RevisitNestedInConstructionObjects_Test_test_info_() {
    *MinorGCTest_RevisitNestedInConstructionObjects_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_46b9);
        string::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RevisitNestedInConstructionObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    865,
                );
                t_2.live()
            },
            GetTypeId_MinorGCTest(),
            SuiteApiResolver_MinorGCTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                865,
            ),
            SuiteApiResolver_MinorGCTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                865,
            ),
            unique_ptr_46b9::release({
                *t_4.p() = make_unique_0848();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTest_RevisitNestedInConstructionObjects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}
