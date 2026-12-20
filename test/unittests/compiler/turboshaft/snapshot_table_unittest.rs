// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/snapshot-table-unittest.cc

use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_c4d3_3c4d3, make_unique_T_712, unique_ptr_3db5, unique_ptr_5e23, unique_ptr_f8fa,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::{initializer_list, std__initializer_list_Snapshot_6f237};
use crate::lib::set::set_i32;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable_Table_bool_KeyData, NoChangeCallback, SnapshotTableKey_bool_KeyData,
    SnapshotTableKey_i32_Data, SnapshotTableKey_i32_NoKeyData, SnapshotTable_Snapshot, SnapshotTable_bool_KeyData,
    SnapshotTable_i32, SnapshotTable_i32_Data,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_SnapshotTableTest;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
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
pub struct SnapshotTableTest {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_vtable {
    pub destroy: unsafe fn(*mut SnapshotTableTest),
    pub delete: unsafe fn(*mut SnapshotTableTest),
    pub SetUp: unsafe fn(*mut SnapshotTableTest),
    pub TearDown: unsafe fn(*mut SnapshotTableTest),
    pub TestBody: unsafe fn(*mut SnapshotTableTest),
    pub Setup: unsafe fn(*mut SnapshotTableTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SnapshotTableTest_VTABLE: rt::Const<(rt::VTable<SnapshotTableTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SnapshotTableTest_vtable {
            destroy: SnapshotTableTest::dtor,
            delete: |p0| unsafe {
                SnapshotTableTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SnapshotTableTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const SnapshotTableTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_BasicTest_Test {
    pub base: SnapshotTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_BasicTest_Test_vtable {
    pub destroy: unsafe fn(*mut SnapshotTableTest_BasicTest_Test),
    pub delete: unsafe fn(*mut SnapshotTableTest_BasicTest_Test),
    pub SetUp: unsafe fn(*mut SnapshotTableTest_BasicTest_Test),
    pub TearDown: unsafe fn(*mut SnapshotTableTest_BasicTest_Test),
    pub TestBody: unsafe fn(*mut SnapshotTableTest_BasicTest_Test),
    pub Setup: unsafe fn(*mut SnapshotTableTest_BasicTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SnapshotTableTest_BasicTest_Test_VTABLE: rt::Const<(rt::VTable<SnapshotTableTest_BasicTest_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SnapshotTableTest_BasicTest_Test_vtable {
            destroy: SnapshotTableTest_BasicTest_Test::dtor,
            delete: |p0| unsafe {
                SnapshotTableTest_BasicTest_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SnapshotTableTest_BasicTest_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SnapshotTableTest_BasicTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SnapshotTableTest::ctor(this as *mut SnapshotTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SnapshotTableTest_BasicTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(table, SnapshotTable_i32);
        SnapshotTable_i32::ctor(table, zone);
        let _table = rt::guard(table);
        let mut k1 = SnapshotTable_i32::turboshaft_NewKey_T_ba651::<42>(table, 1);
        let mut k2 = SnapshotTable_i32::turboshaft_NewKey_T_ba651::<42>(table, 2);
        let mut k3 = SnapshotTable_i32::turboshaft_NewKey_T_ba651::<42>(table, 3);
        let k4 = SnapshotTable_i32::turboshaft_NewKey_T_ba651::<42>(table, 4);
        SnapshotTable_i32::StartNewSnapshot_initializer_list_Snapshot(
            table,
            initializer_list::<SnapshotTable_Snapshot<i32>>::new(),
            &NoChangeCallback { _empty: 0 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"1".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        29,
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
                c"table.Get(k2)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k2),
                &2,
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        30,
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
                c"table.Get(k3)".as_ptr(),
                c"3".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k3),
                &3,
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k4),
                &4,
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        SnapshotTable_i32::Set_SnapshotTableKey_i32_NoKeyData(table, k1, 10);
        SnapshotTable_i32::Set_SnapshotTableKey_i32_NoKeyData(table, k2, 20);
        SnapshotTable_i32::Set_SnapshotTableKey_i32_NoKeyData(table, k4, 4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"10".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
                &10,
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        36,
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
                c"table.Get(k2)".as_ptr(),
                c"20".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k2),
                &20,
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"3".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k3),
                &3,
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k4),
                &4,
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let s1 = SnapshotTable_i32::turboshaft_Seal_94597(table);
        SnapshotTable_i32::StartNewSnapshot_initializer_list_Snapshot(
            table,
            initializer_list::<SnapshotTable_Snapshot<i32>>::new(),
            &NoChangeCallback { _empty: 0 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"1".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
                &1,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k2),
                &2,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"3".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k3),
                &3,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k4),
                &4,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        SnapshotTable_i32::Set_SnapshotTableKey_i32_NoKeyData(table, k1, 11);
        SnapshotTable_i32::Set_SnapshotTableKey_i32_NoKeyData(table, k3, 33);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"11".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
                &11,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k2),
                &2,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"33".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k3),
                &33,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k4),
                &4,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        let s2 = SnapshotTable_i32::turboshaft_Seal_94597(table);
        SnapshotTable_i32::StartNewSnapshot(table, s2, &NoChangeCallback { _empty: 0 });
        // Assignments of the same value are ignored.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"11".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
                &11,
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        SnapshotTable_i32::Set_SnapshotTableKey_i32_NoKeyData(table, k1, 11);
        // Sealing an empty snapshot does not produce a new snapshot.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Snapshot_Snapshot(
                &raw mut gtest_ar,
                c"table.Seal()".as_ptr(),
                c"s2".as_ptr(),
                &SnapshotTable_i32::turboshaft_Seal_94597(table),
                &raw const s2,
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        SnapshotTable_i32::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_initializer_list_Snapshot_Lambda_ref_NoChangeCa_fc1fb(table, initializer_list::<SnapshotTable_Snapshot<i32>> { __begin_: &[s1, s2] as *const [SnapshotTable_Snapshot<i32>; 2] as *const SnapshotTable_Snapshot<i32>, __size_: 2 }, &SnapshotTableTest_BasicTest_Test_TestBody_Lambda_63 { k1: &raw mut k1, k2: &raw mut k2, k3: &raw mut k3 }, &NoChangeCallback { _empty: 0 });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"21".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
                &21,
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"22".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k2),
                &22,
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"36".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k3),
                &36,
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k4),
                &4,
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        SnapshotTable_i32::Set_SnapshotTableKey_i32_NoKeyData(table, k1, 40);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"40".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
                &40,
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"22".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k2),
                &22,
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"36".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k3),
                &36,
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k4),
                &4,
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = t_76.live() as *const Message;
                    AssertHelper::ctor(
                        t_78.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k1, 0)".as_ptr(),
                c"10".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k1, 0),
                &10,
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_79, Message);
                    rt::temp!(t_81, AssertHelper);
                    Message::ctor(t_79.p());
                    let a_80 = t_79.live() as *const Message;
                    AssertHelper::ctor(
                        t_81.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_81.live(), a_80);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k1, 1)".as_ptr(),
                c"11".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k1, 1),
                &11,
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k2, 0)".as_ptr(),
                c"20".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k2, 0),
                &20,
            );
            let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k2, 1)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k2, 1),
                &2,
            );
            let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_88, Message);
                    rt::temp!(t_90, AssertHelper);
                    Message::ctor(t_88.p());
                    let a_89 = t_88.live() as *const Message;
                    AssertHelper::ctor(
                        t_90.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_90.live(), a_89);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k3, 0)".as_ptr(),
                c"3".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k3, 0),
                &3,
            );
            let _gtest_ar_31 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_91, Message);
                    rt::temp!(t_93, AssertHelper);
                    Message::ctor(t_91.p());
                    let a_92 = t_91.live() as *const Message;
                    AssertHelper::ctor(
                        t_93.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_93.live(), a_92);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k3, 1)".as_ptr(),
                c"33".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k3, 1),
                &33,
            );
            let _gtest_ar_32 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_94, Message);
                    rt::temp!(t_96, AssertHelper);
                    Message::ctor(t_94.p());
                    let a_95 = t_94.live() as *const Message;
                    AssertHelper::ctor(
                        t_96.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        92,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_96.live(), a_95);
                }
            }
        }
        SnapshotTable_i32::turboshaft_Seal_94597(table);
        SnapshotTable_i32::StartNewSnapshot_initializer_list_Snapshot(
            table,
            initializer_list::<SnapshotTable_Snapshot<i32>> {
                __begin_: &[s1, s2] as *const [SnapshotTable_Snapshot<i32>; 2] as *const SnapshotTable_Snapshot<i32>,
                __size_: 2,
            },
            &NoChangeCallback { _empty: 0 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"1".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
                &1,
            );
            let _gtest_ar_33 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k2),
                &2,
            );
            let _gtest_ar_34 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_100, Message);
                    rt::temp!(t_102, AssertHelper);
                    Message::ctor(t_100.p());
                    let a_101 = t_100.live() as *const Message;
                    AssertHelper::ctor(
                        t_102.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_102.live(), a_101);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"3".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k3),
                &3,
            );
            let _gtest_ar_35 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_103, Message);
                    rt::temp!(t_105, AssertHelper);
                    Message::ctor(t_103.p());
                    let a_104 = t_103.live() as *const Message;
                    AssertHelper::ctor(
                        t_105.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_105.live(), a_104);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k4),
                &4,
            );
            let _gtest_ar_36 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = t_106.live() as *const Message;
                    AssertHelper::ctor(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        SnapshotTable_i32::turboshaft_Seal_94597(table);
        SnapshotTable_i32::StartNewSnapshot(table, s2, &NoChangeCallback { _empty: 0 });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"11".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
                &11,
            );
            let _gtest_ar_37 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_109, Message);
                    rt::temp!(t_111, AssertHelper);
                    Message::ctor(t_109.p());
                    let a_110 = t_109.live() as *const Message;
                    AssertHelper::ctor(
                        t_111.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_111.live(), a_110);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k2),
                &2,
            );
            let _gtest_ar_38 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_112, Message);
                    rt::temp!(t_114, AssertHelper);
                    Message::ctor(t_112.p());
                    let a_113 = t_112.live() as *const Message;
                    AssertHelper::ctor(
                        t_114.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_114.live(), a_113);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"33".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k3),
                &33,
            );
            let _gtest_ar_39 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_115, Message);
                    rt::temp!(t_117, AssertHelper);
                    Message::ctor(t_115.p());
                    let a_116 = t_115.live() as *const Message;
                    AssertHelper::ctor(
                        t_117.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_117.live(), a_116);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k4),
                &4,
            );
            let _gtest_ar_40 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_118, Message);
                    rt::temp!(t_120, AssertHelper);
                    Message::ctor(t_118.p());
                    let a_119 = t_118.live() as *const Message;
                    AssertHelper::ctor(
                        t_120.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_120.live(), a_119);
                }
            }
        }
        SnapshotTable_i32::Set_SnapshotTableKey_i32_NoKeyData(table, k3, 30);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"30".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k3),
                &30,
            );
            let _gtest_ar_41 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_121, Message);
                    rt::temp!(t_123, AssertHelper);
                    Message::ctor(t_121.p());
                    let a_122 = t_121.live() as *const Message;
                    AssertHelper::ctor(
                        t_123.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_123.live(), a_122);
                }
            }
        }
        let s4 = SnapshotTable_i32::turboshaft_Seal_94597(table);
        SnapshotTable_i32::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_initializer_list_Snapshot_Lambda_ref_NoChangeCa_2bc40(table, initializer_list::<SnapshotTable_Snapshot<i32>> { __begin_: &[s4, s2] as *const [SnapshotTable_Snapshot<i32>; 2] as *const SnapshotTable_Snapshot<i32>, __size_: 2 }, &SnapshotTableTest_BasicTest_Test_TestBody_Lambda_112 { k3: &raw mut k3 }, &NoChangeCallback { _empty: 0 });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"11".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
                &11,
            );
            let _gtest_ar_42 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_124, Message);
                    rt::temp!(t_126, AssertHelper);
                    Message::ctor(t_124.p());
                    let a_125 = t_124.live() as *const Message;
                    AssertHelper::ctor(
                        t_126.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_126.live(), a_125);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k2),
                &2,
            );
            let _gtest_ar_43 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_127, Message);
                    rt::temp!(t_129, AssertHelper);
                    Message::ctor(t_127.p());
                    let a_128 = t_127.live() as *const Message;
                    AssertHelper::ctor(
                        t_129.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_129.live(), a_128);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"63".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k3),
                &63,
            );
            let _gtest_ar_44 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_130, Message);
                    rt::temp!(t_132, AssertHelper);
                    Message::ctor(t_130.p());
                    let a_131 = t_130.live() as *const Message;
                    AssertHelper::ctor(
                        t_132.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_132.live(), a_131);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k4),
                &4,
            );
            let _gtest_ar_45 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_133, Message);
                    rt::temp!(t_135, AssertHelper);
                    Message::ctor(t_133.p());
                    let a_134 = t_133.live() as *const Message;
                    AssertHelper::ctor(
                        t_135.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_135.live(), a_134);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k3, 0)".as_ptr(),
                c"30".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k3, 0),
                &30,
            );
            let _gtest_ar_46 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_136, Message);
                    rt::temp!(t_138, AssertHelper);
                    Message::ctor(t_136.p());
                    let a_137 = t_136.live() as *const Message;
                    AssertHelper::ctor(
                        t_138.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_138.live(), a_137);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k3, 1)".as_ptr(),
                c"33".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k3, 1),
                &33,
            );
            let _gtest_ar_47 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_139, Message);
                    rt::temp!(t_141, AssertHelper);
                    Message::ctor(t_139.p());
                    let a_140 = t_139.live() as *const Message;
                    AssertHelper::ctor(
                        t_141.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_141.live(), a_140);
                }
            }
        }
        SnapshotTable_i32::turboshaft_Seal_94597(table);
        SnapshotTable_i32::StartNewSnapshot(table, s2, &NoChangeCallback { _empty: 0 });
        SnapshotTable_i32::Set_SnapshotTableKey_i32_NoKeyData(table, k1, 5);
        // Creating a new key while the SnapshotTable is already in use. This is the
        // same as creating the key at the beginning.
        let mut k5 = SnapshotTable_i32::turboshaft_NewKey_T_ba651::<42>(table, -1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k5)".as_ptr(),
                c"-1".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k5),
                &-1,
            );
            let _gtest_ar_48 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_142, Message);
                    rt::temp!(t_144, AssertHelper);
                    Message::ctor(t_142.p());
                    let a_143 = t_142.live() as *const Message;
                    AssertHelper::ctor(
                        t_144.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_144.live(), a_143);
                }
            }
        }
        SnapshotTable_i32::Set_SnapshotTableKey_i32_NoKeyData(table, k5, 42);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k5)".as_ptr(),
                c"42".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k5),
                &42,
            );
            let _gtest_ar_49 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_145, Message);
                    rt::temp!(t_147, AssertHelper);
                    Message::ctor(t_145.p());
                    let a_146 = t_145.live() as *const Message;
                    AssertHelper::ctor(
                        t_147.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_147.live(), a_146);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"5".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
                &5,
            );
            let _gtest_ar_50 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_148, Message);
                    rt::temp!(t_150, AssertHelper);
                    Message::ctor(t_148.p());
                    let a_149 = t_148.live() as *const Message;
                    AssertHelper::ctor(
                        t_150.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_150.live(), a_149);
                }
            }
        }
        let s6 = SnapshotTable_i32::turboshaft_Seal_94597(table);
        // We're merging {s6} and {s1}, to make sure that {s1}'s behavior is correct
        // with regard to {k5}, which wasn't created yet when {s1} was sealed.
        SnapshotTable_i32::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_initializer_list_Snapshot_Lambda_ref_NoChangeCa_44934(table, initializer_list::<SnapshotTable_Snapshot<i32>> { __begin_: &[s6, s1] as *const [SnapshotTable_Snapshot<i32>; 2] as *const SnapshotTable_Snapshot<i32>, __size_: 2 }, &SnapshotTableTest_BasicTest_Test_TestBody_Lambda_143 { k1: &raw mut k1, k2: &raw mut k2, k3: &raw mut k3, k5: &raw mut k5 }, &NoChangeCallback { _empty: 0 });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"15".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
                &15,
            );
            let _gtest_ar_51 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_151, Message);
                    rt::temp!(t_153, AssertHelper);
                    Message::ctor(t_151.p());
                    let a_152 = t_151.live() as *const Message;
                    AssertHelper::ctor(
                        t_153.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_153.live(), a_152);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"22".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k2),
                &22,
            );
            let _gtest_ar_52 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_154, Message);
                    rt::temp!(t_156, AssertHelper);
                    Message::ctor(t_154.p());
                    let a_155 = t_154.live() as *const Message;
                    AssertHelper::ctor(
                        t_156.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_156.live(), a_155);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"36".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k3),
                &36,
            );
            let _gtest_ar_53 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_157, Message);
                    rt::temp!(t_159, AssertHelper);
                    Message::ctor(t_157.p());
                    let a_158 = t_157.live() as *const Message;
                    AssertHelper::ctor(
                        t_159.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_159.live(), a_158);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k4),
                &4,
            );
            let _gtest_ar_54 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_160, Message);
                    rt::temp!(t_162, AssertHelper);
                    Message::ctor(t_160.p());
                    let a_161 = t_160.live() as *const Message;
                    AssertHelper::ctor(
                        t_162.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_162.live(), a_161);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k5)".as_ptr(),
                c"127".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k5),
                &127,
            );
            let _gtest_ar_55 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_163, Message);
                    rt::temp!(t_165, AssertHelper);
                    Message::ctor(t_163.p());
                    let a_164 = t_163.live() as *const Message;
                    AssertHelper::ctor(
                        t_165.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_165.live(), a_164);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k1, 0)".as_ptr(),
                c"5".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k1, 0),
                &5,
            );
            let _gtest_ar_56 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_166, Message);
                    rt::temp!(t_168, AssertHelper);
                    Message::ctor(t_166.p());
                    let a_167 = t_166.live() as *const Message;
                    AssertHelper::ctor(
                        t_168.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_168.live(), a_167);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k1, 1)".as_ptr(),
                c"10".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k1, 1),
                &10,
            );
            let _gtest_ar_57 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_169, Message);
                    rt::temp!(t_171, AssertHelper);
                    Message::ctor(t_169.p());
                    let a_170 = t_169.live() as *const Message;
                    AssertHelper::ctor(
                        t_171.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_171.live(), a_170);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k2, 0)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k2, 0),
                &2,
            );
            let _gtest_ar_58 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_172, Message);
                    rt::temp!(t_174, AssertHelper);
                    Message::ctor(t_172.p());
                    let a_173 = t_172.live() as *const Message;
                    AssertHelper::ctor(
                        t_174.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_174.live(), a_173);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k2, 1)".as_ptr(),
                c"20".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k2, 1),
                &20,
            );
            let _gtest_ar_59 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_175, Message);
                    rt::temp!(t_177, AssertHelper);
                    Message::ctor(t_175.p());
                    let a_176 = t_175.live() as *const Message;
                    AssertHelper::ctor(
                        t_177.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_177.live(), a_176);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k3, 0)".as_ptr(),
                c"33".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k3, 0),
                &33,
            );
            let _gtest_ar_60 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_178, Message);
                    rt::temp!(t_180, AssertHelper);
                    Message::ctor(t_178.p());
                    let a_179 = t_178.live() as *const Message;
                    AssertHelper::ctor(
                        t_180.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_180.live(), a_179);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k3, 1)".as_ptr(),
                c"3".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k3, 1),
                &3,
            );
            let _gtest_ar_61 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_181, Message);
                    rt::temp!(t_183, AssertHelper);
                    Message::ctor(t_181.p());
                    let a_182 = t_181.live() as *const Message;
                    AssertHelper::ctor(
                        t_183.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_183.live(), a_182);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k5, 0)".as_ptr(),
                c"42".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k5, 0),
                &42,
            );
            let _gtest_ar_62 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_184, Message);
                    rt::temp!(t_186, AssertHelper);
                    Message::ctor(t_184.p());
                    let a_185 = t_184.live() as *const Message;
                    AssertHelper::ctor(
                        t_186.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_186.live(), a_185);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k5, 1)".as_ptr(),
                c"-1".as_ptr(),
                SnapshotTable_i32::turboshaft_GetPredecessorValue_T_i32_3cf25(table, k5, 1),
                &-1,
            );
            let _gtest_ar_63 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_187, Message);
                    rt::temp!(t_189, AssertHelper);
                    Message::ctor(t_187.p());
                    let a_188 = t_187.live() as *const Message;
                    AssertHelper::ctor(
                        t_189.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        174,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_189.live(), a_188);
                }
            }
        }
        // We're not setting anything else, but the merges should produce entries in
        // the log.
        let s7 = SnapshotTable_i32::turboshaft_Seal_94597(table);
        SnapshotTable_i32::StartNewSnapshot(table, s7, &NoChangeCallback { _empty: 0 });
        // We're checking that {s7} did indeed capture the merge entries, despite
        // that we didn't do any explicit Set.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"15".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
                &15,
            );
            let _gtest_ar_64 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_190, Message);
                    rt::temp!(t_192, AssertHelper);
                    Message::ctor(t_190.p());
                    let a_191 = t_190.live() as *const Message;
                    AssertHelper::ctor(
                        t_192.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_192.live(), a_191);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"22".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k2),
                &22,
            );
            let _gtest_ar_65 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_193, Message);
                    rt::temp!(t_195, AssertHelper);
                    Message::ctor(t_193.p());
                    let a_194 = t_193.live() as *const Message;
                    AssertHelper::ctor(
                        t_195.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_195.live(), a_194);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"36".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k3),
                &36,
            );
            let _gtest_ar_66 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_196, Message);
                    rt::temp!(t_198, AssertHelper);
                    Message::ctor(t_196.p());
                    let a_197 = t_196.live() as *const Message;
                    AssertHelper::ctor(
                        t_198.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_198.live(), a_197);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k4),
                &4,
            );
            let _gtest_ar_67 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_199, Message);
                    rt::temp!(t_201, AssertHelper);
                    Message::ctor(t_199.p());
                    let a_200 = t_199.live() as *const Message;
                    AssertHelper::ctor(
                        t_201.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_201.live(), a_200);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"table.Get(k5)".as_ptr(),
                c"127".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k5),
                &127,
            );
            let _gtest_ar_68 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_202, Message);
                    rt::temp!(t_204, AssertHelper);
                    Message::ctor(t_202.p());
                    let a_203 = t_202.live() as *const Message;
                    AssertHelper::ctor(
                        t_204.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_204.live(), a_203);
                }
            }
        }
        SnapshotTable_i32::turboshaft_Seal_94597(table);
    }
}

