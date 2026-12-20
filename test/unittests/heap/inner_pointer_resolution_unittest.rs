// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/inner-pointer-resolution-unittest.cc

use crate::include::v8_internal::{MB, kNullAddress, kNullAddress_};
use crate::include::v8_persistent_handle::{Global_FixedArray, PersistentBase_FixedArray};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::build_config::kPageSizeBits;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::common::globals::{
    AllocationHint, NEW_LO_SPACE, NEW_SPACE, NOT_EXECUTABLE, PtrComprCageBase, allocation_type,
    garbage_collection_reason, garbage_collector, kTaggedSize, kZapValue,
};
use crate::src::copies::lib::__optional::optional::optional_AllocationType;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue_bool, FlagValues, v8_flags};
use crate::src::handles::handles::HandleScope;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::conservative_stack_visitor::{
    ConservativeStackVisitor, ConservativeStackVisitorBase_ConservativeStackVisitor,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::gc_tracer::{GCTracer, gc_tracer_marking_type};
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_state::MarkingStateBase_MarkingState_0;
use crate::src::heap::memory_allocator::{MemoryAllocator, memory_allocator_allocation_mode, memory_allocator_free_mode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::safepoint::{SafepointScope, kGlobalSafepointForSharedSpaceIsolate};
use crate::src::heap::spaces::Space;
use crate::src::objects::casting::{Cast_FixedArray_HeapObject_Tagged, SbxCast_MutablePage_BasePage};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::SKIP_WRITE_BARRIER;
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Map};
use crate::src::objects::visitors::RootVisitor;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::include::v8_persistent_handle::Persistent_FixedArray;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_046b_712_5046b, __Cr_make_unique_578d_712_b578d, __Cr_make_unique_60d7_712_560d7,
    __Cr_make_unique_8162_712_88162, __Cr_make_unique_997c_712_5997c, __Cr_make_unique_d8a7_712_0d8a7,
    __Cr_make_unique_e1d8_712_ce1d8, __Cr_unique_ptr_03e1_b03e1, __Cr_unique_ptr_47dc_947dc,
    __Cr_unique_ptr_78fb_478fb, __Cr_unique_ptr_87f3_987f3, __Cr_unique_ptr_cd20_3cd20, make_unique_187c,
    make_unique_3ca3, make_unique_46d1, make_unique_49f7, make_unique_57d9, make_unique_5c49, make_unique_63c2,
    make_unique_65f8, make_unique_665a, make_unique_688f, make_unique_772e, make_unique_97e3, make_unique_b6cc,
    make_unique_bd5d, make_unique_c159, make_unique_ccaf, make_unique_d519, make_unique_f025, make_unique_f899,
    unique_ptr_01e5, unique_ptr_0759, unique_ptr_0f24, unique_ptr_1c96, unique_ptr_1f49, unique_ptr_2ebd,
    unique_ptr_3960, unique_ptr_3ecc, unique_ptr_4c0e, unique_ptr_600f, unique_ptr_6732, unique_ptr_933d,
    unique_ptr_a13c, unique_ptr_b001, unique_ptr_b133, unique_ptr_d150, unique_ptr_d192, unique_ptr_e014,
    unique_ptr_ec5b, unique_ptr_f44d, unique_ptr_f91b,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    get_0_const_i32_MutablePage_ptr, get_1_const_i32_MutablePage_ptr,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_ObjectRequest;
use crate::test_::unittests::copies::lib::initializer_list::initializer_list_ObjectRequest;
use crate::test_::unittests::copies::lib::map::{
    __map_iterator_ae25, map_i32_MutablePage_ptr, op_ne___map_iterator_ae25_ref,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperLE_usize_usize, CmpHelperNE_MemoryChunk_ptr_MemoryChunk_ptr, CmpHelperNE_mutrtcvoid_6cff,
    internal_CmpHelperNE_mutrtcvoid_LargePage_ptr_i8_ptr_i8_ptr_mutrtcvoid_ref_LargePage_ptr_ref__8af5b,
    internal_CmpHelperNE_mutrtcvoid_NormalPage_ptr_i8_ptr_i8_ptr_mutrtcvoid_ref_NormalPage_ptr_ref_f4fea,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_InnerPointerResolutionHeapTest, GetTypeId_InnerPointerResolutionTest,
    SuiteApiResolver_InnerPointerResolutionHeapTest, SuiteApiResolver_InnerPointerResolutionTest,
};
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals};
use crate::test_::unittests::test_utils::{
    TestWithHeapInternalsAndContext, WithInternalIsolateMixin_091f, WithIsolateMixin_WithCppHeap_TestWithPlatform,
    internal_TestWithIsolate,
};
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

