// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/page-memory-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_5785_95785, __Cr_unique_ptr_cbe7_7cbe7, __Cr_unique_ptr_d4b9_4d4b9, __Cr_unique_ptr_fda6_7fda6,
    make_unique_T_712, unique_ptr_4806, unique_ptr_4d47, unique_ptr_5081, unique_ptr_6149, unique_ptr_766a,
    unique_ptr_85c7, unique_ptr_992b, unique_ptr_DeathTest, unique_ptr_bb15, unique_ptr_bccd, unique_ptr_cb39,
    unique_ptr_cc38, unique_ptr_cd69,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_PageMemoryRegion_ptr;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::macros::RoundUp_usize;
use crate::src::base::page_allocator::PageAllocator;
use crate::src::heap::cppgc_internal::globals::kPageSize;
use crate::src::heap::cppgc_internal::page_memory::{
    MemoryRegion, NormalPageMemoryPool, PageBackend, PageMemoryRegion, PageMemoryRegionTree,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperNE_mutrtcvoid_u8_ptr, CmpHelperNE_u8_ptr_u8_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    AlwaysTrue, GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTest_Construct_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTest_Construct_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryRegionTest_Construct_Test),
    pub delete: unsafe fn(*mut MemoryRegionTest_Construct_Test),
    pub SetUp: unsafe fn(*mut MemoryRegionTest_Construct_Test),
    pub TearDown: unsafe fn(*mut MemoryRegionTest_Construct_Test),
    pub TestBody: unsafe fn(*mut MemoryRegionTest_Construct_Test),
    pub Setup: unsafe fn(*mut MemoryRegionTest_Construct_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryRegionTest_Construct_Test_VTABLE: rt::Const<(rt::VTable<MemoryRegionTest_Construct_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryRegionTest_Construct_Test_vtable {
            destroy: MemoryRegionTest_Construct_Test::dtor,
            delete: |p0| unsafe {
                MemoryRegionTest_Construct_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemoryRegionTest_Construct_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemoryRegionTest_Construct_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemoryRegionTest_Construct_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kSize: usize = 17;
        rt::local!(dummy, [u8; 17]);
        let region = MemoryRegion::new(dummy as *mut u8, kSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_array_u8_ptr(
                &raw mut gtest_ar,
                c"dummy".as_ptr(),
                c"region.base()".as_ptr(),
                dummy,
                &region.base(),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        20,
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
                c"kSize".as_ptr(),
                c"region.size()".as_ptr(),
                &raw const kSize,
                &region.size(),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"dummy + kSize".as_ptr(),
                c"region.end()".as_ptr(),
                &(dummy as *mut u8).add(kSize),
                &region.end(),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        22,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static MemoryRegionTest_Construct_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryRegionTest_Construct_Test_test_info_() {
    *MemoryRegionTest_Construct_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cd69);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryRegionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Construct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    16,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                16,
            ),
            unique_ptr_cd69::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryRegionTest_Construct_Test>>(TestFactoryImpl::<
                    MemoryRegionTest_Construct_Test,
                >::internal_new_5e989(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryRegionTest_Construct_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn AtOffset(base: *mut u8, offset: isize) -> *mut u8 {
    (base as usize as isize).wrapping_add(offset) as usize as *mut u8
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTest_ContainsAddress_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTest_ContainsAddress_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryRegionTest_ContainsAddress_Test),
    pub delete: unsafe fn(*mut MemoryRegionTest_ContainsAddress_Test),
    pub SetUp: unsafe fn(*mut MemoryRegionTest_ContainsAddress_Test),
    pub TearDown: unsafe fn(*mut MemoryRegionTest_ContainsAddress_Test),
    pub TestBody: unsafe fn(*mut MemoryRegionTest_ContainsAddress_Test),
    pub Setup: unsafe fn(*mut MemoryRegionTest_ContainsAddress_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryRegionTest_ContainsAddress_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryRegionTest_ContainsAddress_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryRegionTest_ContainsAddress_Test_vtable {
        destroy: MemoryRegionTest_ContainsAddress_Test::dtor,
        delete: |p0| unsafe {
            MemoryRegionTest_ContainsAddress_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryRegionTest_ContainsAddress_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryRegionTest_ContainsAddress_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemoryRegionTest_ContainsAddress_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kSize: usize = 7;
        rt::local!(dummy, [u8; 7]);
        let region = MemoryRegion::new(dummy as *mut u8, kSize);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(region.Contains(AtOffset(dummy as *mut u8, -1))),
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
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        37,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(AtOffset(dummy, -1))".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(region.Contains(dummy as *const u8)),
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
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        38,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(dummy)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(region.Contains((dummy as *mut u8).add(kSize).sub(1))),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        39,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(dummy + kSize - 1)".as_ptr(),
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
                    region.Contains(AtOffset(dummy as *mut u8, kSize as isize)),
                ),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        40,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(AtOffset(dummy, kSize))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static MemoryRegionTest_ContainsAddress_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryRegionTest_ContainsAddress_Test_test_info_() {
    *MemoryRegionTest_ContainsAddress_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_992b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryRegionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContainsAddress".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                33,
            ),
            unique_ptr_992b::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MemoryRegionTest_ContainsAddress_Test>>(TestFactoryImpl::<
                        MemoryRegionTest_ContainsAddress_Test,
                    >::internal_new_c93a0(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryRegionTest_ContainsAddress_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTest_ContainsMemoryRegion_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTest_ContainsMemoryRegion_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryRegionTest_ContainsMemoryRegion_Test),
    pub delete: unsafe fn(*mut MemoryRegionTest_ContainsMemoryRegion_Test),
    pub SetUp: unsafe fn(*mut MemoryRegionTest_ContainsMemoryRegion_Test),
    pub TearDown: unsafe fn(*mut MemoryRegionTest_ContainsMemoryRegion_Test),
    pub TestBody: unsafe fn(*mut MemoryRegionTest_ContainsMemoryRegion_Test),
    pub Setup: unsafe fn(*mut MemoryRegionTest_ContainsMemoryRegion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryRegionTest_ContainsMemoryRegion_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryRegionTest_ContainsMemoryRegion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryRegionTest_ContainsMemoryRegion_Test_vtable {
        destroy: MemoryRegionTest_ContainsMemoryRegion_Test::dtor,
        delete: |p0| unsafe {
            MemoryRegionTest_ContainsMemoryRegion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryRegionTest_ContainsMemoryRegion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryRegionTest_ContainsMemoryRegion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemoryRegionTest_ContainsMemoryRegion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kSize: usize = 7;
        rt::local!(dummy, [u8; 7]);
        let region = MemoryRegion::new(dummy as *mut u8, kSize);
        let contained_region1 = MemoryRegion::new(dummy as *mut u8, 7 - 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(region.Contains_MemoryRegion_ref(contained_region1)),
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
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        48,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(contained_region1)".as_ptr(),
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
        let contained_region2 = MemoryRegion::new((dummy as *mut u8).add(1), 7 - 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(region.Contains_MemoryRegion_ref(contained_region2)),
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
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        50,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(contained_region2)".as_ptr(),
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
        let not_contained_region1 = MemoryRegion::new(AtOffset(dummy as *mut u8, -1), kSize);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(region.Contains_MemoryRegion_ref(not_contained_region1)),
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
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(not_contained_region1)".as_ptr(),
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
        let not_contained_region2 = MemoryRegion::new(AtOffset(dummy as *mut u8, kSize as isize), 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(region.Contains_MemoryRegion_ref(not_contained_region2)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(not_contained_region2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static MemoryRegionTest_ContainsMemoryRegion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryRegionTest_ContainsMemoryRegion_Test_test_info_() {
    *MemoryRegionTest_ContainsMemoryRegion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc38);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryRegionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContainsMemoryRegion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    43,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                43,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                43,
            ),
            unique_ptr_cc38::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryRegionTest_ContainsMemoryRegion_Test>>(
                    TestFactoryImpl::<MemoryRegionTest_ContainsMemoryRegion_Test>::internal_new_9d2e9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryRegionTest_ContainsMemoryRegion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[inline(never)]
pub unsafe fn access(u: *const u8) -> u8 { rt::load_volatile(u) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendDeathTest_ReservationIsFreed_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendDeathTest_ReservationIsFreed_Test_vtable {
    pub destroy: unsafe fn(*mut PageBackendDeathTest_ReservationIsFreed_Test),
    pub delete: unsafe fn(*mut PageBackendDeathTest_ReservationIsFreed_Test),
    pub SetUp: unsafe fn(*mut PageBackendDeathTest_ReservationIsFreed_Test),
    pub TearDown: unsafe fn(*mut PageBackendDeathTest_ReservationIsFreed_Test),
    pub TestBody: unsafe fn(*mut PageBackendDeathTest_ReservationIsFreed_Test),
    pub Setup: unsafe fn(*mut PageBackendDeathTest_ReservationIsFreed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageBackendDeathTest_ReservationIsFreed_Test_VTABLE: rt::Const<(
    rt::VTable<PageBackendDeathTest_ReservationIsFreed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendDeathTest_ReservationIsFreed_Test_vtable {
        destroy: PageBackendDeathTest_ReservationIsFreed_Test::dtor,
        delete: |p0| unsafe {
            PageBackendDeathTest_ReservationIsFreed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageBackendDeathTest_ReservationIsFreed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageBackendDeathTest_ReservationIsFreed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const PageBackendDeathTest_ReservationIsFreed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        // Full sequence as part of the death test macro as otherwise, the macro
        // may expand to statements that re-purpose the previously freed memory
        // and thus not crash.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"v8::base::PageAllocator allocator; Address base; { PageBackend backend(allocator, allocator); base = backend.TryAllocateLargePageMemory(1024); } access(*base);".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 72, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                rt::local!(allocator, PageAllocator);
                                PageAllocator::ctor(allocator);
                                let base: *mut u8 = {
                                    rt::local!(backend, PageBackend);
                                    PageBackend::ctor(
                                        backend,
                                        allocator as *mut crate::include::v8_platform::PageAllocator,
                                        allocator as *mut crate::include::v8_platform::PageAllocator,
                                    );
                                    let _backend = rt::guard(backend);
                                    PageBackend::TryAllocateLargePageMemory(backend, 1024)
                                };
                                access(base);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        72,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
    }
}

pub static PageBackendDeathTest_ReservationIsFreed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageBackendDeathTest_ReservationIsFreed_Test_test_info_() {
    *PageBackendDeathTest_ReservationIsFreed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb15);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageBackendDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReservationIsFreed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                63,
            ),
            unique_ptr_bb15::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageBackendDeathTest_ReservationIsFreed_Test>>(
                    TestFactoryImpl::<PageBackendDeathTest_ReservationIsFreed_Test>::internal_new_6141d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendDeathTest_ReservationIsFreed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTreeTest_AddNormalLookupRemove_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTreeTest_AddNormalLookupRemove_Test_vtable {
    pub destroy: unsafe fn(*mut PageBackendTreeTest_AddNormalLookupRemove_Test),
    pub delete: unsafe fn(*mut PageBackendTreeTest_AddNormalLookupRemove_Test),
    pub SetUp: unsafe fn(*mut PageBackendTreeTest_AddNormalLookupRemove_Test),
    pub TearDown: unsafe fn(*mut PageBackendTreeTest_AddNormalLookupRemove_Test),
    pub TestBody: unsafe fn(*mut PageBackendTreeTest_AddNormalLookupRemove_Test),
    pub Setup:
        unsafe fn(*mut PageBackendTreeTest_AddNormalLookupRemove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageBackendTreeTest_AddNormalLookupRemove_Test_VTABLE: rt::Const<(
    rt::VTable<PageBackendTreeTest_AddNormalLookupRemove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendTreeTest_AddNormalLookupRemove_Test_vtable {
        destroy: PageBackendTreeTest_AddNormalLookupRemove_Test::dtor,
        delete: |p0| unsafe {
            PageBackendTreeTest_AddNormalLookupRemove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageBackendTreeTest_AddNormalLookupRemove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageBackendTreeTest_AddNormalLookupRemove_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const PageBackendTreeTest_AddNormalLookupRemove_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, PageAllocator);
        PageAllocator::ctor(allocator);
        rt::local!(backend, PageBackend);
        PageBackend::ctor(
            backend,
            allocator as *mut crate::include::v8_platform::PageAllocator,
            allocator as *mut crate::include::v8_platform::PageAllocator,
        );
        let _backend = rt::guard(backend);
        let writable_base = PageBackend::TryAllocateNormalPageMemory(backend);
        let reserved_base = writable_base;
        let tree = PageBackend::get_page_memory_region_tree_for_testing(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"reserved_base".as_ptr(),
                c"tree.Lookup(reserved_base)->region().base()".as_ptr(),
                &raw const reserved_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::Lookup(tree, reserved_base)).base(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"reserved_base".as_ptr(),
                c"tree.Lookup(reserved_base + kPageSize - 1)->region().base()".as_ptr(),
                &raw const reserved_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::Lookup(tree, reserved_base.add(kPageSize).sub(1)))
                    .base(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::Lookup(tree, reserved_base.sub(1)),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base + kPageSize)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::Lookup(tree, reserved_base.add(kPageSize)),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        PageBackend::FreeNormalPageMemory(backend, writable_base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::Lookup(tree, reserved_base),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base + kPageSize - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::Lookup(tree, reserved_base.add(kPageSize).sub(1)),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
    }
}

pub static PageBackendTreeTest_AddNormalLookupRemove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageBackendTreeTest_AddNormalLookupRemove_Test_test_info_() {
    *PageBackendTreeTest_AddNormalLookupRemove_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d4b9_4d4b9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageBackendTreeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddNormalLookupRemove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    75,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                75,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                75,
            ),
            __Cr_unique_ptr_d4b9_4d4b9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageBackendTreeTest_AddNormalLookupRemove_Test>>(
                    TestFactoryImpl::<PageBackendTreeTest_AddNormalLookupRemove_Test>::internal_new_27dca(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendTreeTest_AddNormalLookupRemove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTreeTest_AddLargeLookupRemove_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTreeTest_AddLargeLookupRemove_Test_vtable {
    pub destroy: unsafe fn(*mut PageBackendTreeTest_AddLargeLookupRemove_Test),
    pub delete: unsafe fn(*mut PageBackendTreeTest_AddLargeLookupRemove_Test),
    pub SetUp: unsafe fn(*mut PageBackendTreeTest_AddLargeLookupRemove_Test),
    pub TearDown: unsafe fn(*mut PageBackendTreeTest_AddLargeLookupRemove_Test),
    pub TestBody: unsafe fn(*mut PageBackendTreeTest_AddLargeLookupRemove_Test),
    pub Setup: unsafe fn(*mut PageBackendTreeTest_AddLargeLookupRemove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageBackendTreeTest_AddLargeLookupRemove_Test_VTABLE: rt::Const<(
    rt::VTable<PageBackendTreeTest_AddLargeLookupRemove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendTreeTest_AddLargeLookupRemove_Test_vtable {
        destroy: PageBackendTreeTest_AddLargeLookupRemove_Test::dtor,
        delete: |p0| unsafe {
            PageBackendTreeTest_AddLargeLookupRemove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageBackendTreeTest_AddLargeLookupRemove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageBackendTreeTest_AddLargeLookupRemove_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const PageBackendTreeTest_AddLargeLookupRemove_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, PageAllocator);
        PageAllocator::ctor(allocator);
        let kLargeSize: usize = 5012;
        let allocated_page_size = RoundUp_usize(kLargeSize, PageAllocator::AllocatePageSize(allocator) as isize);
        rt::local!(backend, PageBackend);
        PageBackend::ctor(
            backend,
            allocator as *mut crate::include::v8_platform::PageAllocator,
            allocator as *mut crate::include::v8_platform::PageAllocator,
        );
        let _backend = rt::guard(backend);
        let writable_base = PageBackend::TryAllocateLargePageMemory(backend, kLargeSize);
        let reserved_base = writable_base;
        let tree = PageBackend::get_page_memory_region_tree_for_testing(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"reserved_base".as_ptr(),
                c"tree.Lookup(reserved_base)->region().base()".as_ptr(),
                &raw const reserved_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::Lookup(tree, reserved_base)).base(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"reserved_base".as_ptr(),
                c"tree.Lookup(reserved_base + allocated_page_size - 1)->region().base()".as_ptr(),
                &raw const reserved_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::Lookup(
                    tree,
                    reserved_base.add(allocated_page_size).sub(1),
                ))
                .base(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::Lookup(tree, reserved_base.sub(1)),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base + allocated_page_size)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::Lookup(tree, reserved_base.add(allocated_page_size)),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        PageBackend::FreeLargePageMemory(backend, writable_base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::Lookup(tree, reserved_base),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base + allocated_page_size - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::Lookup(tree, reserved_base.add(allocated_page_size).sub(1)),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
    }
}

pub static PageBackendTreeTest_AddLargeLookupRemove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageBackendTreeTest_AddLargeLookupRemove_Test_test_info_() {
    *PageBackendTreeTest_AddLargeLookupRemove_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_766a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageBackendTreeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddLargeLookupRemove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                91,
            ),
            unique_ptr_766a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageBackendTreeTest_AddLargeLookupRemove_Test>>(
                    TestFactoryImpl::<PageBackendTreeTest_AddLargeLookupRemove_Test>::internal_new_e482a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendTreeTest_AddLargeLookupRemove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTreeTest_AddLookupRemoveMultiple_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTreeTest_AddLookupRemoveMultiple_Test_vtable {
    pub destroy: unsafe fn(*mut PageBackendTreeTest_AddLookupRemoveMultiple_Test),
    pub delete: unsafe fn(*mut PageBackendTreeTest_AddLookupRemoveMultiple_Test),
    pub SetUp: unsafe fn(*mut PageBackendTreeTest_AddLookupRemoveMultiple_Test),
    pub TearDown: unsafe fn(*mut PageBackendTreeTest_AddLookupRemoveMultiple_Test),
    pub TestBody: unsafe fn(*mut PageBackendTreeTest_AddLookupRemoveMultiple_Test),
    pub Setup:
        unsafe fn(*mut PageBackendTreeTest_AddLookupRemoveMultiple_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageBackendTreeTest_AddLookupRemoveMultiple_Test_VTABLE: rt::Const<(
    rt::VTable<PageBackendTreeTest_AddLookupRemoveMultiple_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendTreeTest_AddLookupRemoveMultiple_Test_vtable {
        destroy: PageBackendTreeTest_AddLookupRemoveMultiple_Test::dtor,
        delete: |p0| unsafe {
            PageBackendTreeTest_AddLookupRemoveMultiple_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageBackendTreeTest_AddLookupRemoveMultiple_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageBackendTreeTest_AddLookupRemoveMultiple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const PageBackendTreeTest_AddLookupRemoveMultiple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, PageAllocator);
        PageAllocator::ctor(allocator);
        let kLargeSize: usize = 3127;
        let allocated_page_size = RoundUp_usize(kLargeSize, PageAllocator::AllocatePageSize(allocator) as isize);
        rt::local!(backend, PageBackend);
        PageBackend::ctor(
            backend,
            allocator as *mut crate::include::v8_platform::PageAllocator,
            allocator as *mut crate::include::v8_platform::PageAllocator,
        );
        let _backend = rt::guard(backend);
        let tree = PageBackend::get_page_memory_region_tree_for_testing(backend);
        let writable_normal_base = PageBackend::TryAllocateNormalPageMemory(backend);
        let reserved_normal_base = writable_normal_base;
        let writable_large_base = PageBackend::TryAllocateLargePageMemory(backend, kLargeSize);
        let reserved_large_base = writable_large_base;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"reserved_normal_base".as_ptr(),
                c"tree.Lookup(reserved_normal_base)->region().base()".as_ptr(),
                &raw const reserved_normal_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::Lookup(tree, reserved_normal_base)).base(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"reserved_normal_base".as_ptr(),
                c"tree.Lookup(reserved_normal_base + kPageSize - 1)->region().base()".as_ptr(),
                &raw const reserved_normal_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::Lookup(
                    tree,
                    reserved_normal_base.add(kPageSize).sub(1),
                ))
                .base(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"reserved_large_base".as_ptr(),
                c"tree.Lookup(reserved_large_base)->region().base()".as_ptr(),
                &raw const reserved_large_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::Lookup(tree, reserved_large_base)).base(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"reserved_large_base".as_ptr(),
                c"tree.Lookup(reserved_large_base + allocated_page_size - 1) ->region() .base()".as_ptr(),
                &raw const reserved_large_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::Lookup(
                    tree,
                    reserved_large_base.add(allocated_page_size).sub(1),
                ))
                .base(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        PageBackend::FreeNormalPageMemory(backend, writable_normal_base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"reserved_large_base".as_ptr(),
                c"tree.Lookup(reserved_large_base)->region().base()".as_ptr(),
                &raw const reserved_large_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::Lookup(tree, reserved_large_base)).base(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"reserved_large_base".as_ptr(),
                c"tree.Lookup(reserved_large_base + allocated_page_size - 1) ->region() .base()".as_ptr(),
                &raw const reserved_large_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::Lookup(
                    tree,
                    reserved_large_base.add(allocated_page_size).sub(1),
                ))
                .base(),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
        PageBackend::FreeLargePageMemory(backend, writable_large_base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_large_base)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::Lookup(tree, reserved_large_base),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_large_base + allocated_page_size - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::Lookup(tree, reserved_large_base.add(allocated_page_size).sub(1)),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
    }
}

pub static PageBackendTreeTest_AddLookupRemoveMultiple_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageBackendTreeTest_AddLookupRemoveMultiple_Test_test_info_() {
    *PageBackendTreeTest_AddLookupRemoveMultiple_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cbe7_7cbe7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageBackendTreeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddLookupRemoveMultiple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                111,
            ),
            __Cr_unique_ptr_cbe7_7cbe7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageBackendTreeTest_AddLookupRemoveMultiple_Test>>(
                    TestFactoryImpl::<PageBackendTreeTest_AddLookupRemoveMultiple_Test>::internal_new_97a56(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendTreeTest_AddLookupRemoveMultiple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTest_ConstructorEmpty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTest_ConstructorEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut PageBackendPoolTest_ConstructorEmpty_Test),
    pub delete: unsafe fn(*mut PageBackendPoolTest_ConstructorEmpty_Test),
    pub SetUp: unsafe fn(*mut PageBackendPoolTest_ConstructorEmpty_Test),
    pub TearDown: unsafe fn(*mut PageBackendPoolTest_ConstructorEmpty_Test),
    pub TestBody: unsafe fn(*mut PageBackendPoolTest_ConstructorEmpty_Test),
    pub Setup: unsafe fn(*mut PageBackendPoolTest_ConstructorEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageBackendPoolTest_ConstructorEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<PageBackendPoolTest_ConstructorEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendPoolTest_ConstructorEmpty_Test_vtable {
        destroy: PageBackendPoolTest_ConstructorEmpty_Test::dtor,
        delete: |p0| unsafe {
            PageBackendPoolTest_ConstructorEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageBackendPoolTest_ConstructorEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageBackendPoolTest_ConstructorEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PageBackendPoolTest_ConstructorEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, PageAllocator);
        PageAllocator::ctor(allocator);
        rt::local!(backend, PageBackend);
        PageBackend::ctor(
            backend,
            allocator as *mut crate::include::v8_platform::PageAllocator,
            allocator as *mut crate::include::v8_platform::PageAllocator,
        );
        let _backend = rt::guard(backend);
        let pool = PageBackend::page_pool(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"pool.Take()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                NormalPageMemoryPool::Take(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static PageBackendPoolTest_ConstructorEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageBackendPoolTest_ConstructorEmpty_Test_test_info_() {
    *PageBackendPoolTest_ConstructorEmpty_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6149);
            <basic_string<i8>>::ctor_0(t_1.p(), c"PageBackendPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ConstructorEmpty".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        152,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                    152,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                    152,
                ),
                unique_ptr_6149::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageBackendPoolTest_ConstructorEmpty_Test>>(
                        TestFactoryImpl::<PageBackendPoolTest_ConstructorEmpty_Test>::internal_new_048da(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl PageBackendPoolTest_ConstructorEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTest_AddTake_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTest_AddTake_Test_vtable {
    pub destroy: unsafe fn(*mut PageBackendPoolTest_AddTake_Test),
    pub delete: unsafe fn(*mut PageBackendPoolTest_AddTake_Test),
    pub SetUp: unsafe fn(*mut PageBackendPoolTest_AddTake_Test),
    pub TearDown: unsafe fn(*mut PageBackendPoolTest_AddTake_Test),
    pub TestBody: unsafe fn(*mut PageBackendPoolTest_AddTake_Test),
    pub Setup: unsafe fn(*mut PageBackendPoolTest_AddTake_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageBackendPoolTest_AddTake_Test_VTABLE: rt::Const<(rt::VTable<PageBackendPoolTest_AddTake_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageBackendPoolTest_AddTake_Test_vtable {
            destroy: PageBackendPoolTest_AddTake_Test::dtor,
            delete: |p0| unsafe {
                PageBackendPoolTest_AddTake_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: PageBackendPoolTest_AddTake_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PageBackendPoolTest_AddTake_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PageBackendPoolTest_AddTake_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, PageAllocator);
        PageAllocator::ctor(allocator);
        rt::local!(backend, PageBackend);
        PageBackend::ctor(
            backend,
            allocator as *mut crate::include::v8_platform::PageAllocator,
            allocator as *mut crate::include::v8_platform::PageAllocator,
        );
        let _backend = rt::guard(backend);
        let pool = PageBackend::page_pool(backend);
        let raw_pool = NormalPageMemoryPool::get_raw_pool_for_testing(pool);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_PageMemoryRegion_ptr::empty(raw_pool)),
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
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        165,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
        let writable_base1 = PageBackend::TryAllocateNormalPageMemory(backend);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_PageMemoryRegion_ptr::empty(raw_pool)),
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
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
        PageBackend::FreeNormalPageMemory(backend, writable_base1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_PageMemoryRegion_ptr::empty(raw_pool)),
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
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_168_6fdf1::<PageMemoryRegion>(
                    *vector_PageMemoryRegion_ptr::op_index(raw_pool, 0),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        171,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool[0]".as_ptr(),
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
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"raw_pool[0]->region().base()".as_ptr(),
                c"writable_base1".as_ptr(),
                &PageMemoryRegion::region(*vector_PageMemoryRegion_ptr::op_index(raw_pool, 0)).base(),
                &raw const writable_base1,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        let writable_base2 = PageBackend::TryAllocateNormalPageMemory(backend);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_PageMemoryRegion_ptr::empty(raw_pool)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        175,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_23.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"writable_base1".as_ptr(),
                c"writable_base2".as_ptr(),
                &raw const writable_base1,
                &raw const writable_base2,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
    }
}

pub static PageBackendPoolTest_AddTake_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageBackendPoolTest_AddTake_Test_test_info_() {
    *PageBackendPoolTest_AddTake_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d47);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageBackendPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddTake".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                159,
            ),
            unique_ptr_4d47::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageBackendPoolTest_AddTake_Test>>(TestFactoryImpl::<
                    PageBackendPoolTest_AddTake_Test,
                >::internal_new_b5b7a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendPoolTest_AddTake_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test_vtable {
    pub destroy: unsafe fn(*mut PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test),
    pub delete: unsafe fn(*mut PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test),
    pub SetUp: unsafe fn(*mut PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test),
    pub TearDown: unsafe fn(*mut PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test),
    pub TestBody: unsafe fn(*mut PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test),
    pub Setup: unsafe fn(
        *mut PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test_VTABLE: rt::Const<(
    rt::VTable<PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test_vtable {
        destroy: PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test::dtor,
        delete: |p0| unsafe {
            PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, PageAllocator);
        PageAllocator::ctor(allocator);
        rt::local!(backend, PageBackend);
        PageBackend::ctor(
            backend,
            allocator as *mut crate::include::v8_platform::PageAllocator,
            allocator as *mut crate::include::v8_platform::PageAllocator,
        );
        let _backend = rt::guard(backend);
        let pool = PageBackend::page_pool(backend);
        let raw_pool = NormalPageMemoryPool::get_raw_pool_for_testing(pool);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_PageMemoryRegion_ptr::empty(raw_pool)),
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
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
        let writable_base1 = PageBackend::TryAllocateNormalPageMemory(backend);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_PageMemoryRegion_ptr::empty(raw_pool)),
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
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        187,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &0,
                &NormalPageMemoryPool::PooledMemory(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        PageBackend::FreeNormalPageMemory(backend, writable_base1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_PageMemoryRegion_ptr::empty(raw_pool)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        191,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_168_6fdf1::<PageMemoryRegion>(
                    *vector_PageMemoryRegion_ptr::op_index(raw_pool, 0),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        192,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool[0]".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"raw_pool[0]->region().base()".as_ptr(),
                c"writable_base1".as_ptr(),
                &PageMemoryRegion::region(*vector_PageMemoryRegion_ptr::op_index(raw_pool, 0)).base(),
                &raw const writable_base1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        let size = PageMemoryRegion::region(*vector_PageMemoryRegion_ptr::op_index(raw_pool, 0)).size();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"size".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &raw const size,
                &NormalPageMemoryPool::PooledMemory(pool),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        PageBackend::ReleasePooledPages(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &0,
                &NormalPageMemoryPool::PooledMemory(pool),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_PageMemoryRegion_ptr::empty(raw_pool)),
                expected_result: true,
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
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        199,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        let writable_base2 = PageBackend::TryAllocateNormalPageMemory(backend);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_PageMemoryRegion_ptr::empty(raw_pool)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        202,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &0,
                &NormalPageMemoryPool::PooledMemory(pool),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        // After ReleasePooledPages() the memory is returned to the OS.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_u8_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"writable_base2".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const writable_base2,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        // Should not die: memory is writable.
        rt::memset(writable_base2 as *mut rt::c_void, 12i32, size);
        PageBackend::FreeNormalPageMemory(backend, writable_base2);
    }
}

pub static PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test_test_info_() {
    *PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5081);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageBackendPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddTakeWithReleasePooledPagesInBetween".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    179,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                179,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                179,
            ),
            unique_ptr_5081::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test>,
                >(TestFactoryImpl::<
                    PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test,
                >::internal_new_1c4f7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendPoolTest_AddTakeWithReleasePooledPagesInBetween_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTest_PoolMemoryAccounting_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTest_PoolMemoryAccounting_Test_vtable {
    pub destroy: unsafe fn(*mut PageBackendPoolTest_PoolMemoryAccounting_Test),
    pub delete: unsafe fn(*mut PageBackendPoolTest_PoolMemoryAccounting_Test),
    pub SetUp: unsafe fn(*mut PageBackendPoolTest_PoolMemoryAccounting_Test),
    pub TearDown: unsafe fn(*mut PageBackendPoolTest_PoolMemoryAccounting_Test),
    pub TestBody: unsafe fn(*mut PageBackendPoolTest_PoolMemoryAccounting_Test),
    pub Setup: unsafe fn(*mut PageBackendPoolTest_PoolMemoryAccounting_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageBackendPoolTest_PoolMemoryAccounting_Test_VTABLE: rt::Const<(
    rt::VTable<PageBackendPoolTest_PoolMemoryAccounting_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendPoolTest_PoolMemoryAccounting_Test_vtable {
        destroy: PageBackendPoolTest_PoolMemoryAccounting_Test::dtor,
        delete: |p0| unsafe {
            PageBackendPoolTest_PoolMemoryAccounting_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageBackendPoolTest_PoolMemoryAccounting_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageBackendPoolTest_PoolMemoryAccounting_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const PageBackendPoolTest_PoolMemoryAccounting_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, PageAllocator);
        PageAllocator::ctor(allocator);
        rt::local!(backend, PageBackend);
        PageBackend::ctor(
            backend,
            allocator as *mut crate::include::v8_platform::PageAllocator,
            allocator as *mut crate::include::v8_platform::PageAllocator,
        );
        let _backend = rt::guard(backend);
        let pool = PageBackend::page_pool(backend);
        let writable_base1 = PageBackend::TryAllocateNormalPageMemory(backend);
        let writable_base2 = PageBackend::TryAllocateNormalPageMemory(backend);
        PageBackend::FreeNormalPageMemory(backend, writable_base1);
        PageBackend::FreeNormalPageMemory(backend, writable_base2);
        let normal_page_size = PageMemoryRegion::region(*vector_PageMemoryRegion_ptr::op_index(
            NormalPageMemoryPool::get_raw_pool_for_testing(pool),
            0,
        ))
        .size();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2 * normal_page_size".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &2usize.wrapping_mul(normal_page_size),
                &NormalPageMemoryPool::PooledMemory(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        PageBackend::ReleasePooledPages(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &0,
                &NormalPageMemoryPool::PooledMemory(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let writable_base3 = PageBackend::TryAllocateNormalPageMemory(backend);
        PageBackend::FreeNormalPageMemory(backend, writable_base3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"normal_page_size".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &raw const normal_page_size,
                &NormalPageMemoryPool::PooledMemory(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        PageBackend::ReleasePooledPages(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &0,
                &NormalPageMemoryPool::PooledMemory(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static PageBackendPoolTest_PoolMemoryAccounting_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageBackendPoolTest_PoolMemoryAccounting_Test_test_info_() {
    *PageBackendPoolTest_PoolMemoryAccounting_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_85c7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageBackendPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PoolMemoryAccounting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                211,
            ),
            unique_ptr_85c7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageBackendPoolTest_PoolMemoryAccounting_Test>>(
                    TestFactoryImpl::<PageBackendPoolTest_PoolMemoryAccounting_Test>::internal_new_a004d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendPoolTest_PoolMemoryAccounting_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTest_AllocateNormalUsesPool_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTest_AllocateNormalUsesPool_Test_vtable {
    pub destroy: unsafe fn(*mut PageBackendTest_AllocateNormalUsesPool_Test),
    pub delete: unsafe fn(*mut PageBackendTest_AllocateNormalUsesPool_Test),
    pub SetUp: unsafe fn(*mut PageBackendTest_AllocateNormalUsesPool_Test),
    pub TearDown: unsafe fn(*mut PageBackendTest_AllocateNormalUsesPool_Test),
    pub TestBody: unsafe fn(*mut PageBackendTest_AllocateNormalUsesPool_Test),
    pub Setup: unsafe fn(*mut PageBackendTest_AllocateNormalUsesPool_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageBackendTest_AllocateNormalUsesPool_Test_VTABLE: rt::Const<(
    rt::VTable<PageBackendTest_AllocateNormalUsesPool_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendTest_AllocateNormalUsesPool_Test_vtable {
        destroy: PageBackendTest_AllocateNormalUsesPool_Test::dtor,
        delete: |p0| unsafe {
            PageBackendTest_AllocateNormalUsesPool_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageBackendTest_AllocateNormalUsesPool_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageBackendTest_AllocateNormalUsesPool_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PageBackendTest_AllocateNormalUsesPool_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, PageAllocator);
        PageAllocator::ctor(allocator);
        rt::local!(backend, PageBackend);
        PageBackend::ctor(
            backend,
            allocator as *mut crate::include::v8_platform::PageAllocator,
            allocator as *mut crate::include::v8_platform::PageAllocator,
        );
        let _backend = rt::guard(backend);
        let writeable_base1 = PageBackend::TryAllocateNormalPageMemory(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_u8_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"writeable_base1".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const writeable_base1,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        PageBackend::FreeNormalPageMemory(backend, writeable_base1);
        let writeable_base2 = PageBackend::TryAllocateNormalPageMemory(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_u8_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"writeable_base2".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const writeable_base2,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"writeable_base1".as_ptr(),
                c"writeable_base2".as_ptr(),
                &raw const writeable_base1,
                &raw const writeable_base2,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static PageBackendTest_AllocateNormalUsesPool_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageBackendTest_AllocateNormalUsesPool_Test_test_info_() {
    *PageBackendTest_AllocateNormalUsesPool_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fda6_7fda6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageBackendTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateNormalUsesPool".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    233,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                233,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                233,
            ),
            __Cr_unique_ptr_fda6_7fda6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageBackendTest_AllocateNormalUsesPool_Test>>(
                    TestFactoryImpl::<PageBackendTest_AllocateNormalUsesPool_Test>::internal_new_15302(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendTest_AllocateNormalUsesPool_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTest_AllocateLarge_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTest_AllocateLarge_Test_vtable {
    pub destroy: unsafe fn(*mut PageBackendTest_AllocateLarge_Test),
    pub delete: unsafe fn(*mut PageBackendTest_AllocateLarge_Test),
    pub SetUp: unsafe fn(*mut PageBackendTest_AllocateLarge_Test),
    pub TearDown: unsafe fn(*mut PageBackendTest_AllocateLarge_Test),
    pub TestBody: unsafe fn(*mut PageBackendTest_AllocateLarge_Test),
    pub Setup: unsafe fn(*mut PageBackendTest_AllocateLarge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageBackendTest_AllocateLarge_Test_VTABLE: rt::Const<(
    rt::VTable<PageBackendTest_AllocateLarge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendTest_AllocateLarge_Test_vtable {
        destroy: PageBackendTest_AllocateLarge_Test::dtor,
        delete: |p0| unsafe {
            PageBackendTest_AllocateLarge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageBackendTest_AllocateLarge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageBackendTest_AllocateLarge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PageBackendTest_AllocateLarge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, PageAllocator);
        PageAllocator::ctor(allocator);
        rt::local!(backend, PageBackend);
        PageBackend::ctor(
            backend,
            allocator as *mut crate::include::v8_platform::PageAllocator,
            allocator as *mut crate::include::v8_platform::PageAllocator,
        );
        let _backend = rt::guard(backend);
        let writeable_base1 = PageBackend::TryAllocateLargePageMemory(backend, 13731);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_u8_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"writeable_base1".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const writeable_base1,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let writeable_base2 = PageBackend::TryAllocateLargePageMemory(backend, 9478);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_u8_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"writeable_base2".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const writeable_base2,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        250,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"writeable_base1".as_ptr(),
                c"writeable_base2".as_ptr(),
                &raw const writeable_base1,
                &raw const writeable_base2,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        PageBackend::FreeLargePageMemory(backend, writeable_base1);
        PageBackend::FreeLargePageMemory(backend, writeable_base2);
    }
}

pub static PageBackendTest_AllocateLarge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageBackendTest_AllocateLarge_Test_test_info_() {
    *PageBackendTest_AllocateLarge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cb39);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageBackendTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                244,
            ),
            unique_ptr_cb39::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageBackendTest_AllocateLarge_Test>>(TestFactoryImpl::<
                    PageBackendTest_AllocateLarge_Test,
                >::internal_new_7ad33(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendTest_AllocateLarge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTest_LookupNormal_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTest_LookupNormal_Test_vtable {
    pub destroy: unsafe fn(*mut PageBackendTest_LookupNormal_Test),
    pub delete: unsafe fn(*mut PageBackendTest_LookupNormal_Test),
    pub SetUp: unsafe fn(*mut PageBackendTest_LookupNormal_Test),
    pub TearDown: unsafe fn(*mut PageBackendTest_LookupNormal_Test),
    pub TestBody: unsafe fn(*mut PageBackendTest_LookupNormal_Test),
    pub Setup: unsafe fn(*mut PageBackendTest_LookupNormal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageBackendTest_LookupNormal_Test_VTABLE: rt::Const<
    (rt::VTable<PageBackendTest_LookupNormal_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendTest_LookupNormal_Test_vtable {
        destroy: PageBackendTest_LookupNormal_Test::dtor,
        delete: |p0| unsafe {
            PageBackendTest_LookupNormal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageBackendTest_LookupNormal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageBackendTest_LookupNormal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PageBackendTest_LookupNormal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, PageAllocator);
        PageAllocator::ctor(allocator);
        rt::local!(backend, PageBackend);
        PageBackend::ctor(
            backend,
            allocator as *mut crate::include::v8_platform::PageAllocator,
            allocator as *mut crate::include::v8_platform::PageAllocator,
        );
        let _backend = rt::guard(backend);
        let writeable_base = PageBackend::TryAllocateNormalPageMemory(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend.Lookup(writeable_base - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageBackend::Lookup(backend, writeable_base.sub(1)),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"writeable_base".as_ptr(),
                c"backend.Lookup(writeable_base)".as_ptr(),
                &raw const writeable_base,
                &PageBackend::Lookup(backend, writeable_base),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"writeable_base".as_ptr(),
                c"backend.Lookup(writeable_base + kPageSize - 1)".as_ptr(),
                &raw const writeable_base,
                &PageBackend::Lookup(backend, writeable_base.add(kPageSize).sub(1)),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend.Lookup(writeable_base + kPageSize)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageBackend::Lookup(backend, writeable_base.add(kPageSize)),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static PageBackendTest_LookupNormal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageBackendTest_LookupNormal_Test_test_info_() {
    *PageBackendTest_LookupNormal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4806);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageBackendTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LookupNormal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                256,
            ),
            unique_ptr_4806::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageBackendTest_LookupNormal_Test>>(TestFactoryImpl::<
                    PageBackendTest_LookupNormal_Test,
                >::internal_new_b9c1e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendTest_LookupNormal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTest_LookupLarge_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTest_LookupLarge_Test_vtable {
    pub destroy: unsafe fn(*mut PageBackendTest_LookupLarge_Test),
    pub delete: unsafe fn(*mut PageBackendTest_LookupLarge_Test),
    pub SetUp: unsafe fn(*mut PageBackendTest_LookupLarge_Test),
    pub TearDown: unsafe fn(*mut PageBackendTest_LookupLarge_Test),
    pub TestBody: unsafe fn(*mut PageBackendTest_LookupLarge_Test),
    pub Setup: unsafe fn(*mut PageBackendTest_LookupLarge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageBackendTest_LookupLarge_Test_VTABLE: rt::Const<(rt::VTable<PageBackendTest_LookupLarge_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageBackendTest_LookupLarge_Test_vtable {
            destroy: PageBackendTest_LookupLarge_Test::dtor,
            delete: |p0| unsafe {
                PageBackendTest_LookupLarge_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: PageBackendTest_LookupLarge_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PageBackendTest_LookupLarge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PageBackendTest_LookupLarge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, PageAllocator);
        PageAllocator::ctor(allocator);
        rt::local!(backend, PageBackend);
        PageBackend::ctor(
            backend,
            allocator as *mut crate::include::v8_platform::PageAllocator,
            allocator as *mut crate::include::v8_platform::PageAllocator,
        );
        let _backend = rt::guard(backend);
        let kSize: usize = 7934;
        let writeable_base = PageBackend::TryAllocateLargePageMemory(backend, kSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend.Lookup(writeable_base - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageBackend::Lookup(backend, writeable_base.sub(1)),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"writeable_base".as_ptr(),
                c"backend.Lookup(writeable_base)".as_ptr(),
                &raw const writeable_base,
                &PageBackend::Lookup(backend, writeable_base),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"writeable_base".as_ptr(),
                c"backend.Lookup(writeable_base + kSize - 1)".as_ptr(),
                &raw const writeable_base,
                &PageBackend::Lookup(backend, writeable_base.add(kSize).sub(1)),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        273,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static PageBackendTest_LookupLarge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageBackendTest_LookupLarge_Test_test_info_() {
    *PageBackendTest_LookupLarge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5785_95785);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageBackendTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LookupLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    266,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                266,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                266,
            ),
            __Cr_unique_ptr_5785_95785::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageBackendTest_LookupLarge_Test>>(TestFactoryImpl::<
                    PageBackendTest_LookupLarge_Test,
                >::internal_new_5a33b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendTest_LookupLarge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test_vtable {
    pub destroy: unsafe fn(*mut PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test),
    pub delete: unsafe fn(*mut PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test),
    pub SetUp: unsafe fn(*mut PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test),
    pub TearDown: unsafe fn(*mut PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test),
    pub TestBody: unsafe fn(*mut PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test),
    pub Setup: unsafe fn(
        *mut PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test_VTABLE: rt::Const<(
    rt::VTable<PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test_vtable {
        destroy: PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test::dtor,
        delete: |p0| unsafe {
            PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(allocator, PageAllocator);
        PageAllocator::ctor(allocator);
        let base: *mut u8 = {
            rt::local!(backend, PageBackend);
            PageBackend::ctor(
                backend,
                allocator as *mut crate::include::v8_platform::PageAllocator,
                allocator as *mut crate::include::v8_platform::PageAllocator,
            );
            let _backend = rt::guard(backend);
            PageBackend::TryAllocateNormalPageMemory(backend)
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"access(base[0])".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        283,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                access(base.add(0));
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        283,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
    }
}

pub static PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test_test_info_() {
    *PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bccd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageBackendDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DestructingBackendDestroysPageMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    276,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                276,
            ),
            unique_ptr_bccd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test>,
                >(TestFactoryImpl::<
                    PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test,
                >::internal_new_1fe5e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendDeathTest_DestructingBackendDestroysPageMemory_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