pub static SnapshotTableTest_BasicTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SnapshotTableTest_BasicTest_Test_test_info_() {
    *SnapshotTableTest_BasicTest_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c4d3_3c4d3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SnapshotTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BasicTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            GetTypeId_SnapshotTableTest(),
            SuiteApiResolver::<SnapshotTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<SnapshotTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                14,
            ),
            __Cr_unique_ptr_c4d3_3c4d3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SnapshotTableTest_BasicTest_Test>>(TestFactoryImpl::<
                    SnapshotTableTest_BasicTest_Test,
                >::internal_new_f354a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SnapshotTableTest_BasicTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SnapshotTableTest::dtor(this as *mut SnapshotTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_BasicTest_Test_TestBody_Lambda_63 {
    pub k1: *mut SnapshotTableKey_i32_NoKeyData,
    pub k2: *mut SnapshotTableKey_i32_NoKeyData,
    pub k3: *mut SnapshotTableKey_i32_NoKeyData,
}

impl SnapshotTableTest_BasicTest_Test_TestBody_Lambda_63 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: SnapshotTableKey_i32_NoKeyData, values: base_Vector_d161b<i32>) -> i32 {
        if key.op_eq(*(*this).k1) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"values[0]".as_ptr(),
                    c"10".as_ptr(),
                    values.op_index(0),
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            65,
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
                    c"values[1]".as_ptr(),
                    c"11".as_ptr(),
                    values.op_index(1),
                    &11,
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            66,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        } else if key.op_eq(*(*this).k2) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"values[0]".as_ptr(),
                    c"20".as_ptr(),
                    values.op_index(0),
                    &20,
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            68,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"values[1]".as_ptr(),
                    c"2".as_ptr(),
                    values.op_index(1),
                    &2,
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            69,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        } else if key.op_eq(*(*this).k3) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"values[0]".as_ptr(),
                    c"3".as_ptr(),
                    values.op_index(0),
                    &3,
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            71,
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
                    c"values[1]".as_ptr(),
                    c"33".as_ptr(),
                    values.op_index(1),
                    &33,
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            72,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
        } else {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(false),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_22, basic_string<i8>);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc"
                                    .as_ptr(),
                                __size_: 67,
                                _of: std::marker::PhantomData,
                            },
                            74,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_22.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"false".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_22.live()
                            }),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
        (*values.op_index(0)).wrapping_add(*values.op_index(1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_BasicTest_Test_TestBody_Lambda_112 {
    pub k3: *mut SnapshotTableKey_i32_NoKeyData,
}

impl SnapshotTableTest_BasicTest_Test_TestBody_Lambda_112 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: SnapshotTableKey_i32_NoKeyData, values: base_Vector_d161b<i32>) -> i32 {
        if key.op_eq(*(*this).k3) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"values[0]".as_ptr(),
                    c"30".as_ptr(),
                    values.op_index(0),
                    &30,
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            114,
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
                    c"values[1]".as_ptr(),
                    c"33".as_ptr(),
                    values.op_index(1),
                    &33,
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            115,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        } else {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(false),
                    expected_result: true,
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
                                __data_: c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc"
                                    .as_ptr(),
                                __size_: 67,
                                _of: std::marker::PhantomData,
                            },
                            117,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_10.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"false".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_10.live()
                            }),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        (*values.op_index(0)).wrapping_add(*values.op_index(1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_BasicTest_Test_TestBody_Lambda_143 {
    pub k1: *mut SnapshotTableKey_i32_NoKeyData,
    pub k2: *mut SnapshotTableKey_i32_NoKeyData,
    pub k3: *mut SnapshotTableKey_i32_NoKeyData,
    pub k5: *mut SnapshotTableKey_i32_NoKeyData,
}

impl SnapshotTableTest_BasicTest_Test_TestBody_Lambda_143 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: SnapshotTableKey_i32_NoKeyData, values: base_Vector_d161b<i32>) -> i32 {
        if key.op_eq(*(*this).k1) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"values[1]".as_ptr(),
                    c"10".as_ptr(),
                    values.op_index(1),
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            145,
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
                    c"values[0]".as_ptr(),
                    c"5".as_ptr(),
                    values.op_index(0),
                    &5,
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            146,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        } else if key.op_eq(*(*this).k2) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"values[1]".as_ptr(),
                    c"20".as_ptr(),
                    values.op_index(1),
                    &20,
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            148,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"values[0]".as_ptr(),
                    c"2".as_ptr(),
                    values.op_index(0),
                    &2,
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            149,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        } else if key.op_eq(*(*this).k3) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"values[1]".as_ptr(),
                    c"3".as_ptr(),
                    values.op_index(1),
                    &3,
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            151,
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
                    c"values[0]".as_ptr(),
                    c"33".as_ptr(),
                    values.op_index(0),
                    &33,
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
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            152,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
        } else if key.op_eq(*(*this).k5) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"values[0]".as_ptr(),
                    c"42".as_ptr(),
                    values.op_index(0),
                    &42,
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
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            154,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"values[1]".as_ptr(),
                    c"-1".as_ptr(),
                    values.op_index(1),
                    &-1,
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
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            155,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            return 127;
        } else {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(false),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc"
                                    .as_ptr(),
                                __size_: 67,
                                _of: std::marker::PhantomData,
                            },
                            158,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"false".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_28.live()
                            }),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
        (*values.op_index(0)).wrapping_add(*values.op_index(1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_KeyData_Test {
    pub base: SnapshotTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_KeyData_Test_vtable {
    pub destroy: unsafe fn(*mut SnapshotTableTest_KeyData_Test),
    pub delete: unsafe fn(*mut SnapshotTableTest_KeyData_Test),
    pub SetUp: unsafe fn(*mut SnapshotTableTest_KeyData_Test),
    pub TearDown: unsafe fn(*mut SnapshotTableTest_KeyData_Test),
    pub TestBody: unsafe fn(*mut SnapshotTableTest_KeyData_Test),
    pub Setup: unsafe fn(*mut SnapshotTableTest_KeyData_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SnapshotTableTest_KeyData_Test_VTABLE: rt::Const<(rt::VTable<SnapshotTableTest_KeyData_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SnapshotTableTest_KeyData_Test_vtable {
            destroy: SnapshotTableTest_KeyData_Test::dtor,
            delete: |p0| unsafe {
                SnapshotTableTest_KeyData_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SnapshotTableTest_KeyData_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SnapshotTableTest_KeyData_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SnapshotTableTest::ctor(this as *mut SnapshotTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SnapshotTableTest_KeyData_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(table, SnapshotTable_i32_Data);
        SnapshotTable_i32_Data::ctor(table, zone);
        let _table = rt::guard(table);
        let mut k1 = SnapshotTable_i32_Data::turboshaft_NewKey_T_T_035b5(
            table,
            SnapshotTableTest_KeyData_Test_TestBody_Data { x: 5 },
            1,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"k1.data().x".as_ptr(),
                c"5".as_ptr(),
                &raw const (*SnapshotTableKey_i32_Data::data(&raw mut k1)).x,
                &5,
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SnapshotTableTest_KeyData_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SnapshotTableTest_KeyData_Test_test_info_() {
    *SnapshotTableTest_KeyData_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e23);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SnapshotTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"KeyData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    190,
                );
                t_2.live()
            },
            GetTypeId_SnapshotTableTest(),
            SuiteApiResolver::<SnapshotTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                190,
            ),
            SuiteApiResolver::<SnapshotTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                190,
            ),
            unique_ptr_5e23::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SnapshotTableTest_KeyData_Test>>(TestFactoryImpl::<
                    SnapshotTableTest_KeyData_Test,
                >::internal_new_b3dc3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SnapshotTableTest_KeyData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SnapshotTableTest::dtor(this as *mut SnapshotTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_KeyData_Test_TestBody_Data {
    pub x: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_ChangeCallback_Test {
    pub base: SnapshotTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_ChangeCallback_Test_vtable {
    pub destroy: unsafe fn(*mut SnapshotTableTest_ChangeCallback_Test),
    pub delete: unsafe fn(*mut SnapshotTableTest_ChangeCallback_Test),
    pub SetUp: unsafe fn(*mut SnapshotTableTest_ChangeCallback_Test),
    pub TearDown: unsafe fn(*mut SnapshotTableTest_ChangeCallback_Test),
    pub TestBody: unsafe fn(*mut SnapshotTableTest_ChangeCallback_Test),
    pub Setup: unsafe fn(*mut SnapshotTableTest_ChangeCallback_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SnapshotTableTest_ChangeCallback_Test_VTABLE: rt::Const<(
    rt::VTable<SnapshotTableTest_ChangeCallback_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SnapshotTableTest_ChangeCallback_Test_vtable {
        destroy: SnapshotTableTest_ChangeCallback_Test::dtor,
        delete: |p0| unsafe {
            SnapshotTableTest_ChangeCallback_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SnapshotTableTest_ChangeCallback_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SnapshotTableTest_ChangeCallback_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SnapshotTableTest::ctor(this as *mut SnapshotTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SnapshotTableTest_ChangeCallback_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(table, SnapshotTable_i32);
        SnapshotTable_i32::ctor(table, zone);
        let _table = rt::guard(table);
        let mut k1 = SnapshotTable_i32::turboshaft_NewKey_T_ba651::<42>(table, 1);
        SnapshotTable_i32::StartNewSnapshot_initializer_list_Snapshot(
            table,
            initializer_list::<SnapshotTable_Snapshot<i32>>::new(),
            &NoChangeCallback { _empty: 0 },
        );
        SnapshotTable_i32::Set_SnapshotTableKey_i32_NoKeyData(table, k1, 5);
        let s1 = SnapshotTable_i32::turboshaft_Seal_94597(table);
        let mut invoked: i32 = 0;
        SnapshotTable_i32::StartNewSnapshot_Lambda_initializer_list_Snapshot(
            table,
            initializer_list::<SnapshotTable_Snapshot<i32>>::new(),
            &SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222 { invoked: &raw mut invoked, k1: &raw mut k1 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"invoked".as_ptr(), c"1".as_ptr(), &raw const invoked, &1);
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        SnapshotTable_i32::Set_SnapshotTableKey_i32_NoKeyData(table, k1, 7);
        let s2 = SnapshotTable_i32::turboshaft_Seal_94597(table);
        invoked = 0;
        SnapshotTable_i32::StartNewSnapshot_Lambda_Lambda_initializer_list_Snapshot(
            table,
            initializer_list::<SnapshotTable_Snapshot<i32>> {
                __begin_: &[s1, s2] as *const [SnapshotTable_Snapshot<i32>; 2] as *const SnapshotTable_Snapshot<i32>,
                __size_: 2,
            },
            &SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_235 { k1: &raw mut k1 },
            &SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241 { invoked: &raw mut invoked, k1: &raw mut k1 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"invoked".as_ptr(), c"2".as_ptr(), &raw const invoked, &2);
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        260,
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
                c"table.Get(k1)".as_ptr(),
                c"10".as_ptr(),
                SnapshotTable_i32::turboshaft_Get_T_const_c099d(table, k1),
                &10,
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static SnapshotTableTest_ChangeCallback_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SnapshotTableTest_ChangeCallback_Test_test_info_() {
    *SnapshotTableTest_ChangeCallback_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3db5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SnapshotTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            GetTypeId_SnapshotTableTest(),
            SuiteApiResolver::<SnapshotTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<SnapshotTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                208,
            ),
            unique_ptr_3db5::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SnapshotTableTest_ChangeCallback_Test>>(TestFactoryImpl::<
                        SnapshotTableTest_ChangeCallback_Test,
                    >::internal_new_1b83d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SnapshotTableTest_ChangeCallback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SnapshotTableTest::dtor(this as *mut SnapshotTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222 {
    pub invoked: *mut i32,
    pub k1: *mut SnapshotTableKey_i32_NoKeyData,
}

impl SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: SnapshotTableKey_i32_NoKeyData, old_value: i32, new_value: i32) {
        *(*this).invoked = (*(*this).invoked).wrapping_add(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_5151(&raw mut gtest_ar, c"key".as_ptr(), c"k1".as_ptr(), &raw const key, (*this).k1);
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        224,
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
                c"old_value".as_ptr(),
                c"5".as_ptr(),
                &raw const old_value,
                &5,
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        225,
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
                c"new_value".as_ptr(),
                c"1".as_ptr(),
                &raw const new_value,
                &1,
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_235 {
    pub k1: *mut SnapshotTableKey_i32_NoKeyData,
}

impl SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_235 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: SnapshotTableKey_i32_NoKeyData, values: base_Vector_d161b<i32>) -> i32 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_5151(&raw mut gtest_ar, c"key".as_ptr(), c"k1".as_ptr(), &raw const key, (*this).k1);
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"values[0]".as_ptr(), c"5".as_ptr(), values.op_index(0), &5);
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"values[1]".as_ptr(), c"7".as_ptr(), values.op_index(1), &7);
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        10
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241 {
    pub invoked: *mut i32,
    pub k1: *mut SnapshotTableKey_i32_NoKeyData,
}

impl SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: SnapshotTableKey_i32_NoKeyData, old_value: i32, new_value: i32) {
        // We are invoked twice because the table is rolled back first and then
        // merged. But the only important invariant we should rely on is that
        // the updates collectively transform the table into the new state.
        let v_1 = *(*this).invoked;
        *(*this).invoked = v_1.wrapping_add(1);
        match v_1 {
            0 => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_5151(
                        &raw mut gtest_ar,
                        c"key".as_ptr(),
                        c"k1".as_ptr(),
                        &raw const key,
                        (*this).k1,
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
                                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                247,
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
                        c"old_value".as_ptr(),
                        c"7".as_ptr(),
                        &raw const old_value,
                        &7,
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
                                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                248,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"new_value".as_ptr(),
                        c"1".as_ptr(),
                        &raw const new_value,
                        &1,
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_8, Message);
                            rt::temp!(t_10, AssertHelper);
                            Message::ctor(t_8.p());
                            let a_9 = t_8.live() as *const Message;
                            AssertHelper::ctor(
                                t_10.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                249,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_10.live(), a_9);
                        }
                    }
                }
            }
            1 => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_5151(
                        &raw mut gtest_ar,
                        c"key".as_ptr(),
                        c"k1".as_ptr(),
                        &raw const key,
                        (*this).k1,
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_11, Message);
                            rt::temp!(t_13, AssertHelper);
                            Message::ctor(t_11.p());
                            let a_12 = t_11.live() as *const Message;
                            AssertHelper::ctor(
                                t_13.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                252,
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
                        c"old_value".as_ptr(),
                        c"1".as_ptr(),
                        &raw const old_value,
                        &1,
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_14, Message);
                            rt::temp!(t_16, AssertHelper);
                            Message::ctor(t_14.p());
                            let a_15 = t_14.live() as *const Message;
                            AssertHelper::ctor(
                                t_16.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                253,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_16.live(), a_15);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"new_value".as_ptr(),
                        c"10".as_ptr(),
                        &raw const new_value,
                        &10,
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_17, Message);
                            rt::temp!(t_19, AssertHelper);
                            Message::ctor(t_17.p());
                            let a_18 = t_17.live() as *const Message;
                            AssertHelper::ctor(
                                t_19.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                254,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_19.live(), a_18);
                        }
                    }
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_ChangeTrackingSnapshotTable_Test {
    pub base: SnapshotTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_ChangeTrackingSnapshotTable_Test_vtable {
    pub destroy: unsafe fn(*mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test),
    pub delete: unsafe fn(*mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test),
    pub SetUp: unsafe fn(*mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test),
    pub TearDown: unsafe fn(*mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test),
    pub TestBody: unsafe fn(*mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test),
    pub Setup:
        unsafe fn(*mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SnapshotTableTest_ChangeTrackingSnapshotTable_Test_VTABLE: rt::Const<(
    rt::VTable<SnapshotTableTest_ChangeTrackingSnapshotTable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SnapshotTableTest_ChangeTrackingSnapshotTable_Test_vtable {
        destroy: SnapshotTableTest_ChangeTrackingSnapshotTable_Test::dtor,
        delete: |p0| unsafe {
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SnapshotTableTest_ChangeTrackingSnapshotTable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SnapshotTableTest_ChangeTrackingSnapshotTable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SnapshotTableTest::ctor(this as *mut SnapshotTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SnapshotTableTest_ChangeTrackingSnapshotTable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(table, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table);
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table::ctor(table, zone);
        let _table = rt::guard(table);
        let k1 = ChangeTrackingSnapshotTable_Table_bool_KeyData::NewKey_KeyData_bool(
            table as *mut ChangeTrackingSnapshotTable_Table_bool_KeyData,
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData { id: 5 },
            true,
        );
        let k2 = ChangeTrackingSnapshotTable_Table_bool_KeyData::NewKey_KeyData_bool(
            table as *mut ChangeTrackingSnapshotTable_Table_bool_KeyData,
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData { id: 7 },
            false,
        );
        ChangeTrackingSnapshotTable_Table_bool_KeyData::turboshaft_StartNewSnapshot_initializer_list_Snapshot_2a412(
            table as *mut ChangeTrackingSnapshotTable_Table_bool_KeyData,
            std__initializer_list_Snapshot_6f237::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_2 = rt::room!([i32; 1]);
                rt::temp!(t_1, set_i32);
                EqHelper::Compare_set_i32_set_i32(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({5})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        set_i32::ctor_initializer_list_i32(
                            t_1.p(),
                            initializer_list::<i32> {
                                __begin_: {
                                    t_2 = [5];
                                    &raw const t_2
                                } as *const i32,
                                __size_: 1,
                            },
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_1.live()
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        297,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        ChangeTrackingSnapshotTable_Table_bool_KeyData::Set_SnapshotTableKey_bool_KeyData(
            table as *mut ChangeTrackingSnapshotTable_Table_bool_KeyData,
            k2,
            true,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_7 = rt::room!([i32; 2]);
                rt::temp!(t_6, set_i32);
                EqHelper::Compare_set_i32_set_i32(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({5, 7})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        set_i32::ctor_initializer_list_i32(
                            t_6.p(),
                            initializer_list::<i32> {
                                __begin_: {
                                    t_7 = [5, 7];
                                    &raw const t_7
                                } as *const i32,
                                __size_: 2,
                            },
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_6.live()
                    },
                );
            }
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        299,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let s1 = SnapshotTable_bool_KeyData::turboshaft_Seal_6d017(table as *mut SnapshotTable_bool_KeyData);
        ChangeTrackingSnapshotTable_Table_bool_KeyData::turboshaft_StartNewSnapshot_initializer_list_Snapshot_2a412(
            table as *mut ChangeTrackingSnapshotTable_Table_bool_KeyData,
            std__initializer_list_Snapshot_6f237::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_12 = rt::room!([i32; 1]);
                rt::temp!(t_11, set_i32);
                EqHelper::Compare_set_i32_set_i32(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({5})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        set_i32::ctor_initializer_list_i32(
                            t_11.p(),
                            initializer_list::<i32> {
                                __begin_: {
                                    t_12 = [5];
                                    &raw const t_12
                                } as *const i32,
                                __size_: 1,
                            },
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_11.live()
                    },
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        303,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        ChangeTrackingSnapshotTable_Table_bool_KeyData::Set_SnapshotTableKey_bool_KeyData(
            table as *mut ChangeTrackingSnapshotTable_Table_bool_KeyData,
            k1,
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, set_i32);
                EqHelper::Compare_set_i32_set_i32(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        set_i32::ctor_initializer_list_i32(
                            t_16.p(),
                            initializer_list::<i32>::new(),
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_16.live()
                    },
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        ChangeTrackingSnapshotTable_Table_bool_KeyData::Set_SnapshotTableKey_bool_KeyData(
            table as *mut ChangeTrackingSnapshotTable_Table_bool_KeyData,
            k2,
            true,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_21 = rt::room!([i32; 1]);
                rt::temp!(t_20, set_i32);
                EqHelper::Compare_set_i32_set_i32(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({7})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        set_i32::ctor_initializer_list_i32(
                            t_20.p(),
                            initializer_list::<i32> {
                                __begin_: {
                                    t_21 = [7];
                                    &raw const t_21
                                } as *const i32,
                                __size_: 1,
                            },
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_20.live()
                    },
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let s2 = SnapshotTable_bool_KeyData::turboshaft_Seal_6d017(table as *mut SnapshotTable_bool_KeyData);
        ChangeTrackingSnapshotTable_Table_bool_KeyData::turboshaft_StartNewSnapshot_Lambda_initializer_list_Snapshot_Lambda_ref_549_6c4b1(table as *mut ChangeTrackingSnapshotTable_Table_bool_KeyData, std__initializer_list_Snapshot_6f237 { __begin_: &[s1, s2] as *const [SnapshotTable_Snapshot<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>; 2] as *const SnapshotTable_Snapshot<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>, __size_: 2 }, &SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311 { _empty: 0 });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_26 = rt::room!([i32; 1]);
                rt::temp!(t_25, set_i32);
                EqHelper::Compare_set_i32_set_i32(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({5})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        set_i32::ctor_initializer_list_i32(
                            t_25.p(),
                            initializer_list::<i32> {
                                __begin_: {
                                    t_26 = [5];
                                    &raw const t_26
                                } as *const i32,
                                __size_: 1,
                            },
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_25.live()
                    },
                );
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        315,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        SnapshotTable_bool_KeyData::turboshaft_Seal_6d017(table as *mut SnapshotTable_bool_KeyData);
        ChangeTrackingSnapshotTable_Table_bool_KeyData::turboshaft_StartNewSnapshot_Lambda_initializer_list_Snapshot_Lambda_ref_549_f146c(table as *mut ChangeTrackingSnapshotTable_Table_bool_KeyData, std__initializer_list_Snapshot_6f237 { __begin_: &[s1, s2] as *const [SnapshotTable_Snapshot<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>; 2] as *const SnapshotTable_Snapshot<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>, __size_: 2 }, &SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319 { _empty: 0 });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_31 = rt::room!([i32; 2]);
                rt::temp!(t_30, set_i32);
                EqHelper::Compare_set_i32_set_i32(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({5, 7})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        set_i32::ctor_initializer_list_i32(
                            t_30.p(),
                            initializer_list::<i32> {
                                __begin_: {
                                    t_31 = [5, 7];
                                    &raw const t_31
                                } as *const i32,
                                __size_: 2,
                            },
                            rt::zeroed!(__Cr_less_755af<i32>),
                        );
                        t_30.live()
                    },
                );
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
        SnapshotTable_bool_KeyData::turboshaft_Seal_6d017(table as *mut SnapshotTable_bool_KeyData);
    }
}

pub static SnapshotTableTest_ChangeTrackingSnapshotTable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SnapshotTableTest_ChangeTrackingSnapshotTable_Test_test_info_() {
    *SnapshotTableTest_ChangeTrackingSnapshotTable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f8fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SnapshotTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeTrackingSnapshotTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    264,
                );
                t_2.live()
            },
            GetTypeId_SnapshotTableTest(),
            SuiteApiResolver::<SnapshotTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                264,
            ),
            SuiteApiResolver::<SnapshotTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                264,
            ),
            unique_ptr_f8fa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SnapshotTableTest_ChangeTrackingSnapshotTable_Test>>(
                    TestFactoryImpl::<SnapshotTableTest_ChangeTrackingSnapshotTable_Test>::internal_new_8b9f7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SnapshotTableTest_ChangeTrackingSnapshotTable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SnapshotTableTest::dtor(this as *mut SnapshotTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData {
    pub id: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table {
    pub base: ChangeTrackingSnapshotTable_Table_bool_KeyData,
    pub active_keys: set_i32,
}

impl rt::Destroy for SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table) {
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table::dtor(this)
    }
}

impl SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        ChangeTrackingSnapshotTable_Table_bool_KeyData::ctor(
            this as *mut ChangeTrackingSnapshotTable_Table_bool_KeyData,
            p1,
        );
        set_i32::ctor(&raw mut (*this).active_keys);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        set_i32::__Cr_dtor_92975(&raw mut (*this).active_keys);
        ChangeTrackingSnapshotTable_Table_bool_KeyData::dtor::<32, 32>(
            this as *mut ChangeTrackingSnapshotTable_Table_bool_KeyData,
        );
    }

    #[inline]
    pub unsafe fn OnNewKey(this: *mut Self, mut key: SnapshotTableKey_bool_KeyData, value: bool) {
        if value {
            set_i32::__Cr_insert_i32_ref_4ba5f(
                &raw mut (*this).active_keys,
                &raw const (*SnapshotTableKey_bool_KeyData::data(&raw mut key)).id,
            );
        }
    }

    #[inline]
    pub unsafe fn OnValueChange(
        this: *mut Self,
        mut key: SnapshotTableKey_bool_KeyData,
        old_value: bool,
        new_value: bool,
    ) {
        if old_value && !new_value {
            set_i32::erase_i32_ref(
                &raw mut (*this).active_keys,
                &raw const (*SnapshotTableKey_bool_KeyData::data(&raw mut key)).id,
            );
        } else if !old_value && new_value {
            set_i32::__Cr_insert_i32_ref_4ba5f(
                &raw mut (*this).active_keys,
                &raw const (*SnapshotTableKey_bool_KeyData::data(&raw mut key)).id,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311 {
    pub _empty: u8,
}

impl SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: SnapshotTableKey_bool_KeyData, values: base_Vector_d161b<bool>) -> i32 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"values.size()".as_ptr(),
                c"2u".as_ptr(),
                &values.size(),
                &2,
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        312,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        (*values.op_index(0) ^ *values.op_index(1)) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319 {
    pub _empty: u8,
}

impl SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: SnapshotTableKey_bool_KeyData, values: base_Vector_d161b<bool>) -> bool {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"values.size()".as_ptr(),
                c"2u".as_ptr(),
                &values.size(),
                &2,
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
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *values.op_index(0) || *values.op_index(1)
    }
}
