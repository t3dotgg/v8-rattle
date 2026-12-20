// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/custom-spaces-unittest.cc

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::heap::{Heap, Heap_HeapOptions};
use crate::include::cppgc::platform::Platform;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Heap_f7447, make_unique_T_712, unique_ptr_30bd, unique_ptr_6450, unique_ptr_64c0, unique_ptr_6509,
    unique_ptr_d129, unique_ptr_e870,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_unique_ptr_CustomSpaceBase;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::heap_space::BaseSpace;
use crate::src::heap::cppgc_internal::raw_heap::{RawHeap, RawHeap_kNumberOfRegularSpaces_, raw_heap_regular_space_type};
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_5208, MakeGarbageCollected_CustomGCed1, MakeGarbageCollected_CustomGCed2,
    MakeGarbageCollected_CustomGCedFinal1, MakeGarbageCollected_CustomGCedFinal2,
    MakeGarbageCollected_DefaultCompactableGCed, MakeGarbageCollected_NotCompactableGCed,
    MakeGarbageCollected_RegularGCed, cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_9da65,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_66ac, GetTypeId_TestWithHeapWithCustomSpaces,
};
use crate::test_::unittests::heap::cppgc::tests::{TestWithPlatform, TestWithPlatform_platform_};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp, UnitTest,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7,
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
pub struct CustomSpace1 {
    pub base: CustomSpace<CustomSpace1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace1_vtable {
    pub destroy: unsafe fn(*mut CustomSpace1),
    pub delete: unsafe fn(*mut CustomSpace1),
    pub GetCustomSpaceIndex: unsafe fn(*const CustomSpace1) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CustomSpace1) -> bool,
}

pub static CustomSpace1_VTABLE: rt::Const<(rt::VTable<CustomSpace1_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace1_vtable {
        destroy: CustomSpace1::dtor,
        delete: |p0| unsafe {
            CustomSpace1::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: |p0| unsafe {
            CustomSpace::<CustomSpace1>::cppgc_GetCustomSpaceIndex_const_0724a(p0 as *const CustomSpace<CustomSpace1>)
        },
        IsCompactable: |p0| unsafe {
            CustomSpace::<CustomSpace1>::cppgc_IsCompactable_const_6dcf6(p0 as *const CustomSpace<CustomSpace1>)
        },
    },
},));

impl CustomSpace1 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::cppgc_new_5e23a() };
        this.base.base.vptr = &raw const CustomSpace1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpace::<Self>::cppgc_dtor_02f35(this as *mut CustomSpace<Self>); }

    pub const kSpaceIndex: usize = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace2 {
    pub base: CustomSpace<CustomSpace2>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace2_vtable {
    pub destroy: unsafe fn(*mut CustomSpace2),
    pub delete: unsafe fn(*mut CustomSpace2),
    pub GetCustomSpaceIndex: unsafe fn(*const CustomSpace2) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CustomSpace2) -> bool,
}

pub static CustomSpace2_VTABLE: rt::Const<(rt::VTable<CustomSpace2_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace2_vtable {
        destroy: CustomSpace2::dtor,
        delete: |p0| unsafe {
            CustomSpace2::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: |p0| unsafe {
            CustomSpace::<CustomSpace2>::cppgc_GetCustomSpaceIndex_const_5d53f(p0 as *const CustomSpace<CustomSpace2>)
        },
        IsCompactable: |p0| unsafe {
            CustomSpace::<CustomSpace2>::cppgc_IsCompactable_const_4bec6(p0 as *const CustomSpace<CustomSpace2>)
        },
    },
},));

impl CustomSpace2 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::cppgc_new_9fa3f() };
        this.base.base.vptr = &raw const CustomSpace2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpace::<Self>::cppgc_dtor_284dd(this as *mut CustomSpace<Self>); }

    pub const kSpaceIndex: usize = 1;
}

