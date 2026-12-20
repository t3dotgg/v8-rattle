// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-code-manager-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1cff_d1cff, make_unique_T_712, unique_ptr_0a91, unique_ptr_1ade, unique_ptr_57a1, unique_ptr_59fc,
    unique_ptr_726a, unique_ptr_9e85, unique_ptr_a486, unique_ptr_a6dd, unique_ptr_ad8a, unique_ptr_c4c2,
    unique_ptr_cc04, unique_ptr_cd11, unique_ptr_ed80,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_AddressRegion_518b};
use crate::lib::initializer_list::initializer_list;
use crate::lib::set::set_AddressRegion_StartAddressLess;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::address_region::AddressRegion;
use crate::src::wasm::wasm_code_manager::DisjointAllocationPool;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_DisjointAllocationPoolTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
pub struct DisjointAllocationPoolTest {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest),
    pub Setup: unsafe fn(*mut DisjointAllocationPoolTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_VTABLE: rt::Const<(rt::VTable<DisjointAllocationPoolTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DisjointAllocationPoolTest_vtable {
            destroy: DisjointAllocationPoolTest::dtor,
            delete: |p0| unsafe {
                DisjointAllocationPoolTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DisjointAllocationPoolTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DisjointAllocationPoolTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }

    pub unsafe fn CheckPool(
        this: *mut Self,
        mem: *const DisjointAllocationPool,
        expected_regions: initializer_list<AddressRegion>,
    ) {
        let regions = DisjointAllocationPool::regions(mem);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"regions.size()".as_ptr(),
                c"expected_regions.size()".as_ptr(),
                &set_AddressRegion_StartAddressLess::__Cr_size_const_35003(regions),
                &expected_regions.size(),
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
                        c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut iter = expected_regions.begin();
        let mut it = set_AddressRegion_StartAddressLess::__Cr_begin_const_c3da7::<
            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
        >(regions);
        let e = set_AddressRegion_StartAddressLess::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
        >(regions);
        while __Cr_op_ne_T_T_76893::<AddressRegion, __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(it, e) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_AddressRegion_AddressRegion(
                    &raw mut gtest_ar,
                    c"*it".as_ptr(),
                    c"*iter".as_ptr(),
                    __tree_const_iterator_AddressRegion_518b::__Cr_op_deref_const_5e1ef(&raw const it),
                    iter,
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
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            34,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            __tree_const_iterator_AddressRegion_518b::op_inc(&raw mut it);
            iter = iter.add(1);
        }
    }

    pub unsafe fn CheckRange(this: *mut Self, region1: AddressRegion, region2: AddressRegion) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_AddressRegion_AddressRegion(
                &raw mut gtest_ar,
                c"region1".as_ptr(),
                c"region2".as_ptr(),
                &raw const region1,
                &raw const region2,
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
                        c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    pub unsafe fn Make(ret: *mut DisjointAllocationPool, this: *mut Self, regions: initializer_list<AddressRegion>) {
        DisjointAllocationPool::ctor(ret);
        let _ret = rt::guard(ret);
        for region in rt::each(regions.begin(), regions.end()) {
            DisjointAllocationPool::Merge(ret, *region);
        }
        core::mem::forget(_ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_ConstructEmpty_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_ConstructEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_ConstructEmpty_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_ConstructEmpty_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_ConstructEmpty_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_ConstructEmpty_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_ConstructEmpty_Test),
    pub Setup:
        unsafe fn(*mut DisjointAllocationPoolTest_ConstructEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_ConstructEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_ConstructEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_ConstructEmpty_Test_vtable {
        destroy: DisjointAllocationPoolTest_ConstructEmpty_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_ConstructEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_ConstructEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_ConstructEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_ConstructEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPool::ctor(a);
        let _a = rt::guard(a);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DisjointAllocationPool::IsEmpty(a)),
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
                            __data_: c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.IsEmpty()".as_ptr(),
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
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion>::new(),
        );
        DisjointAllocationPool::Merge(a, AddressRegion::new_usize(1, 4));
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(1, 4)] as *const [AddressRegion; 1] as *const AddressRegion,
                __size_: 1,
            },
        );
    }
}

