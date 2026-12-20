// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/minor-gc-unittest.cc

use crate::include::cppgc::allocation::{
    AdditionalBytes, cppgc_MakeGarbageCollected_AllocationHandle_ref_T_336_89a17,
    cppgc_MakeGarbageCollected_AllocationHandle_ref_T_336_bb0c7,
};
use crate::include::cppgc::explicit_management::{FreeUnreferencedObject, Resize};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::heap_consistency::{HeapConsistency, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, CagedHeapLocalData, age_table_age};
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::internal::write_barrier::{WriteBarrier_Params, write_barrier_type};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    BasicMember, BasicMember_5294, BasicMember_Large_757b, BasicMember_SimpleGCedBase_9e4f, BasicMember_Small_7548,
};
use crate::include::cppgc::persistent::{
    BasicPersistent, BasicPersistent_3387, BasicPersistent_Large_StrongPersistentPolicy,
    BasicPersistent_SimpleGCed_16_0d75, BasicPersistent_Small_StrongPersistentPolicy, BasicPersistent_aa38,
    BasicPersistent_b189, BasicPersistent_f07d,
};
use crate::include::cppgc::sentinel_pointer::kSentinelPointer;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::includes::includes_e7be;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4c5b_a4c5b, __Cr_unique_ptr_4d13_67d4afacdd7c4d13, __Cr_unique_ptr_6821_66821,
    __Cr_unique_ptr_c675_0c675, make_unique_T_712, unique_ptr_46b9, unique_ptr_69e8, unique_ptr_b6b2, unique_ptr_ee66,
    unique_ptr_eee7,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::__Cr___tree_node_c55ed;
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list;
use crate::lib::set::{set_HeapObjectHeader_ptr, set_void_ptr};
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::StrongMemberTag;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, FREE_EMPTY_BUCKETS, KEEP_SLOT, SlotCallbackResult};
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_2040, MakeGarbageCollected_5372, MakeGarbageCollected_545e, MakeGarbageCollected_8ca9,
    MakeGarbageCollected_Large, MakeGarbageCollected_SimpleGCed_16, MakeGarbageCollected_Small,
    MakeGarbageCollected_Small_AdditionalBytes,
    cppgc_MakeGarbageCollected_GCedWithCustomWeakCallback_AllocationHandle_ref_336_76e1f,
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
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_Age_Age;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_MinorGCTest;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, GenerateNames, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
    internal_TypeParameterizedTest_97c4b,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::gtest_type_params_MinorGCTestForType_;
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};
use rt::offset_of;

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
            GarbageCollected::<SimpleGCedBase>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: SimpleGCedBase::Trace,
    },
},));

impl SimpleGCedBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const SimpleGCedBase_VTABLE.0.0.slots as *const rt::Table,
            next: BasicMember_SimpleGCedBase_9e4f::internal_new_0c6a5(),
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
pub struct SimpleGCed_vtable<const Size: usize> {
    pub destroy: unsafe fn(*mut SimpleGCed<Size>),
    pub delete: unsafe fn(*mut SimpleGCed<Size>),
    pub Trace: unsafe fn(*const SimpleGCed<Size>, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCed<const Size: usize> {
    pub vptr: *const rt::Table,
    pub next: BasicMember_SimpleGCedBase_9e4f,
    pub array: [i8; Size],
}

pub static Large_VTABLE: rt::Const<(rt::VTable<SimpleGCed_vtable<131072>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimpleGCed_vtable::<131072> {
        destroy: SimpleGCed::<131072>::local_dtor_c4684,
        delete: |p0| unsafe {
            SimpleGCed::<131072>::local_dtor_c4684(p0);
            GarbageCollected::<SimpleGCedBase>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: |p0, p1| unsafe { SimpleGCedBase::Trace(p0 as *const SimpleGCedBase, p1) },
    },
},));

impl SimpleGCed<131072> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let made_1 = SimpleGCedBase::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(SimpleGCedBase, next) + size_of::<BasicMember_SimpleGCedBase_9e4f>(),
        );
        (*this).vptr = &raw const Large_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn local_dtor_c4684(this: *mut Self) { SimpleGCedBase::dtor(this as *mut SimpleGCedBase); }
}

pub static SimpleGCed_16_VTABLE: rt::Const<(rt::VTable<SimpleGCed_vtable<16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimpleGCed_vtable::<16> {
        destroy: SimpleGCed::<16>::local_dtor_4b881,
        delete: |p0| unsafe {
            SimpleGCed::<16>::local_dtor_4b881(p0);
            GarbageCollected::<SimpleGCedBase>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: |p0, p1| unsafe { SimpleGCedBase::Trace(p0 as *const SimpleGCedBase, p1) },
    },
},));

impl SimpleGCed<16> {
    #[inline]
    pub unsafe fn local_new_bc1c0() -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            next: rt::zeroed!(BasicMember_SimpleGCedBase_9e4f),
            array: [0; 16],
        };
        let made_1 = SimpleGCedBase::new();
        rt::copy_bytes(
            &raw mut this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(SimpleGCedBase, next) + size_of::<BasicMember_SimpleGCedBase_9e4f>(),
        );
        this.vptr = &raw const SimpleGCed_16_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn local_dtor_4b881(this: *mut Self) { SimpleGCedBase::dtor(this as *mut SimpleGCedBase); }
}

pub static Small_VTABLE: rt::Const<(rt::VTable<SimpleGCed_vtable<64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimpleGCed_vtable::<64> {
        destroy: SimpleGCed::<64>::local_dtor_48062,
        delete: |p0| unsafe {
            SimpleGCed::<64>::local_dtor_48062(p0);
            GarbageCollected::<SimpleGCedBase>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: |p0, p1| unsafe { SimpleGCedBase::Trace(p0 as *const SimpleGCedBase, p1) },
    },
},));