pub static g_destructor_callcount: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces {
    pub base: TestWithPlatform,
    pub heap_: __Cr_unique_ptr_Heap_f7447,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces_vtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCustomSpaces),
    pub delete: unsafe fn(*mut TestWithHeapWithCustomSpaces),
    pub SetUp: unsafe fn(*mut TestWithHeapWithCustomSpaces),
    pub TearDown: unsafe fn(*mut TestWithHeapWithCustomSpaces),
    pub TestBody: unsafe fn(*mut TestWithHeapWithCustomSpaces),
    pub Setup: unsafe fn(*mut TestWithHeapWithCustomSpaces) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithHeapWithCustomSpaces_VTABLE: rt::Const<(rt::VTable<TestWithHeapWithCustomSpaces_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithHeapWithCustomSpaces_vtable {
            destroy: TestWithHeapWithCustomSpaces::dtor,
            delete: |p0| unsafe {
                TestWithHeapWithCustomSpaces::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TestWithHeapWithCustomSpaces {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const TestWithHeapWithCustomSpaces_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_Heap_f7447::__Cr_dtor_76a6f(&raw mut (*this).heap_);
        TestWithPlatform::dtor(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const TestWithHeapWithCustomSpaces_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = __Cr_unique_ptr_Heap_f7447::new_157();
        let mut options = Heap_HeapOptions::new();
        let _options = rt::guard(&raw mut options);
        vector_unique_ptr_CustomSpaceBase::emplace_back_unique_ptr_CustomSpace1(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique_T_712::<CustomSpace1>(CustomSpace1::new())).0,
        );
        vector_unique_ptr_CustomSpaceBase::emplace_back_unique_ptr_CustomSpace2(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique_T_712::<CustomSpace2>(CustomSpace2::new())).0,
        );
        __Cr_unique_ptr_Heap_f7447::op_assign_unique_ptr_Heap_ref(
            &raw mut (*this).heap_,
            &mut rt::scoped(Heap::Create(
                <shared_ptr<Platform>>::new_TestPlatform_0(*TestWithPlatform_platform_.p()),
                &mut rt::scoped(Heap_HeapOptions::new_HeapOptions_ref(&raw mut options)).0,
            ))
            .0,
        );
        *g_destructor_callcount.p() = 0;
    }

    #[inline]
    pub unsafe fn PreciseGC(this: *mut Self) {
        Heap::ForceGarbageCollectionSlow(
            (*this).heap_.op_arrow(),
            TestInfo::name(UnitTest::current_test_info(UnitTest::GetInstance())),
            c"Testing".as_ptr(),
            embedder_stack_state::kNoHeapPointers,
        );
    }

    #[inline]
    pub unsafe fn GetHeap(this: *const Self) -> *mut Heap { (*this).heap_.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegularGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomGCed1 {
    pub _empty: u8,
}

impl CustomGCed1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomGCed2 {
    pub _empty: u8,
}

impl CustomGCed2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomGCedFinal1 {
    pub _empty: u8,
}

impl CustomGCedFinal1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomGCedFinal2 {
    pub _empty: u8,
}

impl CustomGCedFinal2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1); }
}