pub static DisjointAllocationPoolTest_ConstructEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_ConstructEmpty_Test_test_info_() {
    *DisjointAllocationPoolTest_ConstructEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1cff_d1cff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstructEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            GetTypeId_DisjointAllocationPoolTest(),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                52,
            ),
            __Cr_unique_ptr_1cff_d1cff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisjointAllocationPoolTest_ConstructEmpty_Test>>(
                    TestFactoryImpl::<DisjointAllocationPoolTest_ConstructEmpty_Test>::internal_new_2b273(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisjointAllocationPoolTest_ConstructEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_ConstructWithRange_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_ConstructWithRange_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_ConstructWithRange_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_ConstructWithRange_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_ConstructWithRange_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_ConstructWithRange_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_ConstructWithRange_Test),
    pub Setup:
        unsafe fn(*mut DisjointAllocationPoolTest_ConstructWithRange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_ConstructWithRange_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_ConstructWithRange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_ConstructWithRange_Test_vtable {
        destroy: DisjointAllocationPoolTest_ConstructWithRange_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_ConstructWithRange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_ConstructWithRange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_ConstructWithRange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_ConstructWithRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPool::ctor_AddressRegion(a, AddressRegion::new_usize(1, 4));
        let _a = rt::guard(a);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DisjointAllocationPool::IsEmpty(a)),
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
                            __data_: c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        62,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.IsEmpty()".as_ptr(),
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
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(1, 4)] as *const [AddressRegion; 1] as *const AddressRegion,
                __size_: 1,
            },
        );
    }
}

pub static DisjointAllocationPoolTest_ConstructWithRange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_ConstructWithRange_Test_test_info_() {
    *DisjointAllocationPoolTest_ConstructWithRange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_57a1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstructWithRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    60,
                );
                t_2.live()
            },
            GetTypeId_DisjointAllocationPoolTest(),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                60,
            ),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                60,
            ),
            unique_ptr_57a1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisjointAllocationPoolTest_ConstructWithRange_Test>>(
                    TestFactoryImpl::<DisjointAllocationPoolTest_ConstructWithRange_Test>::internal_new_e5bdf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisjointAllocationPoolTest_ConstructWithRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_SimpleExtract_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_SimpleExtract_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_SimpleExtract_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_SimpleExtract_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_SimpleExtract_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_SimpleExtract_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_SimpleExtract_Test),
    pub Setup: unsafe fn(*mut DisjointAllocationPoolTest_SimpleExtract_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_SimpleExtract_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_SimpleExtract_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_SimpleExtract_Test_vtable {
        destroy: DisjointAllocationPoolTest_SimpleExtract_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_SimpleExtract_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_SimpleExtract_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_SimpleExtract_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_SimpleExtract_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPoolTest::Make(
            a,
            this as *mut DisjointAllocationPoolTest,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(1, 4)] as *const [AddressRegion; 1] as *const AddressRegion,
                __size_: 1,
            },
        );
        let _a = rt::guard(a);
        let b = DisjointAllocationPool::Allocate(a, 2);
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(3, 2)] as *const [AddressRegion; 1] as *const AddressRegion,
                __size_: 1,
            },
        );
        DisjointAllocationPoolTest::CheckRange(
            this as *mut DisjointAllocationPoolTest,
            b,
            AddressRegion::new_usize(1, 2),
        );
        DisjointAllocationPool::Merge(a, b);
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(1, 4)] as *const [AddressRegion; 1] as *const AddressRegion,
                __size_: 1,
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"a.regions().size()".as_ptr(),
                c"uint32_t{1}".as_ptr(),
                &set_AddressRegion_StartAddressLess::__Cr_size_const_35003(DisjointAllocationPool::regions(a)),
                &1,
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
                        c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"a.regions().begin()->begin()".as_ptr(),
                c"uint32_t{1}".as_ptr(),
                &(*__tree_const_iterator_AddressRegion_518b::__Cr_op_arrow_const_8eb23(
                    &set_AddressRegion_StartAddressLess::__Cr_begin_const_c3da7::<
                        __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                    >(DisjointAllocationPool::regions(a)),
                ))
                .begin(),
                &1,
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
                        c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"a.regions().begin()->end()".as_ptr(),
                c"uint32_t{5}".as_ptr(),
                &(*__tree_const_iterator_AddressRegion_518b::__Cr_op_arrow_const_8eb23(
                    &set_AddressRegion_StartAddressLess::__Cr_begin_const_c3da7::<
                        __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                    >(DisjointAllocationPool::regions(a)),
                ))
                .end(),
                &5,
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
                        c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static DisjointAllocationPoolTest_SimpleExtract_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_SimpleExtract_Test_test_info_() {
    *DisjointAllocationPoolTest_SimpleExtract_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc04);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleExtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            GetTypeId_DisjointAllocationPoolTest(),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                66,
            ),
            unique_ptr_cc04::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisjointAllocationPoolTest_SimpleExtract_Test>>(
                    TestFactoryImpl::<DisjointAllocationPoolTest_SimpleExtract_Test>::internal_new_7dadf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisjointAllocationPoolTest_SimpleExtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_ExtractAll_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_ExtractAll_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_ExtractAll_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_ExtractAll_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_ExtractAll_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_ExtractAll_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_ExtractAll_Test),
    pub Setup: unsafe fn(*mut DisjointAllocationPoolTest_ExtractAll_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_ExtractAll_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_ExtractAll_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_ExtractAll_Test_vtable {
        destroy: DisjointAllocationPoolTest_ExtractAll_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_ExtractAll_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_ExtractAll_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_ExtractAll_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_ExtractAll_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPool::ctor_AddressRegion(a, AddressRegion::new_usize(1, 4));
        let _a = rt::guard(a);
        let b = DisjointAllocationPool::Allocate(a, 4);
        DisjointAllocationPoolTest::CheckRange(
            this as *mut DisjointAllocationPoolTest,
            b,
            AddressRegion::new_usize(1, 4),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DisjointAllocationPool::IsEmpty(a)),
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
                            __data_: c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        82,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.IsEmpty()".as_ptr(),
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
        DisjointAllocationPool::Merge(a, b);
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(1, 4)] as *const [AddressRegion; 1] as *const AddressRegion,
                __size_: 1,
            },
        );
    }
}

