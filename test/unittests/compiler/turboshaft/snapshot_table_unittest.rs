// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/snapshot-table-unittest.cc

use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrSnapshotTableTestBasicTestTest, UniquePtrSnapshotTableTestChangeCallbackTest,
    UniquePtrSnapshotTableTestChangeTrackingSnapshotTableTest, UniquePtrSnapshotTableTestKeyDataTest, allocator,
    make_unique,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::__tree_node_2;
use crate::src::base::logging::unreachable;
use crate::src::base::vector::ConstVector;
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, NoChangeCallback, NoKeyData, OnValueChange, SnapshotTable, SnapshotTableBool,
    SnapshotTableEntryNoKeyData, SnapshotTableI32, SnapshotTableKey, SnapshotTableKeyBool, SnapshotTableKeyI32,
    SnapshotTableSnapshot,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_snapshot_table_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest {
    pub base: TestWithPlatform,
}

impl SnapshotTableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(SNAPSHOT_TABLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithPlatform::destroy(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestVtable {
    pub destroy: unsafe fn(*mut SnapshotTableTest),
    pub delete: unsafe fn(*mut SnapshotTableTest),
    pub set_up: unsafe fn(*mut SnapshotTableTest),
    pub tear_down: unsafe fn(*mut SnapshotTableTest),
    pub test_body: unsafe fn(*mut SnapshotTableTest),
    pub setup: unsafe fn(*mut SnapshotTableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SNAPSHOT_TABLE_TEST_VTABLE: rt::Const<(rt::VTable<SnapshotTableTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SnapshotTableTestVtable {
            destroy: SnapshotTableTest::destroy,
            delete: |p0| unsafe {
                SnapshotTableTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestBasicTestTest {
    pub base: SnapshotTableTest,
}

impl SnapshotTableTestBasicTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        rt::object!(table = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::construct(zone));
        let _1 = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::new_key::<42>(table, 1);
        let _2 = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::new_key::<42>(table, 2);
        let _3 = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::new_key::<42>(table, 3);
        let _4 = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::new_key::<42>(table, 4);
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::start_new_snapshot_initializer_list(
            table,
            initializer_list::<SnapshotTableSnapshot<i32>>::new(),
            &NoChangeCallback { _empty: 0 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"1".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _2),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"3".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _3),
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _4),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::set(table, _1, 10);
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::set(table, _2, 20);
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::set(table, _4, 4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"10".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &10,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"20".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _2),
                &20,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"3".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _3),
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _4),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let s1 = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::seal(table);
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::start_new_snapshot_initializer_list(
            table,
            initializer_list::<SnapshotTableSnapshot<i32>>::new(),
            &NoChangeCallback { _empty: 0 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"1".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _2),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"3".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _3),
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _4),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::set(table, _1, 11);
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::set(table, _3, 33);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"11".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &11,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _2),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"33".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _3),
                &33,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _4),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let s2 = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::seal(table);
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::start_new_snapshot_snapshot_table_snapshot(
            table,
            s2,
            &NoChangeCallback { _empty: 0 },
        );
        // Assignments of the same value are ignored.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"11".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &11,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::set(table, _1, 11);
        // Sealing an empty snapshot does not produce a new snapshot.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<SnapshotTableSnapshot<i32>, SnapshotTableSnapshot<i32>>(
                &raw mut gtest_ar,
                c"table.Seal()".as_ptr(),
                c"s2".as_ptr(),
                &SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::seal(table),
                &raw const s2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::start_new_snapshot_initializer_list_closure(
            table,
            initializer_list::of(&[s1, s2]),
            move |key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
                  values: ConstVector<i32>|
                  -> i32 {
                if key.eq(_1) {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[0]".as_ptr(),
                            c"10".as_ptr(),
                            values.index(0),
                            &10,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    65,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[1]".as_ptr(),
                            c"11".as_ptr(),
                            values.index(1),
                            &11,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    66,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                } else if key.eq(_2) {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[0]".as_ptr(),
                            c"20".as_ptr(),
                            values.index(0),
                            &20,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    68,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[1]".as_ptr(),
                            c"2".as_ptr(),
                            values.index(1),
                            &2,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    69,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                } else if key.eq(_3) {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[0]".as_ptr(),
                            c"3".as_ptr(),
                            values.index(0),
                            &3,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    71,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[1]".as_ptr(),
                            c"33".as_ptr(),
                            values.index(1),
                            &33,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    72,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                } else {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(false),
                                expected_result: true
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    string_view::of(
                                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                                    ),
                                    74,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"false".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
                (*values.index(0)).wrapping_add(*values.index(1))
            },
            &NoChangeCallback { _empty: 0 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"21".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &21,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"22".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _2),
                &22,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"36".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _3),
                &36,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _4),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::set(table, _1, 40);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"40".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &40,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"22".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _2),
                &22,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"36".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _3),
                &36,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _4),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k1, 0)".as_ptr(),
                c"10".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _1, 0),
                &10,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k1, 1)".as_ptr(),
                c"11".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _1, 1),
                &11,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k2, 0)".as_ptr(),
                c"20".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _2, 0),
                &20,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k2, 1)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _2, 1),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k3, 0)".as_ptr(),
                c"3".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _3, 0),
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k3, 1)".as_ptr(),
                c"33".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _3, 1),
                &33,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        92,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::seal(table);
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::start_new_snapshot_initializer_list(
            table,
            initializer_list::of(&[s1, s2]),
            &NoChangeCallback { _empty: 0 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"1".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _2),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"3".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _3),
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _4),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::seal(table);
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::start_new_snapshot_snapshot_table_snapshot(
            table,
            s2,
            &NoChangeCallback { _empty: 0 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"11".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &11,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _2),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"33".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _3),
                &33,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _4),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::set(table, _3, 30);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"30".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _3),
                &30,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let s4 = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::seal(table);
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::start_new_snapshot_initializer_list_closure(
            table,
            initializer_list::of(&[s4, s2]),
            move |key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
                  values: ConstVector<i32>|
                  -> i32 {
                if key.eq(_3) {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[0]".as_ptr(),
                            c"30".as_ptr(),
                            values.index(0),
                            &30,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    114,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[1]".as_ptr(),
                            c"33".as_ptr(),
                            values.index(1),
                            &33,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    115,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                } else {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(false),
                                expected_result: true
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    string_view::of(
                                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                                    ),
                                    117,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"false".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
                (*values.index(0)).wrapping_add(*values.index(1))
            },
            &NoChangeCallback { _empty: 0 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"11".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &11,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _2),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"63".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _3),
                &63,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _4),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k3, 0)".as_ptr(),
                c"30".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _3, 0),
                &30,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k3, 1)".as_ptr(),
                c"33".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _3, 1),
                &33,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::seal(table);
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::start_new_snapshot_snapshot_table_snapshot(
            table,
            s2,
            &NoChangeCallback { _empty: 0 },
        );
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::set(table, _1, 5);
        // Creating a new key while the SnapshotTable is already in use. This is the
        // same as creating the key at the beginning.
        let _5 = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::new_key::<42>(table, -1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k5)".as_ptr(),
                c"-1".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _5),
                &-1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::set(table, _5, 42);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k5)".as_ptr(),
                c"42".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _5),
                &42,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"5".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &5,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let s6 = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::seal(table);
        // We're merging {s6} and {s1}, to make sure that {s1}'s behavior is correct
        // with regard to {k5}, which wasn't created yet when {s1} was sealed.
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::start_new_snapshot_initializer_list_closure(
            table,
            initializer_list::of(&[s6, s1]),
            move |key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
                  values: ConstVector<i32>|
                  -> i32 {
                if key.eq(_1) {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[1]".as_ptr(),
                            c"10".as_ptr(),
                            values.index(1),
                            &10,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    145,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[0]".as_ptr(),
                            c"5".as_ptr(),
                            values.index(0),
                            &5,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    146,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                } else if key.eq(_2) {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[1]".as_ptr(),
                            c"20".as_ptr(),
                            values.index(1),
                            &20,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    148,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[0]".as_ptr(),
                            c"2".as_ptr(),
                            values.index(0),
                            &2,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    149,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                } else if key.eq(_3) {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[1]".as_ptr(),
                            c"3".as_ptr(),
                            values.index(1),
                            &3,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    151,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[0]".as_ptr(),
                            c"33".as_ptr(),
                            values.index(0),
                            &33,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    152,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                } else if key.eq(_5) {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[0]".as_ptr(),
                            c"42".as_ptr(),
                            values.index(0),
                            &42,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    154,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"values[1]".as_ptr(),
                            c"-1".as_ptr(),
                            values.index(1),
                            &-1,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    155,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    return 127;
                } else {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(false),
                                expected_result: true
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    string_view::of(
                                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                                    ),
                                    158,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"false".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
                (*values.index(0)).wrapping_add(*values.index(1))
            },
            &NoChangeCallback { _empty: 0 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"15".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &15,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"22".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _2),
                &22,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"36".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _3),
                &36,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _4),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k5)".as_ptr(),
                c"127".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _5),
                &127,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k1, 0)".as_ptr(),
                c"5".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _1, 0),
                &5,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k1, 1)".as_ptr(),
                c"10".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _1, 1),
                &10,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k2, 0)".as_ptr(),
                c"2".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _2, 0),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k2, 1)".as_ptr(),
                c"20".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _2, 1),
                &20,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k3, 0)".as_ptr(),
                c"33".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _3, 0),
                &33,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k3, 1)".as_ptr(),
                c"3".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _3, 1),
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k5, 0)".as_ptr(),
                c"42".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _5, 0),
                &42,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.GetPredecessorValue(k5, 1)".as_ptr(),
                c"-1".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get_predecessor_value(table, _5, 1),
                &-1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        174,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // We're not setting anything else, but the merges should produce entries in
        // the log.
        let s7 = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::seal(table);
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::start_new_snapshot_snapshot_table_snapshot(
            table,
            s7,
            &NoChangeCallback { _empty: 0 },
        );
        // We're checking that {s7} did indeed capture the merge entries, despite
        // that we didn't do any explicit Set.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"15".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &15,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k2)".as_ptr(),
                c"22".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _2),
                &22,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k3)".as_ptr(),
                c"36".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _3),
                &36,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k4)".as_ptr(),
                c"4".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _4),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k5)".as_ptr(),
                c"127".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _5),
                &127,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::seal(table);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SnapshotTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BasicTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                14,
            ))
            .0,
            get_type_id_snapshot_table_test(),
            SuiteApiResolver::<SnapshotTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<SnapshotTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                14,
            ),
            UniquePtrSnapshotTableTestBasicTestTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SnapshotTableTestBasicTestTest>,
                    UniquePtrSnapshotTableTestBasicTestTest,
                >(
                    TestFactoryImpl::<SnapshotTableTestBasicTestTest>::new_snapshot_table_test_basic_test_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl SnapshotTableTestBasicTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SnapshotTableTest::construct(this as *mut SnapshotTableTest);
        *(this as *mut *const rt::Table) = rt::table!(SNAPSHOT_TABLE_TEST_BASIC_TEST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SnapshotTableTest::destroy(this as *mut SnapshotTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestBasicTestTestVtable {
    pub destroy: unsafe fn(*mut SnapshotTableTestBasicTestTest),
    pub delete: unsafe fn(*mut SnapshotTableTestBasicTestTest),
    pub set_up: unsafe fn(*mut SnapshotTableTestBasicTestTest),
    pub tear_down: unsafe fn(*mut SnapshotTableTestBasicTestTest),
    pub test_body: unsafe fn(*mut SnapshotTableTestBasicTestTest),
    pub setup: unsafe fn(*mut SnapshotTableTestBasicTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SNAPSHOT_TABLE_TEST_BASIC_TEST_TEST_VTABLE: rt::Const<(rt::VTable<SnapshotTableTestBasicTestTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SnapshotTableTestBasicTestTestVtable {
            destroy: SnapshotTableTestBasicTestTest::destroy,
            delete: |p0| unsafe {
                SnapshotTableTestBasicTestTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SnapshotTableTestBasicTestTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestKeyDataTest {
    pub base: SnapshotTableTest,
}

impl SnapshotTableTestKeyDataTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        rt::object!(table = SnapshotTableI32::construct(zone));
        let mut _1 = SnapshotTableI32::new_key_with_initial_value_2::<32>(
            table,
            SnapshotTableTestKeyDataTestTestBodyData { x: 5 },
            1,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"k1.data().x".as_ptr(),
                c"5".as_ptr(),
                &raw const (*SnapshotTableKeyI32::data(&raw mut _1)).x,
                &5,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SNAPSHOT_TABLE_TEST_KEY_DATA_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_snapshot_table_test_key_data_test_test_info() {
    *SNAPSHOT_TABLE_TEST_KEY_DATA_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SnapshotTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"KeyData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                190,
            ))
            .0,
            get_type_id_snapshot_table_test(),
            SuiteApiResolver::<SnapshotTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                190,
            ),
            SuiteApiResolver::<SnapshotTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                190,
            ),
            UniquePtrSnapshotTableTestKeyDataTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SnapshotTableTestKeyDataTest>,
                    UniquePtrSnapshotTableTestKeyDataTest,
                >(
                    TestFactoryImpl::<SnapshotTableTestKeyDataTest>::new_snapshot_table_test_key_data_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestKeyDataTestTestBodyData {
    pub x: i32,
}

impl SnapshotTableTestKeyDataTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SnapshotTableTest::construct(this as *mut SnapshotTableTest);
        *(this as *mut *const rt::Table) = rt::table!(SNAPSHOT_TABLE_TEST_KEY_DATA_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SnapshotTableTest::destroy(this as *mut SnapshotTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestKeyDataTestVtable {
    pub destroy: unsafe fn(*mut SnapshotTableTestKeyDataTest),
    pub delete: unsafe fn(*mut SnapshotTableTestKeyDataTest),
    pub set_up: unsafe fn(*mut SnapshotTableTestKeyDataTest),
    pub tear_down: unsafe fn(*mut SnapshotTableTestKeyDataTest),
    pub test_body: unsafe fn(*mut SnapshotTableTestKeyDataTest),
    pub setup: unsafe fn(*mut SnapshotTableTestKeyDataTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SNAPSHOT_TABLE_TEST_KEY_DATA_TEST_VTABLE: rt::Const<(rt::VTable<SnapshotTableTestKeyDataTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SnapshotTableTestKeyDataTestVtable {
            destroy: SnapshotTableTestKeyDataTest::destroy,
            delete: |p0| unsafe {
                SnapshotTableTestKeyDataTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SnapshotTableTestKeyDataTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestChangeCallbackTest {
    pub base: SnapshotTableTest,
}

impl SnapshotTableTestChangeCallbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        rt::object!(table = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::construct(zone));
        let mut _1 = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::new_key::<42>(table, 1);
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::start_new_snapshot_initializer_list(
            table,
            initializer_list::<SnapshotTableSnapshot<i32>>::new(),
            &NoChangeCallback { _empty: 0 },
        );
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::set(table, _1, 5);
        let s1 = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::seal(table);
        let mut invoked: i32 = 0;
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::start_new_snapshot_initializer_list_i32(
            table,
            initializer_list::<SnapshotTableSnapshot<i32>>::new(),
            {
                let invoked = &raw mut invoked;
                let _1 = &raw mut _1;
                move |key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
                      old_value: i32,
                      new_value: i32| {
                    *invoked = (*invoked).wrapping_add(1);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<
                            SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
                            SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
                        >(
                            &raw mut gtest_ar, c"key".as_ptr(), c"k1".as_ptr(), &raw const key, _1
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    224,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"old_value".as_ptr(),
                            c"5".as_ptr(),
                            &raw const old_value,
                            &5,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    225,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"new_value".as_ptr(),
                            c"1".as_ptr(),
                            &raw const new_value,
                            &1,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                                    226,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                }
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"invoked".as_ptr(),
                c"1".as_ptr(),
                &raw const invoked,
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::set(table, _1, 7);
        let s2 = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::seal(table);
        invoked = 0;
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::start_new_snapshot_initializer_list_closure_i32(table, initializer_list::of(&[s1, s2]), {
            let _1 = &raw mut _1;
            move |key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, values: ConstVector<i32>| -> i32 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>(&raw mut gtest_ar, c"key".as_ptr(), c"k1".as_ptr(), &raw const key, _1);
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 236, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"values[0]".as_ptr(), c"5".as_ptr(), values.index(0), &5);
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 237, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"values[1]".as_ptr(), c"7".as_ptr(), values.index(1), &7);
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 238, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                10
            }
        }, {
            let invoked = &raw mut invoked;
            let _1 = &raw mut _1;
            move |key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, old_value: i32, new_value: i32| {
                // We are invoked twice because the table is rolled back first and then
                // merged. But the only important invariant we should rely on is that
                // the updates collectively transform the table into the new state.
                let v = *invoked;
                *invoked = v.wrapping_add(1);
                match v {
                    0 => {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>(&raw mut gtest_ar, c"key".as_ptr(), c"k1".as_ptr(), &raw const key, _1);
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 247, AssertionResult::failure_message(&raw const gtest_ar));
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"old_value".as_ptr(), c"7".as_ptr(), &raw const old_value, &7);
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 248, AssertionResult::failure_message(&raw const gtest_ar));
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"new_value".as_ptr(), c"1".as_ptr(), &raw const new_value, &1);
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 249, AssertionResult::failure_message(&raw const gtest_ar));
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    }
                    1 => {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>(&raw mut gtest_ar, c"key".as_ptr(), c"k1".as_ptr(), &raw const key, _1);
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 252, AssertionResult::failure_message(&raw const gtest_ar));
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"old_value".as_ptr(), c"1".as_ptr(), &raw const old_value, &1);
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 253, AssertionResult::failure_message(&raw const gtest_ar));
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"new_value".as_ptr(), c"10".as_ptr(), &raw const new_value, &10);
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 254, AssertionResult::failure_message(&raw const gtest_ar));
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
        });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"invoked".as_ptr(),
                c"2".as_ptr(),
                &raw const invoked,
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"table.Get(k1)".as_ptr(),
                c"10".as_ptr(),
                SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::get(table, _1),
                &10,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SNAPSHOT_TABLE_TEST_CHANGE_CALLBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_snapshot_table_test_change_callback_test_test_info() {
    *SNAPSHOT_TABLE_TEST_CHANGE_CALLBACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SnapshotTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ChangeCallback".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 208)).0, get_type_id_snapshot_table_test(), SuiteApiResolver::<SnapshotTableTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 208), SuiteApiResolver::<SnapshotTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 208), UniquePtrSnapshotTableTestChangeCallbackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SnapshotTableTestChangeCallbackTest>, UniquePtrSnapshotTableTestChangeCallbackTest>(TestFactoryImpl::<SnapshotTableTestChangeCallbackTest>::new_snapshot_table_test_change_callback_test())).0) as *mut TestFactoryBase)
    };
}

impl SnapshotTableTestChangeCallbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SnapshotTableTest::construct(this as *mut SnapshotTableTest);
        *(this as *mut *const rt::Table) = rt::table!(SNAPSHOT_TABLE_TEST_CHANGE_CALLBACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SnapshotTableTest::destroy(this as *mut SnapshotTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestChangeCallbackTestVtable {
    pub destroy: unsafe fn(*mut SnapshotTableTestChangeCallbackTest),
    pub delete: unsafe fn(*mut SnapshotTableTestChangeCallbackTest),
    pub set_up: unsafe fn(*mut SnapshotTableTestChangeCallbackTest),
    pub tear_down: unsafe fn(*mut SnapshotTableTestChangeCallbackTest),
    pub test_body: unsafe fn(*mut SnapshotTableTestChangeCallbackTest),
    pub setup: unsafe fn(*mut SnapshotTableTestChangeCallbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SNAPSHOT_TABLE_TEST_CHANGE_CALLBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<SnapshotTableTestChangeCallbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SnapshotTableTestChangeCallbackTestVtable {
        destroy: SnapshotTableTestChangeCallbackTest::destroy,
        delete: |p0| unsafe {
            SnapshotTableTestChangeCallbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SnapshotTableTestChangeCallbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestChangeTrackingSnapshotTableTest {
    pub base: SnapshotTableTest,
}

impl SnapshotTableTestChangeTrackingSnapshotTableTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        rt::object!(table = TestBodyTable::construct(zone));
        let _1 = ChangeTrackingSnapshotTable::<TestBodyTable, bool, TestBodyKeyData>::new_key_test_body_table(
            table as *mut ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData>,
            TestBodyKeyData { id: 5 },
            true,
        );
        let _2 = ChangeTrackingSnapshotTable::<TestBodyTable, bool, TestBodyKeyData>::new_key_test_body_table(
            table as *mut ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData>,
            TestBodyKeyData { id: 7 },
            false,
        );
        ChangeTrackingSnapshotTable::<TestBodyTable, bool, TestBodyKeyData>::start_new_snapshot_initializer_list(
            table as *mut ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData>,
            initializer_list::<SnapshotTableSnapshot<bool, TestBodyKeyData>>::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!([i32; 1]);
                rt::temp!(t_2, SetI32Allocator);
                EqHelper::compare_3::<SetI32Allocator, i32, less<i32>, __tree_node_2<i32>>(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({5})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        SetI32Allocator::construct_with_il(
                            t_2.p(),
                            initializer_list::<i32>::of({
                                t = [5];
                                &raw const t
                            }),
                            rt::zeroed!(less<i32>),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        297,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ChangeTrackingSnapshotTable::<TestBodyTable, bool, TestBodyKeyData>::set(
            table as *mut ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData>,
            _2,
            true,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!([i32; 2]);
                rt::temp!(t_2, SetI32Allocator);
                EqHelper::compare_3::<SetI32Allocator, i32, less<i32>, __tree_node_2<i32>>(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({5, 7})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        SetI32Allocator::construct_with_il(
                            t_2.p(),
                            initializer_list::<i32>::of({
                                t = [5, 7];
                                &raw const t
                            }),
                            rt::zeroed!(less<i32>),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        299,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let s1 = SnapshotTableBool::seal(table as *mut SnapshotTableBool);
        ChangeTrackingSnapshotTable::<TestBodyTable, bool, TestBodyKeyData>::start_new_snapshot_initializer_list(
            table as *mut ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData>,
            initializer_list::<SnapshotTableSnapshot<bool, TestBodyKeyData>>::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!([i32; 1]);
                rt::temp!(t_2, SetI32Allocator);
                EqHelper::compare_3::<SetI32Allocator, i32, less<i32>, __tree_node_2<i32>>(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({5})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        SetI32Allocator::construct_with_il(
                            t_2.p(),
                            initializer_list::<i32>::of({
                                t = [5];
                                &raw const t
                            }),
                            rt::zeroed!(less<i32>),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        303,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ChangeTrackingSnapshotTable::<TestBodyTable, bool, TestBodyKeyData>::set(
            table as *mut ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData>,
            _1,
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, SetI32Allocator);
                EqHelper::compare_3::<SetI32Allocator, i32, less<i32>, __tree_node_2<i32>>(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        SetI32Allocator::construct_with_il(
                            t.p(),
                            initializer_list::<i32>::new(),
                            rt::zeroed!(less<i32>),
                        );
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ChangeTrackingSnapshotTable::<TestBodyTable, bool, TestBodyKeyData>::set(
            table as *mut ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData>,
            _2,
            true,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!([i32; 1]);
                rt::temp!(t_2, SetI32Allocator);
                EqHelper::compare_3::<SetI32Allocator, i32, less<i32>, __tree_node_2<i32>>(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({7})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        SetI32Allocator::construct_with_il(
                            t_2.p(),
                            initializer_list::<i32>::of({
                                t = [7];
                                &raw const t
                            }),
                            rt::zeroed!(less<i32>),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let s2 = SnapshotTableBool::seal(table as *mut SnapshotTableBool);
        ChangeTrackingSnapshotTable::<TestBodyTable, bool, TestBodyKeyData>::start_new_snapshot_initializer_list_with_merge_fun(table as *mut ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData>, initializer_list::of(&[s1, s2]), |key: SnapshotTableKeyBool, values: ConstVector<bool>| -> i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(&raw mut gtest_ar, c"values.size()".as_ptr(), c"2u".as_ptr(), &values.size(), &2);
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 312, AssertionResult::failure_message(&raw const gtest_ar));
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            (*values.index(0) ^ *values.index(1)) as i32
        });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!([i32; 1]);
                rt::temp!(t_2, SetI32Allocator);
                EqHelper::compare_3::<SetI32Allocator, i32, less<i32>, __tree_node_2<i32>>(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({5})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        SetI32Allocator::construct_with_il(
                            t_2.p(),
                            initializer_list::<i32>::of({
                                t = [5];
                                &raw const t
                            }),
                            rt::zeroed!(less<i32>),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        315,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTableBool::seal(table as *mut SnapshotTableBool);
        ChangeTrackingSnapshotTable::<TestBodyTable, bool, TestBodyKeyData>::start_new_snapshot_initializer_list_with_merge_fun_2(table as *mut ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData>, initializer_list::of(&[s1, s2]), |key: SnapshotTableKeyBool, values: ConstVector<bool>| -> bool {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(&raw mut gtest_ar, c"values.size()".as_ptr(), c"2u".as_ptr(), &values.size(), &2);
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 320, AssertionResult::failure_message(&raw const gtest_ar));
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            *values.index(0) || *values.index(1)
        });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!([i32; 2]);
                rt::temp!(t_2, SetI32Allocator);
                EqHelper::compare_3::<SetI32Allocator, i32, less<i32>, __tree_node_2<i32>>(
                    &raw mut gtest_ar,
                    c"table.active_keys".as_ptr(),
                    c"std::set<int>({5, 7})".as_ptr(),
                    &raw const (*table).active_keys,
                    {
                        SetI32Allocator::construct_with_il(
                            t_2.p(),
                            initializer_list::<i32>::of({
                                t = [5, 7];
                                &raw const t
                            }),
                            rt::zeroed!(less<i32>),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SnapshotTableBool::seal(table as *mut SnapshotTableBool);
    }
}

pub static SNAPSHOT_TABLE_TEST_CHANGE_TRACKING_SNAPSHOT_TABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_snapshot_table_test_change_tracking_snapshot_table_test_test_info() {
    *SNAPSHOT_TABLE_TEST_CHANGE_TRACKING_SNAPSHOT_TABLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SnapshotTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ChangeTrackingSnapshotTable".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 264)).0, get_type_id_snapshot_table_test(), SuiteApiResolver::<SnapshotTableTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 264), SuiteApiResolver::<SnapshotTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".as_ptr(), 264), UniquePtrSnapshotTableTestChangeTrackingSnapshotTableTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SnapshotTableTestChangeTrackingSnapshotTableTest>, UniquePtrSnapshotTableTestChangeTrackingSnapshotTableTest>(TestFactoryImpl::<SnapshotTableTestChangeTrackingSnapshotTableTest>::new_snapshot_table_test_change_tracking_snapshot_table_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyKeyData {
    pub id: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyTable {
    pub base: ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData>,
    pub active_keys: SetI32Allocator,
}

impl TestBodyTable {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: *mut Zone) {
        ChangeTrackingSnapshotTable::<Self, bool, TestBodyKeyData>::construct(
            this as *mut ChangeTrackingSnapshotTable<Self, bool, TestBodyKeyData>,
            p1,
        );
        SetI32Allocator::construct(&raw mut (*this).active_keys);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SetI32Allocator::destroy_2(&raw mut (*this).active_keys);
        ChangeTrackingSnapshotTable::<Self, bool, TestBodyKeyData>::destroy::<32, 32>(
            this as *mut ChangeTrackingSnapshotTable<Self, bool, TestBodyKeyData>,
        );
    }

    #[inline]
    pub unsafe fn on_new_key(this: *mut Self, mut key: SnapshotTableKeyBool, value: bool) {
        if value {
            SetI32Allocator::insert_copy_i32(
                &raw mut (*this).active_keys,
                &raw const (*SnapshotTableKeyBool::data(&raw mut key)).id,
            );
        }
    }

    #[inline]
    pub unsafe fn on_value_change(this: *mut Self, mut key: SnapshotTableKeyBool, old_value: bool, new_value: bool) {
        if old_value && !new_value {
            SetI32Allocator::erase_k(
                &raw mut (*this).active_keys,
                &raw const (*SnapshotTableKeyBool::data(&raw mut key)).id,
            );
        } else if !old_value && new_value {
            SetI32Allocator::insert_copy_i32(
                &raw mut (*this).active_keys,
                &raw const (*SnapshotTableKeyBool::data(&raw mut key)).id,
            );
        }
    }
}

impl rt::Destroy for TestBodyTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestBodyTable) { TestBodyTable::destroy(this) }
}

impl SnapshotTableTestChangeTrackingSnapshotTableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SnapshotTableTest::construct(this as *mut SnapshotTableTest);
        *(this as *mut *const rt::Table) = rt::table!(SNAPSHOT_TABLE_TEST_CHANGE_TRACKING_SNAPSHOT_TABLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SnapshotTableTest::destroy(this as *mut SnapshotTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestChangeTrackingSnapshotTableTestVtable {
    pub destroy: unsafe fn(*mut SnapshotTableTestChangeTrackingSnapshotTableTest),
    pub delete: unsafe fn(*mut SnapshotTableTestChangeTrackingSnapshotTableTest),
    pub set_up: unsafe fn(*mut SnapshotTableTestChangeTrackingSnapshotTableTest),
    pub tear_down: unsafe fn(*mut SnapshotTableTestChangeTrackingSnapshotTableTest),
    pub test_body: unsafe fn(*mut SnapshotTableTestChangeTrackingSnapshotTableTest),
    pub setup: unsafe fn(*mut SnapshotTableTestChangeTrackingSnapshotTableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SNAPSHOT_TABLE_TEST_CHANGE_TRACKING_SNAPSHOT_TABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SnapshotTableTestChangeTrackingSnapshotTableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SnapshotTableTestChangeTrackingSnapshotTableTestVtable {
        destroy: SnapshotTableTestChangeTrackingSnapshotTableTest::destroy,
        delete: |p0| unsafe {
            SnapshotTableTestChangeTrackingSnapshotTableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SnapshotTableTestChangeTrackingSnapshotTableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(TestBodyTable as OnValueChange<bool, TestBodyKeyData>: on_value_change(this: *mut Self, key: SnapshotTableKeyBool, old_value: bool, new_value: bool) = Self::on_value_change);