pub const kDoubleWord: usize = 2 * size_of::<*mut rt::c_void>();

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct CustomGCedWithDoubleWordAlignment {
    pub _empty: [u8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test {
    pub base: TestWithHeapWithCustomSpaces,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test),
    pub delete: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test),
    pub SetUp: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test),
    pub TearDown: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test),
    pub TestBody: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test),
    pub Setup: unsafe fn(
        *mut TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test_vtable {
        destroy: TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test::dtor,
        delete: |p0| unsafe {
            TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let regular = MakeGarbageCollected_RegularGCed(Heap::GetAllocationHandle(
            TestWithHeapWithCustomSpaces::GetHeap(this as *const TestWithHeapWithCustomSpaces),
        ));
        let custom1 = MakeGarbageCollected_CustomGCed1(Heap::GetAllocationHandle(
            TestWithHeapWithCustomSpaces::GetHeap(this as *const TestWithHeapWithCustomSpaces),
        ));
        let custom2 = MakeGarbageCollected_CustomGCed2(Heap::GetAllocationHandle(
            TestWithHeapWithCustomSpaces::GetHeap(this as *const TestWithHeapWithCustomSpaces),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"RawHeap::kNumberOfRegularSpaces".as_ptr(),
                c"NormalPage::FromPayload(custom1)->space().index()".as_ptr(),
                RawHeap_kNumberOfRegularSpaces_.p(),
                &BaseSpace::index(BasePage::space(BasePage::internal_FromPayload_void_ptr_18f29(
                    custom1 as *mut rt::c_void,
                ))),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        123,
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
                c"RawHeap::kNumberOfRegularSpaces + 1".as_ptr(),
                c"NormalPage::FromPayload(custom2)->space().index()".as_ptr(),
                &(RawHeap::kNumberOfRegularSpaces + 1),
                &BaseSpace::index(BasePage::space(BasePage::internal_FromPayload_void_ptr_18f29(
                    custom2 as *mut rt::c_void,
                ))),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        125,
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
                c"static_cast<size_t>(RawHeap::RegularSpaceType::kNormal1)".as_ptr(),
                c"NormalPage::FromPayload(regular)->space().index()".as_ptr(),
                &(raw_heap_regular_space_type::kNormal1 as usize),
                &BaseSpace::index(BasePage::space(BasePage::internal_FromPayload_void_ptr_18f29(
                    regular as *mut rt::c_void,
                ))),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapWithCustomSpaces::ctor(this as *mut TestWithHeapWithCustomSpaces);
        *(this as *mut *const rt::Table) =
            &raw const TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test_test_info_() {
    *TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_30bd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TestWithHeapWithCustomSpaces".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateOnCustomSpaces".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapWithCustomSpaces(),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                115,
            ),
            unique_ptr_30bd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test>>(
                    TestFactoryImpl::<TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test>::internal_new_4f2b0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithHeapWithCustomSpaces_AllocateOnCustomSpaces_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapWithCustomSpaces::dtor(this as *mut TestWithHeapWithCustomSpaces);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test {
    pub base: TestWithHeapWithCustomSpaces,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test),
    pub delete: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test),
    pub SetUp: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test),
    pub TearDown: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test),
    pub TestBody: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test),
    pub Setup: unsafe fn(
        *mut TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test_vtable {
        destroy: TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test::dtor,
        delete: |p0| unsafe {
            TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let custom_aligned = MakeGarbageCollected_5208(Heap::GetAllocationHandle(
            TestWithHeapWithCustomSpaces::GetHeap(this as *const TestWithHeapWithCustomSpaces),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"reinterpret_cast<uintptr_t>(custom_aligned) & kAlignmentMask".as_ptr(),
                &0,
                &(custom_aligned as usize
                    & TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test_TestBody_kAlignmentMask),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapWithCustomSpaces::ctor(this as *mut TestWithHeapWithCustomSpaces);
        *(this as *mut *const rt::Table) =
            &raw const TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test_test_info_() {
    *TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6509);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TestWithHeapWithCustomSpaces".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateDoubleWordAlignedOnCustomSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    130,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapWithCustomSpaces(),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                130,
            ),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                130,
            ),
            unique_ptr_6509::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test>,
                >(TestFactoryImpl::<
                    TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test,
                >::internal_new_0c33b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapWithCustomSpaces::dtor(this as *mut TestWithHeapWithCustomSpaces);
    }
}

pub const TestWithHeapWithCustomSpaces_AllocateDoubleWordAlignedOnCustomSpace_Test_TestBody_kAlignmentMask: usize =
    kDoubleWord - 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test {
    pub base: TestWithHeapWithCustomSpaces,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test),
    pub delete: unsafe fn(*mut TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test),
    pub SetUp: unsafe fn(*mut TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test),
    pub TearDown: unsafe fn(*mut TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test),
    pub TestBody: unsafe fn(*mut TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test),
    pub Setup: unsafe fn(
        *mut TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test_vtable {
        destroy: TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test::dtor,
        delete: |p0| unsafe {
            TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let regular = MakeGarbageCollected_RegularGCed(Heap::GetAllocationHandle(
            TestWithHeapWithCustomSpaces::GetHeap(this as *const TestWithHeapWithCustomSpaces),
        ));
        let custom1 = MakeGarbageCollected_CustomGCed1(Heap::GetAllocationHandle(
            TestWithHeapWithCustomSpaces::GetHeap(this as *const TestWithHeapWithCustomSpaces),
        ));
        let custom2 = MakeGarbageCollected_CustomGCed2(Heap::GetAllocationHandle(
            TestWithHeapWithCustomSpaces::GetHeap(this as *const TestWithHeapWithCustomSpaces),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7::<BasePage>(
                &raw mut gtest_ar,
                c"NormalPage::FromPayload(regular)".as_ptr(),
                c"NormalPage::FromPayload(custom1)".as_ptr(),
                &BasePage::internal_FromPayload_void_ptr_18f29(regular as *mut rt::c_void),
                &BasePage::internal_FromPayload_void_ptr_18f29(custom1 as *mut rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7::<BasePage>(
                &raw mut gtest_ar,
                c"NormalPage::FromPayload(regular)".as_ptr(),
                c"NormalPage::FromPayload(custom2)".as_ptr(),
                &BasePage::internal_FromPayload_void_ptr_18f29(regular as *mut rt::c_void),
                &BasePage::internal_FromPayload_void_ptr_18f29(custom2 as *mut rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7::<BasePage>(
                &raw mut gtest_ar,
                c"NormalPage::FromPayload(custom1)".as_ptr(),
                c"NormalPage::FromPayload(custom2)".as_ptr(),
                &BasePage::internal_FromPayload_void_ptr_18f29(custom1 as *mut rt::c_void),
                &BasePage::internal_FromPayload_void_ptr_18f29(custom2 as *mut rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapWithCustomSpaces::ctor(this as *mut TestWithHeapWithCustomSpaces);
        *(this as *mut *const rt::Table) =
            &raw const TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test_test_info_() {
    *TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e870);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TestWithHeapWithCustomSpaces".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DifferentSpacesUsesDifferentPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    138,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapWithCustomSpaces(),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                138,
            ),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                138,
            ),
            unique_ptr_e870::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test>,
                >(TestFactoryImpl::<
                    TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test,
                >::internal_new_76f14());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithHeapWithCustomSpaces_DifferentSpacesUsesDifferentPages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapWithCustomSpaces::dtor(this as *mut TestWithHeapWithCustomSpaces);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test {
    pub base: TestWithHeapWithCustomSpaces,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test),
    pub delete: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test),
    pub SetUp: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test),
    pub TearDown: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test),
    pub TestBody: unsafe fn(*mut TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test),
    pub Setup: unsafe fn(
        *mut TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test_vtable {
        destroy: TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test::dtor,
        delete: |p0| unsafe {
            TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let regular = MakeGarbageCollected_RegularGCed(Heap::GetAllocationHandle(
            TestWithHeapWithCustomSpaces::GetHeap(this as *const TestWithHeapWithCustomSpaces),
        ));
        let custom1 = MakeGarbageCollected_CustomGCedFinal1(Heap::GetAllocationHandle(
            TestWithHeapWithCustomSpaces::GetHeap(this as *const TestWithHeapWithCustomSpaces),
        ));
        let custom2 = MakeGarbageCollected_CustomGCedFinal2(Heap::GetAllocationHandle(
            TestWithHeapWithCustomSpaces::GetHeap(this as *const TestWithHeapWithCustomSpaces),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"RawHeap::kNumberOfRegularSpaces".as_ptr(),
                c"NormalPage::FromPayload(custom1)->space().index()".as_ptr(),
                RawHeap_kNumberOfRegularSpaces_.p(),
                &BaseSpace::index(BasePage::space(BasePage::internal_FromPayload_void_ptr_18f29(
                    custom1 as *mut rt::c_void,
                ))),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        159,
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
                c"RawHeap::kNumberOfRegularSpaces".as_ptr(),
                c"NormalPage::FromPayload(custom2)->space().index()".as_ptr(),
                RawHeap_kNumberOfRegularSpaces_.p(),
                &BaseSpace::index(BasePage::space(BasePage::internal_FromPayload_void_ptr_18f29(
                    custom2 as *mut rt::c_void,
                ))),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        161,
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
                c"static_cast<size_t>(RawHeap::RegularSpaceType::kNormal1)".as_ptr(),
                c"NormalPage::FromPayload(regular)->space().index()".as_ptr(),
                &(raw_heap_regular_space_type::kNormal1 as usize),
                &BaseSpace::index(BasePage::space(BasePage::internal_FromPayload_void_ptr_18f29(
                    regular as *mut rt::c_void,
                ))),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapWithCustomSpaces::ctor(this as *mut TestWithHeapWithCustomSpaces);
        *(this as *mut *const rt::Table) =
            &raw const TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test_test_info_() {
    *TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d129);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TestWithHeapWithCustomSpaces".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateOnCustomSpacesSpecifiedThroughBase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    151,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapWithCustomSpaces(),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                151,
            ),
            unique_ptr_d129::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test>,
                >(TestFactoryImpl::<
                    TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test,
                >::internal_new_a5262());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithHeapWithCustomSpaces_AllocateOnCustomSpacesSpecifiedThroughBase_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapWithCustomSpaces::dtor(this as *mut TestWithHeapWithCustomSpaces);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces_SweepCustomSpace_Test {
    pub base: TestWithHeapWithCustomSpaces,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces_SweepCustomSpace_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCustomSpaces_SweepCustomSpace_Test),
    pub delete: unsafe fn(*mut TestWithHeapWithCustomSpaces_SweepCustomSpace_Test),
    pub SetUp: unsafe fn(*mut TestWithHeapWithCustomSpaces_SweepCustomSpace_Test),
    pub TearDown: unsafe fn(*mut TestWithHeapWithCustomSpaces_SweepCustomSpace_Test),
    pub TestBody: unsafe fn(*mut TestWithHeapWithCustomSpaces_SweepCustomSpace_Test),
    pub Setup:
        unsafe fn(*mut TestWithHeapWithCustomSpaces_SweepCustomSpace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithHeapWithCustomSpaces_SweepCustomSpace_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapWithCustomSpaces_SweepCustomSpace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCustomSpaces_SweepCustomSpace_Test_vtable {
        destroy: TestWithHeapWithCustomSpaces_SweepCustomSpace_Test::dtor,
        delete: |p0| unsafe {
            TestWithHeapWithCustomSpaces_SweepCustomSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithHeapWithCustomSpaces_SweepCustomSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithHeapWithCustomSpaces_SweepCustomSpace_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        MakeGarbageCollected_CustomGCedFinal1(Heap::GetAllocationHandle(TestWithHeapWithCustomSpaces::GetHeap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        MakeGarbageCollected_CustomGCedFinal2(Heap::GetAllocationHandle(TestWithHeapWithCustomSpaces::GetHeap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        MakeGarbageCollected_CustomGCed1(Heap::GetAllocationHandle(TestWithHeapWithCustomSpaces::GetHeap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        MakeGarbageCollected_CustomGCed2(Heap::GetAllocationHandle(TestWithHeapWithCustomSpaces::GetHeap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        TestWithHeapWithCustomSpaces::PreciseGC(this as *mut TestWithHeapWithCustomSpaces);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &4,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapWithCustomSpaces::ctor(this as *mut TestWithHeapWithCustomSpaces);
        *(this as *mut *const rt::Table) =
            &raw const TestWithHeapWithCustomSpaces_SweepCustomSpace_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestWithHeapWithCustomSpaces_SweepCustomSpace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TestWithHeapWithCustomSpaces_SweepCustomSpace_Test_test_info_() {
    *TestWithHeapWithCustomSpaces_SweepCustomSpace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_64c0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TestWithHeapWithCustomSpaces".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SweepCustomSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    166,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapWithCustomSpaces(),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                166,
            ),
            unique_ptr_64c0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TestWithHeapWithCustomSpaces_SweepCustomSpace_Test>>(
                    TestFactoryImpl::<TestWithHeapWithCustomSpaces_SweepCustomSpace_Test>::internal_new_2953c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithHeapWithCustomSpaces_SweepCustomSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapWithCustomSpaces::dtor(this as *mut TestWithHeapWithCustomSpaces);
    }
}

// Test custom space compactability.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpace {
    pub base: CustomSpace<CompactableCustomSpace>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpace_vtable {
    pub destroy: unsafe fn(*mut CompactableCustomSpace),
    pub delete: unsafe fn(*mut CompactableCustomSpace),
    pub GetCustomSpaceIndex: unsafe fn(*const CompactableCustomSpace) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CompactableCustomSpace) -> bool,
}

pub static CompactableCustomSpace_VTABLE: rt::Const<(rt::VTable<CompactableCustomSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompactableCustomSpace_vtable {
            destroy: CompactableCustomSpace::dtor,
            delete: |p0| unsafe {
                CompactableCustomSpace::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCustomSpaceIndex: |p0| unsafe {
                CustomSpace::<CompactableCustomSpace>::cppgc_GetCustomSpaceIndex_const_3e70b(
                    p0 as *const CustomSpace<CompactableCustomSpace>,
                )
            },
            IsCompactable: |p0| unsafe {
                CustomSpace::<CompactableCustomSpace>::cppgc_IsCompactable_const_30a8e(
                    p0 as *const CustomSpace<CompactableCustomSpace>,
                )
            },
        },
    },));

impl CompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::cppgc_new_4e42c() };
        this.base.base.vptr = &raw const CompactableCustomSpace_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpace::<Self>::cppgc_dtor_178ad(this as *mut CustomSpace<Self>); }

    pub const kSpaceIndex: usize = 0;

    pub const kSupportsCompaction: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotCompactableCustomSpace {
    pub base: CustomSpace<NotCompactableCustomSpace>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotCompactableCustomSpace_vtable {
    pub destroy: unsafe fn(*mut NotCompactableCustomSpace),
    pub delete: unsafe fn(*mut NotCompactableCustomSpace),
    pub GetCustomSpaceIndex: unsafe fn(*const NotCompactableCustomSpace) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const NotCompactableCustomSpace) -> bool,
}

pub static NotCompactableCustomSpace_VTABLE: rt::Const<(rt::VTable<NotCompactableCustomSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NotCompactableCustomSpace_vtable {
            destroy: NotCompactableCustomSpace::dtor,
            delete: |p0| unsafe {
                NotCompactableCustomSpace::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCustomSpaceIndex: |p0| unsafe {
                CustomSpace::<NotCompactableCustomSpace>::cppgc_GetCustomSpaceIndex_const_1e2c5(
                    p0 as *const CustomSpace<NotCompactableCustomSpace>,
                )
            },
            IsCompactable: |p0| unsafe {
                CustomSpace::<NotCompactableCustomSpace>::cppgc_IsCompactable_const_459c3(
                    p0 as *const CustomSpace<NotCompactableCustomSpace>,
                )
            },
        },
    },));

impl NotCompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::cppgc_new_a9f8d() };
        this.base.base.vptr = &raw const NotCompactableCustomSpace_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpace::<Self>::cppgc_dtor_ed349(this as *mut CustomSpace<Self>); }

    pub const kSpaceIndex: usize = 1;

    pub const kSupportsCompaction: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultCompactableCustomSpace {
    pub base: CustomSpace<DefaultCompactableCustomSpace>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultCompactableCustomSpace_vtable {
    pub destroy: unsafe fn(*mut DefaultCompactableCustomSpace),
    pub delete: unsafe fn(*mut DefaultCompactableCustomSpace),
    pub GetCustomSpaceIndex: unsafe fn(*const DefaultCompactableCustomSpace) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const DefaultCompactableCustomSpace) -> bool,
}

pub static DefaultCompactableCustomSpace_VTABLE: rt::Const<(rt::VTable<DefaultCompactableCustomSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultCompactableCustomSpace_vtable {
            destroy: DefaultCompactableCustomSpace::dtor,
            delete: |p0| unsafe {
                DefaultCompactableCustomSpace::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCustomSpaceIndex: |p0| unsafe {
                CustomSpace::<DefaultCompactableCustomSpace>::cppgc_GetCustomSpaceIndex_const_56f33(
                    p0 as *const CustomSpace<DefaultCompactableCustomSpace>,
                )
            },
            IsCompactable: |p0| unsafe {
                CustomSpace::<DefaultCompactableCustomSpace>::cppgc_IsCompactable_const_2ed95(
                    p0 as *const CustomSpace<DefaultCompactableCustomSpace>,
                )
            },
        },
    },));

impl DefaultCompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::cppgc_new_e4b63() };
        this.base.base.vptr = &raw const DefaultCompactableCustomSpace_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpace::<Self>::cppgc_dtor_73b28(this as *mut CustomSpace<Self>); }

    pub const kSpaceIndex: usize = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCompactableCustomSpaces {
    pub base: TestWithPlatform,
    pub heap_: __Cr_unique_ptr_Heap_f7447,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCompactableCustomSpaces_vtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces),
    pub delete: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces),
    pub SetUp: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces),
    pub TearDown: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces),
    pub TestBody: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces),
    pub Setup: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithHeapWithCompactableCustomSpaces_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapWithCompactableCustomSpaces_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCompactableCustomSpaces_vtable {
        destroy: TestWithHeapWithCompactableCustomSpaces::dtor,
        delete: |p0| unsafe {
            TestWithHeapWithCompactableCustomSpaces::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithHeapWithCompactableCustomSpaces {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const TestWithHeapWithCompactableCustomSpaces_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_Heap_f7447::__Cr_dtor_76a6f(&raw mut (*this).heap_);
        TestWithPlatform::dtor(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr =
            &raw const TestWithHeapWithCompactableCustomSpaces_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = __Cr_unique_ptr_Heap_f7447::new_157();
        let mut options = Heap_HeapOptions::new();
        let _options = rt::guard(&raw mut options);
        vector_unique_ptr_CustomSpaceBase::emplace_back_2ae9(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique_T_712::<CompactableCustomSpace>(CompactableCustomSpace::new())).0,
        );
        vector_unique_ptr_CustomSpaceBase::emplace_back_9044(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique_T_712::<NotCompactableCustomSpace>(NotCompactableCustomSpace::new())).0,
        );
        vector_unique_ptr_CustomSpaceBase::emplace_back_f94f(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique_T_712::<DefaultCompactableCustomSpace>(DefaultCompactableCustomSpace::new())).0,
        );
        __Cr_unique_ptr_Heap_f7447::op_assign_unique_ptr_Heap_ref(
            &raw mut (*this).heap_,
            &mut rt::scoped(Heap::Create(
                <shared_ptr<Platform>>::new_TestPlatform_0(*TestWithPlatform_platform_.p()),
                &mut rt::scoped(Heap_HeapOptions::new_HeapOptions_ref(&raw mut options)).0,
            ))
            .0,
        );
        *g_destructor_callcount.p() = 0;
    }

    #[inline]
    pub unsafe fn GetHeap(this: *const Self) -> *mut Heap { (*this).heap_.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test {
    pub base: TestWithHeapWithCompactableCustomSpaces,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test),
    pub delete: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test),
    pub SetUp: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test),
    pub TearDown: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test),
    pub TestBody: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test),
    pub Setup: unsafe fn(
        *mut TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test_vtable {
        destroy: TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test::dtor,
        delete: |p0| unsafe {
            TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let compactable = cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_9da65(
            Heap::GetAllocationHandle(TestWithHeapWithCompactableCustomSpaces::GetHeap(
                this as *const TestWithHeapWithCompactableCustomSpaces,
            )),
        );
        let not_compactable = MakeGarbageCollected_NotCompactableGCed(Heap::GetAllocationHandle(
            TestWithHeapWithCompactableCustomSpaces::GetHeap(this as *const TestWithHeapWithCompactableCustomSpaces),
        ));
        let default_compactable = MakeGarbageCollected_DefaultCompactableGCed(Heap::GetAllocationHandle(
            TestWithHeapWithCompactableCustomSpaces::GetHeap(this as *const TestWithHeapWithCompactableCustomSpaces),
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BaseSpace::is_compactable(BasePage::space(
                    BasePage::internal_FromPayload_void_ptr_18f29(compactable as *mut rt::c_void),
                ))),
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
                            __data_: c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        270,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NormalPage::FromPayload(compactable)->space().is_compactable()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(BaseSpace::is_compactable(BasePage::space(
                    BasePage::internal_FromPayload_void_ptr_18f29(not_compactable as *mut rt::c_void),
                ))),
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
                            __data_: c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        272,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NormalPage::FromPayload(not_compactable)->space().is_compactable()".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BaseSpace::is_compactable(BasePage::space(
                    BasePage::internal_FromPayload_void_ptr_18f29(default_compactable as *mut rt::c_void),
                ))),
                expected_result: false,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        274,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NormalPage::FromPayload(default_compactable)->space().is_compactable()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapWithCompactableCustomSpaces::ctor(this as *mut TestWithHeapWithCompactableCustomSpaces);
        *(this as *mut *const rt::Table) =
            &raw const TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test_test_info_() {
    *TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6450);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"TestWithHeapWithCompactableCustomSpaces".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(t_1.live(), c"AllocateOnCompactableCustomSpaces".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 263);
            t_2.live()
        }, GetTypeId_66ac(), SuiteApiResolver::<TestWithHeapWithCompactableCustomSpaces>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(), 263), SuiteApiResolver::<TestWithHeapWithCompactableCustomSpaces>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(), 263), unique_ptr_6450::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test>>(TestFactoryImpl::<TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test>::internal_new_13d41());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl TestWithHeapWithCompactableCustomSpaces_AllocateOnCompactableCustomSpaces_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapWithCompactableCustomSpaces::dtor(this as *mut TestWithHeapWithCompactableCustomSpaces);
    }
}