pub const FullCell: i32 = (MarkingBitmap::kBitsPerCell * kTaggedSize as u32) as i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTest {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTest_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionHeapTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionHeapTest),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionHeapTest),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionHeapTest),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionHeapTest),
    pub Setup: unsafe fn(*mut InnerPointerResolutionHeapTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionHeapTest_VTABLE: rt::Const<(rt::VTable<InnerPointerResolutionHeapTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InnerPointerResolutionHeapTest_vtable {
            destroy: InnerPointerResolutionHeapTest::dtor,
            delete: |p0| unsafe {
                InnerPointerResolutionHeapTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl InnerPointerResolutionHeapTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionHeapTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInnerPointerResolutionMixin_TestWithIsolate {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInnerPointerResolutionMixin_TestWithIsolate_vtable {
    pub destroy: unsafe fn(*mut WithInnerPointerResolutionMixin_TestWithIsolate),
    pub delete: unsafe fn(*mut WithInnerPointerResolutionMixin_TestWithIsolate),
    pub SetUp: unsafe fn(*mut WithInnerPointerResolutionMixin_TestWithIsolate),
    pub TearDown: unsafe fn(*mut WithInnerPointerResolutionMixin_TestWithIsolate),
    pub TestBody: unsafe fn(*mut WithInnerPointerResolutionMixin_TestWithIsolate),
    pub Setup:
        unsafe fn(*mut WithInnerPointerResolutionMixin_TestWithIsolate) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithInnerPointerResolutionMixin_TestWithIsolate_VTABLE: rt::Const<(
    rt::VTable<WithInnerPointerResolutionMixin_TestWithIsolate_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInnerPointerResolutionMixin_TestWithIsolate_vtable {
        destroy: WithInnerPointerResolutionMixin_TestWithIsolate::dtor,
        delete: |p0| unsafe {
            WithInnerPointerResolutionMixin_TestWithIsolate::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithInnerPointerResolutionMixin_TestWithIsolate {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const WithInnerPointerResolutionMixin_TestWithIsolate_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

impl InnerPointerResolutionHeapTest {
    #[inline]
    pub unsafe fn ResolveInnerPointer(this: *mut Self, maybe_inner_ptr: usize) -> usize {
        // This can only resolve inner pointers in the regular cage.
        let cage_base = PtrComprCageBase::new_Isolate_ptr(WithInternalIsolateMixin_091f::isolate(
            this as *const WithInternalIsolateMixin_091f,
        ));
        ConservativeStackVisitorBase_ConservativeStackVisitor::FindBasePtr(
            &rt::scoped(ConservativeStackVisitor::new(
                WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
                std::ptr::null_mut::<RootVisitor>(),
            ))
            .0
            .base,
            maybe_inner_ptr,
            cage_base,
        )
    }
}

impl WithInnerPointerResolutionMixin_TestWithIsolate {
    #[inline]
    pub unsafe fn ResolveInnerPointer(this: *mut Self, maybe_inner_ptr: usize) -> usize {
        // This can only resolve inner pointers in the regular cage.
        let cage_base = PtrComprCageBase::new_Isolate_ptr(internal_TestWithIsolate::isolate(
            this as *const internal_TestWithIsolate,
        ));
        ConservativeStackVisitorBase_ConservativeStackVisitor::FindBasePtr(
            &rt::scoped(ConservativeStackVisitor::new(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                std::ptr::null_mut::<RootVisitor>(),
            ))
            .0
            .base,
            maybe_inner_ptr,
            cage_base,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest {
    pub base: WithInnerPointerResolutionMixin_TestWithIsolate,
    pub pages_: map_i32_MutablePage_ptr,
    pub next_page_id_: i32,
    pub objects_: vector_ObjectRequest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest),
    pub Setup: unsafe fn(*mut InnerPointerResolutionTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_VTABLE: rt::Const<(rt::VTable<InnerPointerResolutionTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InnerPointerResolutionTest_vtable {
            destroy: InnerPointerResolutionTest::dtor,
            delete: |p0| unsafe {
                InnerPointerResolutionTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_ObjectRequest {
    pub size: i32,
    pub type_: InnerPointerResolutionTest_ObjectRequest_Enum_35,
    pub marked: InnerPointerResolutionTest_ObjectRequest_Enum_36,
    // If index_in_cell >= 0, the object is placed at the lowest address s.t.
    // MarkingBitmap::IndexInCell(MarkingBitmap::AddressToIndex(address)) ==
    // index_in_cell. To achieve this, padding (i.e., introducing a free-space
    // object of the appropriate size) may be necessary. If padding ==
    // CONSECUTIVE, no such padding is allowed and it is just checked that
    // object layout is as intended.
    pub index_in_cell: i32,
    pub padding: InnerPointerResolutionTest_ObjectRequest_Enum_44,
    // The id of the page on which the object was allocated and its address are
    // stored here.
    pub page_id: i32,
    pub address: usize,
}

pub type InnerPointerResolutionTest_ObjectRequest_Enum_35 = u32;
impl InnerPointerResolutionTest_ObjectRequest {
    pub const REGULAR: InnerPointerResolutionTest_ObjectRequest_Enum_35 = 0;
    pub const FREE: InnerPointerResolutionTest_ObjectRequest_Enum_35 = 1;
    pub const LARGE: InnerPointerResolutionTest_ObjectRequest_Enum_35 = 2;
}

pub type InnerPointerResolutionTest_ObjectRequest_Enum_36 = u32;
impl InnerPointerResolutionTest_ObjectRequest {
    pub const UNMARKED: InnerPointerResolutionTest_ObjectRequest_Enum_36 = 0;
    pub const MARKED: InnerPointerResolutionTest_ObjectRequest_Enum_36 = 1;
    pub const MARKED_AREA: InnerPointerResolutionTest_ObjectRequest_Enum_36 = 2;
}

pub type InnerPointerResolutionTest_ObjectRequest_Enum_44 = u32;
impl InnerPointerResolutionTest_ObjectRequest {
    pub const CONSECUTIVE: InnerPointerResolutionTest_ObjectRequest_Enum_44 = 0;
    pub const PAD_UNMARKED: InnerPointerResolutionTest_ObjectRequest_Enum_44 = 1;
    pub const PAD_MARKED: InnerPointerResolutionTest_ObjectRequest_Enum_44 = 2;
}

impl InnerPointerResolutionTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInnerPointerResolutionMixin_TestWithIsolate::ctor(
            this as *mut WithInnerPointerResolutionMixin_TestWithIsolate,
        );
        *(this as *mut *const rt::Table) = &raw const InnerPointerResolutionTest_VTABLE.0.0.slots as *const rt::Table;
        map_i32_MutablePage_ptr::ctor(&raw mut (*this).pages_);
        (*this).next_page_id_ = 0;
        (*this).objects_ = vector_ObjectRequest::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const InnerPointerResolutionTest_VTABLE.0.0.slots as *const rt::Table;
        let mut begin_1 = map_i32_MutablePage_ptr::begin(&raw mut (*this).pages_);
        let end_1 = map_i32_MutablePage_ptr::end(&raw mut (*this).pages_);
        while op_ne___map_iterator_ae25_ref(begin_1, end_1) {
            let mut parts = *__map_iterator_ae25::op_deref(&raw const begin_1);
            let id: *const i32 = get_0_const_i32_MutablePage_ptr(&raw mut parts);
            let page: *mut *mut MutablePage = get_1_const_i32_MutablePage_ptr(&raw mut parts);
            MemoryAllocator::Free(Self::allocator(this), memory_allocator_free_mode::kImmediately, *page);
            __map_iterator_ae25::op_inc(&raw mut begin_1);
        }
        vector_ObjectRequest::dtor(&raw mut (*this).objects_);
        map_i32_MutablePage_ptr::dtor(&raw mut (*this).pages_);
        WithInnerPointerResolutionMixin_TestWithIsolate::dtor(
            this as *mut WithInnerPointerResolutionMixin_TestWithIsolate,
        );
    }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap {
        Isolate::heap(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
    }

    #[inline]
    pub unsafe fn allocator(this: *const Self) -> *mut MemoryAllocator { Heap::memory_allocator(Self::heap(this)) }

    #[inline]
    pub unsafe fn CreateNormalPage(this: *mut Self) -> i32 {
        let old_space = Heap::old_space(Self::heap(this));
        let page = MemoryAllocator::AllocatePage(
            Self::allocator(this),
            memory_allocator_allocation_mode::kRegular,
            old_space as *mut Space,
            NOT_EXECUTABLE,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_mutrtcvoid_NormalPage_ptr_i8_ptr_i8_ptr_mutrtcvoid_ref_NormalPage_ptr_ref_f4fea(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"page".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const page,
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let page_id: i32 = (*this).next_page_id_;
        (*this).next_page_id_ = page_id.wrapping_add(1);
        *map_i32_MutablePage_ptr::op_index(&raw mut (*this).pages_, &raw const page_id) = page as *mut MutablePage;
        page_id
    }

    #[inline]
    pub unsafe fn CreateLargePage(this: *mut Self, size: usize) -> i32 {
        let lo_space = Heap::lo_space(Self::heap(this));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_6cff(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"lo_space".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const lo_space,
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let page = MemoryAllocator::AllocateLargePage(
            Self::allocator(this),
            lo_space as *mut LargeObjectSpace,
            size,
            NOT_EXECUTABLE,
            AllocationHint::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_mutrtcvoid_LargePage_ptr_i8_ptr_i8_ptr_mutrtcvoid_ref_LargePage_ptr_ref__8af5b(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"page".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const page,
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let page_id: i32 = (*this).next_page_id_;
        (*this).next_page_id_ = page_id.wrapping_add(1);
        *map_i32_MutablePage_ptr::op_index(&raw mut (*this).pages_, &raw const page_id) = page as *mut MutablePage;
        page_id
    }

    #[inline]
    pub unsafe fn FreePage(this: *mut Self, page_id: i32) {
        let it = map_i32_MutablePage_ptr::find(&raw mut (*this).pages_, &raw const page_id);
        MemoryAllocator::Free(
            Self::allocator(this),
            memory_allocator_free_mode::kImmediately,
            (*__map_iterator_ae25::op_arrow(&raw const it)).second,
        );
        map_i32_MutablePage_ptr::erase(&raw mut (*this).pages_, it);
    }

    #[inline]
    pub unsafe fn LookupPage(this: *mut Self, page_id: i32) -> *mut MutablePage {
        let it = map_i32_MutablePage_ptr::find(&raw mut (*this).pages_, &raw const page_id);
        (*__map_iterator_ae25::op_arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn IsPageAlive(this: *mut Self, page_id: i32) -> bool {
        op_ne___map_iterator_ae25_ref(
            map_i32_MutablePage_ptr::find(&raw mut (*this).pages_, &raw const page_id),
            map_i32_MutablePage_ptr::end(&raw mut (*this).pages_),
        )
    }

    // Creates a list of objects in a page and ensures that the page is iterable.
    #[inline]
    pub unsafe fn CreateObjectsInPage(this: *mut Self, objects: *const vector_ObjectRequest) -> i32 {
        let page_id = Self::CreateNormalPage(this);
        let page = Self::LookupPage(this, page_id);
        let mut ptr = BasePage::area_start(page as *const BasePage);
        for mut object in
            rt::values(vector_ObjectRequest::begin_const(objects).__i_, vector_ObjectRequest::end_const(objects).__i_)
        {
            // Check if padding is needed.
            let mut index_in_cell = MarkingBitmap::IndexInCell(MarkingBitmap::AddressToIndex(ptr)) as i32;
            if object.index_in_cell < 0 {
                object.index_in_cell = index_in_cell;
            } else if object.padding as i32 != InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE as i32 {
                let needed_padding_size = (MarkingBitmap::kBitsPerCell
                    .wrapping_add(object.index_in_cell as u32)
                    .wrapping_sub(index_in_cell as u32)
                    % MarkingBitmap::kBitsPerCell)
                    .wrapping_mul(kTaggedSize as u32) as i32;
                if needed_padding_size > 0 {
                    let pad = InnerPointerResolutionTest_ObjectRequest {
                        size: needed_padding_size,
                        type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                        marked: if object.padding as i32 == InnerPointerResolutionTest_ObjectRequest::PAD_MARKED as i32
                        {
                            InnerPointerResolutionTest_ObjectRequest::MARKED_AREA
                        } else {
                            InnerPointerResolutionTest_ObjectRequest::UNMARKED
                        },
                        index_in_cell,
                        padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                        page_id,
                        address: ptr,
                    };
                    ptr = ptr.wrapping_add(needed_padding_size as usize);
                    Self::CreateObject(this, &raw const pad);
                    index_in_cell = MarkingBitmap::IndexInCell(MarkingBitmap::AddressToIndex(ptr)) as i32;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"index_in_cell".as_ptr(),
                    c"object.index_in_cell".as_ptr(),
                    &raw const index_in_cell,
                    &raw const object.index_in_cell,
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            155,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            object.page_id = page_id;
            object.address = ptr;
            ptr = ptr.wrapping_add(object.size as usize);
            Self::CreateObject(this, &raw const object);
        }
        // Create one last object that uses the remaining space on the page; this
        // simulates freeing the page's LAB.
        let remaining_size = BasePage::area_end(page as *const BasePage).wrapping_sub(ptr) as i32;
        let index = MarkingBitmap::AddressToIndex(ptr);
        let mut index_in_cell = MarkingBitmap::IndexInCell(index);
        let last = InnerPointerResolutionTest_ObjectRequest {
            size: remaining_size,
            type_: InnerPointerResolutionTest_ObjectRequest::FREE,
            marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
            index_in_cell: index_in_cell as i32,
            padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
            page_id,
            address: ptr,
        };
        Self::CreateObject(this, &raw const last);
        page_id
    }

    #[inline]
    pub unsafe fn CreateLargeObjects(ret: *mut vector_i32, this: *mut Self, objects: *const vector_ObjectRequest) {
        *ret = vector_i32::new();
        let _result = rt::guard(ret);
        for mut object in
            rt::values(vector_ObjectRequest::begin_const(objects).__i_, vector_ObjectRequest::end_const(objects).__i_)
        {
            let page_id = Self::CreateLargePage(this, object.size as usize);
            let page = Self::LookupPage(this, page_id);
            object.page_id = page_id;
            object.address = BasePage::area_start(page as *const BasePage);
            let _cmp = CmpEQImpl_usize_usize(
                object.address.wrapping_add(object.size as usize),
                BasePage::area_end(page as *const BasePage),
            );
            rt::check!(_cmp, V8_Fatal, c"object.address + object.size == page->area_end()");
            Self::CreateObject(this, &raw const object);
            vector_i32::__Cr_push_back_i32_ref_d2721(ret, &raw const page_id);
        }
        _result.forget();
    }

    #[inline]
    pub unsafe fn CreateObject(this: *mut Self, object: *const InnerPointerResolutionTest_ObjectRequest) {
        vector_ObjectRequest::push_back(&raw mut (*this).objects_, object);
        // "Allocate" (i.e., manually place) the object in the page, set the map
        // and the size.
        match (*object).type_ {
            InnerPointerResolutionTest_ObjectRequest::REGULAR | InnerPointerResolutionTest_ObjectRequest::LARGE => {
                let roots = ReadOnlyRoots::new(Self::heap(this));
                let heap_object = HeapObject::FromAddress((*object).address);
                HeapObject::set_map_after_allocation_Isolate(
                    heap_object.op_arrow(),
                    Heap::isolate(Self::heap(this)),
                    Tagged_Map::new_ReadOnly_Map(roots.unchecked_fixed_array_map()),
                    SKIP_WRITE_BARRIER,
                );
                let arr = Cast_FixedArray_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
                FixedArrayBase::set_length(
                    &raw mut (*arr.op_arrow()).base.base,
                    ((*object).size.wrapping_sub(TaggedArrayBase_FixedArray_Object::SizeFor(0)) / kTaggedSize) as u32,
                );
            }
            InnerPointerResolutionTest_ObjectRequest::FREE => {
                Heap::CreateFillerObjectAt(
                    Self::heap(this),
                    (*object).address,
                    (*object).size,
                    ClearFreedMemoryMode::new(false),
                    optional_AllocationType::new(),
                );
            }
            _ => {}
        }
        // Mark the object in the bitmap, if necessary.
        match (*object).marked {
            InnerPointerResolutionTest_ObjectRequest::UNMARKED => {}
            InnerPointerResolutionTest_ObjectRequest::MARKED => {
                MarkingStateBase_MarkingState_0::TryMark(
                    Heap::marking_state(Self::heap(this)) as *mut MarkingStateBase_MarkingState_0,
                    HeapObject::FromAddress((*object).address),
                );
            }
            InnerPointerResolutionTest_ObjectRequest::MARKED_AREA => {
                let page = Self::LookupPage(this, (*object).page_id);
                MarkingBitmap::SetRange_1(
                    MutablePage::marking_bitmap(page),
                    MarkingBitmap::AddressToIndex((*object).address),
                    MarkingBitmap::LimitAddressToIndex((*object).address.wrapping_add((*object).size as usize)),
                );
            }
            _ => {}
        }
    }

    // This must be called with a created object and an offset inside it.
    #[inline]
    pub unsafe fn RunTestInside(this: *mut Self, object: *const InnerPointerResolutionTest_ObjectRequest, offset: i32) {
        let base_ptr = WithInnerPointerResolutionMixin_TestWithIsolate::ResolveInnerPointer(
            this as *mut WithInnerPointerResolutionMixin_TestWithIsolate,
            (*object).address.wrapping_add(offset as usize),
        );
        let should_return_null: bool = !Self::IsPageAlive(this, (*object).page_id)
            || (*object).type_ as i32 == InnerPointerResolutionTest_ObjectRequest::FREE as i32;
        if should_return_null {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kNullAddress".as_ptr(),
                    c"base_ptr".as_ptr(),
                    kNullAddress_.p(),
                    &raw const base_ptr,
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            247,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"object.address".as_ptr(),
                    c"base_ptr".as_ptr(),
                    &raw const (*object).address,
                    &raw const base_ptr,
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            249,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
    }

    // This must be called with an address not contained in any created object.
    #[inline]
    pub unsafe fn RunTestOutside(this: *mut Self, ptr: usize) {
        let base_ptr = WithInnerPointerResolutionMixin_TestWithIsolate::ResolveInnerPointer(
            this as *mut WithInnerPointerResolutionMixin_TestWithIsolate,
            ptr,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"base_ptr".as_ptr(),
                kNullAddress_.p(),
                &raw const base_ptr,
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        256,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestAll(this: *mut Self) {
        for object in rt::values(
            vector_ObjectRequest::begin(&raw mut (*this).objects_).__i_,
            vector_ObjectRequest::end(&raw mut (*this).objects_).__i_,
        ) {
            Self::RunTestInside(this, &raw const object, 0);
            Self::RunTestInside(this, &raw const object, 1);
            Self::RunTestInside(this, &raw const object, object.size / 2);
            Self::RunTestInside(this, &raw const object, object.size.wrapping_sub(1));
        }
        let mut begin_2 = map_i32_MutablePage_ptr::begin(&raw mut (*this).pages_);
        let end_2 = map_i32_MutablePage_ptr::end(&raw mut (*this).pages_);
        while op_ne___map_iterator_ae25_ref(begin_2, end_2) {
            let mut parts = *__map_iterator_ae25::op_deref(&raw const begin_2);
            let id: *const i32 = get_0_const_i32_MutablePage_ptr(&raw mut parts);
            let page: *mut *mut MutablePage = get_1_const_i32_MutablePage_ptr(&raw mut parts);
            let outside_ptr: usize = BasePage::area_start(*page as *const BasePage).wrapping_sub(3);
            Self::RunTestOutside(this, outside_ptr);
            __map_iterator_ae25::op_inc(&raw mut begin_2);
        }
        Self::RunTestOutside(this, kNullAddress);
        Self::RunTestOutside(this, 42);
        if !Self::IsZapPageAllocated(this) {
            Self::RunTestOutside(this, kZapValue);
        }
    }

    #[inline]
    pub unsafe fn IsZapPageAllocated(this: *const Self) -> bool {
        !MemoryAllocator::LookupChunkContainingAddress(Self::allocator(this), kZapValue).is_null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_EmptyPage_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_EmptyPage_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_EmptyPage_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_EmptyPage_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_EmptyPage_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_EmptyPage_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_EmptyPage_Test),
    pub Setup: unsafe fn(*mut InnerPointerResolutionTest_EmptyPage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_EmptyPage_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_EmptyPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_EmptyPage_Test_vtable {
        destroy: InnerPointerResolutionTest_EmptyPage_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_EmptyPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_EmptyPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_EmptyPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_EmptyPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InnerPointerResolutionTest::CreateObjectsInPage(
            this as *mut InnerPointerResolutionTest,
            &rt::scoped(vector_ObjectRequest::new()).0,
        );
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_EmptyPage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_EmptyPage_Test_test_info_() {
    *InnerPointerResolutionTest_EmptyPage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec5b);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    291,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                291,
            ),
            unique_ptr_ec5b::release({
                *t_4.p() = __Cr_make_unique_046b_712_5046b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_EmptyPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_NothingMarked_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_NothingMarked_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_NothingMarked_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_NothingMarked_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_NothingMarked_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_NothingMarked_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_NothingMarked_Test),
    pub Setup: unsafe fn(*mut InnerPointerResolutionTest_NothingMarked_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_NothingMarked_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_NothingMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_NothingMarked_Test_vtable {
        destroy: InnerPointerResolutionTest_NothingMarked_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_NothingMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_NothingMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_NothingMarked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_NothingMarked_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 9]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 12 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 13 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 1 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 15 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 10544 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 9,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_NothingMarked_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_NothingMarked_Test_test_info_() {
    *InnerPointerResolutionTest_NothingMarked_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d150);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NothingMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    298,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                298,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                298,
            ),
            unique_ptr_d150::release({
                *t_4.p() = make_unique_5c49();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_NothingMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_AllMarked_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_AllMarked_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_AllMarked_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_AllMarked_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_AllMarked_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_AllMarked_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_AllMarked_Test),
    pub Setup: unsafe fn(*mut InnerPointerResolutionTest_AllMarked_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_AllMarked_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_AllMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_AllMarked_Test_vtable {
        destroy: InnerPointerResolutionTest_AllMarked_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_AllMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_AllMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_AllMarked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_AllMarked_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 9]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 12 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 13 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 1 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 15 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 10544 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 9,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_AllMarked_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_AllMarked_Test_test_info_() {
    *InnerPointerResolutionTest_AllMarked_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c96);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    313,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                313,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                313,
            ),
            unique_ptr_1c96::release({
                *t_4.p() = make_unique_ccaf();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_AllMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_SomeMarked_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_SomeMarked_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_SomeMarked_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_SomeMarked_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_SomeMarked_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_SomeMarked_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_SomeMarked_Test),
    pub Setup: unsafe fn(*mut InnerPointerResolutionTest_SomeMarked_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_SomeMarked_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_SomeMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_SomeMarked_Test_vtable {
        destroy: InnerPointerResolutionTest_SomeMarked_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_SomeMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_SomeMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_SomeMarked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_SomeMarked_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 9]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 12 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 13 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 1 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 15 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 10544 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 9,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_SomeMarked_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_SomeMarked_Test_test_info_() {
    *InnerPointerResolutionTest_SomeMarked_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ecc);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SomeMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    328,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                328,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                328,
            ),
            unique_ptr_3ecc::release({
                *t_4.p() = __Cr_make_unique_8162_712_88162();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_SomeMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_MarkedAreas_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_MarkedAreas_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreas_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreas_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreas_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreas_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreas_Test),
    pub Setup: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreas_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_MarkedAreas_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_MarkedAreas_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_MarkedAreas_Test_vtable {
        destroy: InnerPointerResolutionTest_MarkedAreas_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_MarkedAreas_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_MarkedAreas_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_MarkedAreas_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_MarkedAreas_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 9]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 12 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 13 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 1 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 15 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 10544 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 9,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_MarkedAreas_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_MarkedAreas_Test_test_info_() {
    *InnerPointerResolutionTest_MarkedAreas_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4c0e);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkedAreas".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                343,
            ),
            unique_ptr_4c0e::release({
                *t_4.p() = __Cr_make_unique_578d_712_b578d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_MarkedAreas_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test_vtable {
        destroy: InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 6]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 5 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: 20,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 8 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: 3,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 12 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: 11,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 5 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: 23,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: 17,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 6,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test_test_info_() {
    *InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_78fb_478fb);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ThreeMarkedObjectsInSameCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    360,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                360,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                360,
            ),
            __Cr_unique_ptr_78fb_478fb::release({
                *t_4.p() = make_unique_b6cc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_ThreeMarkedObjectsInSameCell_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test_vtable {
        destroy: InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 6]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 5 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: 20,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 8 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: 3,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 12 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: 11,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 5 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: 23,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: 17,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 6,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test_test_info_() {
    *InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_01e5);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ThreeMarkedAreasInSameCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    379,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                379,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                379,
            ),
            unique_ptr_01e5::release({
                *t_4.p() = make_unique_46d1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_ThreeMarkedAreasInSameCell_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test_vtable {
        destroy: InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 1]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [InnerPointerResolutionTest_ObjectRequest {
                            size: 16 * kTaggedSize,
                            type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                            marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                            index_in_cell: 30,
                            padding: InnerPointerResolutionTest_ObjectRequest::PAD_MARKED,
                            page_id: -1,
                            address: kNullAddress,
                        }];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 1,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test_test_info_() {
    *InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f24);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallMarkedAreaAtPageStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    399,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                399,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                399,
            ),
            unique_ptr_0f24::release({
                *t_4.p() = make_unique_49f7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_SmallMarkedAreaAtPageStart_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test_vtable {
        destroy: InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 2]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: 0,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_MARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 2,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test_test_info_() {
    *InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cd20_3cd20);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallMarkedAreaAtPageStartUntilCellBoundary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    408,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                408,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                408,
            ),
            __Cr_unique_ptr_cd20_3cd20::release({
                *t_4.p() = make_unique_f025();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_SmallMarkedAreaAtPageStartUntilCellBoundary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test_vtable {
        destroy: InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 2]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 42 * FullCell,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: 30,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_MARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 2,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test_test_info_() {
    *InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2ebd);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargeMarkedAreaAtPageStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    417,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                417,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                417,
            ),
            unique_ptr_2ebd::release({
                *t_4.p() = make_unique_bd5d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_LargeMarkedAreaAtPageStart_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test_vtable {
        destroy: InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 2]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 42 * FullCell,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: 0,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_MARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 2,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test_test_info_() {
    *InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b133);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargeMarkedAreaAtPageStartUntilCellBoundary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    427,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                427,
            ),
            unique_ptr_b133::release({
                *t_4.p() = __Cr_make_unique_997c_712_5997c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_LargeMarkedAreaAtPageStartUntilCellBoundary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test_vtable {
        destroy: InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 2]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 5 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: 0,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 2,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test_test_info_() {
    *InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_933d);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallMarkedAreaStartingAtCellBoundary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    436,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                436,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                436,
            ),
            unique_ptr_933d::release({
                *t_4.p() = make_unique_772e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_SmallMarkedAreaStartingAtCellBoundary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test_vtable {
        destroy: InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 2]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 42 * FullCell + 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: 0,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 2,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test_test_info_() {
    *InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e014);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargeMarkedAreaStartingAtCellBoundary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    445,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                445,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                445,
            ),
            unique_ptr_e014::release({
                *t_4.p() = __Cr_make_unique_d8a7_712_0d8a7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_LargeMarkedAreaStartingAtCellBoundary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test_vtable {
        destroy: InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 3]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: 13,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: 0,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_MARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 3,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test_test_info_() {
    *InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f49);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallMarkedAreaEndingAtCellBoundary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    454,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                454,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                454,
            ),
            unique_ptr_1f49::release({
                *t_4.p() = __Cr_make_unique_60d7_712_560d7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_SmallMarkedAreaEndingAtCellBoundary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test_vtable {
        destroy: InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 3]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 42 * FullCell + 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: 0,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: 0,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_MARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 3,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test_test_info_() {
    *InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3960);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargeMarkedAreaEndingAtCellBoundary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                465,
            ),
            unique_ptr_3960::release({
                *t_4.p() = make_unique_57d9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_LargeMarkedAreaEndingAtCellBoundary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test_vtable {
        destroy: InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 4]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 6 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: 0,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: 25,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: 0,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_MARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 4,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test_test_info_() {
    *InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6732);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoSmallMarkedAreasAtCellBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    476,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                476,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                476,
            ),
            unique_ptr_6732::release({
                *t_4.p() = make_unique_f899();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_TwoSmallMarkedAreasAtCellBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_MarkedAreaOfOneCell_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_MarkedAreaOfOneCell_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreaOfOneCell_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreaOfOneCell_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreaOfOneCell_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreaOfOneCell_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreaOfOneCell_Test),
    pub Setup:
        unsafe fn(*mut InnerPointerResolutionTest_MarkedAreaOfOneCell_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_MarkedAreaOfOneCell_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_MarkedAreaOfOneCell_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_MarkedAreaOfOneCell_Test_vtable {
        destroy: InnerPointerResolutionTest_MarkedAreaOfOneCell_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_MarkedAreaOfOneCell_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_MarkedAreaOfOneCell_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_MarkedAreaOfOneCell_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_MarkedAreaOfOneCell_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 2]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 1 * FullCell,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: 0,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 2,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_MarkedAreaOfOneCell_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_MarkedAreaOfOneCell_Test_test_info_() {
    *InnerPointerResolutionTest_MarkedAreaOfOneCell_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f44d);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkedAreaOfOneCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    489,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                489,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                489,
            ),
            unique_ptr_f44d::release({
                *t_4.p() = make_unique_665a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_MarkedAreaOfOneCell_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_MarkedAreaOfManyCells_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_MarkedAreaOfManyCells_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreaOfManyCells_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreaOfManyCells_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreaOfManyCells_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreaOfManyCells_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_MarkedAreaOfManyCells_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionTest_MarkedAreaOfManyCells_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_MarkedAreaOfManyCells_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_MarkedAreaOfManyCells_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_MarkedAreaOfManyCells_Test_vtable {
        destroy: InnerPointerResolutionTest_MarkedAreaOfManyCells_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_MarkedAreaOfManyCells_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_MarkedAreaOfManyCells_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_MarkedAreaOfManyCells_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_MarkedAreaOfManyCells_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 2]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 17 * FullCell,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: 0,
                                padding: InnerPointerResolutionTest_ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 2,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_MarkedAreaOfManyCells_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_MarkedAreaOfManyCells_Test_test_info_() {
    *InnerPointerResolutionTest_MarkedAreaOfManyCells_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f91b);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkedAreaOfManyCells".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    498,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                498,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                498,
            ),
            unique_ptr_f91b::release({
                *t_4.p() = make_unique_97e3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_MarkedAreaOfManyCells_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_TwoPages_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_TwoPages_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_TwoPages_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_TwoPages_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_TwoPages_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_TwoPages_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_TwoPages_Test),
    pub Setup: unsafe fn(*mut InnerPointerResolutionTest_TwoPages_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_TwoPages_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_TwoPages_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_TwoPages_Test_vtable {
        destroy: InnerPointerResolutionTest_TwoPages_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_TwoPages_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_TwoPages_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_TwoPages_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_TwoPages_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 5]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 13 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 15 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 10544 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 5,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        {
            let mut t_4 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 8]);
            rt::temp!(t_3, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_3.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_4 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 12 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 13 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 1 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 15 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_4
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 8,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_3.live())
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_TwoPages_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_TwoPages_Test_test_info_() {
    *InnerPointerResolutionTest_TwoPages_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_87f3_987f3);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    509,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                509,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                509,
            ),
            __Cr_unique_ptr_87f3_987f3::release({
                *t_4.p() = make_unique_688f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_TwoPages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_OneLargePage_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_OneLargePage_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_OneLargePage_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_OneLargePage_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_OneLargePage_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_OneLargePage_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_OneLargePage_Test),
    pub Setup: unsafe fn(*mut InnerPointerResolutionTest_OneLargePage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_OneLargePage_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_OneLargePage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_OneLargePage_Test_vtable {
        destroy: InnerPointerResolutionTest_OneLargePage_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_OneLargePage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_OneLargePage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_OneLargePage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_OneLargePage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_3 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 1]);
            rt::temp!(t_2, vector_ObjectRequest);
            rt::temp!(t_1, vector_i32);
            InnerPointerResolutionTest::CreateLargeObjects(t_1.p(), this as *mut InnerPointerResolutionTest, {
                vector_ObjectRequest::ctor(
                    t_2.p(),
                    initializer_list_ObjectRequest {
                        __begin_: {
                            t_3 = [InnerPointerResolutionTest_ObjectRequest {
                                size: 1 * MB,
                                type_: InnerPointerResolutionTest_ObjectRequest::LARGE,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            }];
                            &raw const t_3
                        } as *const InnerPointerResolutionTest_ObjectRequest,
                        __size_: 1,
                    },
                );
                t_2.live()
            });
            t_1.live()
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_OneLargePage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_OneLargePage_Test_test_info_() {
    *InnerPointerResolutionTest_OneLargePage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b001);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneLargePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                530,
            ),
            unique_ptr_b001::release({
                *t_4.p() = make_unique_d519();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_OneLargePage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_SeveralLargePages_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_SeveralLargePages_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_SeveralLargePages_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_SeveralLargePages_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_SeveralLargePages_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_SeveralLargePages_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_SeveralLargePages_Test),
    pub Setup:
        unsafe fn(*mut InnerPointerResolutionTest_SeveralLargePages_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_SeveralLargePages_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_SeveralLargePages_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_SeveralLargePages_Test_vtable {
        destroy: InnerPointerResolutionTest_SeveralLargePages_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_SeveralLargePages_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_SeveralLargePages_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_SeveralLargePages_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_SeveralLargePages_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_3 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 2]);
            rt::temp!(t_2, vector_ObjectRequest);
            rt::temp!(t_1, vector_i32);
            InnerPointerResolutionTest::CreateLargeObjects(t_1.p(), this as *mut InnerPointerResolutionTest, {
                vector_ObjectRequest::ctor(
                    t_2.p(),
                    initializer_list_ObjectRequest {
                        __begin_: {
                            t_3 = [
                                InnerPointerResolutionTest_ObjectRequest {
                                    size: 1 * MB,
                                    type_: InnerPointerResolutionTest_ObjectRequest::LARGE,
                                    marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                    index_in_cell: -1,
                                    padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                    page_id: -1,
                                    address: kNullAddress,
                                },
                                InnerPointerResolutionTest_ObjectRequest {
                                    size: 32 * MB,
                                    type_: InnerPointerResolutionTest_ObjectRequest::LARGE,
                                    marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                    index_in_cell: -1,
                                    padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                    page_id: -1,
                                    address: kNullAddress,
                                },
                            ];
                            &raw const t_3
                        } as *const InnerPointerResolutionTest_ObjectRequest,
                        __size_: 2,
                    },
                );
                t_2.live()
            });
            t_1.live()
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_SeveralLargePages_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_SeveralLargePages_Test_test_info_() {
    *InnerPointerResolutionTest_SeveralLargePages_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_03e1_b03e1);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SeveralLargePages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    537,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                537,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                537,
            ),
            __Cr_unique_ptr_03e1_b03e1::release({
                *t_4.p() = make_unique_187c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_SeveralLargePages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_PagesOfBothKind_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_PagesOfBothKind_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_PagesOfBothKind_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_PagesOfBothKind_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_PagesOfBothKind_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_PagesOfBothKind_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_PagesOfBothKind_Test),
    pub Setup:
        unsafe fn(*mut InnerPointerResolutionTest_PagesOfBothKind_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_PagesOfBothKind_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_PagesOfBothKind_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_PagesOfBothKind_Test_vtable {
        destroy: InnerPointerResolutionTest_PagesOfBothKind_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_PagesOfBothKind_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_PagesOfBothKind_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_PagesOfBothKind_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_PagesOfBothKind_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 5]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 13 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 15 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 10544 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 5,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        {
            let mut t_4 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 8]);
            rt::temp!(t_3, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_3.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_4 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 12 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 13 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 1 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 15 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_4
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 8,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_3.live())
        };
        {
            let mut t_7 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 2]);
            rt::temp!(t_6, vector_ObjectRequest);
            rt::temp!(t_5, vector_i32);
            InnerPointerResolutionTest::CreateLargeObjects(t_5.p(), this as *mut InnerPointerResolutionTest, {
                vector_ObjectRequest::ctor(
                    t_6.p(),
                    initializer_list_ObjectRequest {
                        __begin_: {
                            t_7 = [
                                InnerPointerResolutionTest_ObjectRequest {
                                    size: 1 * MB,
                                    type_: InnerPointerResolutionTest_ObjectRequest::LARGE,
                                    marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                    index_in_cell: -1,
                                    padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                    page_id: -1,
                                    address: kNullAddress,
                                },
                                InnerPointerResolutionTest_ObjectRequest {
                                    size: 32 * MB,
                                    type_: InnerPointerResolutionTest_ObjectRequest::LARGE,
                                    marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                    index_in_cell: -1,
                                    padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                    page_id: -1,
                                    address: kNullAddress,
                                },
                            ];
                            &raw const t_7
                        } as *const InnerPointerResolutionTest_ObjectRequest,
                        __size_: 2,
                    },
                );
                t_6.live()
            });
            t_5.live()
        };
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_PagesOfBothKind_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_PagesOfBothKind_Test_test_info_() {
    *InnerPointerResolutionTest_PagesOfBothKind_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0759);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PagesOfBothKind".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    545,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                545,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                545,
            ),
            unique_ptr_0759::release({
                *t_4.p() = __Cr_make_unique_e1d8_712_ce1d8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_PagesOfBothKind_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_FreePages_Test {
    pub base: InnerPointerResolutionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest_FreePages_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest_FreePages_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest_FreePages_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionTest_FreePages_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionTest_FreePages_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionTest_FreePages_Test),
    pub Setup: unsafe fn(*mut InnerPointerResolutionTest_FreePages_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionTest_FreePages_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTest_FreePages_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTest_FreePages_Test_vtable {
        destroy: InnerPointerResolutionTest_FreePages_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionTest_FreePages_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionTest_FreePages_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionTest_FreePages_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionTest::ctor(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionTest_FreePages_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let some_normal_page: i32 = {
            let mut t_2 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 5]);
            rt::temp!(t_1, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_1.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_2 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 13 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 15 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 10544 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_2
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 5,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_1.live())
        };
        {
            let mut t_4 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 8]);
            rt::temp!(t_3, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_3.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_4 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 128 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 16 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 12 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 13 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 1 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::FREE,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 2 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 15 * kTaggedSize,
                                type_: InnerPointerResolutionTest_ObjectRequest::REGULAR,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_4
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 8,
                },
            );
            InnerPointerResolutionTest::CreateObjectsInPage(this as *mut InnerPointerResolutionTest, t_3.live())
        };
        let mut large_pages = rt::room!(vector_i32);
        {
            let mut t_6 = rt::room!([InnerPointerResolutionTest_ObjectRequest; 2]);
            rt::temp!(t_5, vector_ObjectRequest);
            vector_ObjectRequest::ctor(
                t_5.p(),
                initializer_list_ObjectRequest {
                    __begin_: {
                        t_6 = [
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 1 * MB,
                                type_: InnerPointerResolutionTest_ObjectRequest::LARGE,
                                marked: InnerPointerResolutionTest_ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                            InnerPointerResolutionTest_ObjectRequest {
                                size: 32 * MB,
                                type_: InnerPointerResolutionTest_ObjectRequest::LARGE,
                                marked: InnerPointerResolutionTest_ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: InnerPointerResolutionTest_ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: kNullAddress,
                            },
                        ];
                        &raw const t_6
                    } as *const InnerPointerResolutionTest_ObjectRequest,
                    __size_: 2,
                },
            );
            InnerPointerResolutionTest::CreateLargeObjects(
                &raw mut large_pages,
                this as *mut InnerPointerResolutionTest,
                t_5.live(),
            );
        }
        let _large_pages = rt::guard(&raw mut large_pages);
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
        InnerPointerResolutionTest::FreePage(this as *mut InnerPointerResolutionTest, some_normal_page);
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
        InnerPointerResolutionTest::FreePage(
            this as *mut InnerPointerResolutionTest,
            *vector_i32::op_index(&raw mut large_pages, 0),
        );
        InnerPointerResolutionTest::TestAll(this as *mut InnerPointerResolutionTest);
    }
}

pub static InnerPointerResolutionTest_FreePages_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionTest_FreePages_Test_test_info_() {
    *InnerPointerResolutionTest_FreePages_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_47dc_947dc);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FreePages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    570,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionTest(),
            SuiteApiResolver_InnerPointerResolutionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                570,
            ),
            SuiteApiResolver_InnerPointerResolutionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                570,
            ),
            __Cr_unique_ptr_47dc_947dc::release({
                *t_4.p() = make_unique_65f8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTest_FreePages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InnerPointerResolutionTest::dtor(this as *mut InnerPointerResolutionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test {
    pub base: InnerPointerResolutionHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test_vtable {
        destroy: InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionHeapTest::ctor(this as *mut InnerPointerResolutionHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        // Use predictable mode to prevent shrinking new space and releasing unused
        // pages, which this test expects will remain allocated.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).predictable, true);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let mut weak1 = Persistent_FixedArray::new();
        let _weak1 = rt::guard(&raw mut weak1);
        let mut weak2 = Persistent_FixedArray::new();
        let _weak2 = rt::guard(&raw mut weak2);
        let mut strong = Persistent_FixedArray::new();
        let _strong = rt::guard(&raw mut strong);
        let mut inner_ptr1: usize = 0;
        let mut inner_ptr2: usize = 0;
        let mut inner_ptr3: usize = 0;
        let mut outside_ptr1: usize = 0;
        let mut outside_ptr2: usize = 0;
        let mut page1 = std::ptr::null_mut::<MemoryChunk>();
        let mut page2 = std::ptr::null_mut::<MemoryChunk>();
        let allocator = Heap::memory_allocator(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        {
            let _handle_scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin_091f::isolate(
                this as *const WithInternalIsolateMixin_091f,
            )));
            // Allocate two objects, large enough that they fall in two different young
            // generation pages. Keep weak references to these objects.
            let length: i32 = Heap::MaxRegularHeapObjectSize(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                allocation_type::kYoung,
            )
            .wrapping_sub(TaggedArrayBase_FixedArray_Object::SizeFor(0))
                / kTaggedSize;
            let h1 = FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
            let h2 = FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
            PersistentBase_FixedArray::Reset_FixedArray(
                &raw mut weak1.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &Utils::FixedArrayToLocal_Handle_FixedArray(h1),
            );
            PersistentBase_FixedArray::Reset_FixedArray(
                &raw mut weak2.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &Utils::FixedArrayToLocal_Handle_FixedArray(h2),
            );
            PersistentBase_FixedArray::SetWeak(&raw mut weak1.base);
            PersistentBase_FixedArray::SetWeak(&raw mut weak2.base);
            let obj1: Tagged_FixedArray = h1.op_deref();
            let obj2: Tagged_FixedArray = h2.op_deref();
            page1 = MemoryChunk::FromHeapObject_FixedArray(obj1);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(!BasePage::is_large(MemoryChunk::Metadata(page1))),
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
                                __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size_: 62,
                            },
                            636,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!page1->Metadata()->is_large()".as_ptr(),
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
                    assertion_result: AssertionResult::new_bool_0(
                        (*v8_flags.p()).minor_ms.to_bool() || MemoryChunk::IsToPage(page1),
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
                                __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size_: 62,
                            },
                            637,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v8_flags.minor_ms || page1->IsToPage()".as_ptr(),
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
            page2 = MemoryChunk::FromHeapObject_FixedArray(obj2);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(!BasePage::is_large(MemoryChunk::Metadata(page2))),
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
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size_: 62,
                            },
                            639,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!page2->Metadata()->is_large()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        (*v8_flags.p()).minor_ms.to_bool() || MemoryChunk::IsToPage(page2),
                    ),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, string);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size_: 62,
                            },
                            640,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v8_flags.minor_ms || page2->IsToPage()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_16.live()
                            }),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_MemoryChunk_ptr_MemoryChunk_ptr(
                    &raw mut gtest_ar,
                    c"page1".as_ptr(),
                    c"page2".as_ptr(),
                    &raw const page1,
                    &raw const page2,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor(
                            t_19.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            641,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
            // Allocate one more object, small enough that it fits in either page1 or
            // page2. Keep a strong reference to this object.
            let h3 = FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                16,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
            PersistentBase_FixedArray::Reset_FixedArray(
                &raw mut strong.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &Utils::FixedArrayToLocal_Handle_FixedArray(h3),
            );
            let obj3: Tagged_FixedArray = h3.op_deref();
            let page3 = MemoryChunk::FromHeapObject_FixedArray(obj3);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(page3 == page1 || page3 == page2),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_20, Message);
                        rt::temp!(t_23, string);
                        rt::temp!(t_22, AssertHelper);
                        Message::ctor(t_20.p());
                        let a_21 = t_20.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_22.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size_: 62,
                            },
                            649,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_23.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"page3 == page1 || page3 == page2".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_23.live()
                            }),
                        );
                        AssertHelper::op_assign(t_22.live(), a_21);
                    }
                }
            }
            if page3 == page1 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"obj3.address()".as_ptr(),
                        c"obj1.address() + obj1->Size()".as_ptr(),
                        &obj3.base.address(),
                        &obj1
                            .base
                            .address()
                            .wrapping_add(HeapObject::Size(&raw const (*obj1.op_arrow()).base.base.base) as usize),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_24, Message);
                            rt::temp!(t_26, AssertHelper);
                            Message::ctor(t_24.p());
                            let a_25 = t_24.live() as *const Message;
                            AssertHelper::ctor(
                                t_26.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                651,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_26.live(), a_25);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"obj3.address()".as_ptr(),
                        c"obj2.address() + obj2->Size()".as_ptr(),
                        &obj3.base.address(),
                        &obj2
                            .base
                            .address()
                            .wrapping_add(HeapObject::Size(&raw const (*obj2.op_arrow()).base.base.base) as usize),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_27, Message);
                            rt::temp!(t_29, AssertHelper);
                            Message::ctor(t_27.p());
                            let a_28 = t_27.live() as *const Message;
                            AssertHelper::ctor(
                                t_29.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                653,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_29.live(), a_28);
                        }
                    }
                }
            }
            // Keep inner pointers to all objects.
            inner_ptr1 = obj1.base.address().wrapping_add((17 * kTaggedSize) as usize);
            inner_ptr2 = obj2.base.address().wrapping_add((37 * kTaggedSize) as usize);
            inner_ptr3 = obj3.base.address().wrapping_add((7 * kTaggedSize) as usize);
            // Keep pointers to the end of the pages, after the objects.
            outside_ptr1 = BasePage::area_end(MemoryChunk::Metadata(page1)).wrapping_sub((3 * kTaggedSize) as usize);
            outside_ptr2 = BasePage::area_end(MemoryChunk::Metadata(page2)).wrapping_sub((2 * kTaggedSize) as usize);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_usize_usize(
                    &raw mut gtest_ar,
                    c"obj1.address() + obj1->Size()".as_ptr(),
                    c"outside_ptr1".as_ptr(),
                    &obj1
                        .base
                        .address()
                        .wrapping_add(HeapObject::Size(&raw const (*obj1.op_arrow()).base.base.base) as usize),
                    &raw const outside_ptr1,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_30, Message);
                        rt::temp!(t_32, AssertHelper);
                        Message::ctor(t_30.p());
                        let a_31 = t_30.live() as *const Message;
                        AssertHelper::ctor(
                            t_32.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            664,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_32.live(), a_31);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_usize_usize(
                    &raw mut gtest_ar,
                    c"obj2.address() + obj2->Size()".as_ptr(),
                    c"outside_ptr2".as_ptr(),
                    &obj2
                        .base
                        .address()
                        .wrapping_add(HeapObject::Size(&raw const (*obj2.op_arrow()).base.base.base) as usize),
                    &raw const outside_ptr2,
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_33, Message);
                        rt::temp!(t_35, AssertHelper);
                        Message::ctor(t_33.p());
                        let a_34 = t_33.live() as *const Message;
                        AssertHelper::ctor(
                            t_35.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            665,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_35.live(), a_34);
                    }
                }
            }
            if page3 == page1 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    CmpHelperLE_usize_usize(
                        &raw mut gtest_ar,
                        c"obj3.address() + obj3->Size()".as_ptr(),
                        c"outside_ptr1".as_ptr(),
                        &obj3
                            .base
                            .address()
                            .wrapping_add(HeapObject::Size(&raw const (*obj3.op_arrow()).base.base.base) as usize),
                        &raw const outside_ptr1,
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_36, Message);
                            rt::temp!(t_38, AssertHelper);
                            Message::ctor(t_36.p());
                            let a_37 = t_36.live() as *const Message;
                            AssertHelper::ctor(
                                t_38.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                667,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_38.live(), a_37);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    CmpHelperLE_usize_usize(
                        &raw mut gtest_ar,
                        c"obj3.address() + obj3->Size()".as_ptr(),
                        c"outside_ptr2".as_ptr(),
                        &obj3
                            .base
                            .address()
                            .wrapping_add(HeapObject::Size(&raw const (*obj3.op_arrow()).base.base.base) as usize),
                        &raw const outside_ptr2,
                    );
                    let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_39, Message);
                            rt::temp!(t_41, AssertHelper);
                            Message::ctor(t_39.p());
                            let a_40 = t_39.live() as *const Message;
                            AssertHelper::ctor(
                                t_41.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                669,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_41.live(), a_40);
                        }
                    }
                }
            }
            // Ensure the young generation space is iterable.
            MainAllocator::MakeLinearAllocationAreaIterable(HeapAllocator::new_space_allocator(Heap::allocator(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            )));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"obj1.address()".as_ptr(),
                    c"ResolveInnerPointer(inner_ptr1)".as_ptr(),
                    &obj1.base.address(),
                    &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                        this as *mut InnerPointerResolutionHeapTest,
                        inner_ptr1,
                    ),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_42, Message);
                        rt::temp!(t_44, AssertHelper);
                        Message::ctor(t_42.p());
                        let a_43 = t_42.live() as *const Message;
                        AssertHelper::ctor(
                            t_44.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            680,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_44.live(), a_43);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"obj2.address()".as_ptr(),
                    c"ResolveInnerPointer(inner_ptr2)".as_ptr(),
                    &obj2.base.address(),
                    &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                        this as *mut InnerPointerResolutionHeapTest,
                        inner_ptr2,
                    ),
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_45, Message);
                        rt::temp!(t_47, AssertHelper);
                        Message::ctor(t_45.p());
                        let a_46 = t_45.live() as *const Message;
                        AssertHelper::ctor(
                            t_47.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            681,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_47.live(), a_46);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"obj3.address()".as_ptr(),
                    c"ResolveInnerPointer(inner_ptr3)".as_ptr(),
                    &obj3.base.address(),
                    &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                        this as *mut InnerPointerResolutionHeapTest,
                        inner_ptr3,
                    ),
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_48, Message);
                        rt::temp!(t_50, AssertHelper);
                        Message::ctor(t_48.p());
                        let a_49 = t_48.live() as *const Message;
                        AssertHelper::ctor(
                            t_50.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            682,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_50.live(), a_49);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kNullAddress".as_ptr(),
                    c"ResolveInnerPointer(outside_ptr1)".as_ptr(),
                    kNullAddress_.p(),
                    &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                        this as *mut InnerPointerResolutionHeapTest,
                        outside_ptr1,
                    ),
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_51, Message);
                        rt::temp!(t_53, AssertHelper);
                        Message::ctor(t_51.p());
                        let a_52 = t_51.live() as *const Message;
                        AssertHelper::ctor(
                            t_53.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            683,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_53.live(), a_52);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kNullAddress".as_ptr(),
                    c"ResolveInnerPointer(outside_ptr2)".as_ptr(),
                    kNullAddress_.p(),
                    &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                        this as *mut InnerPointerResolutionHeapTest,
                        outside_ptr2,
                    ),
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_54, Message);
                        rt::temp!(t_56, AssertHelper);
                        Message::ctor(t_54.p());
                        let a_55 = t_54.live() as *const Message;
                        AssertHelper::ctor(
                            t_56.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            684,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_56.live(), a_55);
                    }
                }
            }
            // Start incremental marking and mark the third object.
            let marking = Heap::incremental_marking(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
            if IncrementalMarking::IsStopped(marking) {
                let mut scope = rt::room!(SafepointScope);
                SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
                    &raw mut scope,
                    Heap::isolate(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
                    kGlobalSafepointForSharedSpaceIsolate,
                );
                let _scope = rt::guard(&raw mut scope);
                GCTracer::StartCycle(
                    Heap::tracer(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
                    garbage_collector::MARK_COMPACTOR,
                    garbage_collection_reason::kTesting,
                    c"unit test".as_ptr(),
                    gc_tracer_marking_type::kIncremental,
                );
                IncrementalMarking::Start(
                    marking,
                    garbage_collector::MARK_COMPACTOR,
                    garbage_collection_reason::kTesting,
                    c"testing".as_ptr(),
                );
            }
            let marking_state = Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
            MarkingStateBase_MarkingState_0::TryMarkAndAccountLiveBytes(
                marking_state as *mut MarkingStateBase_MarkingState_0,
                obj3.base,
            );
        }
        // Garbage collection should reclaim the two large objects with the weak
        // references, but not the small one with the strong reference.
        TestWithHeapInternals::InvokeAtomicMinorGC(this as *mut TestWithHeapInternals);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(weak1.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        704,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak1.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(weak2.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        705,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak2.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!strong.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_68, string);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        706,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_68.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!strong.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_68.live()
                        }),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MemoryChunk_ptr_db7e(
                &raw mut gtest_ar,
                c"page1".as_ptr(),
                c"allocator->LookupChunkContainingAddress(inner_ptr1)".as_ptr(),
                &raw const page1,
                &MemoryAllocator::LookupChunkContainingAddress(allocator, inner_ptr1),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        708,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MemoryChunk_ptr_db7e(
                &raw mut gtest_ar,
                c"page2".as_ptr(),
                c"allocator->LookupChunkContainingAddress(inner_ptr2)".as_ptr(),
                &raw const page2,
                &MemoryAllocator::LookupChunkContainingAddress(allocator, inner_ptr2),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_72, Message);
                    rt::temp!(t_74, AssertHelper);
                    Message::ctor(t_72.p());
                    let a_73 = t_72.live() as *const Message;
                    AssertHelper::ctor(
                        t_74.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        709,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_74.live(), a_73);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_AllocationSpace_AllocationSpace(
                &raw mut gtest_ar,
                c"AllocationSpace::NEW_SPACE".as_ptr(),
                c"SbxCast<MutablePage>(page1->Metadata())->owner_identity()".as_ptr(),
                &NEW_SPACE,
                &BasePage::owner_identity(SbxCast_MutablePage_BasePage(
                    MemoryChunk::Metadata(page1),
                    SourceLocation::CurrentIfDebug(),
                ) as *const BasePage),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_75, Message);
                    rt::temp!(t_77, AssertHelper);
                    Message::ctor(t_75.p());
                    let a_76 = t_75.live() as *const Message;
                    AssertHelper::ctor(
                        t_77.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        711,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_77.live(), a_76);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_AllocationSpace_AllocationSpace(
                &raw mut gtest_ar,
                c"AllocationSpace::NEW_SPACE".as_ptr(),
                c"SbxCast<MutablePage>(page2->Metadata())->owner_identity()".as_ptr(),
                &NEW_SPACE,
                &BasePage::owner_identity(SbxCast_MutablePage_BasePage(
                    MemoryChunk::Metadata(page2),
                    SourceLocation::CurrentIfDebug(),
                ) as *const BasePage),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        713,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*v8_flags.p()).minor_ms.to_bool() || MemoryChunk::IsFromPage(page1),
                ),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_81, Message);
                    rt::temp!(t_84, string);
                    rt::temp!(t_83, AssertHelper);
                    Message::ctor(t_81.p());
                    let a_82 = t_81.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_83.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        714,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_84.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.minor_ms || page1->IsFromPage()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_84.live()
                        }),
                    );
                    AssertHelper::op_assign(t_83.live(), a_82);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*v8_flags.p()).minor_ms.to_bool() || MemoryChunk::IsFromPage(page2),
                ),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_88, string);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        715,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_88.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.minor_ms || page2->IsFromPage()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_88.live()
                        }),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"ResolveInnerPointer(inner_ptr1)".as_ptr(),
                kNullAddress_.p(),
                &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                    this as *mut InnerPointerResolutionHeapTest,
                    inner_ptr1,
                ),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        720,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"ResolveInnerPointer(inner_ptr2)".as_ptr(),
                kNullAddress_.p(),
                &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                    this as *mut InnerPointerResolutionHeapTest,
                    inner_ptr2,
                ),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_92, Message);
                    rt::temp!(t_94, AssertHelper);
                    Message::ctor(t_92.p());
                    let a_93 = t_92.live() as *const Message;
                    AssertHelper::ctor(
                        t_94.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        721,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_94.live(), a_93);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"ResolveInnerPointer(inner_ptr3)".as_ptr(),
                kNullAddress_.p(),
                &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                    this as *mut InnerPointerResolutionHeapTest,
                    inner_ptr3,
                ),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_95, Message);
                    rt::temp!(t_97, AssertHelper);
                    Message::ctor(t_95.p());
                    let a_96 = t_95.live() as *const Message;
                    AssertHelper::ctor(
                        t_97.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        722,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_97.live(), a_96);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"ResolveInnerPointer(outside_ptr1)".as_ptr(),
                kNullAddress_.p(),
                &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                    this as *mut InnerPointerResolutionHeapTest,
                    outside_ptr1,
                ),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_98, Message);
                    rt::temp!(t_100, AssertHelper);
                    Message::ctor(t_98.p());
                    let a_99 = t_98.live() as *const Message;
                    AssertHelper::ctor(
                        t_100.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        723,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_100.live(), a_99);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"ResolveInnerPointer(outside_ptr2)".as_ptr(),
                kNullAddress_.p(),
                &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                    this as *mut InnerPointerResolutionHeapTest,
                    outside_ptr2,
                ),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_101, Message);
                    rt::temp!(t_103, AssertHelper);
                    Message::ctor(t_101.p());
                    let a_102 = t_101.live() as *const Message;
                    AssertHelper::ctor(
                        t_103.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        724,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_103.live(), a_102);
                }
            }
        }
        // Garbage collection once more.
        TestWithHeapInternals::InvokeAtomicMinorGC(this as *mut TestWithHeapInternals);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_AllocationSpace_AllocationSpace(
                &raw mut gtest_ar,
                c"AllocationSpace::NEW_SPACE".as_ptr(),
                c"SbxCast<MutablePage>(page1->Metadata())->owner_identity()".as_ptr(),
                &NEW_SPACE,
                &BasePage::owner_identity(SbxCast_MutablePage_BasePage(
                    MemoryChunk::Metadata(page1),
                    SourceLocation::CurrentIfDebug(),
                ) as *const BasePage),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_104, Message);
                    rt::temp!(t_106, AssertHelper);
                    Message::ctor(t_104.p());
                    let a_105 = t_104.live() as *const Message;
                    AssertHelper::ctor(
                        t_106.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        729,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_106.live(), a_105);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_AllocationSpace_AllocationSpace(
                &raw mut gtest_ar,
                c"AllocationSpace::NEW_SPACE".as_ptr(),
                c"SbxCast<MutablePage>(page2->Metadata())->owner_identity()".as_ptr(),
                &NEW_SPACE,
                &BasePage::owner_identity(SbxCast_MutablePage_BasePage(
                    MemoryChunk::Metadata(page2),
                    SourceLocation::CurrentIfDebug(),
                ) as *const BasePage),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_107, Message);
                    rt::temp!(t_109, AssertHelper);
                    Message::ctor(t_107.p());
                    let a_108 = t_107.live() as *const Message;
                    AssertHelper::ctor(
                        t_109.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        731,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_109.live(), a_108);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MemoryChunk_ptr_db7e(
                &raw mut gtest_ar,
                c"page1".as_ptr(),
                c"allocator->LookupChunkContainingAddress(inner_ptr1)".as_ptr(),
                &raw const page1,
                &MemoryAllocator::LookupChunkContainingAddress(allocator, inner_ptr1),
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_110, Message);
                    rt::temp!(t_112, AssertHelper);
                    Message::ctor(t_110.p());
                    let a_111 = t_110.live() as *const Message;
                    AssertHelper::ctor(
                        t_112.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        733,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MemoryChunk_ptr_db7e(
                &raw mut gtest_ar,
                c"page2".as_ptr(),
                c"allocator->LookupChunkContainingAddress(inner_ptr2)".as_ptr(),
                &raw const page2,
                &MemoryAllocator::LookupChunkContainingAddress(allocator, inner_ptr2),
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_113, Message);
                    rt::temp!(t_115, AssertHelper);
                    Message::ctor(t_113.p());
                    let a_114 = t_113.live() as *const Message;
                    AssertHelper::ctor(
                        t_115.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        734,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_115.live(), a_114);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*v8_flags.p()).minor_ms.to_bool() || MemoryChunk::IsToPage(page1),
                ),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_116, Message);
                    rt::temp!(t_119, string);
                    rt::temp!(t_118, AssertHelper);
                    Message::ctor(t_116.p());
                    let a_117 = t_116.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_118.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        735,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_119.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.minor_ms || page1->IsToPage()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_119.live()
                        }),
                    );
                    AssertHelper::op_assign(t_118.live(), a_117);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*v8_flags.p()).minor_ms.to_bool() || MemoryChunk::IsToPage(page2),
                ),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_120, Message);
                    rt::temp!(t_123, string);
                    rt::temp!(t_122, AssertHelper);
                    Message::ctor(t_120.p());
                    let a_121 = t_120.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_122.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        736,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_123.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.minor_ms || page2->IsToPage()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_123.live()
                        }),
                    );
                    AssertHelper::op_assign(t_122.live(), a_121);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"ResolveInnerPointer(inner_ptr1)".as_ptr(),
                kNullAddress_.p(),
                &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                    this as *mut InnerPointerResolutionHeapTest,
                    inner_ptr1,
                ),
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_124, Message);
                    rt::temp!(t_126, AssertHelper);
                    Message::ctor(t_124.p());
                    let a_125 = t_124.live() as *const Message;
                    AssertHelper::ctor(
                        t_126.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        741,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_126.live(), a_125);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"ResolveInnerPointer(inner_ptr2)".as_ptr(),
                kNullAddress_.p(),
                &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                    this as *mut InnerPointerResolutionHeapTest,
                    inner_ptr2,
                ),
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_127, Message);
                    rt::temp!(t_129, AssertHelper);
                    Message::ctor(t_127.p());
                    let a_128 = t_127.live() as *const Message;
                    AssertHelper::ctor(
                        t_129.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        742,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_129.live(), a_128);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"ResolveInnerPointer(inner_ptr3)".as_ptr(),
                kNullAddress_.p(),
                &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                    this as *mut InnerPointerResolutionHeapTest,
                    inner_ptr3,
                ),
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_130, Message);
                    rt::temp!(t_132, AssertHelper);
                    Message::ctor(t_130.p());
                    let a_131 = t_130.live() as *const Message;
                    AssertHelper::ctor(
                        t_132.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        743,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_132.live(), a_131);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"ResolveInnerPointer(outside_ptr1)".as_ptr(),
                kNullAddress_.p(),
                &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                    this as *mut InnerPointerResolutionHeapTest,
                    outside_ptr1,
                ),
            );
            let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_133, Message);
                    rt::temp!(t_135, AssertHelper);
                    Message::ctor(t_133.p());
                    let a_134 = t_133.live() as *const Message;
                    AssertHelper::ctor(
                        t_135.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        744,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_135.live(), a_134);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"ResolveInnerPointer(outside_ptr2)".as_ptr(),
                kNullAddress_.p(),
                &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                    this as *mut InnerPointerResolutionHeapTest,
                    outside_ptr2,
                ),
            );
            let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_136, Message);
                    rt::temp!(t_138, AssertHelper);
                    Message::ctor(t_136.p());
                    let a_137 = t_136.live() as *const Message;
                    AssertHelper::ctor(
                        t_138.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        745,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_138.live(), a_137);
                }
            }
        }
    }
}