pub static DisjointAllocationPoolTest_ExtractAll_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_ExtractAll_Test_test_info_() {
    *DisjointAllocationPoolTest_ExtractAll_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c4c2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExtractAll".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            GetTypeId_DisjointAllocationPoolTest(),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                78,
            ),
            unique_ptr_c4c2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisjointAllocationPoolTest_ExtractAll_Test>>(
                    TestFactoryImpl::<DisjointAllocationPoolTest_ExtractAll_Test>::internal_new_d36f8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisjointAllocationPoolTest_ExtractAll_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_FailToExtract_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_FailToExtract_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_FailToExtract_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_FailToExtract_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_FailToExtract_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_FailToExtract_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_FailToExtract_Test),
    pub Setup: unsafe fn(*mut DisjointAllocationPoolTest_FailToExtract_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_FailToExtract_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_FailToExtract_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_FailToExtract_Test_vtable {
        destroy: DisjointAllocationPoolTest_FailToExtract_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_FailToExtract_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_FailToExtract_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_FailToExtract_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_FailToExtract_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPoolTest::Make(
            a,
            this as *mut DisjointAllocationPoolTest,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(1, 4)] as *const [AddressRegion; 1] as *const AddressRegion,
                __size_: 1,
            },
        );
        let _a = rt::guard(a);
        let b = DisjointAllocationPool::Allocate(a, 5);
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(1, 4)] as *const [AddressRegion; 1] as *const AddressRegion,
                __size_: 1,
            },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(b.is_empty()),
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
                            __data_: c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"b.is_empty()".as_ptr(),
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
    }
}

