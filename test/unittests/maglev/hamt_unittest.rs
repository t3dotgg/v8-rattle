// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/hamt-unittest.cc

use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1372_81372, __Cr_unique_ptr_52e1_352e1, __Cr_unique_ptr_8ff9_ad49b8fdc2c58ff9,
    __Cr_unique_ptr_b034_cb034, __Cr_unique_ptr_f0ae_ef0ae, make_unique_T_712, unique_ptr_0c46, unique_ptr_0e0b,
    unique_ptr_2960, unique_ptr_2c32, unique_ptr_36a2, unique_ptr_3abe, unique_ptr_5784, unique_ptr_6ac2,
    unique_ptr_7472, unique_ptr_8a3b, unique_ptr_a202, unique_ptr_b3a9, unique_ptr_b6b8, unique_ptr_d78a,
    unique_ptr_efc5, unique_ptr_f4de, unique_ptr_f62f,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__tree_iterator_730f, __tree_node___value_type_i32_i32_void_ptr};
use crate::lib::__utility::pair::pair;
use crate::lib::initializer_list::initializer_list_pair_const_i32_i32;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_i32_i32};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::maglev::hamt::{HAMT, HAMT_Iterator_, kLeaf};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperLT_usize_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_HAMTMismatchedShapesTest, GetTypeId_HAMTTest,
};
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b,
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
pub struct HAMTTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_vtable {
    pub destroy: unsafe fn(*mut HAMTTest),
    pub delete: unsafe fn(*mut HAMTTest),
    pub SetUp: unsafe fn(*mut HAMTTest),
    pub TearDown: unsafe fn(*mut HAMTTest),
    pub TestBody: unsafe fn(*mut HAMTTest),
    pub Setup: unsafe fn(*mut HAMTTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_VTABLE: rt::Const<(rt::VTable<HAMTTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_vtable {
        destroy: HAMTTest::dtor,
        delete: |p0| unsafe {
            HAMTTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const HAMTTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    /// Helper to collect all items into a std::map for easy verification
    #[inline]
    pub unsafe fn ToMap(ret: *mut map_i32_i32, this: *mut Self, hamt: *const HAMT<i32, i32>) {
        map_i32_i32::ctor(ret);
        let _result = rt::guard(ret);
        {
            let mut it = rt::room!(HAMT_Iterator_<i32, i32>);
            HAMT::<i32, i32>::begin(&raw mut it, *hamt);
            let _it = rt::guard(&raw mut it);
            while {
                rt::temp!(t_1, HAMT_Iterator_<i32, i32>);
                HAMT::<i32, i32>::end(t_1.p(), *hamt);
                HAMT_Iterator_::<i32, i32>::op_ne(&raw const it, t_1.live())
            } {
                let pair = HAMT_Iterator_::<i32, i32>::op_deref(&raw const it);
                *map_i32_i32::__Cr_op_index_i32_ref_5e3bc(ret, &raw const pair.first) = pair.second;
                HAMT_Iterator_::<i32, i32>::op_inc(&raw mut it);
            }
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn InsertWithHash(
        this: *mut Self,
        hamt: *mut HAMT<i32, i32>,
        key: i32,
        value: i32,
        hash: usize,
    ) -> HAMT<i32, i32> {
        HAMT::<i32, i32>::new_Node(HAMT::<i32, i32>::InsertRec(
            hamt,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            (*hamt).root_,
            &raw const key,
            &raw const value,
            hash,
            0,
        ))
    }

    #[inline]
    pub unsafe fn FindWithHash(this: *const Self, hamt: HAMT<i32, i32>, key: i32, hash: usize) -> *const i32 {
        hamt.FindHelper(hamt.root_, &raw const key, hash, 0)
    }

    #[inline]
    pub unsafe fn SameRoot(this: *const Self, a: HAMT<i32, i32>, b: HAMT<i32, i32>) -> bool { a.root_.op_eq(b.root_) }

    #[inline]
    pub unsafe fn IsLeafRoot(this: *const Self, a: HAMT<i32, i32>) -> bool {
        !a.root_.IsNull() && a.root_.type_() == kLeaf
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_EmptyState_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_EmptyState_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_EmptyState_Test),
    pub delete: unsafe fn(*mut HAMTTest_EmptyState_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_EmptyState_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_EmptyState_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_EmptyState_Test),
    pub Setup: unsafe fn(*mut HAMTTest_EmptyState_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_EmptyState_Test_VTABLE: rt::Const<(rt::VTable<HAMTTest_EmptyState_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HAMTTest_EmptyState_Test_vtable {
            destroy: HAMTTest_EmptyState_Test::dtor,
            delete: |p0| unsafe {
                HAMTTest_EmptyState_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HAMTTest_EmptyState_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HAMTTest_EmptyState_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) = &raw const HAMTTest_EmptyState_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let hamt = HAMT::<i32, i32>::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1, HAMT_Iterator_<i32, i32>);
                rt::temp!(t_2, HAMT_Iterator_<i32, i32>);
                EqHelper::internal_Compare_Iterator__Iterator__i8_ptr_i8_ptr_Iterator__ref_Iterator__ref_1415_eb0cf(
                    &raw mut gtest_ar,
                    c"hamt.begin()".as_ptr(),
                    c"hamt.end()".as_ptr(),
                    {
                        HAMT::<i32, i32>::begin(t_1.p(), hamt);
                        t_1.live()
                    },
                    {
                        HAMT::<i32, i32>::end(t_2.p(), hamt);
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd::<i32>(
                &raw mut gtest_ar,
                c"hamt.find(100)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const hamt, &100),
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static HAMTTest_EmptyState_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_EmptyState_Test_test_info_() {
    *HAMTTest_EmptyState_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8a3b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyState".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                47,
            ),
            unique_ptr_8a3b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_EmptyState_Test>>(TestFactoryImpl::<
                    HAMTTest_EmptyState_Test,
                >::internal_new_31d82(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_EmptyState_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_BasicInsertAndFind_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_BasicInsertAndFind_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_BasicInsertAndFind_Test),
    pub delete: unsafe fn(*mut HAMTTest_BasicInsertAndFind_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_BasicInsertAndFind_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_BasicInsertAndFind_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_BasicInsertAndFind_Test),
    pub Setup: unsafe fn(*mut HAMTTest_BasicInsertAndFind_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_BasicInsertAndFind_Test_VTABLE: rt::Const<(rt::VTable<HAMTTest_BasicInsertAndFind_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HAMTTest_BasicInsertAndFind_Test_vtable {
            destroy: HAMTTest_BasicInsertAndFind_Test::dtor,
            delete: |p0| unsafe {
                HAMTTest_BasicInsertAndFind_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HAMTTest_BasicInsertAndFind_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HAMTTest_BasicInsertAndFind_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_BasicInsertAndFind_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h0 = HAMT::<i32, i32>::new();
        // Insert first element
        let h1 = HAMT::<i32, i32>::insert(
            &raw const h0,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            100,
        );
        // Verify h1 has it
        let val = HAMT::<i32, i32>::find(&raw const h1, &1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<i32>(
                &raw mut gtest_ar,
                c"val".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const val,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"*val".as_ptr(), c"100".as_ptr(), val, &100);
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Verify h0 is still empty (Persistence/Immutability)
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd::<i32>(
                &raw mut gtest_ar,
                c"h0.find(1)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const h0, &1),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // Insert second element
        let h2 = HAMT::<i32, i32>::insert(
            &raw const h1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            2,
            200,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*h2.find(1)".as_ptr(),
                c"100".as_ptr(),
                HAMT::<i32, i32>::find(&raw const h2, &1),
                &100,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*h2.find(2)".as_ptr(),
                c"200".as_ptr(),
                HAMT::<i32, i32>::find(&raw const h2, &2),
                &200,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // Verify h1 didn't change
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd::<i32>(
                &raw mut gtest_ar,
                c"h1.find(2)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const h1, &2),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static HAMTTest_BasicInsertAndFind_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_BasicInsertAndFind_Test_test_info_() {
    *HAMTTest_BasicInsertAndFind_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5784);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BasicInsertAndFind".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                54,
            ),
            unique_ptr_5784::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_BasicInsertAndFind_Test>>(TestFactoryImpl::<
                    HAMTTest_BasicInsertAndFind_Test,
                >::internal_new_33705(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_BasicInsertAndFind_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_OverwriteValues_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_OverwriteValues_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_OverwriteValues_Test),
    pub delete: unsafe fn(*mut HAMTTest_OverwriteValues_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_OverwriteValues_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_OverwriteValues_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_OverwriteValues_Test),
    pub Setup: unsafe fn(*mut HAMTTest_OverwriteValues_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_OverwriteValues_Test_VTABLE: rt::Const<(rt::VTable<HAMTTest_OverwriteValues_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HAMTTest_OverwriteValues_Test_vtable {
            destroy: HAMTTest_OverwriteValues_Test::dtor,
            delete: |p0| unsafe {
                HAMTTest_OverwriteValues_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HAMTTest_OverwriteValues_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HAMTTest_OverwriteValues_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_OverwriteValues_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h0 = HAMT::<i32, i32>::new();
        h0 = HAMT::<i32, i32>::insert(
            &raw const h0,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            42,
            100,
        );
        // Overwrite key 42 with 999
        let h1 = HAMT::<i32, i32>::insert(
            &raw const h0,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            42,
            999,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*h0.find(42)".as_ptr(),
                c"100".as_ptr(),
                HAMT::<i32, i32>::find(&raw const h0, &42),
                &100,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*h1.find(42)".as_ptr(),
                c"999".as_ptr(),
                HAMT::<i32, i32>::find(&raw const h1, &42),
                &999,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static HAMTTest_OverwriteValues_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_OverwriteValues_Test_test_info_() {
    *HAMTTest_OverwriteValues_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8ff9_ad49b8fdc2c58ff9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OverwriteValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                78,
            ),
            __Cr_unique_ptr_8ff9_ad49b8fdc2c58ff9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_OverwriteValues_Test>>(TestFactoryImpl::<
                    HAMTTest_OverwriteValues_Test,
                >::internal_new_0afe4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_OverwriteValues_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_LargeInsertionToTriggerBranching_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_LargeInsertionToTriggerBranching_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_LargeInsertionToTriggerBranching_Test),
    pub delete: unsafe fn(*mut HAMTTest_LargeInsertionToTriggerBranching_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_LargeInsertionToTriggerBranching_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_LargeInsertionToTriggerBranching_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_LargeInsertionToTriggerBranching_Test),
    pub Setup:
        unsafe fn(*mut HAMTTest_LargeInsertionToTriggerBranching_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_LargeInsertionToTriggerBranching_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTTest_LargeInsertionToTriggerBranching_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_LargeInsertionToTriggerBranching_Test_vtable {
        destroy: HAMTTest_LargeInsertionToTriggerBranching_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_LargeInsertionToTriggerBranching_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_LargeInsertionToTriggerBranching_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_LargeInsertionToTriggerBranching_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_LargeInsertionToTriggerBranching_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Insert enough items to force creation of Branch nodes and multiple levels.
        // The 5-bit window means 32 items could potentially fill one node,
        // so we go higher to force depth.
        let mut hamt = HAMT::<i32, i32>::new();
        rt::local!(expected, map_i32_i32);
        map_i32_i32::ctor(expected);
        let _expected = rt::guard(expected);
        let mut i: i32 = 0;
        while i < 1000 {
            hamt = HAMT::<i32, i32>::insert(
                &raw const hamt,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                i,
                i.wrapping_mul(2),
            );
            *map_i32_i32::__Cr_op_index_i32_ref_5e3bc(expected, &raw const i) = i.wrapping_mul(2);
            i = i.wrapping_add(1);
        }
        // Verify all items are present
        let mut begin_1 = map_i32_i32::begin::<__tree_node___value_type_i32_i32_void_ptr>(expected);
        let end_1 = map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(expected);
        while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(begin_1, end_1) {
            let kv = __map_iterator::<__tree_iterator_730f>::__Cr_op_deref_const_a5d6b(&raw const begin_1)
                as *const pair<i32, i32>;
            let val = HAMT::<i32, i32>::find(&raw const hamt, &raw const (*kv).first);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<i32>(
                    &raw mut gtest_ar,
                    c"val".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const val,
                    &std::ptr::null_mut::<rt::c_void>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = Message::op_shl_i32(
                            Message::op_shl_i8_array_ref::<20>(
                                t_1.live(),
                                c"Failed to find key ".as_ptr() as *const [i8; 20],
                            ),
                            (*kv).first,
                        ) as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            104,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"*val".as_ptr(),
                    c"kv.second".as_ptr(),
                    val,
                    &raw const (*kv).second,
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
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            105,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut begin_1);
        }
        // Verify Iterator covers everything
        let mut actual = rt::room!(map_i32_i32);
        HAMTTest::ToMap(&raw mut actual, this as *mut HAMTTest, &raw const hamt);
        let _actual = rt::guard(&raw mut actual);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_map_i32_i32_map_i32_i32(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"actual".as_ptr(),
                expected,
                &raw const actual,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static HAMTTest_LargeInsertionToTriggerBranching_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_LargeInsertionToTriggerBranching_Test_test_info_() {
    *HAMTTest_LargeInsertionToTriggerBranching_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a202);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargeInsertionToTriggerBranching".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                89,
            ),
            unique_ptr_a202::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_LargeInsertionToTriggerBranching_Test>>(
                    TestFactoryImpl::<HAMTTest_LargeInsertionToTriggerBranching_Test>::internal_new_40289(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_LargeInsertionToTriggerBranching_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_ForceHashCollision_Chaining_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_ForceHashCollision_Chaining_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_ForceHashCollision_Chaining_Test),
    pub delete: unsafe fn(*mut HAMTTest_ForceHashCollision_Chaining_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_ForceHashCollision_Chaining_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_ForceHashCollision_Chaining_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_ForceHashCollision_Chaining_Test),
    pub Setup: unsafe fn(*mut HAMTTest_ForceHashCollision_Chaining_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_ForceHashCollision_Chaining_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTTest_ForceHashCollision_Chaining_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_ForceHashCollision_Chaining_Test_vtable {
        destroy: HAMTTest_ForceHashCollision_Chaining_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_ForceHashCollision_Chaining_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_ForceHashCollision_Chaining_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_ForceHashCollision_Chaining_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_ForceHashCollision_Chaining_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Scenario: Two different keys have the EXACT same hash.
        // Expectation: They should live in the same Leaf node via the 'next' pointer.
        // We don't have access to internal Node pointers easily, but we verify
        // that both keys are retrievable despite the collision.

        let mut hamt = HAMT::<i32, i32>::new();
        let kFixedHash: usize = 0xDEADBEEF;
        // Insert Key 1
        hamt = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hamt, 1, 10, kFixedHash);
        // Insert Key 2 with SAME hash
        hamt = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hamt, 2, 20, kFixedHash);
        // Verify both exist
        let v1 = HAMTTest::FindWithHash(this as *const HAMTTest, hamt, 1, kFixedHash);
        let v2 = HAMTTest::FindWithHash(this as *const HAMTTest, hamt, 2, kFixedHash);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<i32>(
                &raw mut gtest_ar,
                c"v1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const v1,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<i32>(
                &raw mut gtest_ar,
                c"v2".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const v2,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"*v1".as_ptr(), c"10".as_ptr(), v1, &10);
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"*v2".as_ptr(), c"20".as_ptr(), v2, &20);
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Verify non-existent key with same hash returns null
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(hamt, 3, kFixedHash)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::FindWithHash(this as *const HAMTTest, hamt, 3, kFixedHash),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static HAMTTest_ForceHashCollision_Chaining_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_ForceHashCollision_Chaining_Test_test_info_() {
    *HAMTTest_ForceHashCollision_Chaining_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_36a2);
            <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ForceHashCollision_Chaining".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        113,
                    );
                    t_2.live()
                },
                GetTypeId_HAMTTest(),
                SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                    113,
                ),
                SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                    113,
                ),
                unique_ptr_36a2::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_ForceHashCollision_Chaining_Test>>(
                        TestFactoryImpl::<HAMTTest_ForceHashCollision_Chaining_Test>::internal_new_7e6a6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HAMTTest_ForceHashCollision_Chaining_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_ForceHashCollision_BranchSplit_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_ForceHashCollision_BranchSplit_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_ForceHashCollision_BranchSplit_Test),
    pub delete: unsafe fn(*mut HAMTTest_ForceHashCollision_BranchSplit_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_ForceHashCollision_BranchSplit_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_ForceHashCollision_BranchSplit_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_ForceHashCollision_BranchSplit_Test),
    pub Setup: unsafe fn(*mut HAMTTest_ForceHashCollision_BranchSplit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_ForceHashCollision_BranchSplit_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTTest_ForceHashCollision_BranchSplit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_ForceHashCollision_BranchSplit_Test_vtable {
        destroy: HAMTTest_ForceHashCollision_BranchSplit_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_ForceHashCollision_BranchSplit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_ForceHashCollision_BranchSplit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_ForceHashCollision_BranchSplit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_ForceHashCollision_BranchSplit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Scenario: Two keys collide on the first 5 bits (Level 0),
        // but differ on the next 5 bits (Level 1).
        // Expectation: The HAMT should grow a new Branch node at Level 1.

        let mut hamt = HAMT::<i32, i32>::new();
        // Hash A: ...00000 00000 (0)
        let hashA: usize = 0;
        // Hash B: ...00001 00000 (32)
        // Level 0 (bits 0-4): 0 (Same as hashA -> Collision)
        // Level 1 (bits 5-9): 1 (Different -> Split)
        let hashB = (1i32 << 5) as usize;
        hamt = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hamt, 1, 10, hashA);
        hamt = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hamt, 2, 20, hashB);
        // Both should be found
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*FindWithHash(hamt, 1, hashA)".as_ptr(),
                c"10".as_ptr(),
                HAMTTest::FindWithHash(this as *const HAMTTest, hamt, 1, hashA),
                &10,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*FindWithHash(hamt, 2, hashB)".as_ptr(),
                c"20".as_ptr(),
                HAMTTest::FindWithHash(this as *const HAMTTest, hamt, 2, hashB),
                &20,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static HAMTTest_ForceHashCollision_BranchSplit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_ForceHashCollision_BranchSplit_Test_test_info_() {
    *HAMTTest_ForceHashCollision_BranchSplit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6ac2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ForceHashCollision_BranchSplit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                141,
            ),
            unique_ptr_6ac2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_ForceHashCollision_BranchSplit_Test>>(
                    TestFactoryImpl::<HAMTTest_ForceHashCollision_BranchSplit_Test>::internal_new_0458a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_ForceHashCollision_BranchSplit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_ForceHashCollision_DeepRecursion_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_ForceHashCollision_DeepRecursion_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_ForceHashCollision_DeepRecursion_Test),
    pub delete: unsafe fn(*mut HAMTTest_ForceHashCollision_DeepRecursion_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_ForceHashCollision_DeepRecursion_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_ForceHashCollision_DeepRecursion_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_ForceHashCollision_DeepRecursion_Test),
    pub Setup:
        unsafe fn(*mut HAMTTest_ForceHashCollision_DeepRecursion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_ForceHashCollision_DeepRecursion_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTTest_ForceHashCollision_DeepRecursion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_ForceHashCollision_DeepRecursion_Test_vtable {
        destroy: HAMTTest_ForceHashCollision_DeepRecursion_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_ForceHashCollision_DeepRecursion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_ForceHashCollision_DeepRecursion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_ForceHashCollision_DeepRecursion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_ForceHashCollision_DeepRecursion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Scenario: Force a collision that persists for several levels
        // to ensure the recursive InsertRec logic works.

        let mut h0 = HAMT::<i32, i32>::new();
        // Both hashes are 0 for the first 10 bits (Level 0 and Level 1).
        // They diverge at Level 2 (bits 10-14).
        let hashA: usize = 0;
        let hashB = (1i32 << 10) as usize; // 1024
        let mut h1 = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut h0, 1, 100, hashA);
        let h2 = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut h1, 2, 200, hashB);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(h0, 1, hashA)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::FindWithHash(this as *const HAMTTest, h0, 1, hashA),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(h0, 2, hashB)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::FindWithHash(this as *const HAMTTest, h0, 2, hashB),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*FindWithHash(h1, 1, hashA)".as_ptr(),
                c"100".as_ptr(),
                HAMTTest::FindWithHash(this as *const HAMTTest, h1, 1, hashA),
                &100,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(h1, 2, hashB)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::FindWithHash(this as *const HAMTTest, h1, 2, hashB),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*FindWithHash(h2, 1, hashA)".as_ptr(),
                c"100".as_ptr(),
                HAMTTest::FindWithHash(this as *const HAMTTest, h2, 1, hashA),
                &100,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*FindWithHash(h2, 2, hashB)".as_ptr(),
                c"200".as_ptr(),
                HAMTTest::FindWithHash(this as *const HAMTTest, h2, 2, hashB),
                &200,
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static HAMTTest_ForceHashCollision_DeepRecursion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_ForceHashCollision_DeepRecursion_Test_test_info_() {
    *HAMTTest_ForceHashCollision_DeepRecursion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_52e1_352e1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ForceHashCollision_DeepRecursion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                164,
            ),
            __Cr_unique_ptr_52e1_352e1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_ForceHashCollision_DeepRecursion_Test>>(
                    TestFactoryImpl::<HAMTTest_ForceHashCollision_DeepRecursion_Test>::internal_new_07cd7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_ForceHashCollision_DeepRecursion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_UpdateInCollisionChain_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_UpdateInCollisionChain_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_UpdateInCollisionChain_Test),
    pub delete: unsafe fn(*mut HAMTTest_UpdateInCollisionChain_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_UpdateInCollisionChain_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_UpdateInCollisionChain_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_UpdateInCollisionChain_Test),
    pub Setup: unsafe fn(*mut HAMTTest_UpdateInCollisionChain_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_UpdateInCollisionChain_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTTest_UpdateInCollisionChain_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_UpdateInCollisionChain_Test_vtable {
        destroy: HAMTTest_UpdateInCollisionChain_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_UpdateInCollisionChain_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_UpdateInCollisionChain_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_UpdateInCollisionChain_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_UpdateInCollisionChain_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Scenario: We have a linked list of collisions. We update one of them.
        // This verifies that `InsertInCollisionListRec` handles immutable updates
        // correctly (copying the path down the linked list).

        let mut h0 = HAMT::<i32, i32>::new();
        let kHash: usize = 0x555;
        // Create chain: [Key1] -> [Key2] -> [Key3]
        h0 = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut h0, 1, 10, kHash);
        h0 = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut h0, 2, 20, kHash);
        h0 = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut h0, 3, 30, kHash);
        // Update Key 2 (middle of chain)
        let h1 = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut h0, 2, 222, kHash);
        // Verify h1 (New Tree)
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*FindWithHash(h1, 1, kHash)".as_ptr(),
                c"10".as_ptr(),
                HAMTTest::FindWithHash(this as *const HAMTTest, h1, 1, kHash),
                &10,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*FindWithHash(h1, 2, kHash)".as_ptr(),
                c"222".as_ptr(),
                HAMTTest::FindWithHash(this as *const HAMTTest, h1, 2, kHash),
                &222,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*FindWithHash(h1, 3, kHash)".as_ptr(),
                c"30".as_ptr(),
                HAMTTest::FindWithHash(this as *const HAMTTest, h1, 3, kHash),
                &30,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // Verify h0 (Old Tree) - Persistence Check
        let old_val = HAMTTest::FindWithHash(this as *const HAMTTest, h0, 2, kHash);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<i32>(
                &raw mut gtest_ar,
                c"old_val".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const old_val,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"*old_val".as_ptr(), c"20".as_ptr(), old_val, &20);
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static HAMTTest_UpdateInCollisionChain_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_UpdateInCollisionChain_Test_test_info_() {
    *HAMTTest_UpdateInCollisionChain_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f0ae_ef0ae);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UpdateInCollisionChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                188,
            ),
            __Cr_unique_ptr_f0ae_ef0ae::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<HAMTTest_UpdateInCollisionChain_Test>>(TestFactoryImpl::<
                        HAMTTest_UpdateInCollisionChain_Test,
                    >::internal_new_c6d1a(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_UpdateInCollisionChain_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_MergeIntoIsLeftJoin_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_MergeIntoIsLeftJoin_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_MergeIntoIsLeftJoin_Test),
    pub delete: unsafe fn(*mut HAMTTest_MergeIntoIsLeftJoin_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_MergeIntoIsLeftJoin_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_MergeIntoIsLeftJoin_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_MergeIntoIsLeftJoin_Test),
    pub Setup: unsafe fn(*mut HAMTTest_MergeIntoIsLeftJoin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_MergeIntoIsLeftJoin_Test_VTABLE: rt::Const<
    (rt::VTable<HAMTTest_MergeIntoIsLeftJoin_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_MergeIntoIsLeftJoin_Test_vtable {
        destroy: HAMTTest_MergeIntoIsLeftJoin_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_MergeIntoIsLeftJoin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_MergeIntoIsLeftJoin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_MergeIntoIsLeftJoin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_MergeIntoIsLeftJoin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Left Join (Keep all from A, update from B).

        let mut hA = HAMT::<i32, i32>::new();
        hA = HAMT::<i32, i32>::insert(
            &raw const hA,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            10,
        );
        hA = HAMT::<i32, i32>::insert(
            &raw const hA,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            2,
            20,
        );
        let mut hB = HAMT::<i32, i32>::new();
        hB = HAMT::<i32, i32>::insert(
            &raw const hB,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            2,
            200,
        );
        hB = HAMT::<i32, i32>::insert(
            &raw const hB,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            3,
            300,
        );
        let mut summer = HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda { _empty: 0 };
        // Perform merge: Result = A merge B
        let result =
            HAMT::<i32, i32>::maglev_merge_into_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_189_40ce1(
                &raw const hA,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                hB,
                &raw mut summer,
            );
        // 1 was in A, not B. Should remain 10.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<i32>(
                &raw mut gtest_ar,
                c"result.find(1)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result, &1),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*result.find(1)".as_ptr(),
                c"10".as_ptr(),
                HAMT::<i32, i32>::find(&raw const result, &1),
                &10,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // 2 was in both. Should be 20 + 200 = 220.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<i32>(
                &raw mut gtest_ar,
                c"result.find(2)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result, &2),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*result.find(2)".as_ptr(),
                c"220".as_ptr(),
                HAMT::<i32, i32>::find(&raw const result, &2),
                &220,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // 3 was in B only. Since implementation iterates mapA (LHS),
        // it should NOT be in the result.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd::<i32>(
                &raw mut gtest_ar,
                c"result.find(3)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result, &3),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static HAMTTest_MergeIntoIsLeftJoin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_MergeIntoIsLeftJoin_Test_test_info_() {
    *HAMTTest_MergeIntoIsLeftJoin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b034_cb034);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeIntoIsLeftJoin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    215,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                215,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                215,
            ),
            __Cr_unique_ptr_b034_cb034::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_MergeIntoIsLeftJoin_Test>>(TestFactoryImpl::<
                    HAMTTest_MergeIntoIsLeftJoin_Test,
                >::internal_new_1c654(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_MergeIntoIsLeftJoin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl HAMTTest_MergeIntoIsLeftJoin_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.wrapping_add(b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test),
    pub delete: unsafe fn(*mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test),
    pub Setup:
        unsafe fn(*mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_vtable {
        destroy: HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut hA = HAMT::<i32, i32>::new();
        let mut hB = HAMT::<i32, i32>::new();
        for i in 0..200i32 {
            hA = HAMT::<i32, i32>::insert(
                &raw const hA,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                i,
                i,
            );
            // {hB} holds smaller values, so a max-merge into {hA} changes nothing.
            hB = HAMT::<i32, i32>::insert(
                &raw const hB,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                i,
                i.wrapping_sub(1),
            );
        }
        let allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut max = HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda { _empty: 0 };
        let result =
            HAMT::<i32, i32>::maglev_merge_into_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_189_fcf57(
                &raw const hA,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                hB,
                &raw mut max,
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HAMTTest::SameRoot(this as *const HAMTTest, result, hA)),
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
                            __data_: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        258,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, hA)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, map_i32_i32);
                rt::temp!(t_9, map_i32_i32);
                EqHelper::Compare_map_i32_i32_map_i32_i32(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"ToMap(hA)".as_ptr(),
                    {
                        HAMTTest::ToMap(t_8.p(), this as *mut HAMTTest, &raw const result);
                        t_8.live()
                    },
                    {
                        HAMTTest::ToMap(t_9.p(), this as *mut HAMTTest, &raw const hA);
                        t_9.live()
                    },
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_test_info_() {
    *HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d78a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeIntoWithoutChangesDoesNotAllocate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                244,
            ),
            unique_ptr_d78a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test>>(
                    TestFactoryImpl::<HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test>::internal_new_6bd7a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl HAMTTest_MergeIntoWithoutChangesDoesNotAllocate_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test),
    pub delete: unsafe fn(*mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test),
    pub Setup: unsafe fn(
        *mut HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_vtable {
        destroy: HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut hA = HAMT::<i32, i32>::new();
        let mut hB = HAMT::<i32, i32>::new();
        // Same hash for every key, so everything ends up in one collision chain.
        for i in 0..10i32 {
            hA = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hA, i, i, 0x1234);
            hB = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hB, i, i.wrapping_sub(1), 0x1234);
        }
        let allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut max = HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda { _empty: 0 };
        let result =
            HAMT::<i32, i32>::maglev_merge_into_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_189_7cf45(
                &raw const hA,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                hB,
                &raw mut max,
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        275,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HAMTTest::SameRoot(this as *const HAMTTest, result, hA)),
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
                            __data_: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        276,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, hA)".as_ptr(),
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
    }
}

pub static HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_test_info_() {
    *HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f4de);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeIntoWithoutChangesDoesNotAllocateWithCollisions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    262,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                262,
            ),
            unique_ptr_f4de::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test>,
                >(TestFactoryImpl::<
                    HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test,
                >::internal_new_b25ae());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl HAMTTest_MergeIntoWithoutChangesDoesNotAllocateWithCollisions_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test),
    pub delete: unsafe fn(*mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test),
    pub Setup:
        unsafe fn(*mut HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_vtable {
        destroy: HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut hA = HAMT::<i32, i32>::new();
        let mut hB = HAMT::<i32, i32>::new();
        for i in 0..200i32 {
            hA = HAMT::<i32, i32>::insert(
                &raw const hA,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                i,
                i,
            );
            hB = HAMT::<i32, i32>::insert(
                &raw const hB,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                i,
                i.wrapping_sub(1),
            );
        }
        // A single key now wins the merge.
        hB = HAMT::<i32, i32>::insert(
            &raw const hB,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            42,
            4242,
        );
        let allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut max = HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda { _empty: 0 };
        let result =
            HAMT::<i32, i32>::maglev_merge_into_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_189_bff6b(
                &raw const hA,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                hB,
                &raw mut max,
            );
        let allocated = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ))
        .wrapping_sub(allocated_before);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HAMTTest::SameRoot(this as *const HAMTTest, result, hA)),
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
                            __data_: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        294,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, hA)".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<i32>(
                &raw mut gtest_ar,
                c"result.find(42)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result, &42),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        295,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*result.find(42)".as_ptr(),
                c"4242".as_ptr(),
                HAMT::<i32, i32>::find(&raw const result, &42),
                &4242,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        296,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let mut i: i32 = 0;
        while i < 200 {
            'next: {
                if i == 42 {
                    break 'next;
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<i32>(
                        &raw mut gtest_ar,
                        c"result.find(i)".as_ptr(),
                        c"nullptr".as_ptr(),
                        &HAMT::<i32, i32>::find(&raw const result, &raw const i),
                        &std::ptr::null_mut::<rt::c_void>(),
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
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                                299,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_13.live(), a_12);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"*result.find(i)".as_ptr(),
                        c"i".as_ptr(),
                        HAMT::<i32, i32>::find(&raw const result, &raw const i),
                        &raw const i,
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
                                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                                300,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_16.live(), a_15);
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        // Only the path to the changed key is rebuilt, not the whole map. The bound
        // is deliberately loose; the point is that it does not scale with the size
        // of the map.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_usize_u32(
                &raw mut gtest_ar,
                c"allocated".as_ptr(),
                c"1024u".as_ptr(),
                &raw const allocated,
                &1024,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_test_info_() {
    *HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_efc5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeIntoWithOneChangeIsAPathCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    279,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                279,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                279,
            ),
            unique_ptr_efc5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test>>(
                    TestFactoryImpl::<HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test>::internal_new_7f994(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl HAMTTest_MergeIntoWithOneChangeIsAPathCopy_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTest {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTest_vtable {
    pub destroy: unsafe fn(*mut HAMTMismatchedShapesTest),
    pub delete: unsafe fn(*mut HAMTMismatchedShapesTest),
    pub SetUp: unsafe fn(*mut HAMTMismatchedShapesTest),
    pub TearDown: unsafe fn(*mut HAMTMismatchedShapesTest),
    pub TestBody: unsafe fn(*mut HAMTMismatchedShapesTest),
    pub Setup: unsafe fn(*mut HAMTMismatchedShapesTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTMismatchedShapesTest_VTABLE: rt::Const<(rt::VTable<HAMTMismatchedShapesTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HAMTMismatchedShapesTest_vtable {
            destroy: HAMTMismatchedShapesTest::dtor,
            delete: |p0| unsafe {
                HAMTMismatchedShapesTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HAMTMismatchedShapesTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) = &raw const HAMTMismatchedShapesTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }

    /// Hashes are picked so that key 1 is a lone leaf in {small} but shares a
    /// level-1 branch with key 3 in {big}:
    ///   0x01: level 0 bit 1, level 1 bit 0
    ///   0x21: level 0 bit 1, level 1 bit 1
    ///   0x02: level 0 bit 2
    ///
    ///   small: root{1: Leaf(1), 2: Leaf(2)}
    ///   big:   root{1: Branch{0: Leaf(1), 1: Leaf(3)}, 2: Leaf(2)}
    pub const kHash1: usize = 1;

    pub const kHash2: usize = 2;

    pub const kHash3: usize = 0x21;

    #[inline]
    pub unsafe fn MakeSmall(this: *mut Self, v1: i32, v2: i32) -> HAMT<i32, i32> {
        let mut h = HAMT::<i32, i32>::new();
        h = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut h, 1, v1, Self::kHash1);
        HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut h, 2, v2, Self::kHash2)
    }

    #[inline]
    pub unsafe fn MakeBig(this: *mut Self, v1: i32, v2: i32, v3: i32) -> HAMT<i32, i32> {
        let mut h = HAMT::<i32, i32>::new();
        h = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut h, 1, v1, Self::kHash1);
        h = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut h, 3, v3, Self::kHash3);
        HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut h, 2, v2, Self::kHash2)
    }

    #[inline]
    pub unsafe fn Max(a: i32, b: i32) -> i32 { a.max(b) }

    #[inline]
    pub unsafe fn Min(a: i32, b: i32) -> i32 { a.min(b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test {
    pub base: HAMTMismatchedShapesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test),
    pub delete: unsafe fn(*mut HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test),
    pub SetUp: unsafe fn(*mut HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test),
    pub TearDown: unsafe fn(*mut HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test),
    pub TestBody: unsafe fn(*mut HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test),
    pub Setup: unsafe fn(
        *mut HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test_vtable {
        destroy: HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test::dtor,
        delete: |p0| unsafe {
            HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTMismatchedShapesTest::ctor(this as *mut HAMTMismatchedShapesTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let small = HAMTMismatchedShapesTest::MakeSmall(this as *mut HAMTMismatchedShapesTest, 10, 20);
        let big = HAMTMismatchedShapesTest::MakeBig(this as *mut HAMTMismatchedShapesTest, 5, 5, 5);
        // Leaf(1) x Branch{1, 3}: MergeIntoLeaf.
        let mut allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut result = HAMT::<i32, i32>::merge_into_fn_ref(
            &raw const small,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            big,
            Some(HAMTMismatchedShapesTest::Max),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        345,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HAMTTest::SameRoot(
                    this as *const HAMTTest,
                    result,
                    small,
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
                            __data_: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        346,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, small)".as_ptr(),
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
        // Branch{1, 3} x Leaf(1): MergeIntoBranch.
        allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        result = HAMT::<i32, i32>::merge_into_fn_ref(
            &raw const big,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            small,
            Some(HAMTMismatchedShapesTest::Min),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HAMTTest::SameRoot(this as *const HAMTTest, result, big)),
                expected_result: true,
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
                            __data_: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        352,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, big)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test_test_info_() {
    *HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3abe);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTMismatchedShapesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WithoutChangesDoesNotAllocate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    338,
                );
                t_2.live()
            },
            GetTypeId_HAMTMismatchedShapesTest(),
            SuiteApiResolver::<HAMTMismatchedShapesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                338,
            ),
            SuiteApiResolver::<HAMTMismatchedShapesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                338,
            ),
            unique_ptr_3abe::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test>,
                >(TestFactoryImpl::<
                    HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test,
                >::internal_new_cbf00());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTMismatchedShapesTest_WithoutChangesDoesNotAllocate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTMismatchedShapesTest::dtor(this as *mut HAMTMismatchedShapesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTest_WithChanges_Test {
    pub base: HAMTMismatchedShapesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTest_WithChanges_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTMismatchedShapesTest_WithChanges_Test),
    pub delete: unsafe fn(*mut HAMTMismatchedShapesTest_WithChanges_Test),
    pub SetUp: unsafe fn(*mut HAMTMismatchedShapesTest_WithChanges_Test),
    pub TearDown: unsafe fn(*mut HAMTMismatchedShapesTest_WithChanges_Test),
    pub TestBody: unsafe fn(*mut HAMTMismatchedShapesTest_WithChanges_Test),
    pub Setup: unsafe fn(*mut HAMTMismatchedShapesTest_WithChanges_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTMismatchedShapesTest_WithChanges_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTMismatchedShapesTest_WithChanges_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTMismatchedShapesTest_WithChanges_Test_vtable {
        destroy: HAMTMismatchedShapesTest_WithChanges_Test::dtor,
        delete: |p0| unsafe {
            HAMTMismatchedShapesTest_WithChanges_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTMismatchedShapesTest_WithChanges_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTMismatchedShapesTest_WithChanges_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTMismatchedShapesTest::ctor(this as *mut HAMTMismatchedShapesTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTMismatchedShapesTest_WithChanges_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let small = HAMTMismatchedShapesTest::MakeSmall(this as *mut HAMTMismatchedShapesTest, 10, 20);
        let big = HAMTMismatchedShapesTest::MakeBig(this as *mut HAMTMismatchedShapesTest, 50, 5, 5);
        // Leaf(1) x Branch{1, 3}: only key 1 changes; key 3 is not in {small}.
        let mut result = HAMT::<i32, i32>::merge_into_fn_ref(
            &raw const small,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            big,
            Some(HAMTMismatchedShapesTest::Max),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HAMTTest::SameRoot(
                    this as *const HAMTTest,
                    result,
                    small,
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
                            __data_: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        361,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, small)".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, map_i32_i32);
                let mut t_7 = rt::room!([pair<i32, i32>; 2]);
                rt::temp!(t_6, map_i32_i32);
                EqHelper::Compare_map_i32_i32_map_i32_i32(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"(std::map<int, int>{{1, 50}, {2, 20}})".as_ptr(),
                    {
                        HAMTTest::ToMap(t_5.p(), this as *mut HAMTTest, &raw const result);
                        t_5.live()
                    },
                    {
                        map_i32_i32::ctor_initializer_list_pair_const_i32_i32(
                            t_6.p(),
                            initializer_list_pair_const_i32_i32 {
                                __begin_: {
                                    t_7 = [
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(1, 50),
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(2, 20),
                                    ];
                                    &raw const t_7
                                } as *const pair<i32, i32>,
                                __size_: 2,
                            },
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_6.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_11, map_i32_i32);
                let mut t_13 = rt::room!([pair<i32, i32>; 2]);
                rt::temp!(t_12, map_i32_i32);
                EqHelper::Compare_map_i32_i32_map_i32_i32(
                    &raw mut gtest_ar,
                    c"ToMap(small)".as_ptr(),
                    c"(std::map<int, int>{{1, 10}, {2, 20}})".as_ptr(),
                    {
                        HAMTTest::ToMap(t_11.p(), this as *mut HAMTTest, &raw const small);
                        t_11.live()
                    },
                    {
                        map_i32_i32::ctor_initializer_list_pair_const_i32_i32(
                            t_12.p(),
                            initializer_list_pair_const_i32_i32 {
                                __begin_: {
                                    t_13 = [
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(1, 10),
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(2, 20),
                                    ];
                                    &raw const t_13
                                } as *const pair<i32, i32>,
                                __size_: 2,
                            },
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_12.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        363,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        // Branch{1, 3} x Leaf(1): only key 1 changes; key 3 keeps its value.
        result = HAMT::<i32, i32>::merge_into_fn_ref(
            &raw const big,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            small,
            Some(HAMTMismatchedShapesTest::Min),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HAMTTest::SameRoot(this as *const HAMTTest, result, big)),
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
                            __data_: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        367,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, big)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_21, map_i32_i32);
                let mut t_23 = rt::room!([pair<i32, i32>; 3]);
                rt::temp!(t_22, map_i32_i32);
                EqHelper::Compare_map_i32_i32_map_i32_i32(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"(std::map<int, int>{{1, 10}, {2, 5}, {3, 5}})".as_ptr(),
                    {
                        HAMTTest::ToMap(t_21.p(), this as *mut HAMTTest, &raw const result);
                        t_21.live()
                    },
                    {
                        map_i32_i32::ctor_initializer_list_pair_const_i32_i32(
                            t_22.p(),
                            initializer_list_pair_const_i32_i32 {
                                __begin_: {
                                    t_23 = [
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(1, 10),
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(2, 5),
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(3, 5),
                                    ];
                                    &raw const t_23
                                } as *const pair<i32, i32>,
                                __size_: 3,
                            },
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_22.live()
                    },
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_27, map_i32_i32);
                let mut t_29 = rt::room!([pair<i32, i32>; 3]);
                rt::temp!(t_28, map_i32_i32);
                EqHelper::Compare_map_i32_i32_map_i32_i32(
                    &raw mut gtest_ar,
                    c"ToMap(big)".as_ptr(),
                    c"(std::map<int, int>{{1, 50}, {2, 5}, {3, 5}})".as_ptr(),
                    {
                        HAMTTest::ToMap(t_27.p(), this as *mut HAMTTest, &raw const big);
                        t_27.live()
                    },
                    {
                        map_i32_i32::ctor_initializer_list_pair_const_i32_i32(
                            t_28.p(),
                            initializer_list_pair_const_i32_i32 {
                                __begin_: {
                                    t_29 = [
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(1, 50),
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(2, 5),
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(3, 5),
                                    ];
                                    &raw const t_29
                                } as *const pair<i32, i32>,
                                __size_: 3,
                            },
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_28.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
    }
}

pub static HAMTMismatchedShapesTest_WithChanges_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTMismatchedShapesTest_WithChanges_Test_test_info_() {
    *HAMTMismatchedShapesTest_WithChanges_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7472);
            <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTMismatchedShapesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WithChanges".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        355,
                    );
                    t_2.live()
                },
                GetTypeId_HAMTMismatchedShapesTest(),
                SuiteApiResolver::<HAMTMismatchedShapesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                    355,
                ),
                SuiteApiResolver::<HAMTMismatchedShapesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                    355,
                ),
                unique_ptr_7472::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTMismatchedShapesTest_WithChanges_Test>>(
                        TestFactoryImpl::<HAMTMismatchedShapesTest_WithChanges_Test>::internal_new_8ab84(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HAMTMismatchedShapesTest_WithChanges_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTMismatchedShapesTest::dtor(this as *mut HAMTMismatchedShapesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectDropsNonSharedKeys_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectDropsNonSharedKeys_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_IntersectDropsNonSharedKeys_Test),
    pub delete: unsafe fn(*mut HAMTTest_IntersectDropsNonSharedKeys_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_IntersectDropsNonSharedKeys_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_IntersectDropsNonSharedKeys_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_IntersectDropsNonSharedKeys_Test),
    pub Setup: unsafe fn(*mut HAMTTest_IntersectDropsNonSharedKeys_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_IntersectDropsNonSharedKeys_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTTest_IntersectDropsNonSharedKeys_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_IntersectDropsNonSharedKeys_Test_vtable {
        destroy: HAMTTest_IntersectDropsNonSharedKeys_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_IntersectDropsNonSharedKeys_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_IntersectDropsNonSharedKeys_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_IntersectDropsNonSharedKeys_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_IntersectDropsNonSharedKeys_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut hA = HAMT::<i32, i32>::new();
        hA = HAMT::<i32, i32>::insert(
            &raw const hA,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            10,
        );
        hA = HAMT::<i32, i32>::insert(
            &raw const hA,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            2,
            20,
        );
        let mut hB = HAMT::<i32, i32>::new();
        hB = HAMT::<i32, i32>::insert(
            &raw const hB,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            2,
            200,
        );
        hB = HAMT::<i32, i32>::insert(
            &raw const hB,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            3,
            300,
        );
        let mut max = HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda { _empty: 0 };
        let result_ab =
            HAMT::<i32, i32>::maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_e0d73(
                &raw const hA,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                hB,
                &raw mut max,
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd::<i32>(
                &raw mut gtest_ar,
                c"result_ab.find(1)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result_ab, &1),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        384,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<i32>(
                &raw mut gtest_ar,
                c"result_ab.find(2)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result_ab, &2),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*result_ab.find(2)".as_ptr(),
                c"200".as_ptr(),
                HAMT::<i32, i32>::find(&raw const result_ab, &2),
                &200,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        386,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd::<i32>(
                &raw mut gtest_ar,
                c"result_ab.find(3)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result_ab, &3),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        let result_ba =
            HAMT::<i32, i32>::maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_e0d73(
                &raw const hB,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                hA,
                &raw mut max,
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_13, map_i32_i32);
                rt::temp!(t_14, map_i32_i32);
                EqHelper::Compare_map_i32_i32_map_i32_i32(
                    &raw mut gtest_ar,
                    c"ToMap(result_ab)".as_ptr(),
                    c"ToMap(result_ba)".as_ptr(),
                    {
                        HAMTTest::ToMap(t_13.p(), this as *mut HAMTTest, &raw const result_ab);
                        t_13.live()
                    },
                    {
                        HAMTTest::ToMap(t_14.p(), this as *mut HAMTTest, &raw const result_ba);
                        t_14.live()
                    },
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        390,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        // Disjoint and empty intersections produce an empty HAMT.
        let mut hC = HAMT::<i32, i32>::new();
        hC = HAMT::<i32, i32>::insert(
            &raw const hC,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            99,
            990,
        );
        let disjoint =
            HAMT::<i32, i32>::maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_e0d73(
                &raw const hA,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                hC,
                &raw mut max,
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_18, HAMT_Iterator_<i32, i32>);
                rt::temp!(t_19, HAMT_Iterator_<i32, i32>);
                EqHelper::internal_Compare_Iterator__Iterator__i8_ptr_i8_ptr_Iterator__ref_Iterator__ref_1415_eb0cf(
                    &raw mut gtest_ar,
                    c"disjoint.begin()".as_ptr(),
                    c"disjoint.end()".as_ptr(),
                    {
                        HAMT::<i32, i32>::begin(t_18.p(), disjoint);
                        t_18.live()
                    },
                    {
                        HAMT::<i32, i32>::end(t_19.p(), disjoint);
                        t_19.live()
                    },
                );
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        let empty_res =
            HAMT::<i32, i32>::maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_e0d73(
                &raw const hA,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                HAMT::<i32, i32>::new(),
                &raw mut max,
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_23, HAMT_Iterator_<i32, i32>);
                rt::temp!(t_24, HAMT_Iterator_<i32, i32>);
                EqHelper::internal_Compare_Iterator__Iterator__i8_ptr_i8_ptr_Iterator__ref_Iterator__ref_1415_eb0cf(
                    &raw mut gtest_ar,
                    c"empty_res.begin()".as_ptr(),
                    c"empty_res.end()".as_ptr(),
                    {
                        HAMT::<i32, i32>::begin(t_23.p(), empty_res);
                        t_23.live()
                    },
                    {
                        HAMT::<i32, i32>::end(t_24.p(), empty_res);
                        t_24.live()
                    },
                );
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        398,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
    }
}

pub static HAMTTest_IntersectDropsNonSharedKeys_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_IntersectDropsNonSharedKeys_Test_test_info_() {
    *HAMTTest_IntersectDropsNonSharedKeys_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b3a9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IntersectDropsNonSharedKeys".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        372,
                    );
                    t_2.live()
                },
                GetTypeId_HAMTTest(),
                SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                    372,
                ),
                SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                    372,
                ),
                unique_ptr_b3a9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_IntersectDropsNonSharedKeys_Test>>(
                        TestFactoryImpl::<HAMTTest_IntersectDropsNonSharedKeys_Test>::internal_new_a7d0a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HAMTTest_IntersectDropsNonSharedKeys_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl HAMTTest_IntersectDropsNonSharedKeys_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test),
    pub delete: unsafe fn(*mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test),
    pub Setup:
        unsafe fn(*mut HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_vtable {
        destroy: HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut hA = HAMT::<i32, i32>::new();
        let mut hB = HAMT::<i32, i32>::new();
        for i in 0..200i32 {
            hA = HAMT::<i32, i32>::insert(
                &raw const hA,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                i,
                i,
            );
            hB = HAMT::<i32, i32>::insert(
                &raw const hB,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                i,
                i.wrapping_sub(1),
            );
        }
        let allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut max = HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda { _empty: 0 };
        let result = HAMT::<i32, i32>::maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_297dc(
            &raw const hA,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            hB,
            &raw mut max,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        413,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HAMTTest::SameRoot(this as *const HAMTTest, result, hA)),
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
                            __data_: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        414,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, hA)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, map_i32_i32);
                rt::temp!(t_9, map_i32_i32);
                EqHelper::Compare_map_i32_i32_map_i32_i32(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"ToMap(hA)".as_ptr(),
                    {
                        HAMTTest::ToMap(t_8.p(), this as *mut HAMTTest, &raw const result);
                        t_8.live()
                    },
                    {
                        HAMTTest::ToMap(t_9.p(), this as *mut HAMTTest, &raw const hA);
                        t_9.live()
                    },
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        415,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_test_info_() {
    *HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2960);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IntersectWithoutChangesDoesNotAllocate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    401,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                401,
            ),
            unique_ptr_2960::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test>>(
                    TestFactoryImpl::<HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test>::internal_new_2f552(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl HAMTTest_IntersectWithoutChangesDoesNotAllocate_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test),
    pub delete: unsafe fn(*mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test),
    pub Setup: unsafe fn(
        *mut HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_vtable {
        destroy: HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut hB = HAMT::<i32, i32>::new();
        for i in 0..200i32 {
            hB = HAMT::<i32, i32>::insert(
                &raw const hB,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                i,
                i,
            );
        }
        // hA only adds keys on top of hB, sharing all of hB's untouched subtrees.
        let mut hA = hB;
        for i in 200..260i32 {
            hA = HAMT::<i32, i32>::insert(
                &raw const hA,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                i,
                i,
            );
        }
        let allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut max = HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda { _empty: 0 };
        let result = HAMT::<i32, i32>::maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_36217(
            &raw const hA,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            hB,
            &raw mut max,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        429,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HAMTTest::SameRoot(this as *const HAMTTest, result, hB)),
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
                            __data_: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        430,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, hB)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, map_i32_i32);
                rt::temp!(t_9, map_i32_i32);
                EqHelper::Compare_map_i32_i32_map_i32_i32(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"ToMap(hB)".as_ptr(),
                    {
                        HAMTTest::ToMap(t_8.p(), this as *mut HAMTTest, &raw const result);
                        t_8.live()
                    },
                    {
                        HAMTTest::ToMap(t_9.p(), this as *mut HAMTTest, &raw const hB);
                        t_9.live()
                    },
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        431,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_test_info_() {
    *HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e0b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IntersectWithSubsetReturnsOtherWithoutAllocating".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    418,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                418,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                418,
            ),
            unique_ptr_0e0b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test>,
                >(TestFactoryImpl::<
                    HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test,
                >::internal_new_4f20f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl HAMTTest_IntersectWithSubsetReturnsOtherWithoutAllocating_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectCollisions_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectCollisions_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_IntersectCollisions_Test),
    pub delete: unsafe fn(*mut HAMTTest_IntersectCollisions_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_IntersectCollisions_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_IntersectCollisions_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_IntersectCollisions_Test),
    pub Setup: unsafe fn(*mut HAMTTest_IntersectCollisions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_IntersectCollisions_Test_VTABLE: rt::Const<
    (rt::VTable<HAMTTest_IntersectCollisions_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_IntersectCollisions_Test_vtable {
        destroy: HAMTTest_IntersectCollisions_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_IntersectCollisions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_IntersectCollisions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_IntersectCollisions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_IntersectCollisions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut hA = HAMT::<i32, i32>::new();
        let mut hB = HAMT::<i32, i32>::new();
        let kHash: usize = 0x1234;
        hA = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hA, 1, 10, kHash);
        hA = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hA, 2, 20, kHash);
        hB = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hB, 2, 200, kHash);
        hB = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hB, 3, 300, kHash);
        let mut max = HAMTTest_IntersectCollisions_Test_TestBody_Lambda { _empty: 0 };
        let result = HAMT::<i32, i32>::maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_89e6d(
            &raw const hA,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            hB,
            &raw mut max,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(result, 1, kHash)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::FindWithHash(this as *const HAMTTest, result, 1, kHash),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        445,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(result, 2, kHash)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::FindWithHash(this as *const HAMTTest, result, 2, kHash),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        446,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*FindWithHash(result, 2, kHash)".as_ptr(),
                c"200".as_ptr(),
                HAMTTest::FindWithHash(this as *const HAMTTest, result, 2, kHash),
                &200,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        447,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(result, 3, kHash)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::FindWithHash(this as *const HAMTTest, result, 3, kHash),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        448,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static HAMTTest_IntersectCollisions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_IntersectCollisions_Test_test_info_() {
    *HAMTTest_IntersectCollisions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f62f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IntersectCollisions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    434,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                434,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                434,
            ),
            unique_ptr_f62f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_IntersectCollisions_Test>>(TestFactoryImpl::<
                    HAMTTest_IntersectCollisions_Test,
                >::internal_new_3ca77(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_IntersectCollisions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectCollisions_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl HAMTTest_IntersectCollisions_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test),
    pub delete: unsafe fn(*mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test),
    pub Setup: unsafe fn(
        *mut HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_vtable {
        destroy: HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Keys share Level 0 and Level 1 bits (0) and diverge at Level 2.
        let hash1: usize = 0;
        let hash2 = (1u32 << 10) as usize;
        let hash3 = (2u32 << 10) as usize;
        let mut hA = HAMT::<i32, i32>::new();
        hA = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hA, 1, 10, hash1);
        hA = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hA, 2, 20, hash2);
        let mut hB = HAMT::<i32, i32>::new();
        hB = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hB, 1, 5, hash1);
        hB = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut hB, 3, 30, hash3);
        let mut max = HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda { _empty: 0 };
        let mut result =
            HAMT::<i32, i32>::maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_17187(
                &raw const hA,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                hB,
                &raw mut max,
            );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HAMTTest::IsLeafRoot(this as *const HAMTTest, result)),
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
                            __data_: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        467,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsLeafRoot(result)".as_ptr(),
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
            {
                rt::temp!(t_5, map_i32_i32);
                let mut t_7 = rt::room!([pair<i32, i32>; 1]);
                rt::temp!(t_6, map_i32_i32);
                EqHelper::Compare_map_i32_i32_map_i32_i32(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"(std::map<int, int>{{1, 10}})".as_ptr(),
                    {
                        HAMTTest::ToMap(t_5.p(), this as *mut HAMTTest, &raw const result);
                        t_5.live()
                    },
                    {
                        map_i32_i32::ctor_initializer_list_pair_const_i32_i32(
                            t_6.p(),
                            initializer_list_pair_const_i32_i32 {
                                __begin_: {
                                    t_7 = [pair::<i32, i32>::__Cr_new_T_T_155_a811d(1, 10)];
                                    &raw const t_7
                                } as *const pair<i32, i32>,
                                __size_: 1,
                            },
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_6.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        468,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        // Verify canonical tree invariants hold under further insertions.
        result = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut result, 2, 200, hash2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*FindWithHash(result, 1, hash1)".as_ptr(),
                c"10".as_ptr(),
                HAMTTest::FindWithHash(this as *const HAMTTest, result, 1, hash1),
                &10,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        472,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*FindWithHash(result, 2, hash2)".as_ptr(),
                c"200".as_ptr(),
                HAMTTest::FindWithHash(this as *const HAMTTest, result, 2, hash2),
                &200,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        473,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        // Max-depth 60-bit prefix collision (differing only in bits 60..63) must NOT
        // collapse its 12 Branch levels into a root Leaf.
        let hash_hi: usize = 1 << 60;
        let mut mA = HAMT::<i32, i32>::new();
        mA = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut mA, 1, 10, hash1);
        mA = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut mA, 2, 20, hash_hi);
        mA = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut mA, 3, 30, 1);
        let mut mB = HAMT::<i32, i32>::new();
        mB = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut mB, 1, 100, hash1);
        mB = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut mB, 2, 20, hash_hi);
        mB = HAMTTest::InsertWithHash(this as *mut HAMTTest, &raw mut mB, 4, 40, 2);
        let m_res = HAMT::<i32, i32>::maglev_intersect_Lambda_ref_Zone_ptr_HAMT_i32_i32_ref_Lambda_ref_const_202_17187(
            &raw const mA,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            mB,
            &raw mut max,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HAMTTest::IsLeafRoot(this as *const HAMTTest, m_res)),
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
                            __data_: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        489,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsLeafRoot(m_res)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*FindWithHash(m_res, 1, hash1)".as_ptr(),
                c"100".as_ptr(),
                HAMTTest::FindWithHash(this as *const HAMTTest, m_res, 1, hash1),
                &100,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        490,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"*FindWithHash(m_res, 2, hash_hi)".as_ptr(),
                c"20".as_ptr(),
                HAMTTest::FindWithHash(this as *const HAMTTest, m_res, 2, hash_hi),
                &20,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
    }
}

pub static HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_test_info_() {
    *HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2c32);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IntersectDeepBranchCollapsesToCanonicalLeaf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    451,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                451,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                451,
            ),
            unique_ptr_2c32::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test>,
                >(TestFactoryImpl::<
                    HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test,
                >::internal_new_70136());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl HAMTTest_IntersectDeepBranchCollapsesToCanonicalLeaf_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test {
    pub base: HAMTMismatchedShapesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test),
    pub delete: unsafe fn(*mut HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test),
    pub SetUp: unsafe fn(*mut HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test),
    pub TearDown: unsafe fn(*mut HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test),
    pub TestBody: unsafe fn(*mut HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test),
    pub Setup: unsafe fn(
        *mut HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test_vtable {
        destroy: HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test::dtor,
        delete: |p0| unsafe {
            HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTMismatchedShapesTest::ctor(this as *mut HAMTMismatchedShapesTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let small = HAMTMismatchedShapesTest::MakeSmall(this as *mut HAMTMismatchedShapesTest, 10, 20);
        let big = HAMTMismatchedShapesTest::MakeBig(this as *mut HAMTMismatchedShapesTest, 5, 5, 5);
        // Leaf(1) x Branch{1, 3}: all keys in {small} are in {big} and unchanged.
        let allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut result = HAMT::<i32, i32>::intersect_fn_ref(
            &raw const small,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            big,
            Some(HAMTMismatchedShapesTest::Max),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        502,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HAMTTest::SameRoot(
                    this as *const HAMTTest,
                    result,
                    small,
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
                            __data_: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        503,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, small)".as_ptr(),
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
        // Branch{1, 3} x Leaf(1): key 3 is dropped, leaving only keys 1 and 2.
        result = HAMT::<i32, i32>::intersect_fn_ref(
            &raw const big,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            small,
            Some(HAMTMismatchedShapesTest::Min),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, map_i32_i32);
                let mut t_10 = rt::room!([pair<i32, i32>; 2]);
                rt::temp!(t_9, map_i32_i32);
                EqHelper::Compare_map_i32_i32_map_i32_i32(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"(std::map<int, int>{{1, 5}, {2, 5}})".as_ptr(),
                    {
                        HAMTTest::ToMap(t_8.p(), this as *mut HAMTTest, &raw const result);
                        t_8.live()
                    },
                    {
                        map_i32_i32::ctor_initializer_list_pair_const_i32_i32(
                            t_9.p(),
                            initializer_list_pair_const_i32_i32 {
                                __begin_: {
                                    t_10 = [
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(1, 5),
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(2, 5),
                                    ];
                                    &raw const t_10
                                } as *const pair<i32, i32>,
                                __size_: 2,
                            },
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_9.live()
                    },
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        507,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_14, map_i32_i32);
                let mut t_16 = rt::room!([pair<i32, i32>; 3]);
                rt::temp!(t_15, map_i32_i32);
                EqHelper::Compare_map_i32_i32_map_i32_i32(
                    &raw mut gtest_ar,
                    c"ToMap(big)".as_ptr(),
                    c"(std::map<int, int>{{1, 5}, {2, 5}, {3, 5}})".as_ptr(),
                    {
                        HAMTTest::ToMap(t_14.p(), this as *mut HAMTTest, &raw const big);
                        t_14.live()
                    },
                    {
                        map_i32_i32::ctor_initializer_list_pair_const_i32_i32(
                            t_15.p(),
                            initializer_list_pair_const_i32_i32 {
                                __begin_: {
                                    t_16 = [
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(1, 5),
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(2, 5),
                                        pair::<i32, i32>::__Cr_new_T_T_155_a811d(3, 5),
                                    ];
                                    &raw const t_16
                                } as *const pair<i32, i32>,
                                __size_: 3,
                            },
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_15.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        508,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test_test_info_() {
    *HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0c46);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTMismatchedShapesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IntersectMismatchedShapes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    495,
                );
                t_2.live()
            },
            GetTypeId_HAMTMismatchedShapesTest(),
            SuiteApiResolver::<HAMTMismatchedShapesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                495,
            ),
            SuiteApiResolver::<HAMTMismatchedShapesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                495,
            ),
            unique_ptr_0c46::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test>>(
                    TestFactoryImpl::<HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test>::internal_new_066c3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTMismatchedShapesTest_IntersectMismatchedShapes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTMismatchedShapesTest::dtor(this as *mut HAMTMismatchedShapesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IteratorTraversal_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IteratorTraversal_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_IteratorTraversal_Test),
    pub delete: unsafe fn(*mut HAMTTest_IteratorTraversal_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_IteratorTraversal_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_IteratorTraversal_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_IteratorTraversal_Test),
    pub Setup: unsafe fn(*mut HAMTTest_IteratorTraversal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_IteratorTraversal_Test_VTABLE: rt::Const<(rt::VTable<HAMTTest_IteratorTraversal_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HAMTTest_IteratorTraversal_Test_vtable {
            destroy: HAMTTest_IteratorTraversal_Test::dtor,
            delete: |p0| unsafe {
                HAMTTest_IteratorTraversal_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HAMTTest_IteratorTraversal_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HAMTTest_IteratorTraversal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_IteratorTraversal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut hamt = HAMT::<i32, i32>::new();
        hamt = HAMT::<i32, i32>::insert(
            &raw const hamt,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            10,
            1,
        );
        hamt = HAMT::<i32, i32>::insert(
            &raw const hamt,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            20,
            2,
        );
        hamt = HAMT::<i32, i32>::insert(
            &raw const hamt,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            30,
            3,
        );
        let mut count: i32 = 0;
        let mut sum_keys: i32 = 0;
        {
            let mut it = rt::room!(HAMT_Iterator_<i32, i32>);
            HAMT::<i32, i32>::begin(&raw mut it, hamt);
            let _it = rt::guard(&raw mut it);
            while {
                rt::temp!(t_1, HAMT_Iterator_<i32, i32>);
                HAMT::<i32, i32>::end(t_1.p(), hamt);
                HAMT_Iterator_::<i32, i32>::op_ne(&raw const it, t_1.live())
            } {
                count = count.wrapping_add(1);
                sum_keys = sum_keys.wrapping_add(HAMT_Iterator_::<i32, i32>::op_deref(&raw const it).first);
                HAMT_Iterator_::<i32, i32>::op_inc(&raw mut it);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"count".as_ptr(), c"3".as_ptr(), &raw const count, &3);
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        524,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"sum_keys".as_ptr(),
                c"10 + 20 + 30".as_ptr(),
                &raw const sum_keys,
                &(10 + 20 + 30),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        525,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static HAMTTest_IteratorTraversal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_IteratorTraversal_Test_test_info_() {
    *HAMTTest_IteratorTraversal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1372_81372);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratorTraversal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    511,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                511,
            ),
            __Cr_unique_ptr_1372_81372::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HAMTTest_IteratorTraversal_Test>>(TestFactoryImpl::<
                    HAMTTest_IteratorTraversal_Test,
                >::internal_new_323f3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_IteratorTraversal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IteratorDeepStructure_Test {
    pub base: HAMTTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTest_IteratorDeepStructure_Test_vtable {
    pub destroy: unsafe fn(*mut HAMTTest_IteratorDeepStructure_Test),
    pub delete: unsafe fn(*mut HAMTTest_IteratorDeepStructure_Test),
    pub SetUp: unsafe fn(*mut HAMTTest_IteratorDeepStructure_Test),
    pub TearDown: unsafe fn(*mut HAMTTest_IteratorDeepStructure_Test),
    pub TestBody: unsafe fn(*mut HAMTTest_IteratorDeepStructure_Test),
    pub Setup: unsafe fn(*mut HAMTTest_IteratorDeepStructure_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HAMTTest_IteratorDeepStructure_Test_VTABLE: rt::Const<(
    rt::VTable<HAMTTest_IteratorDeepStructure_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTest_IteratorDeepStructure_Test_vtable {
        destroy: HAMTTest_IteratorDeepStructure_Test::dtor,
        delete: |p0| unsafe {
            HAMTTest_IteratorDeepStructure_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HAMTTest_IteratorDeepStructure_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HAMTTest_IteratorDeepStructure_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HAMTTest::ctor(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMTTest_IteratorDeepStructure_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Force a deep structure and ensure iterator doesn't crash or miss items
        let mut hamt = HAMT::<i32, i32>::new();
        let kNumItems: i32 = 2000;
        for i in 0..kNumItems {
            hamt = HAMT::<i32, i32>::insert(
                &raw const hamt,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                i,
                i,
            );
        }
        let mut items_seen: i32 = 0;
        {
            let mut it = rt::room!(HAMT_Iterator_<i32, i32>);
            HAMT::<i32, i32>::begin(&raw mut it, hamt);
            let _it = rt::guard(&raw mut it);
            while {
                rt::temp!(t_1, HAMT_Iterator_<i32, i32>);
                HAMT::<i32, i32>::end(t_1.p(), hamt);
                HAMT_Iterator_::<i32, i32>::op_ne(&raw const it, t_1.live())
            } {
                items_seen = items_seen.wrapping_add(1);
                // Verify key integrity
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"(*it).first".as_ptr(),
                        c"(*it).second".as_ptr(),
                        &HAMT_Iterator_::<i32, i32>::op_deref(&raw const it).first,
                        &HAMT_Iterator_::<i32, i32>::op_deref(&raw const it).second,
                    );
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
                                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                                540,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_4.live(), a_3);
                        }
                    }
                }
                HAMT_Iterator_::<i32, i32>::op_inc(&raw mut it);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"items_seen".as_ptr(),
                c"kNumItems".as_ptr(),
                &raw const items_seen,
                &raw const kNumItems,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        542,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static HAMTTest_IteratorDeepStructure_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HAMTTest_IteratorDeepStructure_Test_test_info_() {
    *HAMTTest_IteratorDeepStructure_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b6b8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratorDeepStructure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    528,
                );
                t_2.live()
            },
            GetTypeId_HAMTTest(),
            SuiteApiResolver::<HAMTTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver::<HAMTTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                528,
            ),
            unique_ptr_b6b8::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<HAMTTest_IteratorDeepStructure_Test>>(TestFactoryImpl::<
                        HAMTTest_IteratorDeepStructure_Test,
                    >::internal_new_366f5(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTest_IteratorDeepStructure_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HAMTTest::dtor(this as *mut HAMTTest); }
}