pub static InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test_test_info_() {
    *InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a13c);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnusedRegularYoungPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    602,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionHeapTest(),
            SuiteApiResolver_InnerPointerResolutionHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                602,
            ),
            SuiteApiResolver_InnerPointerResolutionHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                602,
            ),
            unique_ptr_a13c::release({
                *t_4.p() = make_unique_63c2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionHeapTest_UnusedRegularYoungPages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InnerPointerResolutionHeapTest::dtor(this as *mut InnerPointerResolutionHeapTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test {
    pub base: InnerPointerResolutionHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test_vtable {
        destroy: InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionHeapTest::ctor(this as *mut InnerPointerResolutionHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let mut weak = Global_FixedArray::new();
        let _weak = rt::guard(&raw mut weak);
        let mut inner_ptr: usize = 0;
        {
            let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin_091f::isolate(
                this as *const WithInternalIsolateMixin_091f,
            )));
            // Allocate a large object in the young generation.
            let length: i32 = (1i32 << kPageSizeBits).max(2i32.wrapping_mul(Heap::MaxRegularHeapObjectSize(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                allocation_type::kYoung,
            ))) / kTaggedSize;
            let h = FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
            PersistentBase_FixedArray::Reset_FixedArray(
                &raw mut weak.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &Utils::FixedArrayToLocal_Handle_FixedArray(h),
            );
            PersistentBase_FixedArray::SetWeak(&raw mut weak.base);
            let obj: Tagged_FixedArray = h.op_deref();
            let page = MemoryChunk::FromHeapObject_FixedArray(obj);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BasePage::is_large(MemoryChunk::Metadata(page))),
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
                                __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size_: 62,
                            },
                            770,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"page->Metadata()->is_large()".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_AllocationSpace_AllocationSpace(
                    &raw mut gtest_ar,
                    c"AllocationSpace::NEW_LO_SPACE".as_ptr(),
                    c"SbxCast<MutablePage>(page->Metadata())->owner_identity()".as_ptr(),
                    &NEW_LO_SPACE,
                    &BasePage::owner_identity(SbxCast_MutablePage_BasePage(
                        MemoryChunk::Metadata(page),
                        SourceLocation::CurrentIfDebug(),
                    ) as *const BasePage),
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            772,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        (*v8_flags.p()).minor_ms.to_bool() || MemoryChunk::IsToPage(page),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size_: 62,
                            },
                            773,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v8_flags.minor_ms || page->IsToPage()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            // Keep inner pointer.
            inner_ptr = obj.base.address().wrapping_add((17 * kTaggedSize) as usize);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"obj.address()".as_ptr(),
                    c"ResolveInnerPointer(inner_ptr)".as_ptr(),
                    &obj.base.address(),
                    &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                        this as *mut InnerPointerResolutionHeapTest,
                        inner_ptr,
                    ),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            779,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
        }
        // Garbage collection should reclaim the object.
        TestWithHeapInternals::InvokeAtomicMinorGC(this as *mut TestWithHeapInternals);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(weak.base.base.IsEmpty()),
                expected_result: true,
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
                            __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        784,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"ResolveInnerPointer(inner_ptr)".as_ptr(),
                kNullAddress_.p(),
                &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                    this as *mut InnerPointerResolutionHeapTest,
                    inner_ptr,
                ),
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        788,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test_test_info_() {
    *InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d192);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnusedLargeYoungPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    748,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionHeapTest(),
            SuiteApiResolver_InnerPointerResolutionHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                748,
            ),
            SuiteApiResolver_InnerPointerResolutionHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                748,
            ),
            unique_ptr_d192::release({
                *t_4.p() = make_unique_3ca3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionHeapTest_UnusedLargeYoungPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InnerPointerResolutionHeapTest::dtor(this as *mut InnerPointerResolutionHeapTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTest_LargePageAfterEnd_Test {
    pub base: InnerPointerResolutionHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTest_LargePageAfterEnd_Test_vtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionHeapTest_LargePageAfterEnd_Test),
    pub delete: unsafe fn(*mut InnerPointerResolutionHeapTest_LargePageAfterEnd_Test),
    pub SetUp: unsafe fn(*mut InnerPointerResolutionHeapTest_LargePageAfterEnd_Test),
    pub TearDown: unsafe fn(*mut InnerPointerResolutionHeapTest_LargePageAfterEnd_Test),
    pub TestBody: unsafe fn(*mut InnerPointerResolutionHeapTest_LargePageAfterEnd_Test),
    pub Setup: unsafe fn(
        *mut InnerPointerResolutionHeapTest_LargePageAfterEnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InnerPointerResolutionHeapTest_LargePageAfterEnd_Test_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionHeapTest_LargePageAfterEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionHeapTest_LargePageAfterEnd_Test_vtable {
        destroy: InnerPointerResolutionHeapTest_LargePageAfterEnd_Test::dtor,
        delete: |p0| unsafe {
            InnerPointerResolutionHeapTest_LargePageAfterEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InnerPointerResolutionHeapTest_LargePageAfterEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InnerPointerResolutionHeapTest_LargePageAfterEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InnerPointerResolutionHeapTest::ctor(this as *mut InnerPointerResolutionHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const InnerPointerResolutionHeapTest_LargePageAfterEnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let allocator = Heap::memory_allocator(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        // Allocate a large page.
        let lo_space = Heap::lo_space(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_6cff(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"lo_space".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const lo_space,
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        796,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let size: i32 = 3 * (1 << kPageSizeBits) / 2;
        let page = MemoryAllocator::AllocateLargePage(
            allocator,
            lo_space as *mut LargeObjectSpace,
            size as usize,
            NOT_EXECUTABLE,
            AllocationHint::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_mutrtcvoid_LargePage_ptr_i8_ptr_i8_ptr_mutrtcvoid_ref_LargePage_ptr_ref__8af5b(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"page".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const page,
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        800,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(NormalPage::IsAlignedToPageSize(BasePage::area_end(
                    page as *const BasePage,
                ))),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        804,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NormalPage::IsAlignedToPageSize(page->area_end())".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // Inner pointer resolution after the end of the pare area should work.
        let inner_ptr: usize = BasePage::area_end(page as *const BasePage).wrapping_add(kTaggedSize as usize);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(NormalPage::IsAlignedToPageSize(inner_ptr)),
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
                            __data_: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        808,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NormalPage::IsAlignedToPageSize(inner_ptr)".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"ResolveInnerPointer(inner_ptr)".as_ptr(),
                kNullAddress_.p(),
                &InnerPointerResolutionHeapTest::ResolveInnerPointer(
                    this as *mut InnerPointerResolutionHeapTest,
                    inner_ptr,
                ),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        809,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        // Deallocate the page.
        MemoryAllocator::Free(allocator, memory_allocator_free_mode::kImmediately, page as *mut MutablePage);
    }
}

pub static InnerPointerResolutionHeapTest_LargePageAfterEnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InnerPointerResolutionHeapTest_LargePageAfterEnd_Test_test_info_() {
    *InnerPointerResolutionHeapTest_LargePageAfterEnd_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_600f);
        string::ctor_0(t_1.p(), c"InnerPointerResolutionHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargePageAfterEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    791,
                );
                t_2.live()
            },
            GetTypeId_InnerPointerResolutionHeapTest(),
            SuiteApiResolver_InnerPointerResolutionHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                791,
            ),
            SuiteApiResolver_InnerPointerResolutionHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                791,
            ),
            unique_ptr_600f::release({
                *t_4.p() = make_unique_c159();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionHeapTest_LargePageAfterEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InnerPointerResolutionHeapTest::dtor(this as *mut InnerPointerResolutionHeapTest);
    }
}