pub static DisjointAllocationPoolTest_FailToExtract_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_FailToExtract_Test_test_info_() {
    *DisjointAllocationPoolTest_FailToExtract_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a91);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FailToExtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    87,
                );
                t_2.live()
            },
            GetTypeId_DisjointAllocationPoolTest(),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                87,
            ),
            unique_ptr_0a91::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisjointAllocationPoolTest_FailToExtract_Test>>(
                    TestFactoryImpl::<DisjointAllocationPoolTest_FailToExtract_Test>::internal_new_9866e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisjointAllocationPoolTest_FailToExtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_FailToExtractExact_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_FailToExtractExact_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_FailToExtractExact_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_FailToExtractExact_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_FailToExtractExact_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_FailToExtractExact_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_FailToExtractExact_Test),
    pub Setup:
        unsafe fn(*mut DisjointAllocationPoolTest_FailToExtractExact_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_FailToExtractExact_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_FailToExtractExact_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_FailToExtractExact_Test_vtable {
        destroy: DisjointAllocationPoolTest_FailToExtractExact_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_FailToExtractExact_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_FailToExtractExact_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_FailToExtractExact_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_FailToExtractExact_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPoolTest::Make(
            a,
            this as *mut DisjointAllocationPoolTest,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(1, 4), AddressRegion::new_usize(10, 4)]
                    as *const [AddressRegion; 2] as *const AddressRegion,
                __size_: 2,
            },
        );
        let _a = rt::guard(a);
        let b = DisjointAllocationPool::Allocate(a, 5);
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(1, 4), AddressRegion::new_usize(10, 4)]
                    as *const [AddressRegion; 2] as *const AddressRegion,
                __size_: 2,
            },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(b.is_empty()),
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
                            __data_: c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        98,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"b.is_empty()".as_ptr(),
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
    }
}

pub static DisjointAllocationPoolTest_FailToExtractExact_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_FailToExtractExact_Test_test_info_() {
    *DisjointAllocationPoolTest_FailToExtractExact_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_59fc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FailToExtractExact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            GetTypeId_DisjointAllocationPoolTest(),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                94,
            ),
            unique_ptr_59fc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisjointAllocationPoolTest_FailToExtractExact_Test>>(
                    TestFactoryImpl::<DisjointAllocationPoolTest_FailToExtractExact_Test>::internal_new_5a4b2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisjointAllocationPoolTest_FailToExtractExact_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_ExtractExact_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_ExtractExact_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_ExtractExact_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_ExtractExact_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_ExtractExact_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_ExtractExact_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_ExtractExact_Test),
    pub Setup: unsafe fn(*mut DisjointAllocationPoolTest_ExtractExact_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_ExtractExact_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_ExtractExact_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_ExtractExact_Test_vtable {
        destroy: DisjointAllocationPoolTest_ExtractExact_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_ExtractExact_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_ExtractExact_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_ExtractExact_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_ExtractExact_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPoolTest::Make(
            a,
            this as *mut DisjointAllocationPoolTest,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(1, 4), AddressRegion::new_usize(10, 5)]
                    as *const [AddressRegion; 2] as *const AddressRegion,
                __size_: 2,
            },
        );
        let _a = rt::guard(a);
        let b = DisjointAllocationPool::Allocate(a, 5);
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(1, 4)] as *const [AddressRegion; 1] as *const AddressRegion,
                __size_: 1,
            },
        );
        DisjointAllocationPoolTest::CheckRange(
            this as *mut DisjointAllocationPoolTest,
            b,
            AddressRegion::new_usize(10, 5),
        );
    }
}

pub static DisjointAllocationPoolTest_ExtractExact_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_ExtractExact_Test_test_info_() {
    *DisjointAllocationPoolTest_ExtractExact_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a486);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExtractExact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTypeId_DisjointAllocationPoolTest(),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_a486::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisjointAllocationPoolTest_ExtractExact_Test>>(
                    TestFactoryImpl::<DisjointAllocationPoolTest_ExtractExact_Test>::internal_new_9d14c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisjointAllocationPoolTest_ExtractExact_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_Merging_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_Merging_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_Merging_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_Merging_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_Merging_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_Merging_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_Merging_Test),
    pub Setup: unsafe fn(*mut DisjointAllocationPoolTest_Merging_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_Merging_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_Merging_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_Merging_Test_vtable {
        destroy: DisjointAllocationPoolTest_Merging_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_Merging_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_Merging_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_Merging_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_Merging_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPoolTest::Make(
            a,
            this as *mut DisjointAllocationPoolTest,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(10, 5), AddressRegion::new_usize(20, 5)]
                    as *const [AddressRegion; 2] as *const AddressRegion,
                __size_: 2,
            },
        );
        let _a = rt::guard(a);
        DisjointAllocationPool::Merge(a, AddressRegion::new_usize(15, 5));
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(10, 15)] as *const [AddressRegion; 1] as *const AddressRegion,
                __size_: 1,
            },
        );
    }
}

