// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-page-unittest.cc

use crate::include::cppgc::persistent::{BasicPersistent_GCed_131072_161b, BasicPersistent_GCed_8_StrongPersistentPolicy};
use crate::include::cppgc::visitor::Visitor;
use crate::lib::__algorithm::find::find___wrap_iter_BasePage_ptr_ptr;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3d2a_73d2a, __Cr_unique_ptr_7198_77198, make_unique_T_712, unique_ptr_0626, unique_ptr_288b,
    unique_ptr_2910, unique_ptr_35d0, unique_ptr_a430, unique_ptr_dd40, unique_ptr_fdcb,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_f70f, vector_f974};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeList_Block};
use crate::src::heap::cppgc_internal::globals::kLargeObjectSizeThreshold;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage, NormalPage_IteratorImpl};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::raw_heap::{RawHeap, RawHeap_kNumberOfRegularSpaces_, raw_heap_regular_space_type};
use crate::test_::unittests::copies::include::cppgc::allocation::{
    cppgc_MakeGarbageCollected_GCed_128_AllocationHandle_ref_336_9456d,
    cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_fe17d,
    cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_197d7,
    cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_fba05,
    cppgc_MakeGarbageCollected_GCed_64_AllocationHandle_ref_336_48613,
    cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_0a5ee,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_usize_usize, CmpHelperNE_c566, CmpHelperNE_mutrtcvoid_u8_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_PageTest;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_819db,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_vtable {
    pub destroy: unsafe fn(*mut PageTest),
    pub delete: unsafe fn(*mut PageTest),
    pub SetUp: unsafe fn(*mut PageTest),
    pub TearDown: unsafe fn(*mut PageTest),
    pub TestBody: unsafe fn(*mut PageTest),
    pub Setup: unsafe fn(*mut PageTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageTest_VTABLE: rt::Const<(rt::VTable<PageTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageTest_vtable {
        destroy: PageTest::dtor,
        delete: |p0| unsafe {
            PageTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const PageTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn GetRawHeap(this: *mut Self) -> *mut RawHeap {
        HeapBase::raw_heap(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap)) as *mut HeapBase
        )
    }

    #[inline]
    pub unsafe fn GetPageBackend(this: *mut Self) -> *mut PageBackend {
        HeapBase::page_backend(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap)) as *mut HeapBase
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed_vtable<const Size: usize> {
    pub Trace: unsafe fn(*const GCed<Size>, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed<const Size: usize> {
    pub vptr: *const rt::Table,
    pub array: [i8; Size],
}

pub static GCed_128_VTABLE: rt::Const<(rt::VTable<GCed_vtable<128>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<128> { Trace: GCed::<128>::local_Trace_Visitor_ptr_const_26ea5 },
},));

impl GCed<128> {
    #[inline]
    pub unsafe fn local_ctor_bc156(this: *mut Self) {
        (*this).vptr = &raw const GCed_128_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_26ea5(this: *const Self, p1: *mut Visitor) {}
}

pub static GCed_131072_VTABLE: rt::Const<(rt::VTable<GCed_vtable<131072>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<131072> { Trace: GCed::<131072>::local_Trace_Visitor_ptr_const_8dd77 },
},));

impl GCed<131072> {
    #[inline]
    pub unsafe fn local_ctor_4f425(this: *mut Self) {
        (*this).vptr = &raw const GCed_131072_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_8dd77(this: *const Self, p1: *mut Visitor) {}
}

pub static GCed_1_VTABLE: rt::Const<(rt::VTable<GCed_vtable<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<1> { Trace: GCed::<1>::local_Trace_Visitor_ptr_const_0b500 },
},));

impl GCed<1> {
    #[inline]
    pub unsafe fn local_new_14b2f() -> Self {
        Self { vptr: &raw const GCed_1_VTABLE.0.0.slots as *const rt::Table, array: [0; 1] }
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_0b500(this: *const Self, p1: *mut Visitor) {}
}

pub static GCed_32_VTABLE: rt::Const<(rt::VTable<GCed_vtable<32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<32> { Trace: GCed::<32>::local_Trace_Visitor_ptr_const_39b3f },
},));

impl GCed<32> {
    #[inline]
    pub unsafe fn local_new_72915() -> Self {
        Self { vptr: &raw const GCed_32_VTABLE.0.0.slots as *const rt::Table, array: [0; 32] }
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_39b3f(this: *const Self, p1: *mut Visitor) {}
}

pub static GCed_64_VTABLE: rt::Const<(rt::VTable<GCed_vtable<64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<64> { Trace: GCed::<64>::local_Trace_Visitor_ptr_const_38c94 },
},));

impl GCed<64> {
    #[inline]
    pub unsafe fn local_new_fcce5() -> Self {
        Self { vptr: &raw const GCed_64_VTABLE.0.0.slots as *const rt::Table, array: [0; 64] }
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_38c94(this: *const Self, p1: *mut Visitor) {}
}

pub static GCed_8_VTABLE: rt::Const<(rt::VTable<GCed_vtable<8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<8> { Trace: GCed::<8>::local_Trace_Visitor_ptr_const_06bac },
},));