impl SimpleGCed<64> {
    #[inline]
    pub unsafe fn local_new_729e0() -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            next: rt::zeroed!(BasicMember_SimpleGCedBase_9e4f),
            array: [0; 64],
        };
        let made_1 = SimpleGCedBase::new();
        rt::copy_bytes(
            &raw mut this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(SimpleGCedBase, next) + size_of::<BasicMember_SimpleGCedBase_9e4f>(),
        );
        this.vptr = &raw const Small_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn local_dtor_48062(this: *mut Self) { SimpleGCedBase::dtor(this as *mut SimpleGCedBase); }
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
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    65,
                    <basic_string<i8>>::to_string_view({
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
    let age_table = &raw mut (*CagedHeapLocalData::Get()).age_table;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(&raw mut gtest_ar, c"AgeTable::Age::kYoung".as_ptr(), c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))".as_ptr(), &age_table_age::kYoung, &AgeTable::GetAgeForRange(age_table, CagedHeap::OffsetFromAddress_usize(BasePage::PayloadStart(page) as *const rt::c_void), CagedHeap::OffsetFromAddress_usize(BasePage::PayloadEnd(page) as *const rt::c_void)));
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
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    74,
                    <basic_string<i8>>::to_string_view({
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
    let age_table = &raw mut (*CagedHeapLocalData::Get()).age_table;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(&raw mut gtest_ar, c"AgeTable::Age::kMixed".as_ptr(), c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))".as_ptr(), &age_table_age::kMixed, &AgeTable::GetAgeForRange(age_table, CagedHeap::OffsetFromAddress_usize(BasePage::PayloadStart(page) as *const rt::c_void), CagedHeap::OffsetFromAddress_usize(BasePage::PayloadEnd(page) as *const rt::c_void)));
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
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    83,
                    <basic_string<i8>>::to_string_view({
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
    let age_table = &raw mut (*CagedHeapLocalData::Get()).age_table;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(&raw mut gtest_ar, c"AgeTable::Age::kOld".as_ptr(), c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))".as_ptr(), &age_table_age::kOld, &AgeTable::GetAgeForRange(age_table, CagedHeap::OffsetFromAddress_usize(BasePage::PayloadStart(page) as *const rt::c_void), CagedHeap::OffsetFromAddress_usize(BasePage::PayloadEnd(page) as *const rt::c_void)));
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
    pub unsafe fn dtor(this: *mut Self) { set_void_ptr::__Cr_dtor_573f9(&raw mut (*this).slots_); }

    #[inline]
    pub unsafe fn Extract(ret: *mut set_void_ptr, heap: *mut Heap) {
        rt::local!(extractor, Self);
        Self::ctor(extractor);
        let _extractor = rt::guard(extractor);
        HeapVisitor::<Self>::internal_Traverse_RawHeap_ref_e3640(
            extractor as *mut HeapVisitor<Self>,
            HeapBase::raw_heap(
                crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap) as *mut HeapBase
            ),
        );
        set_void_ptr::ctor_T(ret, &raw mut (*extractor).slots_);
    }

    #[inline]
    pub unsafe fn VisitPage(this: *mut Self, page: *mut BasePage) {
        let slot_set = BasePage::slot_set(page);
        if slot_set.is_null() {
            return;
        }
        let page_start = page as usize;
        let buckets_size = BasicSlotSet::<4>::BucketsForSize(BasePage::AllocatedSize(page));
        BasicSlotSet::<4>::base_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_266_f6022(
            slot_set as *mut BasicSlotSet<4>,
            page_start,
            0,
            buckets_size,
            RememberedSetExtractor_VisitPage_Lambda { this_: this },
            FREE_EMPTY_BUCKETS,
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
        set_void_ptr::__Cr_insert_T_c100b(&raw mut (*(*this).this_).slots_, &mut (slot as *mut rt::c_void));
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
pub struct MinorGCTestForType<SmallOrLarge> {
    pub base: MinorGCTest,
    pub _of: std::marker::PhantomData<SmallOrLarge>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_vtable<SmallOrLarge> {
    pub destroy: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub delete: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub SetUp: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub TearDown: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub TestBody: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub Setup: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<SmallOrLarge>,
}

pub static MinorGCTestForType_Large_VTABLE: rt::Const<(rt::VTable<MinorGCTestForType_vtable<SimpleGCed<131072>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MinorGCTestForType_vtable::<SimpleGCed<131072>> {
            destroy: MinorGCTestForType::<SimpleGCed<131072>>::internal_dtor_91ee7,
            delete: |p0| unsafe {
                MinorGCTestForType::<SimpleGCed<131072>>::internal_dtor_91ee7(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl MinorGCTestForType<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_ctor_32cad(this: *mut Self) {
        MinorGCTest::ctor(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) = &raw const MinorGCTestForType_Large_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_91ee7(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}

pub static MinorGCTestForType_Small_VTABLE: rt::Const<(rt::VTable<MinorGCTestForType_vtable<SimpleGCed<64>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MinorGCTestForType_vtable::<SimpleGCed<64>> {
            destroy: MinorGCTestForType::<SimpleGCed<64>>::internal_dtor_3352d,
            delete: |p0| unsafe {
                MinorGCTestForType::<SimpleGCed<64>>::internal_dtor_3352d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl MinorGCTestForType<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_ctor_c09c2(this: *mut Self) {
        MinorGCTest::ctor(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) = &raw const MinorGCTestForType_Small_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_3352d(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}

pub unsafe fn RunGCAndExpectObjectsPromoted_0_1_Small(test: *mut MinorGCTest, args: *mut SimpleGCed<64>) {
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(IsHeapObjectYoung(args as *mut rt::c_void)),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    201,
                    <basic_string<i8>>::to_string_view({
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
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    215,
                    <basic_string<i8>>::to_string_view({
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

pub unsafe fn RunGCAndExpectObjectsPromoted<const N: usize>(
    test: *mut MinorGCTest,
    args: *mut SimpleGCed<N>,
    args_3: *mut SimpleGCed<N>,
    args_4: *mut SimpleGCed<N>,
    args_5: *mut SimpleGCed<N>,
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
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    201,
                    <basic_string<i8>>::to_string_view({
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
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    215,
                    <basic_string<i8>>::to_string_view({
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

pub unsafe fn RunGCAndExpectObjectsPromoted_0_0_Small(test: *mut MinorGCTest, args: *mut SimpleGCed<64>) {
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(IsHeapObjectYoung(args as *mut rt::c_void)),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    201,
                    <basic_string<i8>>::to_string_view({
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
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    215,
                    <basic_string<i8>>::to_string_view({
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
        slots_expected_to_be_remembered: initializer_list<*mut rt::c_void>,
    ) {
        (*this).test_ = test;
        set_void_ptr::__Cr_ctor_T_T_e1afd(
            &raw mut (*this).slots_expected_to_be_remembered_,
            slots_expected_to_be_remembered,
            rt::zeroed!(__Cr_less_755af<*mut rt::c_void>),
        );
        RememberedSetExtractor::Extract(
            &raw mut (*this).initial_slots_,
            TestWithHeap::GetHeap(test as *const TestWithHeap),
        );
        // Check that the remembered set doesn't contain specified slots.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(includes_e7be(
                    set_void_ptr::__Cr_begin_23251::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                        &raw mut (*this).initial_slots_,
                    ),
                    set_void_ptr::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                        &raw mut (*this).initial_slots_,
                    ),
                    set_void_ptr::__Cr_begin_23251::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                        &raw mut (*this).slots_expected_to_be_remembered_,
                    ),
                    set_void_ptr::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                        &raw mut (*this).slots_expected_to_be_remembered_,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        228,
                        <basic_string<i8>>::to_string_view({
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
                    &set_void_ptr::__Cr_size_const_35003(&raw const (*this).initial_slots_).wrapping_add(
                        set_void_ptr::__Cr_size_const_35003(&raw const (*this).slots_expected_to_be_remembered_),
                    ),
                    &set_void_ptr::__Cr_size_const_35003(&raw const current_slots),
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
                        set_void_ptr::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                            &raw const current_slots,
                        ),
                        set_void_ptr::__Cr_end_const_3a711::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                            &raw const current_slots,
                        ),
                        set_void_ptr::__Cr_begin_23251::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                            &raw mut (*this).slots_expected_to_be_remembered_,
                        ),
                        set_void_ptr::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                            &raw mut (*this).slots_expected_to_be_remembered_,
                        ),
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            237,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"std::includes(current_slots.begin(), current_slots.end(), slots_expected_to_be_remembered_.begin(), slots_expected_to_be_remembered_.end())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        set_void_ptr::__Cr_dtor_573f9(&raw mut (*this).initial_slots_);
        set_void_ptr::__Cr_dtor_573f9(&raw mut (*this).slots_expected_to_be_remembered_);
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
        slots_expected_to_be_removed: initializer_list<*mut rt::c_void>,
    ) {
        (*this).test_ = test;
        set_void_ptr::__Cr_ctor_T_T_e1afd(
            &raw mut (*this).slots_expected_to_be_removed_,
            slots_expected_to_be_removed,
            rt::zeroed!(__Cr_less_755af<*mut rt::c_void>),
        );
        RememberedSetExtractor::Extract(
            &raw mut (*this).initial_slots_,
            TestWithHeap::GetHeap(test as *const TestWithHeap),
        );
        // Check that the remembered set does contain specified slots to be removed.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(includes_e7be(
                    set_void_ptr::__Cr_begin_23251::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                        &raw mut (*this).initial_slots_,
                    ),
                    set_void_ptr::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                        &raw mut (*this).initial_slots_,
                    ),
                    set_void_ptr::__Cr_begin_23251::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                        &raw mut (*this).slots_expected_to_be_removed_,
                    ),
                    set_void_ptr::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                        &raw mut (*this).slots_expected_to_be_removed_,
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        257,
                        <basic_string<i8>>::to_string_view({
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
                    &set_void_ptr::__Cr_size_const_35003(&raw const (*this).initial_slots_).wrapping_sub(
                        set_void_ptr::__Cr_size_const_35003(&raw const (*this).slots_expected_to_be_removed_),
                    ),
                    &set_void_ptr::__Cr_size_const_35003(&raw const current_slots),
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
                        set_void_ptr::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                            &raw const current_slots,
                        ),
                        set_void_ptr::__Cr_end_const_3a711::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                            &raw const current_slots,
                        ),
                        set_void_ptr::__Cr_begin_23251::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                            &raw mut (*this).slots_expected_to_be_removed_,
                        ),
                        set_void_ptr::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
                            &raw mut (*this).slots_expected_to_be_removed_,
                        ),
                    )),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            266,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"std::includes(current_slots.begin(), current_slots.end(), slots_expected_to_be_removed_.begin(), slots_expected_to_be_removed_.end())".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        set_void_ptr::__Cr_dtor_573f9(&raw mut (*this).initial_slots_);
        set_void_ptr::__Cr_dtor_573f9(&raw mut (*this).slots_expected_to_be_removed_);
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
        set_void_ptr::__Cr_dtor_573f9(&raw mut (*this).initial_remembered_slots_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_MinorCollection_Test<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_MinorCollection_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_MinorCollection_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_MinorCollection_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MinorGCTestForType_MinorCollection_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_MinorCollection_Test_vtable<SimpleGCed<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_MinorCollection_Test_vtable::<SimpleGCed<131072>> {
        destroy: MinorGCTestForType_MinorCollection_Test::<SimpleGCed<131072>>::internal_dtor_56321,
        delete: |p0| unsafe {
            MinorGCTestForType_MinorCollection_Test::<SimpleGCed<131072>>::internal_dtor_56321(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_MinorCollection_Test::<SimpleGCed<131072>>::internal_TestBody_e57fa,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForType_MinorCollection_Test<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_ctor_ba2cd(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_ctor_32cad(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_MinorCollection_Test_Large_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_e57fa(this: *mut Self) {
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
            rt::local!(no_gc_scope, NoGarbageCollectionScope);
            NoGarbageCollectionScope::ctor(
                no_gc_scope,
                &raw mut (*crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(
                    TestWithHeap::GetHeap(&raw const (*this).base.base.base),
                ))
                .base_HeapBase
                .base_HeapHandle,
            );
            let _no_gc_scope = rt::guard(no_gc_scope);
            let mut prev: *mut SimpleGCed<131072> = std::ptr::null_mut::<SimpleGCed<131072>>();
            for _ in 0..64usize {
                let ptr =
                    MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
                BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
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
    pub unsafe fn internal_dtor_56321(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_dtor_91ee7(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
    }
}

pub static MinorGCTestForType_MinorCollection_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_MinorCollection_Test_vtable<SimpleGCed<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_MinorCollection_Test_vtable::<SimpleGCed<64>> {
        destroy: MinorGCTestForType_MinorCollection_Test::<SimpleGCed<64>>::internal_dtor_3514b,
        delete: |p0| unsafe {
            MinorGCTestForType_MinorCollection_Test::<SimpleGCed<64>>::internal_dtor_3514b(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_MinorCollection_Test::<SimpleGCed<64>>::internal_TestBody_bf5b3,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForType_MinorCollection_Test<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_ctor_526a2(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_ctor_c09c2(this as *mut MinorGCTestForType<SimpleGCed<64>>);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_MinorCollection_Test_Small_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_bf5b3(this: *mut Self) {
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
            rt::local!(no_gc_scope, NoGarbageCollectionScope);
            NoGarbageCollectionScope::ctor(
                no_gc_scope,
                &raw mut (*crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(
                    TestWithHeap::GetHeap(&raw const (*this).base.base.base),
                ))
                .base_HeapBase
                .base_HeapHandle,
            );
            let _no_gc_scope = rt::guard(no_gc_scope);
            let mut prev: *mut SimpleGCed<64> = std::ptr::null_mut::<SimpleGCed<64>>();
            for _ in 0..64usize {
                let ptr =
                    MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
                BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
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
    pub unsafe fn internal_dtor_3514b(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_dtor_3352d(this as *mut MinorGCTestForType<SimpleGCed<64>>);
    }
}

pub static gtest_MinorGCTestForType_MinorCollection_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_MinorCollection_registered_() {
    *gtest_MinorGCTestForType_MinorCollection_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<gtest_type_params_MinorGCTestForType_>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_37d3d(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 293);
            t_1.live()
        }, c"MinorGCTestForType".as_ptr(), c"MinorCollection".as_ptr(), 0, {
            GenerateNames::<SimpleGCed<64>, SimpleGCed<131072>>(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_StickyBits_Test<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_StickyBits_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForType_StickyBits_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForType_StickyBits_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_StickyBits_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_StickyBits_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_StickyBits_Test<gtest_TypeParam_>),
    pub Setup:
        unsafe fn(*mut MinorGCTestForType_StickyBits_Test<gtest_TypeParam_>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MinorGCTestForType_StickyBits_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_StickyBits_Test_vtable<SimpleGCed<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_StickyBits_Test_vtable::<SimpleGCed<131072>> {
        destroy: MinorGCTestForType_StickyBits_Test::<SimpleGCed<131072>>::internal_dtor_59ce9,
        delete: |p0| unsafe {
            MinorGCTestForType_StickyBits_Test::<SimpleGCed<131072>>::internal_dtor_59ce9(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_StickyBits_Test::<SimpleGCed<131072>>::internal_TestBody_9c380,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForType_StickyBits_Test<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_ctor_688d2(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_ctor_32cad(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_StickyBits_Test_Large_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_9c380(this: *mut Self) {
        rt::local!(p1, BasicPersistent_Large_StrongPersistentPolicy);
        BasicPersistent_Large_StrongPersistentPolicy::ctor_Large_ptr(
            p1,
            MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a2f74.p() }),
        );
        let _p1 = rt::guard(p1);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent_Large_StrongPersistentPolicy::internal_Get_const_4bcfd(p1) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        321,
                        <basic_string<i8>>::to_string_view({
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
                        BasicPersistent_Large_StrongPersistentPolicy::internal_Get_const_4bcfd(p1) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        323,
                        <basic_string<i8>>::to_string_view({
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
    pub unsafe fn internal_dtor_59ce9(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_dtor_91ee7(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
    }
}

pub static MinorGCTestForType_StickyBits_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_StickyBits_Test_vtable<SimpleGCed<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_StickyBits_Test_vtable::<SimpleGCed<64>> {
        destroy: MinorGCTestForType_StickyBits_Test::<SimpleGCed<64>>::internal_dtor_28f34,
        delete: |p0| unsafe {
            MinorGCTestForType_StickyBits_Test::<SimpleGCed<64>>::internal_dtor_28f34(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_StickyBits_Test::<SimpleGCed<64>>::internal_TestBody_7e2d5,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForType_StickyBits_Test<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_ctor_f599e(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_ctor_c09c2(this as *mut MinorGCTestForType<SimpleGCed<64>>);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_StickyBits_Test_Small_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_7e2d5(this: *mut Self) {
        rt::local!(p1, BasicPersistent_Small_StrongPersistentPolicy);
        BasicPersistent_Small_StrongPersistentPolicy::ctor_Small_ptr(
            p1,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e35da.p() }),
        );
        let _p1 = rt::guard(p1);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent_Small_StrongPersistentPolicy::internal_Get_const_4bcfd(p1) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        321,
                        <basic_string<i8>>::to_string_view({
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
                        BasicPersistent_Small_StrongPersistentPolicy::internal_Get_const_4bcfd(p1) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        323,
                        <basic_string<i8>>::to_string_view({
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
    pub unsafe fn internal_dtor_28f34(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_dtor_3352d(this as *mut MinorGCTestForType<SimpleGCed<64>>);
    }
}

pub static gtest_MinorGCTestForType_StickyBits_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_StickyBits_registered_() {
    *gtest_MinorGCTestForType_StickyBits_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<gtest_type_params_MinorGCTestForType_>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_470ed(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 316);
            t_1.live()
        }, c"MinorGCTestForType".as_ptr(), c"StickyBits".as_ptr(), 0, {
            GenerateNames::<SimpleGCed<64>, SimpleGCed<131072>>(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OldObjectIsNotVisited_Test<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OldObjectIsNotVisited_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_OldObjectIsNotVisited_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_OldObjectIsNotVisited_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MinorGCTestForType_OldObjectIsNotVisited_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_OldObjectIsNotVisited_Test_vtable<SimpleGCed<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_OldObjectIsNotVisited_Test_vtable::<SimpleGCed<131072>> {
        destroy: MinorGCTestForType_OldObjectIsNotVisited_Test::<SimpleGCed<131072>>::internal_dtor_47264,
        delete: |p0| unsafe {
            MinorGCTestForType_OldObjectIsNotVisited_Test::<SimpleGCed<131072>>::internal_dtor_47264(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_OldObjectIsNotVisited_Test::<SimpleGCed<131072>>::internal_TestBody_b1725,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForType_OldObjectIsNotVisited_Test<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_ctor_4be31(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_ctor_32cad(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_OldObjectIsNotVisited_Test_Large_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_b1725(this: *mut Self) {
        rt::local!(p, BasicPersistent_Large_StrongPersistentPolicy);
        BasicPersistent_Large_StrongPersistentPolicy::ctor_Large_ptr(
            p,
            MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0c192.p() }),
        );
        let _p = rt::guard(p);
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
                        BasicPersistent_Large_StrongPersistentPolicy::internal_Get_const_4bcfd(p) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        333,
                        <basic_string<i8>>::to_string_view({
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
        let raw = BasicPersistent_Large_StrongPersistentPolicy::internal_Release_c007d(p);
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
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        339,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        340,
                        <basic_string<i8>>::to_string_view({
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
    pub unsafe fn internal_dtor_47264(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_dtor_91ee7(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
    }
}

pub static MinorGCTestForType_OldObjectIsNotVisited_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_OldObjectIsNotVisited_Test_vtable<SimpleGCed<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_OldObjectIsNotVisited_Test_vtable::<SimpleGCed<64>> {
        destroy: MinorGCTestForType_OldObjectIsNotVisited_Test::<SimpleGCed<64>>::internal_dtor_42f78,
        delete: |p0| unsafe {
            MinorGCTestForType_OldObjectIsNotVisited_Test::<SimpleGCed<64>>::internal_dtor_42f78(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_OldObjectIsNotVisited_Test::<SimpleGCed<64>>::internal_TestBody_cd72a,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForType_OldObjectIsNotVisited_Test<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_ctor_0fea9(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_ctor_c09c2(this as *mut MinorGCTestForType<SimpleGCed<64>>);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_OldObjectIsNotVisited_Test_Small_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_cd72a(this: *mut Self) {
        rt::local!(p, BasicPersistent_Small_StrongPersistentPolicy);
        BasicPersistent_Small_StrongPersistentPolicy::ctor_Small_ptr(
            p,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3217b.p() }),
        );
        let _p = rt::guard(p);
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
                        BasicPersistent_Small_StrongPersistentPolicy::internal_Get_const_4bcfd(p) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        333,
                        <basic_string<i8>>::to_string_view({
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
        let raw = BasicPersistent_Small_StrongPersistentPolicy::internal_Release_c007d(p);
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
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        339,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        340,
                        <basic_string<i8>>::to_string_view({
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
    pub unsafe fn internal_dtor_42f78(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_dtor_3352d(this as *mut MinorGCTestForType<SimpleGCed<64>>);
    }
}

pub static gtest_MinorGCTestForType_OldObjectIsNotVisited_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_OldObjectIsNotVisited_registered_() {
    *gtest_MinorGCTestForType_OldObjectIsNotVisited_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<gtest_type_params_MinorGCTestForType_>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_6effc(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 327);
            t_1.live()
        }, c"MinorGCTestForType".as_ptr(), c"OldObjectIsNotVisited".as_ptr(), 0, {
            GenerateNames::<SimpleGCed<64>, SimpleGCed<131072>>(t_3.p());
            t_3.live()
        })
    };
}

pub unsafe fn InterGenerationalPointerTest_Large_Large(test: *mut MinorGCTest, heap: *mut Heap) {
    rt::local!(old, BasicPersistent_Large_StrongPersistentPolicy);
    BasicPersistent_Large_StrongPersistentPolicy::ctor_Large_ptr(
        old,
        MakeGarbageCollected_Large(Heap::GetAllocationHandle(heap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2b010.p() }),
    );
    let _old = rt::guard(old);
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    BasicPersistent_Large_StrongPersistentPolicy::internal_Get_const_4bcfd(old) as *mut rt::c_void,
                ),
            )),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    352,
                    <basic_string<i8>>::to_string_view({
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
    let mut young: *mut SimpleGCed<131072> = std::ptr::null_mut::<SimpleGCed<131072>>();
    {
        rt::local!(no_gc_scope, NoGarbageCollectionScope);
        NoGarbageCollectionScope::ctor(
            no_gc_scope,
            &raw mut (*crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap))
                .base_HeapBase
                .base_HeapHandle,
        );
        let _no_gc_scope = rt::guard(no_gc_scope);
        // Allocate young objects.
        for _ in 0..64usize {
            let ptr = MakeGarbageCollected_Large(Heap::GetAllocationHandle(heap));
            BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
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
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            364,
                            <basic_string<i8>>::to_string_view({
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
            // Age may be young or unknown.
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
        set_void_ptr::__Cr_size_const_35003(t_12.live())
    };
    // Issue generational barrier.
    BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
        &raw mut (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(old)).next,
        young as *mut SimpleGCedBase,
    );
    let remembered_set_size_after_barrier: usize = {
        rt::temp!(t_13, set_void_ptr);
        RememberedSetExtractor::Extract(t_13.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
        set_void_ptr::__Cr_size_const_35003(t_13.live())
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
                assertion_result: AssertionResult::new_bool_0(set_void_ptr::__Cr_empty_const_bcfa1(t_20.live())),
                expected_result: true,
            }
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    388,
                    <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        391,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        392,
                        <basic_string<i8>>::to_string_view({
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
        young = BasicMember_SimpleGCedBase_9e4f::internal_Get_const_8bca7(&raw const (*young).next)
            as *mut SimpleGCed<131072>;
    }
    BasicPersistent_Large_StrongPersistentPolicy::internal_Release_c007d(old);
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
    rt::local!(old, BasicPersistent_Large_StrongPersistentPolicy);
    BasicPersistent_Large_StrongPersistentPolicy::ctor_Large_ptr(
        old,
        MakeGarbageCollected_Large(Heap::GetAllocationHandle(heap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1a428.p() }),
    );
    let _old = rt::guard(old);
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    BasicPersistent_Large_StrongPersistentPolicy::internal_Get_const_4bcfd(old) as *mut rt::c_void,
                ),
            )),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    352,
                    <basic_string<i8>>::to_string_view({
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
    let mut young: *mut SimpleGCed<64> = std::ptr::null_mut::<SimpleGCed<64>>();
    {
        rt::local!(no_gc_scope, NoGarbageCollectionScope);
        NoGarbageCollectionScope::ctor(
            no_gc_scope,
            &raw mut (*crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap))
                .base_HeapBase
                .base_HeapHandle,
        );
        let _no_gc_scope = rt::guard(no_gc_scope);
        // Allocate young objects.
        for _ in 0..64usize {
            let ptr = MakeGarbageCollected_Small(Heap::GetAllocationHandle(heap));
            BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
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
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            364,
                            <basic_string<i8>>::to_string_view({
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
            // Age may be young or unknown.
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
        set_void_ptr::__Cr_size_const_35003(t_12.live())
    };
    // Issue generational barrier.
    BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
        &raw mut (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(old)).next,
        young as *mut SimpleGCedBase,
    );
    let remembered_set_size_after_barrier: usize = {
        rt::temp!(t_13, set_void_ptr);
        RememberedSetExtractor::Extract(t_13.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
        set_void_ptr::__Cr_size_const_35003(t_13.live())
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
                assertion_result: AssertionResult::new_bool_0(set_void_ptr::__Cr_empty_const_bcfa1(t_20.live())),
                expected_result: true,
            }
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    388,
                    <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        391,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        392,
                        <basic_string<i8>>::to_string_view({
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
        young =
            BasicMember_SimpleGCedBase_9e4f::internal_Get_const_8bca7(&raw const (*young).next) as *mut SimpleGCed<64>;
    }
    BasicPersistent_Large_StrongPersistentPolicy::internal_Release_c007d(old);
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
    rt::local!(old, BasicPersistent_Small_StrongPersistentPolicy);
    BasicPersistent_Small_StrongPersistentPolicy::ctor_Small_ptr(
        old,
        MakeGarbageCollected_Small(Heap::GetAllocationHandle(heap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_01d94.p() }),
    );
    let _old = rt::guard(old);
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    BasicPersistent_Small_StrongPersistentPolicy::internal_Get_const_4bcfd(old) as *mut rt::c_void,
                ),
            )),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    352,
                    <basic_string<i8>>::to_string_view({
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
    let mut young: *mut SimpleGCed<131072> = std::ptr::null_mut::<SimpleGCed<131072>>();
    {
        rt::local!(no_gc_scope, NoGarbageCollectionScope);
        NoGarbageCollectionScope::ctor(
            no_gc_scope,
            &raw mut (*crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap))
                .base_HeapBase
                .base_HeapHandle,
        );
        let _no_gc_scope = rt::guard(no_gc_scope);
        // Allocate young objects.
        for _ in 0..64usize {
            let ptr = MakeGarbageCollected_Large(Heap::GetAllocationHandle(heap));
            BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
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
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            364,
                            <basic_string<i8>>::to_string_view({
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
            // Age may be young or unknown.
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
        set_void_ptr::__Cr_size_const_35003(t_12.live())
    };
    // Issue generational barrier.
    BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
        &raw mut (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(old)).next,
        young as *mut SimpleGCedBase,
    );
    let remembered_set_size_after_barrier: usize = {
        rt::temp!(t_13, set_void_ptr);
        RememberedSetExtractor::Extract(t_13.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
        set_void_ptr::__Cr_size_const_35003(t_13.live())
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
                assertion_result: AssertionResult::new_bool_0(set_void_ptr::__Cr_empty_const_bcfa1(t_20.live())),
                expected_result: true,
            }
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    388,
                    <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        391,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        392,
                        <basic_string<i8>>::to_string_view({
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
        young = BasicMember_SimpleGCedBase_9e4f::internal_Get_const_8bca7(&raw const (*young).next)
            as *mut SimpleGCed<131072>;
    }
    BasicPersistent_Small_StrongPersistentPolicy::internal_Release_c007d(old);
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
    rt::local!(old, BasicPersistent_Small_StrongPersistentPolicy);
    BasicPersistent_Small_StrongPersistentPolicy::ctor_Small_ptr(
        old,
        MakeGarbageCollected_Small(Heap::GetAllocationHandle(heap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_38230.p() }),
    );
    let _old = rt::guard(old);
    MinorGCTest::CollectMinor(test);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    BasicPersistent_Small_StrongPersistentPolicy::internal_Get_const_4bcfd(old) as *mut rt::c_void,
                ),
            )),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    352,
                    <basic_string<i8>>::to_string_view({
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
    let mut young: *mut SimpleGCed<64> = std::ptr::null_mut::<SimpleGCed<64>>();
    {
        rt::local!(no_gc_scope, NoGarbageCollectionScope);
        NoGarbageCollectionScope::ctor(
            no_gc_scope,
            &raw mut (*crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap))
                .base_HeapBase
                .base_HeapHandle,
        );
        let _no_gc_scope = rt::guard(no_gc_scope);
        // Allocate young objects.
        for _ in 0..64usize {
            let ptr = MakeGarbageCollected_Small(Heap::GetAllocationHandle(heap));
            BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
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
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            364,
                            <basic_string<i8>>::to_string_view({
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
            // Age may be young or unknown.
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
        set_void_ptr::__Cr_size_const_35003(t_12.live())
    };
    // Issue generational barrier.
    BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
        &raw mut (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(old)).next,
        young as *mut SimpleGCedBase,
    );
    let remembered_set_size_after_barrier: usize = {
        rt::temp!(t_13, set_void_ptr);
        RememberedSetExtractor::Extract(t_13.p(), TestWithHeap::GetHeap(test as *const TestWithHeap));
        set_void_ptr::__Cr_size_const_35003(t_13.live())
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
                assertion_result: AssertionResult::new_bool_0(set_void_ptr::__Cr_empty_const_bcfa1(t_20.live())),
                expected_result: true,
            }
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        __size_: 52,
                        _of: std::marker::PhantomData,
                    },
                    388,
                    <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        391,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        392,
                        <basic_string<i8>>::to_string_view({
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
        young =
            BasicMember_SimpleGCedBase_9e4f::internal_Get_const_8bca7(&raw const (*young).next) as *mut SimpleGCed<64>;
    }
    BasicPersistent_Small_StrongPersistentPolicy::internal_Release_c007d(old);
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
pub struct MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large_VTABLE: rt::Const<(rt::VTable<MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_vtable<SimpleGCed<131072>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_vtable::<SimpleGCed<131072>> { destroy: MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test::<SimpleGCed<131072>>::internal_dtor_ab986, delete: |p0| unsafe {
        MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test::<SimpleGCed<131072>>::internal_dtor_ab986(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) }, TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) }, TestBody: MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test::<SimpleGCed<131072>>::internal_TestBody_410a6, Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) }, _of: std::marker::PhantomData } },
));

impl MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_ctor_15d55(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_ctor_32cad(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Large_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_410a6(this: *mut Self) {
        InterGenerationalPointerTest_Large_Large(
            &raw mut (*this).base.base,
            TestWithHeap::GetHeap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_ab986(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_dtor_91ee7(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
    }
}

pub static MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_vtable<SimpleGCed<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_vtable::<SimpleGCed<64>> {
        destroy:
            MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test::<SimpleGCed<64>>::internal_dtor_89dad,
        delete: |p0| unsafe {
            MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test::<SimpleGCed<64>>::internal_dtor_89dad(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test::<SimpleGCed<64>>::internal_TestBody_703fa,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_ctor_eae68(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_ctor_c09c2(this as *mut MinorGCTestForType<SimpleGCed<64>>);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test_Small_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_703fa(this: *mut Self) {
        InterGenerationalPointerTest_Small_Small(
            &raw mut (*this).base.base,
            TestWithHeap::GetHeap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_89dad(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_dtor_3352d(this as *mut MinorGCTestForType<SimpleGCed<64>>);
    }
}

pub static gtest_MinorGCTestForType_InterGenerationalPointerForSamePageTypes_registered_: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_InterGenerationalPointerForSamePageTypes_registered_() {
    *gtest_MinorGCTestForType_InterGenerationalPointerForSamePageTypes_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<gtest_type_params_MinorGCTestForType_>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_75ee6(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 401);
            t_1.live()
        }, c"MinorGCTestForType".as_ptr(), c"InterGenerationalPointerForSamePageTypes".as_ptr(), 0, {
            GenerateNames::<SimpleGCed<64>, SimpleGCed<131072>>(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_vtable<gtest_TypeParam_> {
    pub destroy:
        unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<gtest_TypeParam_>),
    pub TearDown:
        unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<gtest_TypeParam_>),
    pub TestBody:
        unsafe fn(*mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_vtable<SimpleGCed<131072>>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_vtable::<SimpleGCed<131072>> {
                        destroy: MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test::<
                            SimpleGCed<131072>,
                        >::internal_dtor_4e895,
                        delete: |p0| unsafe {
                            MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test::<SimpleGCed<131072>>::internal_dtor_4e895(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
                        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
                        TestBody: MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test::<
                            SimpleGCed<131072>,
                        >::internal_TestBody_fb7d4,
                        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
                        _of: std::marker::PhantomData,
                    },
            },
        ),
    );

impl MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_ctor_beda0(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_ctor_32cad(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Large_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_fb7d4(this: *mut Self) {
        InterGenerationalPointerTest_Large_Small(
            &raw mut (*this).base.base,
            TestWithHeap::GetHeap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_4e895(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_dtor_91ee7(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
    }
}

pub static MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small_VTABLE: rt::Const<(rt::VTable<MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_vtable<SimpleGCed<64>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_vtable::<SimpleGCed<64>> { destroy: MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test::<SimpleGCed<64>>::internal_dtor_d200e, delete: |p0| unsafe {
        MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test::<SimpleGCed<64>>::internal_dtor_d200e(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) }, TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) }, TestBody: MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test::<SimpleGCed<64>>::internal_TestBody_32ffc, Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) }, _of: std::marker::PhantomData } },
));

impl MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_ctor_181df(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_ctor_c09c2(this as *mut MinorGCTestForType<SimpleGCed<64>>);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test_Small_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_32ffc(this: *mut Self) {
        InterGenerationalPointerTest_Small_Large(
            &raw mut (*this).base.base,
            TestWithHeap::GetHeap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_d200e(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_dtor_3352d(this as *mut MinorGCTestForType<SimpleGCed<64>>);
    }
}

pub static gtest_MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_registered_: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_registered_() {
    *gtest_MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<gtest_type_params_MinorGCTestForType_>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_c5a08(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 406);
            t_1.live()
        }, c"MinorGCTestForType".as_ptr(), c"InterGenerationalPointerForDifferentPageTypes".as_ptr(), 0, {
            GenerateNames::<SimpleGCed<64>, SimpleGCed<131072>>(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large_VTABLE: rt::Const<(rt::VTable<MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_vtable<SimpleGCed<131072>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_vtable::<SimpleGCed<131072>> { destroy: MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test::<SimpleGCed<131072>>::internal_dtor_c761e, delete: |p0| unsafe {
        MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test::<SimpleGCed<131072>>::internal_dtor_c761e(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) }, TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) }, TestBody: MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test::<SimpleGCed<131072>>::internal_TestBody_026d2, Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) }, _of: std::marker::PhantomData } },
));

impl MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_ctor_f2381(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_ctor_32cad(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Large_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_026d2(this: *mut Self) {
        let mut stack_object = MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_TestBody_StackAllocated::<
            SimpleGCed<131072>,
        >::new();
        // Try issuing generational barrier for on-stack object.
        stack_object.ptr =
            MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
        let mut params = WriteBarrier_Params::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(&raw mut gtest_ar, c"subtle::HeapConsistency::WriteBarrierType::kNone".as_ptr(), c"subtle::HeapConsistency::GetWriteBarrierType( reinterpret_cast<void*>(&stack_object.ptr), stack_object.ptr, params)".as_ptr(), &write_barrier_type::kNone, &HeapConsistency::GetWriteBarrierType_void_ptr(&raw mut stack_object.ptr as *const rt::c_void, stack_object.ptr as *const rt::c_void, &raw mut params));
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
    pub unsafe fn internal_dtor_c761e(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_dtor_91ee7(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
    }
}

pub static MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_vtable<SimpleGCed<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_vtable::<SimpleGCed<64>> {
        destroy: MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test::<SimpleGCed<64>>::internal_dtor_cb7e0,
        delete: |p0| unsafe {
            MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test::<SimpleGCed<64>>::internal_dtor_cb7e0(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test::<SimpleGCed<64>>::internal_TestBody_ff190,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_ctor_48e90(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_ctor_c09c2(this as *mut MinorGCTestForType<SimpleGCed<64>>);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_Small_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_ff190(this: *mut Self) {
        let mut stack_object = MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_TestBody_StackAllocated::<
            SimpleGCed<64>,
        >::new();
        // Try issuing generational barrier for on-stack object.
        stack_object.ptr =
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
        let mut params = WriteBarrier_Params::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(&raw mut gtest_ar, c"subtle::HeapConsistency::WriteBarrierType::kNone".as_ptr(), c"subtle::HeapConsistency::GetWriteBarrierType( reinterpret_cast<void*>(&stack_object.ptr), stack_object.ptr, params)".as_ptr(), &write_barrier_type::kNone, &HeapConsistency::GetWriteBarrierType_void_ptr(&raw mut stack_object.ptr as *const rt::c_void, stack_object.ptr as *const rt::c_void, &raw mut params));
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
    pub unsafe fn internal_dtor_cb7e0(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_dtor_3352d(this as *mut MinorGCTestForType<SimpleGCed<64>>);
    }
}

pub static gtest_MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_registered_: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_registered_() {
    *gtest_MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<gtest_type_params_MinorGCTestForType_>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_d16a6(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 412);
            t_1.live()
        }, c"MinorGCTestForType".as_ptr(), c"OmitGenerationalBarrierForOnStackObject".as_ptr(), 0, {
            GenerateNames::<SimpleGCed<64>, SimpleGCed<131072>>(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_TestBody_StackAllocated<gtest_TypeParam_> {
    pub ptr: *mut gtest_TypeParam_,
}

impl<const N: usize>
    MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test_TestBody_StackAllocated<SimpleGCed<N>>
{
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: std::ptr::null_mut::<SimpleGCed<N>>() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_vtable<SimpleGCed<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_vtable::<SimpleGCed<131072>> {
        destroy: MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test::<SimpleGCed<131072>>::internal_dtor_01ea1,
        delete: |p0| unsafe {
            MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test::<SimpleGCed<131072>>::internal_dtor_01ea1(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test::<SimpleGCed<131072>>::internal_TestBody_be2be,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_ctor_f9231(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_ctor_32cad(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Large_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_be2be(this: *mut Self) {
        rt::local!(old, BasicPersistent_Large_StrongPersistentPolicy);
        BasicPersistent_Large_StrongPersistentPolicy::ctor_Large_ptr(
            old,
            MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_975c1.p() }),
        );
        let _old = rt::guard(old);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent_Large_StrongPersistentPolicy::internal_Get_const_4bcfd(old) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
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
            rt::local!(unused_, ExpectNoRememberedSlotsAdded);
            ExpectNoRememberedSlotsAdded::ctor(unused_, &raw const (*this).base.base);
            let __ = rt::guard(unused_);
            // Try issuing generational barrier for nullptr.
            BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
                &raw mut (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(old)).next,
                std::ptr::null_mut::<SimpleGCedBase>(),
            );
        }
        {
            rt::local!(unused_, ExpectNoRememberedSlotsAdded);
            ExpectNoRememberedSlotsAdded::ctor(unused_, &raw const (*this).base.base);
            let ___2 = rt::guard(unused_);
            // Try issuing generational barrier for sentinel.
            BasicMember_SimpleGCedBase_9e4f::op_assign_SentinelPointer(
                &raw mut (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(old)).next,
                kSentinelPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_dtor_01ea1(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_dtor_91ee7(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
    }
}

pub static MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_vtable<SimpleGCed<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_vtable::<SimpleGCed<64>> {
        destroy: MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test::<SimpleGCed<64>>::internal_dtor_e5171,
        delete: |p0| unsafe {
            MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test::<SimpleGCed<64>>::internal_dtor_e5171(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test::<SimpleGCed<64>>::internal_TestBody_82562,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_ctor_9a9f7(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_ctor_c09c2(this as *mut MinorGCTestForType<SimpleGCed<64>>);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test_Small_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_82562(this: *mut Self) {
        rt::local!(old, BasicPersistent_Small_StrongPersistentPolicy);
        BasicPersistent_Small_StrongPersistentPolicy::ctor_Small_ptr(
            old,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_75b43.p() }),
        );
        let _old = rt::guard(old);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsYoung_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent_Small_StrongPersistentPolicy::internal_Get_const_4bcfd(old) as *mut rt::c_void,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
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
            rt::local!(unused_, ExpectNoRememberedSlotsAdded);
            ExpectNoRememberedSlotsAdded::ctor(unused_, &raw const (*this).base.base);
            let __ = rt::guard(unused_);
            // Try issuing generational barrier for nullptr.
            BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
                &raw mut (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(old)).next,
                std::ptr::null_mut::<SimpleGCedBase>(),
            );
        }
        {
            rt::local!(unused_, ExpectNoRememberedSlotsAdded);
            ExpectNoRememberedSlotsAdded::ctor(unused_, &raw const (*this).base.base);
            let ___2 = rt::guard(unused_);
            // Try issuing generational barrier for sentinel.
            BasicMember_SimpleGCedBase_9e4f::op_assign_SentinelPointer(
                &raw mut (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(old)).next,
                kSentinelPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_dtor_e5171(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_dtor_3352d(this as *mut MinorGCTestForType<SimpleGCed<64>>);
    }
}

pub static gtest_MinorGCTestForType_OmitGenerationalBarrierForSentinels_registered_: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_OmitGenerationalBarrierForSentinels_registered_() {
    *gtest_MinorGCTestForType_OmitGenerationalBarrierForSentinels_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<gtest_type_params_MinorGCTestForType_>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_a64f6(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 431);
            t_1.live()
        }, c"MinorGCTestForType".as_ptr(), c"OmitGenerationalBarrierForSentinels".as_ptr(), 0, {
            GenerateNames::<SimpleGCed<64>, SimpleGCed<131072>>(t_3.p());
            t_3.live()
        })
    };
}

pub unsafe fn TestRememberedSetInvalidation_Large_Large(test: *mut MinorGCTest) {
    rt::local!(old, BasicPersistent_Large_StrongPersistentPolicy);
    BasicPersistent_Large_StrongPersistentPolicy::ctor_Large_ptr(
        old,
        MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a74c7.p() }),
    );
    let _old = rt::guard(old);
    MinorGCTest::CollectMinor(test);
    let young = MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap));
    {
        rt::local!(unused_, ExpectRememberedSlotsAdded);
        ExpectRememberedSlotsAdded::ctor(
            unused_,
            test,
            initializer_list::<*mut rt::c_void> {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let __ = rt::guard(unused_);
        // Issue the generational barrier.
        BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
            &raw mut (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(old)).next,
            young as *mut SimpleGCedBase,
        );
    }
    {
        rt::local!(unused_, ExpectRememberedSlotsRemoved);
        ExpectRememberedSlotsRemoved::ctor(
            unused_,
            test,
            initializer_list::<*mut rt::c_void> {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let ___2 = rt::guard(unused_);
        // Release the persistent and free the old object.
        let old_raw = BasicPersistent_Large_StrongPersistentPolicy::internal_Release_c007d(old);
        FreeUnreferencedObject::<SimpleGCed<131072>>(TestWithHeap::GetHeapHandle(test as *const TestWithHeap), old_raw);
    }
    // Visiting remembered slots must not fail.
    MinorGCTest::CollectMinor(test);
}

pub unsafe fn TestRememberedSetInvalidation_Large_Small(test: *mut MinorGCTest) {
    rt::local!(old, BasicPersistent_Large_StrongPersistentPolicy);
    BasicPersistent_Large_StrongPersistentPolicy::ctor_Large_ptr(
        old,
        MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_86d2f.p() }),
    );
    let _old = rt::guard(old);
    MinorGCTest::CollectMinor(test);
    let young = MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap));
    {
        rt::local!(unused_, ExpectRememberedSlotsAdded);
        ExpectRememberedSlotsAdded::ctor(
            unused_,
            test,
            initializer_list::<*mut rt::c_void> {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let __ = rt::guard(unused_);
        // Issue the generational barrier.
        BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
            &raw mut (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(old)).next,
            young as *mut SimpleGCedBase,
        );
    }
    {
        rt::local!(unused_, ExpectRememberedSlotsRemoved);
        ExpectRememberedSlotsRemoved::ctor(
            unused_,
            test,
            initializer_list::<*mut rt::c_void> {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Large_StrongPersistentPolicy::op_arrow(old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let ___2 = rt::guard(unused_);
        // Release the persistent and free the old object.
        let old_raw = BasicPersistent_Large_StrongPersistentPolicy::internal_Release_c007d(old);
        FreeUnreferencedObject::<SimpleGCed<131072>>(TestWithHeap::GetHeapHandle(test as *const TestWithHeap), old_raw);
    }
    // Visiting remembered slots must not fail.
    MinorGCTest::CollectMinor(test);
}

pub unsafe fn TestRememberedSetInvalidation_Small_Large(test: *mut MinorGCTest) {
    rt::local!(old, BasicPersistent_Small_StrongPersistentPolicy);
    BasicPersistent_Small_StrongPersistentPolicy::ctor_Small_ptr(
        old,
        MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bc49f.p() }),
    );
    let _old = rt::guard(old);
    MinorGCTest::CollectMinor(test);
    let young = MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap));
    {
        rt::local!(unused_, ExpectRememberedSlotsAdded);
        ExpectRememberedSlotsAdded::ctor(
            unused_,
            test,
            initializer_list::<*mut rt::c_void> {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let __ = rt::guard(unused_);
        // Issue the generational barrier.
        BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
            &raw mut (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(old)).next,
            young as *mut SimpleGCedBase,
        );
    }
    {
        rt::local!(unused_, ExpectRememberedSlotsRemoved);
        ExpectRememberedSlotsRemoved::ctor(
            unused_,
            test,
            initializer_list::<*mut rt::c_void> {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let ___2 = rt::guard(unused_);
        // Release the persistent and free the old object.
        let old_raw = BasicPersistent_Small_StrongPersistentPolicy::internal_Release_c007d(old);
        FreeUnreferencedObject::<SimpleGCed<64>>(TestWithHeap::GetHeapHandle(test as *const TestWithHeap), old_raw);
    }
    // Visiting remembered slots must not fail.
    MinorGCTest::CollectMinor(test);
}

pub unsafe fn TestRememberedSetInvalidation_Small_Small(test: *mut MinorGCTest) {
    rt::local!(old, BasicPersistent_Small_StrongPersistentPolicy);
    BasicPersistent_Small_StrongPersistentPolicy::ctor_Small_ptr(
        old,
        MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_84125.p() }),
    );
    let _old = rt::guard(old);
    MinorGCTest::CollectMinor(test);
    let young = MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap));
    {
        rt::local!(unused_, ExpectRememberedSlotsAdded);
        ExpectRememberedSlotsAdded::ctor(
            unused_,
            test,
            initializer_list::<*mut rt::c_void> {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let __ = rt::guard(unused_);
        // Issue the generational barrier.
        BasicMember_SimpleGCedBase_9e4f::internal_op_assign_T_b2b1d(
            &raw mut (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(old)).next,
            young as *mut SimpleGCedBase,
        );
    }
    {
        rt::local!(unused_, ExpectRememberedSlotsRemoved);
        ExpectRememberedSlotsRemoved::ctor(
            unused_,
            test,
            initializer_list::<*mut rt::c_void> {
                __begin_: &[BasicMember_SimpleGCedBase_9e4f::GetSlotForTesting(
                    &raw const (*BasicPersistent_Small_StrongPersistentPolicy::op_arrow(old)).next,
                ) as *mut rt::c_void] as *const [*mut rt::c_void; 1]
                    as *const *mut rt::c_void,
                __size_: 1,
            },
        );
        let ___2 = rt::guard(unused_);
        // Release the persistent and free the old object.
        let old_raw = BasicPersistent_Small_StrongPersistentPolicy::internal_Release_c007d(old);
        FreeUnreferencedObject::<SimpleGCed<64>>(TestWithHeap::GetHeapHandle(test as *const TestWithHeap), old_raw);
    }
    // Visiting remembered slots must not fail.
    MinorGCTest::CollectMinor(test);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large_VTABLE: rt::Const<(rt::VTable<MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_vtable<SimpleGCed<131072>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_vtable::<SimpleGCed<131072>> { destroy: MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test::<SimpleGCed<131072>>::internal_dtor_e7420, delete: |p0| unsafe {
        MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test::<SimpleGCed<131072>>::internal_dtor_e7420(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) }, TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) }, TestBody: MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test::<SimpleGCed<131072>>::internal_TestBody_a52e4, Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) }, _of: std::marker::PhantomData } },
));

impl MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_ctor_a2882(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_ctor_32cad(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Large_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_a52e4(this: *mut Self) {
        TestRememberedSetInvalidation_Large_Large(&raw mut (*this).base.base);
        TestRememberedSetInvalidation_Large_Small(&raw mut (*this).base.base);
    }

    #[inline]
    pub unsafe fn internal_dtor_e7420(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_dtor_91ee7(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
    }
}

pub static MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_vtable<SimpleGCed<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_vtable::<SimpleGCed<64>> {
        destroy: MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test::<SimpleGCed<64>>::internal_dtor_a6c2c,
        delete: |p0| unsafe {
            MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test::<SimpleGCed<64>>::internal_dtor_a6c2c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test::<SimpleGCed<64>>::internal_TestBody_972c8,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_ctor_93202(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_ctor_c09c2(this as *mut MinorGCTestForType<SimpleGCed<64>>);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test_Small_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_972c8(this: *mut Self) {
        TestRememberedSetInvalidation_Small_Small(&raw mut (*this).base.base);
        TestRememberedSetInvalidation_Small_Large(&raw mut (*this).base.base);
    }

    #[inline]
    pub unsafe fn internal_dtor_a6c2c(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_dtor_3352d(this as *mut MinorGCTestForType<SimpleGCed<64>>);
    }
}

pub static gtest_MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_registered_: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_registered_() {
    *gtest_MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<gtest_type_params_MinorGCTestForType_>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_221b0(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 477);
            t_1.live()
        }, c"MinorGCTestForType".as_ptr(), c"RememberedSetInvalidationOnPromptlyFree".as_ptr(), 0, {
            GenerateNames::<SimpleGCed<64>, SimpleGCed<131072>>(t_3.p());
            t_3.live()
        })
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
        rt::local!(old, BasicPersistent_Small_StrongPersistentPolicy);
        BasicPersistent_Small_StrongPersistentPolicy::ctor_Small_ptr(
            old,
            MakeGarbageCollected_Small_AdditionalBytes(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                AdditionalBytes::new(
                    MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kBytesToAllocate as u32,
                ),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b2228.p() }),
        );
        let _old = rt::guard(old);
        let get_member = MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_Lambda { old };
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        let young = MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let remembered_set_size_before_barrier: usize = {
            rt::temp!(t_1, set_void_ptr);
            RememberedSetExtractor::Extract(t_1.p(), TestWithHeap::GetHeap(&raw const (*this).base.base));
            set_void_ptr::__Cr_size_const_35003(t_1.live())
        };
        // Issue the generational barriers.
        for i in MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kFirstMemberToInvalidate
            ..MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kLastMemberToInvalidate
        {
            // Construct the member.
            rt::new_at(
                MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_Lambda::call(&raw const get_member, i),
                BasicMember_Small_7548::internal_new_0c6a5(),
            );
            // Issue the barrier.
            BasicMember_Small_7548::internal_op_assign_T_b2b1d(
                MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_Lambda::call(&raw const get_member, i),
                young,
            );
        }
        let remembered_set_size_after_barrier: usize = {
            rt::temp!(t_3, set_void_ptr);
            RememberedSetExtractor::Extract(t_3.p(), TestWithHeap::GetHeap(&raw const (*this).base.base));
            set_void_ptr::__Cr_size_const_35003(t_3.live())
        };
        // Check that barriers hit (kLastMemberToInvalidate -
        // kFirstMemberToInvalidate) times.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"remembered_set_size_before_barrier + (kLastMemberToInvalidate - kFirstMemberToInvalidate)".as_ptr(),
                c"remembered_set_size_after_barrier".as_ptr(),
                &remembered_set_size_before_barrier.wrapping_add(64 - 64 / 2),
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
        Resize::<SimpleGCed<64>>(
            BasicPersistent_Small_StrongPersistentPolicy::op_deref(old),
            AdditionalBytes::new((64 * size_of::<BasicMember_Small_7548>() / 2) as u32),
        );
        let remembered_set_after_shrink: usize = {
            rt::temp!(t_7, set_void_ptr);
            RememberedSetExtractor::Extract(t_7.p(), TestWithHeap::GetHeap(&raw const (*this).base.base));
            set_void_ptr::__Cr_size_const_35003(t_7.live())
        };
        // Check that the reference was invalidated.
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4d13_67d4afacdd7c4d13);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RememberedSetInvalidationOnShrink".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MinorGCTest(),
            SuiteApiResolver::<MinorGCTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                484,
            ),
            SuiteApiResolver::<MinorGCTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                484,
            ),
            __Cr_unique_ptr_4d13_67d4afacdd7c4d13::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MinorGCTest_RememberedSetInvalidationOnShrink_Test>>(
                    TestFactoryImpl::<MinorGCTest_RememberedSetInvalidationOnShrink_Test>::internal_new_96d67(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTest_RememberedSetInvalidationOnShrink_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}

pub const MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kBytesToAllocate: usize =
    64 * size_of::<BasicMember_Small_7548>();

pub const MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kFirstMemberToInvalidate: usize = 64 / 2;

pub const MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_kLastMemberToInvalidate: usize = 64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_Lambda {
    pub old: *mut BasicPersistent_Small_StrongPersistentPolicy,
}

impl MinorGCTest_RememberedSetInvalidationOnShrink_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) -> *mut BasicMember_Small_7548 {
        (BasicPersistent_Small_StrongPersistentPolicy::internal_Get_const_4bcfd((*this).old) as *mut u8)
            .add(size_of::<SimpleGCed<64>>())
            .add(i.wrapping_mul(size_of::<BasicMember_Small_7548>())) as *mut BasicMember_Small_7548
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedObject<Value> {
    pub a_: i32,
    pub ref_: BasicMember<Value, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub inner: InlinedObject_Inner<Value>,
    pub _of: std::marker::PhantomData<Value>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedObject_Inner<Value> {
    pub d: f64,
    pub ref_: BasicMember<Value, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub _of: std::marker::PhantomData<Value>,
}

impl<const N: usize> InlinedObject_Inner<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            d: -1.0,
            ref_: <BasicMember<SimpleGCed<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::internal_new_0c6a5(),
            _of: std::marker::PhantomData,
        }
    }
}

impl InlinedObject_Inner<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn local_ctor_AllocationHandle_ref_4d618(this: *mut Self, handle: *mut AllocationHandle) {
        (*this).d = -1.0;
        BasicMember_Large_757b::internal_ctor_T_5f805(&raw mut (*this).ref_, MakeGarbageCollected_Large(handle));
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_f7728(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_Large(v, &raw const (*this).ref_);
    }
}

impl InlinedObject_Inner<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn local_ctor_AllocationHandle_ref_a812c(this: *mut Self, handle: *mut AllocationHandle) {
        (*this).d = -1.0;
        BasicMember_Small_7548::internal_ctor_T_5f805(&raw mut (*this).ref_, MakeGarbageCollected_Small(handle));
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_9e61b(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_Small(v, &raw const (*this).ref_);
    }
}

impl<const N: usize> InlinedObject<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            a_: -1,
            ref_: <BasicMember<SimpleGCed<N>, StrongMemberTag, DijkstraWriteBarrierPolicy>>::internal_new_0c6a5(),
            inner: InlinedObject_Inner::<SimpleGCed<N>>::new(),
            _of: std::marker::PhantomData,
        }
    }
}

impl InlinedObject<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn local_ctor_AllocationHandle_ref_eb065(this: *mut Self, handle: *mut AllocationHandle) {
        (*this).a_ = -1;
        BasicMember_Large_757b::internal_ctor_T_5f805(&raw mut (*this).ref_, MakeGarbageCollected_Large(handle));
        InlinedObject_Inner::<SimpleGCed<131072>>::local_ctor_AllocationHandle_ref_4d618(
            &raw mut (*this).inner,
            handle,
        );
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_182c3(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_Large(v, &raw const (*this).ref_);
        Visitor::cppgc_Trace_Inner_Inner_ref_172_4e959(v, &raw const (*this).inner);
    }
}

impl InlinedObject<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn local_ctor_AllocationHandle_ref_5a06b(this: *mut Self, handle: *mut AllocationHandle) {
        (*this).a_ = -1;
        BasicMember_Small_7548::internal_ctor_T_5f805(&raw mut (*this).ref_, MakeGarbageCollected_Small(handle));
        InlinedObject_Inner::<SimpleGCed<64>>::local_ctor_AllocationHandle_ref_a812c(&raw mut (*this).inner, handle);
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_e442f(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_Small(v, &raw const (*this).ref_);
        Visitor::cppgc_Trace_Inner_Inner_ref_172_3880b(v, &raw const (*this).inner);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInlinedArray<Value> {
    pub objects: [InlinedObject<Value>; kNumObjects],
    pub heap_handle_: *mut HeapHandle,
    pub alloc_handle_: *mut AllocationHandle,
    pub _of: std::marker::PhantomData<Value>,
}

pub const kNumObjects: usize = 16;

impl<const N: usize> GCedWithInlinedArray<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap_handle: *mut HeapHandle, alloc_handle: *mut AllocationHandle) {
        rt::construct_array(
            &raw mut (*this).objects as *mut InlinedObject<SimpleGCed<N>>,
            rt::len(&raw const (*this).objects),
            |e_1| *e_1 = InlinedObject::<SimpleGCed<N>>::new(),
        );
        (*this).heap_handle_ = heap_handle;
        (*this).alloc_handle_ = alloc_handle;
    }

    #[inline]
    pub unsafe fn GenerationalBarrierForSourceObject(this: *mut Self, object: *mut rt::c_void) {
        let mut params = WriteBarrier_Params::new();
        let barrier_type = HeapConsistency::GetWriteBarrierType_void_ptr_Params_ref_Lambda_90::<N>(
            object,
            &raw mut params,
            GCedWithInlinedArray_GenerationalBarrierForSourceObject_Lambda::<SimpleGCed<N>> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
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

impl GCedWithInlinedArray<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn local_SetInPlaceRange_usize_usize_e8db9(this: *mut Self, mut from: usize, to: usize) {
        while from != to {
            InlinedObject::<SimpleGCed<131072>>::local_ctor_AllocationHandle_ref_eb065(
                (&raw mut (*this).objects as *mut InlinedObject<SimpleGCed<131072>>).add(from),
                (*this).alloc_handle_,
            );
            from = from.wrapping_add(1);
        }
        Self::GenerationalBarrierForSourceObject(
            this,
            (&raw mut (*this).objects as *mut InlinedObject<SimpleGCed<131072>>).add(from) as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_fe657(this: *const Self, v: *mut Visitor) {
        for object in rt::each_in(&raw const (*this).objects) {
            Visitor::Trace_InlinedObject_Large(v, object);
        }
    }
}

impl GCedWithInlinedArray<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn local_SetInPlaceRange_usize_usize_42cf1(this: *mut Self, mut from: usize, to: usize) {
        while from != to {
            InlinedObject::<SimpleGCed<64>>::local_ctor_AllocationHandle_ref_5a06b(
                (&raw mut (*this).objects as *mut InlinedObject<SimpleGCed<64>>).add(from),
                (*this).alloc_handle_,
            );
            from = from.wrapping_add(1);
        }
        Self::GenerationalBarrierForSourceObject(
            this,
            (&raw mut (*this).objects as *mut InlinedObject<SimpleGCed<64>>).add(from) as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_aea64(this: *const Self, v: *mut Visitor) {
        for object in rt::each_in(&raw const (*this).objects) {
            Visitor::Trace_InlinedObject_Small(v, object);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInlinedArray_GenerationalBarrierForSourceObject_Lambda<Value> {
    pub this_: *mut GCedWithInlinedArray<Value>,
    pub _of: std::marker::PhantomData<Value>,
}

impl<const N: usize> GCedWithInlinedArray_GenerationalBarrierForSourceObject_Lambda<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut HeapHandle { (*(*this).this_).heap_handle_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_vtable<SimpleGCed<131072>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_vtable::<SimpleGCed<131072>> {
        destroy: MinorGCTestForType_GenerationalBarrierDeferredTracing_Test::<SimpleGCed<131072>>::internal_dtor_3bd46,
        delete: |p0| unsafe {
            MinorGCTestForType_GenerationalBarrierDeferredTracing_Test::<SimpleGCed<131072>>::internal_dtor_3bd46(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            MinorGCTestForType_GenerationalBarrierDeferredTracing_Test::<SimpleGCed<131072>>::internal_TestBody_5a199,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_ctor_ab936(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_ctor_32cad(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Large_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_5a199(this: *mut Self) {
        rt::local!(array, BasicPersistent_f07d);
        BasicPersistent_f07d::ctor_GCedWithInlinedArray_Large_ptr(
            array,
            MakeGarbageCollected_2040(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base),
                TestWithHeap::GetHeapHandle(&raw const (*this).base.base.base),
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_081ae.p() }),
        );
        let _array = rt::guard(array);
        MinorGCTest::CollectMinor(&raw mut (*this).base.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsHeapObjectOld(
                    BasicPersistent_f07d::internal_Get_const_4bcfd(array) as *mut rt::c_void,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        625,
                        <basic_string<i8>>::to_string_view({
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
        let remembered_objects = MinorGCTest::RememberedSourceObjects(&raw const (*this).base.base);
        {
            rt::local!(unused_, ExpectNoRememberedSlotsAdded);
            ExpectNoRememberedSlotsAdded::ctor(unused_, &raw const (*this).base.base);
            let __ = rt::guard(unused_);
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
                            &raw mut (*BasicPersistent_f07d::op_arrow(array)).objects as *mut rt::c_void,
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
            GCedWithInlinedArray::<SimpleGCed<131072>>::local_SetInPlaceRange_usize_usize_e8db9(
                BasicPersistent_f07d::op_arrow(array),
                2,
                4,
            );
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
                            &raw mut (*BasicPersistent_f07d::op_arrow(array)).objects as *mut rt::c_void,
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
        RunGCAndExpectObjectsPromoted::<131072>(
            &raw mut (*this).base.base,
            BasicMember_Large_757b::internal_Get_const_8bca7(
                &raw const (*BasicPersistent_f07d::op_arrow(array)).objects[2].ref_,
            ),
            BasicMember_Large_757b::internal_Get_const_8bca7(
                &raw const (*BasicPersistent_f07d::op_arrow(array)).objects[2].inner.ref_,
            ),
            BasicMember_Large_757b::internal_Get_const_8bca7(
                &raw const (*BasicPersistent_f07d::op_arrow(array)).objects[3].ref_,
            ),
            BasicMember_Large_757b::internal_Get_const_8bca7(
                &raw const (*BasicPersistent_f07d::op_arrow(array)).objects[3].inner.ref_,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"remembered_objects.size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::__Cr_size_const_35003(remembered_objects),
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
    pub unsafe fn internal_dtor_3bd46(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<131072>>::internal_dtor_91ee7(
            this as *mut MinorGCTestForType<SimpleGCed<131072>>,
        );
    }
}

pub static MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_vtable<SimpleGCed<64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_vtable::<SimpleGCed<64>> {
        destroy: MinorGCTestForType_GenerationalBarrierDeferredTracing_Test::<SimpleGCed<64>>::internal_dtor_f2218,
        delete: |p0| unsafe {
            MinorGCTestForType_GenerationalBarrierDeferredTracing_Test::<SimpleGCed<64>>::internal_dtor_f2218(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinorGCTestForType_GenerationalBarrierDeferredTracing_Test::<SimpleGCed<64>>::internal_TestBody_ac9e2,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_ctor_9e677(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_ctor_c09c2(this as *mut MinorGCTestForType<SimpleGCed<64>>);
        *(this as *mut *const rt::Table) =
            &raw const MinorGCTestForType_GenerationalBarrierDeferredTracing_Test_Small_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn internal_TestBody_ac9e2(this: *mut Self) {
        rt::local!(array, BasicPersistent_b189);
        BasicPersistent_b189::ctor_GCedWithInlinedArray_Small_ptr(
            array,
            MakeGarbageCollected_5372(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base),
                TestWithHeap::GetHeapHandle(&raw const (*this).base.base.base),
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cf180.p() }),
        );
        let _array = rt::guard(array);
        MinorGCTest::CollectMinor(&raw mut (*this).base.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsHeapObjectOld(
                    BasicPersistent_b189::internal_Get_const_4bcfd(array) as *mut rt::c_void,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        625,
                        <basic_string<i8>>::to_string_view({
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
        let remembered_objects = MinorGCTest::RememberedSourceObjects(&raw const (*this).base.base);
        {
            rt::local!(unused_, ExpectNoRememberedSlotsAdded);
            ExpectNoRememberedSlotsAdded::ctor(unused_, &raw const (*this).base.base);
            let __ = rt::guard(unused_);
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
                            &raw mut (*BasicPersistent_b189::op_arrow(array)).objects as *mut rt::c_void,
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
            GCedWithInlinedArray::<SimpleGCed<64>>::local_SetInPlaceRange_usize_usize_42cf1(
                BasicPersistent_b189::op_arrow(array),
                2,
                4,
            );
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
                            &raw mut (*BasicPersistent_b189::op_arrow(array)).objects as *mut rt::c_void,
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
        RunGCAndExpectObjectsPromoted::<64>(
            &raw mut (*this).base.base,
            BasicMember_Small_7548::internal_Get_const_8bca7(
                &raw const (*BasicPersistent_b189::op_arrow(array)).objects[2].ref_,
            ),
            BasicMember_Small_7548::internal_Get_const_8bca7(
                &raw const (*BasicPersistent_b189::op_arrow(array)).objects[2].inner.ref_,
            ),
            BasicMember_Small_7548::internal_Get_const_8bca7(
                &raw const (*BasicPersistent_b189::op_arrow(array)).objects[3].ref_,
            ),
            BasicMember_Small_7548::internal_Get_const_8bca7(
                &raw const (*BasicPersistent_b189::op_arrow(array)).objects[3].inner.ref_,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"remembered_objects.size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::__Cr_size_const_35003(remembered_objects),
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
    pub unsafe fn internal_dtor_f2218(this: *mut Self) {
        MinorGCTestForType::<SimpleGCed<64>>::internal_dtor_3352d(this as *mut MinorGCTestForType<SimpleGCed<64>>);
    }
}

pub static gtest_MinorGCTestForType_GenerationalBarrierDeferredTracing_registered_: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_MinorGCTestForType_GenerationalBarrierDeferredTracing_registered_() {
    *gtest_MinorGCTestForType_GenerationalBarrierDeferredTracing_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<gtest_type_params_MinorGCTestForType_>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_d0abc(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 615);
            t_1.live()
        }, c"MinorGCTestForType".as_ptr(), c"GenerationalBarrierDeferredTracing".as_ptr(), 0, {
            GenerateNames::<SimpleGCed<64>, SimpleGCed<131072>>(t_3.p());
            t_3.live()
        })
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
        rt::local!(old, BasicPersistent<GCedWithCustomWeakCallback, StrongPersistentPolicy>);
        BasicPersistent::<GCedWithCustomWeakCallback, StrongPersistentPolicy>::ctor_GCedWithCustomWeakCallback_ptr(
            old,
            cppgc_MakeGarbageCollected_GCedWithCustomWeakCallback_AllocationHandle_ref_336_76e1f(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ba1c5.p() }),
        );
        let _old = rt::guard(old);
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
        // The callback must be called only once.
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
    *MinorGCTest_ReexecuteCustomCallback_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_eee7);
            <basic_string<i8>>::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ReexecuteCustomCallback".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_MinorGCTest(),
                SuiteApiResolver::<MinorGCTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    665,
                ),
                SuiteApiResolver::<MinorGCTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                    665,
                ),
                unique_ptr_eee7::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MinorGCTest_ReexecuteCustomCallback_Test>>(
                        TestFactoryImpl::<MinorGCTest_ReexecuteCustomCallback_Test>::internal_new_1389b(),
                    );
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
        rt::local!(p1, BasicPersistent_SimpleGCed_16_0d75);
        BasicPersistent_SimpleGCed_16_0d75::ctor_SimpleGCed_16_ptr(
            p1,
            MakeGarbageCollected_SimpleGCed_16(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca08c.p() }),
        );
        let _p1 = rt::guard(p1);
        rt::local!(p2, BasicPersistent_Small_StrongPersistentPolicy);
        BasicPersistent_Small_StrongPersistentPolicy::ctor_Small_ptr(
            p2,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a7a07.p() }),
        );
        let _p2 = rt::guard(p2);
        rt::local!(p3, BasicPersistent_Large_StrongPersistentPolicy);
        BasicPersistent_Large_StrongPersistentPolicy::ctor_Large_ptr(
            p3,
            MakeGarbageCollected_Large(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a16f4.p() }),
        );
        let _p3 = rt::guard(p3);
        let page1 = BasePage::internal_FromPayload_void_ptr_18f29(
            BasicPersistent_SimpleGCed_16_0d75::internal_Get_const_4bcfd(p1) as *mut rt::c_void,
        );
        let page2 = BasePage::internal_FromPayload_void_ptr_18f29(
            BasicPersistent_Small_StrongPersistentPolicy::internal_Get_const_4bcfd(p2) as *mut rt::c_void,
        );
        let page3 = BasePage::internal_FromPayload_void_ptr_18f29(
            BasicPersistent_Large_StrongPersistentPolicy::internal_Get_const_4bcfd(p3) as *mut rt::c_void,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasePage::is_large(page1)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        697,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        698,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        699,
                        <basic_string<i8>>::to_string_view({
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
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7::<BasePage>(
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
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7::<BasePage>(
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
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7::<BasePage>(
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
        BasicPersistent_SimpleGCed_16_0d75::op_assign_SimpleGCed_16_ptr(
            p1,
            MakeGarbageCollected_SimpleGCed_16(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
        );
        BasicPersistent_Small_StrongPersistentPolicy::op_assign_Small_ptr(
            p2,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
        );
        BasicPersistent_Large_StrongPersistentPolicy::op_assign_Large_ptr(
            p3,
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
            BasicPersistent_Large_StrongPersistentPolicy::internal_Get_const_4bcfd(p3) as *mut rt::c_void,
        ));
    }
}

pub static MinorGCTest_AgeTableIsReset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MinorGCTest_AgeTableIsReset_Test_test_info_() {
    *MinorGCTest_AgeTableIsReset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4c5b_a4c5b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AgeTableIsReset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MinorGCTest(),
            SuiteApiResolver::<MinorGCTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                684,
            ),
            SuiteApiResolver::<MinorGCTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                684,
            ),
            __Cr_unique_ptr_4c5b_a4c5b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MinorGCTest_AgeTableIsReset_Test>>(TestFactoryImpl::<
                    MinorGCTest_AgeTableIsReset_Test,
                >::internal_new_3108c(
                ));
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
pub struct GCOnConstruction<const TYPE_: i32> {
    pub _empty: u8,
}

impl GCOnConstruction<1> {
    #[inline]
    pub unsafe fn local_new_MinorGCTest_ref_usize_3c1d1(test: *mut MinorGCTest, depth: usize) -> Self {
        let this = Self { _empty: 0 };
        MinorGCTest::CollectMajorWithStack(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"depth".as_ptr(),
                c"test.RememberedInConstructionObjects().size()".as_ptr(),
                &raw const depth,
                &set_HeapObjectHeader_ptr::__Cr_size_const_35003(MinorGCTest::RememberedInConstructionObjects(test)),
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

impl GCOnConstruction<0> {
    #[inline]
    pub unsafe fn local_new_MinorGCTest_ref_usize_4f8c3(test: *mut MinorGCTest, depth: usize) -> Self {
        let this = Self { _empty: 0 };
        MinorGCTest::CollectMinorWithStack(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"depth".as_ptr(),
                c"test.RememberedInConstructionObjects().size()".as_ptr(),
                &raw const depth,
                &set_HeapObjectHeader_ptr::__Cr_size_const_35003(MinorGCTest::RememberedInConstructionObjects(test)),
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
pub struct InConstructionWithYoungRef<const TYPE_: i32> {
    pub call_gc: GCOnConstruction<TYPE_>,
    pub m: BasicMember_Small_7548,
}

impl InConstructionWithYoungRef<1> {
    #[inline]
    pub unsafe fn local_ctor_MinorGCTest_ref_7f91c(this: *mut Self, test: *mut MinorGCTest) {
        _ = GCOnConstruction::<1>::local_new_MinorGCTest_ref_usize_3c1d1(test, 1);
        BasicMember_Small_7548::internal_ctor_T_5f805(
            &raw mut (*this).m,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap)),
        );
    }
}

impl InConstructionWithYoungRef<0> {
    #[inline]
    pub unsafe fn local_ctor_MinorGCTest_ref_933bb(this: *mut Self, test: *mut MinorGCTest) {
        _ = GCOnConstruction::<0>::local_new_MinorGCTest_ref_usize_4f8c3(test, 1);
        BasicMember_Small_7548::internal_ctor_T_5f805(
            &raw mut (*this).m,
            MakeGarbageCollected_Small(TestWithHeap::GetAllocationHandle(test as *const TestWithHeap)),
        );
    }
}

impl<const TYPE_: i32> InConstructionWithYoungRef<TYPE_> {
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
        let gced = cppgc_MakeGarbageCollected_AllocationHandle_ref_T_336_bb0c7::<Self>(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            this,
        );
        RunGCAndExpectObjectsPromoted_0_1_Small(
            this as *mut MinorGCTest,
            BasicMember_Small_7548::internal_Get_const_8bca7(&raw const (*gced).m),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::__Cr_size_const_35003(MinorGCTest::RememberedInConstructionObjects(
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b6b2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RevisitInConstructionObjectsMinorMinorWithStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MinorGCTest(),
            SuiteApiResolver::<MinorGCTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                767,
            ),
            SuiteApiResolver::<MinorGCTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                767,
            ),
            unique_ptr_b6b2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test>,
                >(TestFactoryImpl::<
                    MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test,
                >::internal_new_840a1());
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
        rt::local!(gced, BasicPersistent_aa38);
        BasicPersistent_aa38::ctor_InConstructionWithYoungRef_0_ptr(
            gced,
            cppgc_MakeGarbageCollected_AllocationHandle_ref_T_336_bb0c7::<Self>(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                this,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_101c8.p() }),
        );
        let _gced = rt::guard(gced);
        RunGCAndExpectObjectsPromoted_0_0_Small(
            this as *mut MinorGCTest,
            BasicMember_Small_7548::internal_Get_const_8bca7(&raw const (*BasicPersistent_aa38::op_arrow(gced)).m),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::__Cr_size_const_35003(MinorGCTest::RememberedInConstructionObjects(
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c675_0c675);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RevisitInConstructionObjectsMinorMinorWithoutStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MinorGCTest(),
            SuiteApiResolver::<MinorGCTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                779,
            ),
            SuiteApiResolver::<MinorGCTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                779,
            ),
            __Cr_unique_ptr_c675_0c675::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test>,
                >(TestFactoryImpl::<
                    MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test,
                >::internal_new_6fa98());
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
        let gced = cppgc_MakeGarbageCollected_AllocationHandle_ref_T_336_89a17::<Self>(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            this,
        );
        RunGCAndExpectObjectsPromoted_0_1_Small(
            this as *mut MinorGCTest,
            BasicMember_Small_7548::internal_Get_const_8bca7(&raw const (*gced).m),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::__Cr_size_const_35003(MinorGCTest::RememberedInConstructionObjects(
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_69e8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RevisitInConstructionObjectsMajorMinorWithStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MinorGCTest(),
            SuiteApiResolver::<MinorGCTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver::<MinorGCTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_69e8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test>,
                >(TestFactoryImpl::<
                    MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test,
                >::internal_new_b893c());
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
        rt::local!(gced, BasicPersistent_3387);
        BasicPersistent_3387::ctor_InConstructionWithYoungRef_1_ptr(
            gced,
            cppgc_MakeGarbageCollected_AllocationHandle_ref_T_336_89a17::<Self>(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                this,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca796.p() }),
        );
        let _gced = rt::guard(gced);
        RunGCAndExpectObjectsPromoted_0_0_Small(
            this as *mut MinorGCTest,
            BasicMember_Small_7548::internal_Get_const_8bca7(&raw const (*BasicPersistent_3387::op_arrow(gced)).m),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::__Cr_size_const_35003(MinorGCTest::RememberedInConstructionObjects(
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee66);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RevisitInConstructionObjectsMajorMinorWithoutStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MinorGCTest(),
            SuiteApiResolver::<MinorGCTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                804,
            ),
            SuiteApiResolver::<MinorGCTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                804,
            ),
            unique_ptr_ee66::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test>,
                >(TestFactoryImpl::<
                    MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test,
                >::internal_new_52a81());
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
        cppgc_MakeGarbageCollected_AllocationHandle_ref_T_336_bb0c7::<Self>(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            this,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &1,
                &set_HeapObjectHeader_ptr::__Cr_size_const_35003(MinorGCTest::RememberedInConstructionObjects(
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
                &set_HeapObjectHeader_ptr::__Cr_size_const_35003(MinorGCTest::RememberedInConstructionObjects(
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6821_66821);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PreviousInConstructionObjectsAreDroppedAfterFullGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MinorGCTest(),
            SuiteApiResolver::<MinorGCTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver::<MinorGCTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                817,
            ),
            __Cr_unique_ptr_6821_66821::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test>,
                >(TestFactoryImpl::<
                    MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test,
                >::internal_new_58f2a());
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
    pub call_gc: GCOnConstruction<0>,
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
            BasicMember_5294::internal_ctor_T_5f805(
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
        _ = GCOnConstruction::<0>::local_new_MinorGCTest_ref_usize_4f8c3(test, current_depth);
        BasicMember_Small_7548::internal_ctor_T_5f805(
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
        rt::local!(gced, BasicPersistent<NestedInConstructionWithYoungRef_0, StrongPersistentPolicy>);
        BasicPersistent::<NestedInConstructionWithYoungRef_0, StrongPersistentPolicy>::ctor_NestedInConstructionWithYoungRef_0_ptr(gced, MakeGarbageCollected_8ca9(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), this, &mut 10), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_62c43.p() }));
        let _gced = rt::guard(gced);
        MinorGCTest::CollectMinor(this as *mut MinorGCTest);
        let mut p =
            BasicPersistent::<NestedInConstructionWithYoungRef_0, StrongPersistentPolicy>::internal_Get_const_4bcfd(
                gced,
            );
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
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            875,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            876,
                            <basic_string<i8>>::to_string_view({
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
            p = BasicMember_5294::internal_Get_const_8bca7(&raw const (*p).next);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"RememberedInConstructionObjects().size()".as_ptr(),
                &0,
                &set_HeapObjectHeader_ptr::__Cr_size_const_35003(MinorGCTest::RememberedInConstructionObjects(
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_46b9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MinorGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RevisitNestedInConstructionObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MinorGCTest(),
            SuiteApiResolver::<MinorGCTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                865,
            ),
            SuiteApiResolver::<MinorGCTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                865,
            ),
            unique_ptr_46b9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MinorGCTest_RevisitNestedInConstructionObjects_Test>>(
                    TestFactoryImpl::<MinorGCTest_RevisitNestedInConstructionObjects_Test>::internal_new_31788(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinorGCTest_RevisitNestedInConstructionObjects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MinorGCTest::dtor(this as *mut MinorGCTest); }
}