pub static DisjointAllocationPoolTest_Merging_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_Merging_Test_test_info_() {
    *DisjointAllocationPoolTest_Merging_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_1ade);
            <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Merging".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        108,
                    );
                    t_2.live()
                },
                GetTypeId_DisjointAllocationPoolTest(),
                SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                    108,
                ),
                SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                    108,
                ),
                unique_ptr_1ade::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisjointAllocationPoolTest_Merging_Test>>(
                        TestFactoryImpl::<DisjointAllocationPoolTest_Merging_Test>::internal_new_2ee46(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DisjointAllocationPoolTest_Merging_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_MergingFirst_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_MergingFirst_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_MergingFirst_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_MergingFirst_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_MergingFirst_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_MergingFirst_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_MergingFirst_Test),
    pub Setup: unsafe fn(*mut DisjointAllocationPoolTest_MergingFirst_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_MergingFirst_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_MergingFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_MergingFirst_Test_vtable {
        destroy: DisjointAllocationPoolTest_MergingFirst_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_MergingFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_MergingFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_MergingFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_MergingFirst_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPoolTest::Make(
            a,
            this as *mut DisjointAllocationPoolTest,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(10, 5), AddressRegion::new_usize(20, 5)]
                    as *const [AddressRegion; 2] as *const AddressRegion,
                __size_: 2,
            },
        );
        let _a = rt::guard(a);
        DisjointAllocationPool::Merge(a, AddressRegion::new_usize(5, 5));
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(5, 10), AddressRegion::new_usize(20, 5)]
                    as *const [AddressRegion; 2] as *const AddressRegion,
                __size_: 2,
            },
        );
    }
}

pub static DisjointAllocationPoolTest_MergingFirst_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_MergingFirst_Test_test_info_() {
    *DisjointAllocationPoolTest_MergingFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a6dd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergingFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            GetTypeId_DisjointAllocationPoolTest(),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                114,
            ),
            unique_ptr_a6dd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisjointAllocationPoolTest_MergingFirst_Test>>(
                    TestFactoryImpl::<DisjointAllocationPoolTest_MergingFirst_Test>::internal_new_ea9f0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisjointAllocationPoolTest_MergingFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_MergingAbove_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_MergingAbove_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_MergingAbove_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_MergingAbove_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_MergingAbove_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_MergingAbove_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_MergingAbove_Test),
    pub Setup: unsafe fn(*mut DisjointAllocationPoolTest_MergingAbove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_MergingAbove_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_MergingAbove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_MergingAbove_Test_vtable {
        destroy: DisjointAllocationPoolTest_MergingAbove_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_MergingAbove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_MergingAbove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_MergingAbove_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_MergingAbove_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPoolTest::Make(
            a,
            this as *mut DisjointAllocationPoolTest,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(10, 5), AddressRegion::new_usize(25, 5)]
                    as *const [AddressRegion; 2] as *const AddressRegion,
                __size_: 2,
            },
        );
        let _a = rt::guard(a);
        DisjointAllocationPool::Merge(a, AddressRegion::new_usize(20, 5));
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(10, 5), AddressRegion::new_usize(20, 10)]
                    as *const [AddressRegion; 2] as *const AddressRegion,
                __size_: 2,
            },
        );
    }
}

