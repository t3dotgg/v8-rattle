// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/gc-info-unittest.cc

use crate::include::cppgc::internal::gc_info::{
    GCInfo, GCInfoTrait, __start_gc_info_section, __stop_gc_info_section, kMaxGCInfoIndex_, kMinGCInfoIndex_,
};
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_2b95, unique_ptr_6222, unique_ptr_660b, unique_ptr_682e, unique_ptr_704a,
    unique_ptr_Dummy,
};
use crate::lib::string::basic_string;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGT_u16_u16, CmpHelperGT_u16_u32, CmpHelperGT_usize_u32, CmpHelperLE_u16_u16, CmpHelperLE_u16_usize,
    CmpHelperLT_GCInfo_array_GCInfo_array, CmpHelperNE_u16_u16,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_GCInfoTraitTest;
use crate::test_::unittests::heap::cppgc::tests::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// Tests using the global table and GCInfoTrait.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest_vtable {
    pub destroy: unsafe fn(*mut GCInfoTraitTest),
    pub delete: unsafe fn(*mut GCInfoTraitTest),
    pub SetUp: unsafe fn(*mut GCInfoTraitTest),
    pub TearDown: unsafe fn(*mut GCInfoTraitTest),
    pub TestBody: unsafe fn(*mut GCInfoTraitTest),
    pub Setup: unsafe fn(*mut GCInfoTraitTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCInfoTraitTest_VTABLE: rt::Const<(rt::VTable<GCInfoTraitTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInfoTraitTest_vtable {
        destroy: GCInfoTraitTest::dtor,
        delete: |p0| unsafe {
            GCInfoTraitTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCInfoTraitTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const GCInfoTraitTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherBasicType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest_IndexInBounds_Test {
    pub base: GCInfoTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest_IndexInBounds_Test_vtable {
    pub destroy: unsafe fn(*mut GCInfoTraitTest_IndexInBounds_Test),
    pub delete: unsafe fn(*mut GCInfoTraitTest_IndexInBounds_Test),
    pub SetUp: unsafe fn(*mut GCInfoTraitTest_IndexInBounds_Test),
    pub TearDown: unsafe fn(*mut GCInfoTraitTest_IndexInBounds_Test),
    pub TestBody: unsafe fn(*mut GCInfoTraitTest_IndexInBounds_Test),
    pub Setup: unsafe fn(*mut GCInfoTraitTest_IndexInBounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCInfoTraitTest_IndexInBounds_Test_VTABLE: rt::Const<(
    rt::VTable<GCInfoTraitTest_IndexInBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInfoTraitTest_IndexInBounds_Test_vtable {
        destroy: GCInfoTraitTest_IndexInBounds_Test::dtor,
        delete: |p0| unsafe {
            GCInfoTraitTest_IndexInBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCInfoTraitTest_IndexInBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCInfoTraitTest_IndexInBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCInfoTraitTest::ctor(this as *mut GCInfoTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const GCInfoTraitTest_IndexInBounds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let index = GCInfoTrait::<BasicType>::internal_Index_2ecce();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_u16_u16(
                &raw mut gtest_ar,
                c"kMaxGCInfoIndex".as_ptr(),
                c"index".as_ptr(),
                kMaxGCInfoIndex_.p(),
                &raw const index,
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_u16_u16(
                &raw mut gtest_ar,
                c"kMinGCInfoIndex".as_ptr(),
                c"index".as_ptr(),
                kMinGCInfoIndex_.p(),
                &raw const index,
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static GCInfoTraitTest_IndexInBounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCInfoTraitTest_IndexInBounds_Test_test_info_() {
    *GCInfoTraitTest_IndexInBounds_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_660b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCInfoTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IndexInBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    162,
                );
                t_2.live()
            },
            GetTypeId_GCInfoTraitTest(),
            SuiteApiResolver::<GCInfoTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<GCInfoTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                162,
            ),
            unique_ptr_660b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCInfoTraitTest_IndexInBounds_Test>>(TestFactoryImpl::<
                    GCInfoTraitTest_IndexInBounds_Test,
                >::internal_new_6cf76(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInfoTraitTest_IndexInBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCInfoTraitTest::dtor(this as *mut GCInfoTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test {
    pub base: GCInfoTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test_vtable {
    pub destroy: unsafe fn(*mut GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test),
    pub delete: unsafe fn(*mut GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test),
    pub SetUp: unsafe fn(*mut GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test),
    pub TearDown: unsafe fn(*mut GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test),
    pub TestBody: unsafe fn(*mut GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test),
    pub Setup: unsafe fn(
        *mut GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test_VTABLE: rt::Const<(
    rt::VTable<GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test_vtable {
        destroy: GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test::dtor,
        delete: |p0| unsafe {
            GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCInfoTraitTest::ctor(this as *mut GCInfoTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let index1 = GCInfoTrait::<BasicType>::internal_Index_2ecce();
        let index2 = GCInfoTrait::<BasicType>::internal_Index_2ecce();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"index1".as_ptr(),
                c"index2".as_ptr(),
                &raw const index1,
                &raw const index2,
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test_test_info_() {
    *GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6222);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCInfoTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TraitReturnsSameIndexForSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            GetTypeId_GCInfoTraitTest(),
            SuiteApiResolver::<GCInfoTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<GCInfoTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                168,
            ),
            unique_ptr_6222::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test>>(
                    TestFactoryImpl::<GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test>::internal_new_8db28(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInfoTraitTest_TraitReturnsSameIndexForSameType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCInfoTraitTest::dtor(this as *mut GCInfoTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test {
    pub base: GCInfoTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test_vtable {
    pub destroy: unsafe fn(*mut GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test),
    pub delete: unsafe fn(*mut GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test),
    pub SetUp: unsafe fn(*mut GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test),
    pub TearDown: unsafe fn(*mut GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test),
    pub TestBody: unsafe fn(*mut GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test),
    pub Setup: unsafe fn(
        *mut GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test_VTABLE: rt::Const<(
    rt::VTable<GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test_vtable {
        destroy: GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test::dtor,
        delete: |p0| unsafe {
            GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCInfoTraitTest::ctor(this as *mut GCInfoTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let index1 = GCInfoTrait::<BasicType>::internal_Index_2ecce();
        let index2 = GCInfoTrait::<OtherBasicType>::internal_Index_d107b();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_u16_u16(
                &raw mut gtest_ar,
                c"index1".as_ptr(),
                c"index2".as_ptr(),
                &raw const index1,
                &raw const index2,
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test_test_info_() {
    *GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_704a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCInfoTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TraitReturnsDifferentIndexForDifferentTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            GetTypeId_GCInfoTraitTest(),
            SuiteApiResolver::<GCInfoTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<GCInfoTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                174,
            ),
            unique_ptr_704a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test>,
                >(TestFactoryImpl::<
                    GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test,
                >::internal_new_48bfb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInfoTraitTest_TraitReturnsDifferentIndexForDifferentTypes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCInfoTraitTest::dtor(this as *mut GCInfoTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest_SectionBoundaries_Test {
    pub base: GCInfoTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest_SectionBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut GCInfoTraitTest_SectionBoundaries_Test),
    pub delete: unsafe fn(*mut GCInfoTraitTest_SectionBoundaries_Test),
    pub SetUp: unsafe fn(*mut GCInfoTraitTest_SectionBoundaries_Test),
    pub TearDown: unsafe fn(*mut GCInfoTraitTest_SectionBoundaries_Test),
    pub TestBody: unsafe fn(*mut GCInfoTraitTest_SectionBoundaries_Test),
    pub Setup: unsafe fn(*mut GCInfoTraitTest_SectionBoundaries_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCInfoTraitTest_SectionBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<GCInfoTraitTest_SectionBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInfoTraitTest_SectionBoundaries_Test_vtable {
        destroy: GCInfoTraitTest_SectionBoundaries_Test::dtor,
        delete: |p0| unsafe {
            GCInfoTraitTest_SectionBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCInfoTraitTest_SectionBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCInfoTraitTest_SectionBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCInfoTraitTest::ctor(this as *mut GCInfoTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const GCInfoTraitTest_SectionBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_GCInfo_array_GCInfo_array(
                &raw mut gtest_ar,
                c"__start_gc_info_section".as_ptr(),
                c"__stop_gc_info_section".as_ptr(),
                __start_gc_info_section.p(),
                __stop_gc_info_section.p(),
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let num_infos =
            rt::ptr_diff(__stop_gc_info_section.p() as *const GCInfo, __start_gc_info_section.p() as *const GCInfo)
                as usize;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_u32(&raw mut gtest_ar, c"num_infos".as_ptr(), c"0u".as_ptr(), &raw const num_infos, &0);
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let basic_index = GCInfoTrait::<BasicType>::internal_Index_2ecce();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_u16_u32(&raw mut gtest_ar, c"basic_index".as_ptr(), c"0u".as_ptr(), &raw const basic_index, &0);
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_u16_usize(
                &raw mut gtest_ar,
                c"basic_index".as_ptr(),
                c"num_infos".as_ptr(),
                &raw const basic_index,
                &raw const num_infos,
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        let basic_info =
            (__start_gc_info_section.p() as *const GCInfo).offset((basic_index as i32).wrapping_sub(1) as isize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1415_637aa(
                &raw mut gtest_ar,
                c"TraceTrait<BasicType>::Trace".as_ptr(),
                c"basic_info.trace".as_ptr(),
                Some(TraceTraitBase::<BasicType>::internal_Trace_Visitor_ptr_void_ptr_3678f),
                &raw const (*basic_info).trace,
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static GCInfoTraitTest_SectionBoundaries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCInfoTraitTest_SectionBoundaries_Test_test_info_() {
    *GCInfoTraitTest_SectionBoundaries_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2b95);
            <basic_string<i8>>::ctor_0(t_1.p(), c"GCInfoTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SectionBoundaries".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        181,
                    );
                    t_2.live()
                },
                GetTypeId_GCInfoTraitTest(),
                SuiteApiResolver::<GCInfoTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                    181,
                ),
                SuiteApiResolver::<GCInfoTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                    181,
                ),
                unique_ptr_2b95::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCInfoTraitTest_SectionBoundaries_Test>>(
                        TestFactoryImpl::<GCInfoTraitTest_SectionBoundaries_Test>::internal_new_8891f(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GCInfoTraitTest_SectionBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCInfoTraitTest::dtor(this as *mut GCInfoTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithVirtualDestructor_vtable {
    pub destroy: unsafe fn(*mut BaseWithVirtualDestructor),
    pub delete: unsafe fn(*mut BaseWithVirtualDestructor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithVirtualDestructor {
    pub vptr: *const rt::Table,
    pub non_trivially_destructible_: unique_ptr_Dummy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChildOfBaseWithVirtualDestructor {
    pub base: BaseWithVirtualDestructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChildOfBaseWithVirtualDestructor_vtable {
    pub destroy: unsafe fn(*mut ChildOfBaseWithVirtualDestructor),
    pub delete: unsafe fn(*mut ChildOfBaseWithVirtualDestructor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest_FoldingMatches_Test {
    pub base: GCInfoTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest_FoldingMatches_Test_vtable {
    pub destroy: unsafe fn(*mut GCInfoTraitTest_FoldingMatches_Test),
    pub delete: unsafe fn(*mut GCInfoTraitTest_FoldingMatches_Test),
    pub SetUp: unsafe fn(*mut GCInfoTraitTest_FoldingMatches_Test),
    pub TearDown: unsafe fn(*mut GCInfoTraitTest_FoldingMatches_Test),
    pub TestBody: unsafe fn(*mut GCInfoTraitTest_FoldingMatches_Test),
    pub Setup: unsafe fn(*mut GCInfoTraitTest_FoldingMatches_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCInfoTraitTest_FoldingMatches_Test_VTABLE: rt::Const<(
    rt::VTable<GCInfoTraitTest_FoldingMatches_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInfoTraitTest_FoldingMatches_Test_vtable {
        destroy: GCInfoTraitTest_FoldingMatches_Test::dtor,
        delete: |p0| unsafe {
            GCInfoTraitTest_FoldingMatches_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCInfoTraitTest_FoldingMatches_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCInfoTraitTest_FoldingMatches_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCInfoTraitTest::ctor(this as *mut GCInfoTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const GCInfoTraitTest_FoldingMatches_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_u16_u16(
                &raw mut gtest_ar,
                c"GCInfoTrait<BaseWithVirtualDestructor>::Index()".as_ptr(),
                c"GCInfoTrait<ChildOfBaseWithVirtualDestructor>::Index()".as_ptr(),
                &GCInfoTrait::<BaseWithVirtualDestructor>::internal_Index_e4990(),
                &GCInfoTrait::<ChildOfBaseWithVirtualDestructor>::internal_Index_80e10(),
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        345,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GCInfoTraitTest_FoldingMatches_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCInfoTraitTest_FoldingMatches_Test_test_info_() {
    *GCInfoTraitTest_FoldingMatches_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_682e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCInfoTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FoldingMatches".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    339,
                );
                t_2.live()
            },
            GetTypeId_GCInfoTraitTest(),
            SuiteApiResolver::<GCInfoTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                339,
            ),
            SuiteApiResolver::<GCInfoTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                339,
            ),
            unique_ptr_682e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<GCInfoTraitTest_FoldingMatches_Test>>(TestFactoryImpl::<
                        GCInfoTraitTest_FoldingMatches_Test,
                    >::internal_new_742e6(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInfoTraitTest_FoldingMatches_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCInfoTraitTest::dtor(this as *mut GCInfoTraitTest); }
}