impl GCed<8> {
    #[inline]
    pub unsafe fn local_new_f1122() -> Self {
        Self { vptr: &raw const GCed_8_VTABLE.0.0.slots as *const rt::Table, array: [0; 8] }
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_06bac(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_SpaceIndexing_Test {
    pub base: PageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_SpaceIndexing_Test_vtable {
    pub destroy: unsafe fn(*mut PageTest_SpaceIndexing_Test),
    pub delete: unsafe fn(*mut PageTest_SpaceIndexing_Test),
    pub SetUp: unsafe fn(*mut PageTest_SpaceIndexing_Test),
    pub TearDown: unsafe fn(*mut PageTest_SpaceIndexing_Test),
    pub TestBody: unsafe fn(*mut PageTest_SpaceIndexing_Test),
    pub Setup: unsafe fn(*mut PageTest_SpaceIndexing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageTest_SpaceIndexing_Test_VTABLE: rt::Const<(rt::VTable<PageTest_SpaceIndexing_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageTest_SpaceIndexing_Test_vtable {
            destroy: PageTest_SpaceIndexing_Test::dtor,
            delete: |p0| unsafe {
                PageTest_SpaceIndexing_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: PageTest_SpaceIndexing_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PageTest_SpaceIndexing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PageTest::ctor(this as *mut PageTest);
        *(this as *mut *const rt::Table) = &raw const PageTest_SpaceIndexing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = PageTest::GetRawHeap(this as *mut PageTest);
        let mut space: usize = 0;
        for ptr in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<RawHeap>(
                    &raw mut gtest_ar,
                    c"&heap".as_ptr(),
                    c"ptr.get()->raw_heap()".as_ptr(),
                    &{ heap },
                    &BaseSpace::raw_heap((*ptr).get()),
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
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            45,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"space".as_ptr(),
                    c"ptr->index()".as_ptr(),
                    &raw const space,
                    &BaseSpace::index((*ptr).op_arrow()),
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
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            space = space.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_usize(
                &raw mut gtest_ar,
                c"space".as_ptr(),
                c"RawHeap::kNumberOfRegularSpaces".as_ptr(),
                &raw const space,
                RawHeap_kNumberOfRegularSpaces_.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static PageTest_SpaceIndexing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageTest_SpaceIndexing_Test_test_info_() {
    *PageTest_SpaceIndexing_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fdcb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpaceIndexing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_PageTest(),
            SuiteApiResolver::<PageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<PageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_fdcb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageTest_SpaceIndexing_Test>>(TestFactoryImpl::<
                    PageTest_SpaceIndexing_Test,
                >::internal_new_ca67a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTest_SpaceIndexing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PageTest::dtor(this as *mut PageTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_PredefinedSpaces_Test {
    pub base: PageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_PredefinedSpaces_Test_vtable {
    pub destroy: unsafe fn(*mut PageTest_PredefinedSpaces_Test),
    pub delete: unsafe fn(*mut PageTest_PredefinedSpaces_Test),
    pub SetUp: unsafe fn(*mut PageTest_PredefinedSpaces_Test),
    pub TearDown: unsafe fn(*mut PageTest_PredefinedSpaces_Test),
    pub TestBody: unsafe fn(*mut PageTest_PredefinedSpaces_Test),
    pub Setup: unsafe fn(*mut PageTest_PredefinedSpaces_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageTest_PredefinedSpaces_Test_VTABLE: rt::Const<(rt::VTable<PageTest_PredefinedSpaces_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageTest_PredefinedSpaces_Test_vtable {
            destroy: PageTest_PredefinedSpaces_Test::dtor,
            delete: |p0| unsafe {
                PageTest_PredefinedSpaces_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: PageTest_PredefinedSpaces_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PageTest_PredefinedSpaces_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PageTest::ctor(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PageTest_PredefinedSpaces_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = PageTest::GetRawHeap(this as *mut PageTest);
        let gced = cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_197d7(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        let space = BasePage::space(BasePage::internal_FromPayload_void_ptr_18f29(gced as *mut rt::c_void));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BaseSpace>(
                &raw mut gtest_ar,
                c"heap.Space(SpaceType::kNormal1)".as_ptr(),
                c"&space".as_ptr(),
                &RawHeap::Space_RegularSpaceType(heap, raw_heap_regular_space_type::kNormal1),
                &{ space },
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"space.index()".as_ptr(),
                &0,
                &BaseSpace::index(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BaseSpace::is_large(space)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        60,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.is_large()".as_ptr(),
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
        let gced = cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_fba05(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let space = BasePage::space(BasePage::internal_FromPayload_void_ptr_18f29(gced as *mut rt::c_void));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BaseSpace>(
                &raw mut gtest_ar,
                c"heap.Space(SpaceType::kNormal2)".as_ptr(),
                c"&space".as_ptr(),
                &RawHeap::Space_RegularSpaceType(heap, raw_heap_regular_space_type::kNormal2),
                &{ space },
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"space.index()".as_ptr(),
                &1,
                &BaseSpace::index(space),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BaseSpace::is_large(space)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        67,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.is_large()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        let gced = cppgc_MakeGarbageCollected_GCed_64_AllocationHandle_ref_336_48613(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let space = BasePage::space(BasePage::internal_FromPayload_void_ptr_18f29(gced as *mut rt::c_void));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BaseSpace>(
                &raw mut gtest_ar,
                c"heap.Space(SpaceType::kNormal3)".as_ptr(),
                c"&space".as_ptr(),
                &RawHeap::Space_RegularSpaceType(heap, raw_heap_regular_space_type::kNormal3),
                &{ space },
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"space.index()".as_ptr(),
                &2,
                &BaseSpace::index(space),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BaseSpace::is_large(space)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_30, basic_string<i8>);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_30.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.is_large()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_30.live()
                        }),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        let gced = cppgc_MakeGarbageCollected_GCed_128_AllocationHandle_ref_336_9456d(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let space = BasePage::space(BasePage::internal_FromPayload_void_ptr_18f29(gced as *mut rt::c_void));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BaseSpace>(
                &raw mut gtest_ar,
                c"heap.Space(SpaceType::kNormal4)".as_ptr(),
                c"&space".as_ptr(),
                &RawHeap::Space_RegularSpaceType(heap, raw_heap_regular_space_type::kNormal4),
                &{ space },
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"space.index()".as_ptr(),
                &3,
                &BaseSpace::index(space),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BaseSpace::is_large(space)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        81,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.is_large()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        let gced = cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_fe17d(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let space = BasePage::space(BasePage::internal_FromPayload_void_ptr_18f29(gced as *mut rt::c_void));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BaseSpace>(
                &raw mut gtest_ar,
                c"heap.Space(SpaceType::kLarge)".as_ptr(),
                c"&space".as_ptr(),
                &RawHeap::Space_RegularSpaceType(heap, raw_heap_regular_space_type::kLarge),
                &{ space },
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"space.index()".as_ptr(),
                &4,
                &BaseSpace::index(space),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BaseSpace::is_large(space)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_50, basic_string<i8>);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        89,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_50.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.is_large()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_50.live()
                        }),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
    }
}

pub static PageTest_PredefinedSpaces_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageTest_PredefinedSpaces_Test_test_info_() {
    *PageTest_PredefinedSpaces_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd40);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PredefinedSpaces".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            GetTypeId_PageTest(),
            SuiteApiResolver::<PageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<PageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                52,
            ),
            unique_ptr_dd40::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageTest_PredefinedSpaces_Test>>(TestFactoryImpl::<
                    PageTest_PredefinedSpaces_Test,
                >::internal_new_a1ea5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTest_PredefinedSpaces_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PageTest::dtor(this as *mut PageTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_NormalPageIndexing_Test {
    pub base: PageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_NormalPageIndexing_Test_vtable {
    pub destroy: unsafe fn(*mut PageTest_NormalPageIndexing_Test),
    pub delete: unsafe fn(*mut PageTest_NormalPageIndexing_Test),
    pub SetUp: unsafe fn(*mut PageTest_NormalPageIndexing_Test),
    pub TearDown: unsafe fn(*mut PageTest_NormalPageIndexing_Test),
    pub TestBody: unsafe fn(*mut PageTest_NormalPageIndexing_Test),
    pub Setup: unsafe fn(*mut PageTest_NormalPageIndexing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageTest_NormalPageIndexing_Test_VTABLE: rt::Const<(rt::VTable<PageTest_NormalPageIndexing_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageTest_NormalPageIndexing_Test_vtable {
            destroy: PageTest_NormalPageIndexing_Test::dtor,
            delete: |p0| unsafe {
                PageTest_NormalPageIndexing_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: PageTest_NormalPageIndexing_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PageTest_NormalPageIndexing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PageTest::ctor(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PageTest_NormalPageIndexing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kExpectedNumberOfPages: usize = 10;
        rt::local!(persistents, vector_f974);
        vector_f974::__Cr_ctor_usize_26745(persistents, PageTest_NormalPageIndexing_Test_TestBody_kNumberOfObjects);
        let _persistents = rt::guard(persistents);
        for p in rt::each(vector_f974::begin(persistents).__i_, vector_f974::end(persistents).__i_) {
            BasicPersistent_GCed_8_StrongPersistentPolicy::op_assign_GCed_8_ptr(
                p,
                cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_0a5ee(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
            );
        }
        let heap = PageTest::GetRawHeap(this as *mut PageTest) as *const RawHeap;
        let space = RawHeap::Space_RegularSpaceType_const(heap, raw_heap_regular_space_type::kNormal1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kExpectedNumberOfPages".as_ptr(),
                c"space->size()".as_ptr(),
                &raw const kExpectedNumberOfPages,
                &BaseSpace::size(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut page_n: usize = 0;
        let mut begin_2 = BaseSpace::begin_const(space);
        let end_2 = BaseSpace::end_const(space);
        while !__Cr_op_eq_T_T_1f82b::<*mut BasePage>(begin_2, end_2) {
            let page = *begin_2.op_deref() as *const BasePage;
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BasePage::is_large(page)),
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
                                __data_: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                                __size_: 53,
                                _of: std::marker::PhantomData,
                            },
                            114,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"page->is_large()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_1ea39::<BaseSpace>(
                    &raw mut gtest_ar,
                    c"space".as_ptr(),
                    c"&page->space()".as_ptr(),
                    &raw const space,
                    &BasePage::space(page),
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
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            115,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            page_n = page_n.wrapping_add(1);
            __wrap_iter::<*const *mut BasePage>::__Cr_op_inc_9f5ff(&raw mut begin_2);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"page_n".as_ptr(),
                c"space->size()".as_ptr(),
                &raw const page_n,
                &BaseSpace::size(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static PageTest_NormalPageIndexing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageTest_NormalPageIndexing_Test_test_info_() {
    *PageTest_NormalPageIndexing_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_288b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NormalPageIndexing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            GetTypeId_PageTest(),
            SuiteApiResolver::<PageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<PageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                93,
            ),
            unique_ptr_288b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageTest_NormalPageIndexing_Test>>(TestFactoryImpl::<
                    PageTest_NormalPageIndexing_Test,
                >::internal_new_25f1b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTest_NormalPageIndexing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PageTest::dtor(this as *mut PageTest); }
}

pub const PageTest_NormalPageIndexing_Test_TestBody_kNumberOfObjects: usize = 53720;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_LargePageIndexing_Test {
    pub base: PageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_LargePageIndexing_Test_vtable {
    pub destroy: unsafe fn(*mut PageTest_LargePageIndexing_Test),
    pub delete: unsafe fn(*mut PageTest_LargePageIndexing_Test),
    pub SetUp: unsafe fn(*mut PageTest_LargePageIndexing_Test),
    pub TearDown: unsafe fn(*mut PageTest_LargePageIndexing_Test),
    pub TestBody: unsafe fn(*mut PageTest_LargePageIndexing_Test),
    pub Setup: unsafe fn(*mut PageTest_LargePageIndexing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageTest_LargePageIndexing_Test_VTABLE: rt::Const<(rt::VTable<PageTest_LargePageIndexing_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageTest_LargePageIndexing_Test_vtable {
            destroy: PageTest_LargePageIndexing_Test::dtor,
            delete: |p0| unsafe {
                PageTest_LargePageIndexing_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: PageTest_LargePageIndexing_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PageTest_LargePageIndexing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PageTest::ctor(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PageTest_LargePageIndexing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kExpectedNumberOfPages: usize = 10;
        let kNumberOfObjects = kExpectedNumberOfPages;
        rt::local!(persistents, vector_f70f);
        vector_f70f::__Cr_ctor_usize_bd698(persistents, kNumberOfObjects);
        let _persistents = rt::guard(persistents);
        for p in rt::each(vector_f70f::begin(persistents).__i_, vector_f70f::end(persistents).__i_) {
            BasicPersistent_GCed_131072_161b::op_assign_GCed_131072_ptr(
                p,
                cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_fe17d(
                    TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                ),
            );
        }
        let heap = PageTest::GetRawHeap(this as *mut PageTest) as *const RawHeap;
        let space = RawHeap::Space_RegularSpaceType_const(heap, raw_heap_regular_space_type::kLarge);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kExpectedNumberOfPages".as_ptr(),
                c"space->size()".as_ptr(),
                &raw const kExpectedNumberOfPages,
                &BaseSpace::size(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut page_n: usize = 0;
        let mut begin_2 = BaseSpace::begin_const(space);
        let end_2 = BaseSpace::end_const(space);
        while !__Cr_op_eq_T_T_1f82b::<*mut BasePage>(begin_2, end_2) {
            let page = *begin_2.op_deref() as *const BasePage;
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BasePage::is_large(page)),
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
                                __data_: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                                __size_: 53,
                                _of: std::marker::PhantomData,
                            },
                            139,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"page->is_large()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            page_n = page_n.wrapping_add(1);
            __wrap_iter::<*const *mut BasePage>::__Cr_op_inc_9f5ff(&raw mut begin_2);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"page_n".as_ptr(),
                c"space->size()".as_ptr(),
                &raw const page_n,
                &BaseSpace::size(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static PageTest_LargePageIndexing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageTest_LargePageIndexing_Test_test_info_() {
    *PageTest_LargePageIndexing_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3d2a_73d2a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargePageIndexing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            GetTypeId_PageTest(),
            SuiteApiResolver::<PageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<PageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                121,
            ),
            __Cr_unique_ptr_3d2a_73d2a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageTest_LargePageIndexing_Test>>(TestFactoryImpl::<
                    PageTest_LargePageIndexing_Test,
                >::internal_new_22a5e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTest_LargePageIndexing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PageTest::dtor(this as *mut PageTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_HeapObjectHeaderOnBasePageIndexing_Test {
    pub base: PageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_HeapObjectHeaderOnBasePageIndexing_Test_vtable {
    pub destroy: unsafe fn(*mut PageTest_HeapObjectHeaderOnBasePageIndexing_Test),
    pub delete: unsafe fn(*mut PageTest_HeapObjectHeaderOnBasePageIndexing_Test),
    pub SetUp: unsafe fn(*mut PageTest_HeapObjectHeaderOnBasePageIndexing_Test),
    pub TearDown: unsafe fn(*mut PageTest_HeapObjectHeaderOnBasePageIndexing_Test),
    pub TestBody: unsafe fn(*mut PageTest_HeapObjectHeaderOnBasePageIndexing_Test),
    pub Setup:
        unsafe fn(*mut PageTest_HeapObjectHeaderOnBasePageIndexing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageTest_HeapObjectHeaderOnBasePageIndexing_Test_VTABLE: rt::Const<(
    rt::VTable<PageTest_HeapObjectHeaderOnBasePageIndexing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageTest_HeapObjectHeaderOnBasePageIndexing_Test_vtable {
        destroy: PageTest_HeapObjectHeaderOnBasePageIndexing_Test::dtor,
        delete: |p0| unsafe {
            PageTest_HeapObjectHeaderOnBasePageIndexing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageTest_HeapObjectHeaderOnBasePageIndexing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageTest_HeapObjectHeaderOnBasePageIndexing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PageTest::ctor(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PageTest_HeapObjectHeaderOnBasePageIndexing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kNumberOfObjects: usize = 5373;
        let kLeftSpace: usize = 0;
        rt::local!(persistents, vector_f974);
        vector_f974::__Cr_ctor_usize_26745(persistents, kNumberOfObjects);
        let _persistents = rt::guard(persistents);
        for p in rt::each(vector_f974::begin(persistents).__i_, vector_f974::end(persistents).__i_) {
            BasicPersistent_GCed_8_StrongPersistentPolicy::op_assign_GCed_8_ptr(
                p,
                cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_0a5ee(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
            );
        }
        let page = BasePage::internal_FromPayload_void_ptr_18f29(
            BasicPersistent_GCed_8_StrongPersistentPolicy::internal_Get_const_4bcfd(vector_f974::op_index(
                persistents,
                0,
            )) as *mut rt::c_void,
        ) as *const NormalPage;
        let mut size: usize = 0;
        let mut num: usize = 0;
        let mut begin_2 = NormalPage::begin_const(page);
        let end_2 = NormalPage::end_const(page);
        while NormalPage_IteratorImpl::<*const HeapObjectHeader>::op_ne_IteratorImpl_const_HeapObjectHeader(
            &raw const begin_2,
            end_2,
        ) {
            let header = NormalPage_IteratorImpl::<*const HeapObjectHeader>::op_deref(&raw mut begin_2);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_ptr_u8_ptr(
                    &raw mut gtest_ar,
                    c"reinterpret_cast<Address>(persistents[num].Get())".as_ptr(),
                    c"header.ObjectStart()".as_ptr(),
                    &(BasicPersistent_GCed_8_StrongPersistentPolicy::internal_Get_const_4bcfd(vector_f974::op_index(
                        persistents,
                        num,
                    )) as *mut u8),
                    &HeapObjectHeader::ObjectStart(header),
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
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            164,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            size = size.wrapping_add(HeapObjectHeader::AllocatedSize_0(header));
            num = num.wrapping_add(1);
            NormalPage_IteratorImpl::<*const HeapObjectHeader>::internal_op_inc_51522(&raw mut begin_2);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"num".as_ptr(),
                c"persistents.size()".as_ptr(),
                &raw const num,
                &vector_f974::size(persistents),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"size + kLeftSpace".as_ptr(),
                c"NormalPage::PayloadSize()".as_ptr(),
                &size.wrapping_add(kLeftSpace),
                &NormalPage::PayloadSize(),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static PageTest_HeapObjectHeaderOnBasePageIndexing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageTest_HeapObjectHeaderOnBasePageIndexing_Test_test_info_() {
    *PageTest_HeapObjectHeaderOnBasePageIndexing_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2910);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HeapObjectHeaderOnBasePageIndexing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            GetTypeId_PageTest(),
            SuiteApiResolver::<PageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<PageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                145,
            ),
            unique_ptr_2910::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageTest_HeapObjectHeaderOnBasePageIndexing_Test>>(
                    TestFactoryImpl::<PageTest_HeapObjectHeaderOnBasePageIndexing_Test>::internal_new_7bd1e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTest_HeapObjectHeaderOnBasePageIndexing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PageTest::dtor(this as *mut PageTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_HeapObjectHeaderOnLargePageIndexing_Test {
    pub base: PageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_HeapObjectHeaderOnLargePageIndexing_Test_vtable {
    pub destroy: unsafe fn(*mut PageTest_HeapObjectHeaderOnLargePageIndexing_Test),
    pub delete: unsafe fn(*mut PageTest_HeapObjectHeaderOnLargePageIndexing_Test),
    pub SetUp: unsafe fn(*mut PageTest_HeapObjectHeaderOnLargePageIndexing_Test),
    pub TearDown: unsafe fn(*mut PageTest_HeapObjectHeaderOnLargePageIndexing_Test),
    pub TestBody: unsafe fn(*mut PageTest_HeapObjectHeaderOnLargePageIndexing_Test),
    pub Setup:
        unsafe fn(*mut PageTest_HeapObjectHeaderOnLargePageIndexing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageTest_HeapObjectHeaderOnLargePageIndexing_Test_VTABLE: rt::Const<(
    rt::VTable<PageTest_HeapObjectHeaderOnLargePageIndexing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageTest_HeapObjectHeaderOnLargePageIndexing_Test_vtable {
        destroy: PageTest_HeapObjectHeaderOnLargePageIndexing_Test::dtor,
        delete: |p0| unsafe {
            PageTest_HeapObjectHeaderOnLargePageIndexing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageTest_HeapObjectHeaderOnLargePageIndexing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageTest_HeapObjectHeaderOnLargePageIndexing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PageTest::ctor(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PageTest_HeapObjectHeaderOnLargePageIndexing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let gced = cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_fe17d(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let page = BasePage::internal_FromPayload_void_ptr_18f29(gced as *mut rt::c_void) as *const LargePage;
        let expected_payload_size: usize = 131088;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_payload_size".as_ptr(),
                c"page->PayloadSize()".as_ptr(),
                &raw const expected_payload_size,
                &LargePage::PayloadSize(page),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let header = LargePage::ObjectHeader_const(page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"reinterpret_cast<Address>(gced)".as_ptr(),
                c"header->ObjectStart()".as_ptr(),
                &(gced as *mut u8),
                &HeapObjectHeader::ObjectStart(header),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static PageTest_HeapObjectHeaderOnLargePageIndexing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageTest_HeapObjectHeaderOnLargePageIndexing_Test_test_info_() {
    *PageTest_HeapObjectHeaderOnLargePageIndexing_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a430);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HeapObjectHeaderOnLargePageIndexing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    172,
                );
                t_2.live()
            },
            GetTypeId_PageTest(),
            SuiteApiResolver::<PageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver::<PageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                172,
            ),
            unique_ptr_a430::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageTest_HeapObjectHeaderOnLargePageIndexing_Test>>(
                    TestFactoryImpl::<PageTest_HeapObjectHeaderOnLargePageIndexing_Test>::internal_new_c6cb6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTest_HeapObjectHeaderOnLargePageIndexing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PageTest::dtor(this as *mut PageTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_NormalPageCreationDestruction_Test {
    pub base: PageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_NormalPageCreationDestruction_Test_vtable {
    pub destroy: unsafe fn(*mut PageTest_NormalPageCreationDestruction_Test),
    pub delete: unsafe fn(*mut PageTest_NormalPageCreationDestruction_Test),
    pub SetUp: unsafe fn(*mut PageTest_NormalPageCreationDestruction_Test),
    pub TearDown: unsafe fn(*mut PageTest_NormalPageCreationDestruction_Test),
    pub TestBody: unsafe fn(*mut PageTest_NormalPageCreationDestruction_Test),
    pub Setup: unsafe fn(*mut PageTest_NormalPageCreationDestruction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageTest_NormalPageCreationDestruction_Test_VTABLE: rt::Const<(
    rt::VTable<PageTest_NormalPageCreationDestruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageTest_NormalPageCreationDestruction_Test_vtable {
        destroy: PageTest_NormalPageCreationDestruction_Test::dtor,
        delete: |p0| unsafe {
            PageTest_NormalPageCreationDestruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageTest_NormalPageCreationDestruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageTest_NormalPageCreationDestruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PageTest::ctor(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PageTest_NormalPageCreationDestruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = PageTest::GetRawHeap(this as *mut PageTest);
        let backend = HeapBase::page_backend(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
            &raw const (*this).base.base,
        )) as *mut HeapBase) as *const PageBackend;
        let space =
            RawHeap::Space_RegularSpaceType(heap, raw_heap_regular_space_type::kNormal1) as *mut NormalPageSpace;
        let page = NormalPage::TryCreate(PageTest::GetPageBackend(this as *mut PageTest), space);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_819db::<NormalPage>(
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_u8_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend->Lookup(page->PayloadStart())".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &PageBackend::Lookup(backend, NormalPage::PayloadStart(page)),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        BaseSpace::AddPage(space as *mut BaseSpace, page as *mut BasePage);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_c566(
                &raw mut gtest_ar,
                c"space->end()".as_ptr(),
                c"std::find(space->begin(), space->end(), page)".as_ptr(),
                &BaseSpace::end(space as *mut BaseSpace),
                &find___wrap_iter_BasePage_ptr_ptr::<NormalPage>(
                    BaseSpace::begin(space as *mut BaseSpace),
                    BaseSpace::end(space as *mut BaseSpace),
                    &raw const page,
                ),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        FreeList::Add(
            NormalPageSpace::free_list(space),
            FreeList_Block {
                address: NormalPage::PayloadStart(page) as *mut rt::c_void,
                size: NormalPage::PayloadSize(),
            },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::ContainsForTesting(
                    NormalPageSpace::free_list(space),
                    FreeList_Block {
                        address: NormalPage::PayloadStart(page) as *mut rt::c_void,
                        size: NormalPage::PayloadSize(),
                    },
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        200,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space->free_list().ContainsForTesting( {page->PayloadStart(), page->PayloadSize()})"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        FreeList::Clear(NormalPageSpace::free_list(space));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::ContainsForTesting(
                    NormalPageSpace::free_list(space),
                    FreeList_Block {
                        address: NormalPage::PayloadStart(page) as *mut rt::c_void,
                        size: NormalPage::PayloadSize(),
                    },
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space->free_list().ContainsForTesting( {page->PayloadStart(), page->PayloadSize()})"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        BaseSpace::RemovePage(space as *mut BaseSpace, page as *mut BasePage);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_bea55::<*mut BasePage>(
                &raw mut gtest_ar,
                c"space->end()".as_ptr(),
                c"std::find(space->begin(), space->end(), page)".as_ptr(),
                &BaseSpace::end(space as *mut BaseSpace),
                &find___wrap_iter_BasePage_ptr_ptr::<NormalPage>(
                    BaseSpace::begin(space as *mut BaseSpace),
                    BaseSpace::end(space as *mut BaseSpace),
                    &raw const page,
                ),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        NormalPage::Destroy(page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend->Lookup(page->PayloadStart())".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageBackend::Lookup(backend, NormalPage::PayloadStart(page)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static PageTest_NormalPageCreationDestruction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageTest_NormalPageCreationDestruction_Test_test_info_() {
    *PageTest_NormalPageCreationDestruction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_35d0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NormalPageCreationDestruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    186,
                );
                t_2.live()
            },
            GetTypeId_PageTest(),
            SuiteApiResolver::<PageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                186,
            ),
            SuiteApiResolver::<PageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                186,
            ),
            unique_ptr_35d0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageTest_NormalPageCreationDestruction_Test>>(
                    TestFactoryImpl::<PageTest_NormalPageCreationDestruction_Test>::internal_new_604a8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTest_NormalPageCreationDestruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PageTest::dtor(this as *mut PageTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_LargePageCreationDestruction_Test {
    pub base: PageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_LargePageCreationDestruction_Test_vtable {
    pub destroy: unsafe fn(*mut PageTest_LargePageCreationDestruction_Test),
    pub delete: unsafe fn(*mut PageTest_LargePageCreationDestruction_Test),
    pub SetUp: unsafe fn(*mut PageTest_LargePageCreationDestruction_Test),
    pub TearDown: unsafe fn(*mut PageTest_LargePageCreationDestruction_Test),
    pub TestBody: unsafe fn(*mut PageTest_LargePageCreationDestruction_Test),
    pub Setup: unsafe fn(*mut PageTest_LargePageCreationDestruction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageTest_LargePageCreationDestruction_Test_VTABLE: rt::Const<(
    rt::VTable<PageTest_LargePageCreationDestruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageTest_LargePageCreationDestruction_Test_vtable {
        destroy: PageTest_LargePageCreationDestruction_Test::dtor,
        delete: |p0| unsafe {
            PageTest_LargePageCreationDestruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageTest_LargePageCreationDestruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageTest_LargePageCreationDestruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PageTest::ctor(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PageTest_LargePageCreationDestruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kObjectSize: usize = 2 * kLargeObjectSizeThreshold;
        let heap = PageTest::GetRawHeap(this as *mut PageTest);
        let backend = HeapBase::page_backend(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
            &raw const (*this).base.base,
        )) as *mut HeapBase) as *const PageBackend;
        let space = RawHeap::Space_RegularSpaceType(heap, raw_heap_regular_space_type::kLarge) as *mut LargePageSpace;
        let page = LargePage::TryCreate(PageTest::GetPageBackend(this as *mut PageTest), space, kObjectSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_819db::<LargePage>(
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_u8_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend->Lookup(page->PayloadStart())".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &PageBackend::Lookup(backend, LargePage::PayloadStart(page)),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        BaseSpace::AddPage(space as *mut BaseSpace, page as *mut BasePage);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_c566(
                &raw mut gtest_ar,
                c"space->end()".as_ptr(),
                c"std::find(space->begin(), space->end(), page)".as_ptr(),
                &BaseSpace::end(space as *mut BaseSpace),
                &find___wrap_iter_BasePage_ptr_ptr::<LargePage>(
                    BaseSpace::begin(space as *mut BaseSpace),
                    BaseSpace::end(space as *mut BaseSpace),
                    &raw const page,
                ),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        BaseSpace::RemovePage(space as *mut BaseSpace, page as *mut BasePage);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_bea55::<*mut BasePage>(
                &raw mut gtest_ar,
                c"space->end()".as_ptr(),
                c"std::find(space->begin(), space->end(), page)".as_ptr(),
                &BaseSpace::end(space as *mut BaseSpace),
                &find___wrap_iter_BasePage_ptr_ptr::<LargePage>(
                    BaseSpace::begin(space as *mut BaseSpace),
                    BaseSpace::end(space as *mut BaseSpace),
                    &raw const page,
                ),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        LargePage::Destroy(page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend->Lookup(page->PayloadStart())".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageBackend::Lookup(backend, LargePage::PayloadStart(page)),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        227,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static PageTest_LargePageCreationDestruction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageTest_LargePageCreationDestruction_Test_test_info_() {
    *PageTest_LargePageCreationDestruction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7198_77198);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargePageCreationDestruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            GetTypeId_PageTest(),
            SuiteApiResolver::<PageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<PageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                211,
            ),
            __Cr_unique_ptr_7198_77198::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageTest_LargePageCreationDestruction_Test>>(
                    TestFactoryImpl::<PageTest_LargePageCreationDestruction_Test>::internal_new_9cd49(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTest_LargePageCreationDestruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PageTest::dtor(this as *mut PageTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_ObjectHeaderFromInnerAddress_Test {
    pub base: PageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest_ObjectHeaderFromInnerAddress_Test_vtable {
    pub destroy: unsafe fn(*mut PageTest_ObjectHeaderFromInnerAddress_Test),
    pub delete: unsafe fn(*mut PageTest_ObjectHeaderFromInnerAddress_Test),
    pub SetUp: unsafe fn(*mut PageTest_ObjectHeaderFromInnerAddress_Test),
    pub TearDown: unsafe fn(*mut PageTest_ObjectHeaderFromInnerAddress_Test),
    pub TestBody: unsafe fn(*mut PageTest_ObjectHeaderFromInnerAddress_Test),
    pub Setup: unsafe fn(*mut PageTest_ObjectHeaderFromInnerAddress_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageTest_ObjectHeaderFromInnerAddress_Test_VTABLE: rt::Const<(
    rt::VTable<PageTest_ObjectHeaderFromInnerAddress_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageTest_ObjectHeaderFromInnerAddress_Test_vtable {
        destroy: PageTest_ObjectHeaderFromInnerAddress_Test::dtor,
        delete: |p0| unsafe {
            PageTest_ObjectHeaderFromInnerAddress_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageTest_ObjectHeaderFromInnerAddress_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageTest_ObjectHeaderFromInnerAddress_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PageTest::ctor(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PageTest_ObjectHeaderFromInnerAddress_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = cppgc_MakeGarbageCollected_GCed_64_AllocationHandle_ref_336_48613(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let expected =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void) as *const HeapObjectHeader;
        let mut inner_ptr = object as *const u8;
        while inner_ptr < object.add(1) as *const u8 {
            let hoh = BasePage::ObjectHeaderFromInnerAddress_342::<0>(
                BasePage::internal_FromPayload_void_ptr_18f29(object as *mut rt::c_void),
                inner_ptr as *const rt::c_void,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<HeapObjectHeader>(
                    &raw mut gtest_ar,
                    c"&expected".as_ptr(),
                    c"&hoh".as_ptr(),
                    &{ expected },
                    &{ hoh },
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
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            267,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            inner_ptr = inner_ptr.add(1);
        }
        let object = cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_fe17d(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let expected =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void) as *const HeapObjectHeader;
        let hoh = BasePage::ObjectHeaderFromInnerAddress_342::<0>(
            BasePage::internal_FromPayload_void_ptr_18f29(object as *mut rt::c_void),
            (object as *const u8).add(kLargeObjectSizeThreshold) as *const rt::c_void,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<HeapObjectHeader>(
                &raw mut gtest_ar,
                c"&expected".as_ptr(),
                c"&hoh".as_ptr(),
                &{ expected },
                &{ hoh },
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static PageTest_ObjectHeaderFromInnerAddress_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageTest_ObjectHeaderFromInnerAddress_Test_test_info_() {
    *PageTest_ObjectHeaderFromInnerAddress_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0626);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectHeaderFromInnerAddress".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    257,
                );
                t_2.live()
            },
            GetTypeId_PageTest(),
            SuiteApiResolver::<PageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver::<PageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                257,
            ),
            unique_ptr_0626::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageTest_ObjectHeaderFromInnerAddress_Test>>(
                    TestFactoryImpl::<PageTest_ObjectHeaderFromInnerAddress_Test>::internal_new_ecbab(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTest_ObjectHeaderFromInnerAddress_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PageTest::dtor(this as *mut PageTest); }
}