pub static DisjointAllocationPoolTest_MergingAbove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_MergingAbove_Test_test_info_() {
    *DisjointAllocationPoolTest_MergingAbove_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad8a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergingAbove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    120,
                );
                t_2.live()
            },
            GetTypeId_DisjointAllocationPoolTest(),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                120,
            ),
            unique_ptr_ad8a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisjointAllocationPoolTest_MergingAbove_Test>>(
                    TestFactoryImpl::<DisjointAllocationPoolTest_MergingAbove_Test>::internal_new_0d23d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisjointAllocationPoolTest_MergingAbove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_MergingMore_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_MergingMore_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_MergingMore_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_MergingMore_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_MergingMore_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_MergingMore_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_MergingMore_Test),
    pub Setup: unsafe fn(*mut DisjointAllocationPoolTest_MergingMore_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_MergingMore_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_MergingMore_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_MergingMore_Test_vtable {
        destroy: DisjointAllocationPoolTest_MergingMore_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_MergingMore_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_MergingMore_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_MergingMore_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_MergingMore_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPoolTest::Make(
            a,
            this as *mut DisjointAllocationPoolTest,
            initializer_list::<AddressRegion> {
                __begin_: &[
                    AddressRegion::new_usize(10, 5),
                    AddressRegion::new_usize(20, 5),
                    AddressRegion::new_usize(30, 5),
                ] as *const [AddressRegion; 3] as *const AddressRegion,
                __size_: 3,
            },
        );
        let _a = rt::guard(a);
        DisjointAllocationPool::Merge(a, AddressRegion::new_usize(15, 5));
        DisjointAllocationPool::Merge(a, AddressRegion::new_usize(25, 5));
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(10, 25)] as *const [AddressRegion; 1] as *const AddressRegion,
                __size_: 1,
            },
        );
    }
}

pub static DisjointAllocationPoolTest_MergingMore_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_MergingMore_Test_test_info_() {
    *DisjointAllocationPoolTest_MergingMore_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_726a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergingMore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            GetTypeId_DisjointAllocationPoolTest(),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                126,
            ),
            unique_ptr_726a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisjointAllocationPoolTest_MergingMore_Test>>(
                    TestFactoryImpl::<DisjointAllocationPoolTest_MergingMore_Test>::internal_new_96a54(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisjointAllocationPoolTest_MergingMore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_MergingSkip_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_MergingSkip_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkip_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkip_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkip_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkip_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkip_Test),
    pub Setup: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkip_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_MergingSkip_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_MergingSkip_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_MergingSkip_Test_vtable {
        destroy: DisjointAllocationPoolTest_MergingSkip_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_MergingSkip_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_MergingSkip_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_MergingSkip_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_MergingSkip_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPoolTest::Make(
            a,
            this as *mut DisjointAllocationPoolTest,
            initializer_list::<AddressRegion> {
                __begin_: &[
                    AddressRegion::new_usize(10, 5),
                    AddressRegion::new_usize(20, 5),
                    AddressRegion::new_usize(30, 5),
                ] as *const [AddressRegion; 3] as *const AddressRegion,
                __size_: 3,
            },
        );
        let _a = rt::guard(a);
        DisjointAllocationPool::Merge(a, AddressRegion::new_usize(25, 5));
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(10, 5), AddressRegion::new_usize(20, 15)]
                    as *const [AddressRegion; 2] as *const AddressRegion,
                __size_: 2,
            },
        );
    }
}

pub static DisjointAllocationPoolTest_MergingSkip_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_MergingSkip_Test_test_info_() {
    *DisjointAllocationPoolTest_MergingSkip_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cd11);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergingSkip".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    133,
                );
                t_2.live()
            },
            GetTypeId_DisjointAllocationPoolTest(),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                133,
            ),
            unique_ptr_cd11::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisjointAllocationPoolTest_MergingSkip_Test>>(
                    TestFactoryImpl::<DisjointAllocationPoolTest_MergingSkip_Test>::internal_new_37abc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisjointAllocationPoolTest_MergingSkip_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_MergingSkipLargerSrc_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_MergingSkipLargerSrc_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkipLargerSrc_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkipLargerSrc_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkipLargerSrc_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkipLargerSrc_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkipLargerSrc_Test),
    pub Setup:
        unsafe fn(*mut DisjointAllocationPoolTest_MergingSkipLargerSrc_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_MergingSkipLargerSrc_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_MergingSkipLargerSrc_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_MergingSkipLargerSrc_Test_vtable {
        destroy: DisjointAllocationPoolTest_MergingSkipLargerSrc_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_MergingSkipLargerSrc_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_MergingSkipLargerSrc_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_MergingSkipLargerSrc_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_MergingSkipLargerSrc_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPoolTest::Make(
            a,
            this as *mut DisjointAllocationPoolTest,
            initializer_list::<AddressRegion> {
                __begin_: &[
                    AddressRegion::new_usize(10, 5),
                    AddressRegion::new_usize(20, 5),
                    AddressRegion::new_usize(30, 5),
                ] as *const [AddressRegion; 3] as *const AddressRegion,
                __size_: 3,
            },
        );
        let _a = rt::guard(a);
        DisjointAllocationPool::Merge(a, AddressRegion::new_usize(25, 5));
        DisjointAllocationPool::Merge(a, AddressRegion::new_usize(35, 5));
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[AddressRegion::new_usize(10, 5), AddressRegion::new_usize(20, 20)]
                    as *const [AddressRegion; 2] as *const AddressRegion,
                __size_: 2,
            },
        );
    }
}

pub static DisjointAllocationPoolTest_MergingSkipLargerSrc_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_MergingSkipLargerSrc_Test_test_info_() {
    *DisjointAllocationPoolTest_MergingSkipLargerSrc_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e85);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergingSkipLargerSrc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    139,
                );
                t_2.live()
            },
            GetTypeId_DisjointAllocationPoolTest(),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                139,
            ),
            unique_ptr_9e85::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisjointAllocationPoolTest_MergingSkipLargerSrc_Test>>(
                    TestFactoryImpl::<DisjointAllocationPoolTest_MergingSkipLargerSrc_Test>::internal_new_63748(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisjointAllocationPoolTest_MergingSkipLargerSrc_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test {
    pub base: DisjointAllocationPoolTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test_vtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test),
    pub SetUp: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test),
    pub TearDown: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test),
    pub TestBody: unsafe fn(*mut DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test),
    pub Setup: unsafe fn(
        *mut DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test_vtable {
        destroy: DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test::dtor,
        delete: |p0| unsafe {
            DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DisjointAllocationPoolTest::ctor(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr =
            &raw const DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, DisjointAllocationPool);
        DisjointAllocationPoolTest::Make(
            a,
            this as *mut DisjointAllocationPoolTest,
            initializer_list::<AddressRegion> {
                __begin_: &[
                    AddressRegion::new_usize(10, 5),
                    AddressRegion::new_usize(20, 5),
                    AddressRegion::new_usize(30, 5),
                ] as *const [AddressRegion; 3] as *const AddressRegion,
                __size_: 3,
            },
        );
        let _a = rt::guard(a);
        DisjointAllocationPool::Merge(a, AddressRegion::new_usize(25, 5));
        DisjointAllocationPool::Merge(a, AddressRegion::new_usize(36, 4));
        DisjointAllocationPoolTest::CheckPool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion> {
                __begin_: &[
                    AddressRegion::new_usize(10, 5),
                    AddressRegion::new_usize(20, 15),
                    AddressRegion::new_usize(36, 4),
                ] as *const [AddressRegion; 3] as *const AddressRegion,
                __size_: 3,
            },
        );
    }
}

pub static DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test_test_info_() {
    *DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed80);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergingSkipLargerSrcWithGap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    146,
                );
                t_2.live()
            },
            GetTypeId_DisjointAllocationPoolTest(),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                146,
            ),
            SuiteApiResolver::<DisjointAllocationPoolTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                146,
            ),
            unique_ptr_ed80::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test>,
                >(TestFactoryImpl::<
                    DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test,
                >::internal_new_af60f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisjointAllocationPoolTest_MergingSkipLargerSrcWithGap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DisjointAllocationPoolTest::dtor(this as *mut DisjointAllocationPoolTest); }
}
