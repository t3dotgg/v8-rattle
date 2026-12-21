// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/snapshot-table-unittest.cc

use std::ptr;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrSnapshotTableTestBasicTestTest, UniquePtrSnapshotTableTestChangeCallbackTest,
    UniquePtrSnapshotTableTestChangeTrackingSnapshotTableTest, UniquePtrSnapshotTableTestKeyDataTest, allocator,
    make_unique,
};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::tree::__tree_node_2;
use crate::src::base::logging::unreachable;
use crate::src::base::vector::Vector;
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableEntryNoKeyData,
    SnapshotTableI32, SnapshotTableKey, SnapshotTableKeyBool, SnapshotTableSnapshot,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_snapshot_table_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTest {
    pub base: TestWithPlatform,
}

rt::derives!(SnapshotTableTest, base: TestWithPlatform);

impl SnapshotTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SNAPSHOT_TABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
        type_info: ptr::null(),
        slots: SnapshotTableTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestBasicTestTest {
    pub base: SnapshotTableTest,
}

rt::derives!(SnapshotTableTestBasicTestTest, base: SnapshotTableTest);

impl SnapshotTableTestBasicTestTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        rt::object!(table = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::construct(zone));
        let _1 = table.new_key::<42>(1);
        let _2 = table.new_key::<42>(2);
        let _3 = table.new_key::<42>(3);
        let _4 = table.new_key::<42>(4);
        table.start_new_snapshot_initializer_list(
            initializer_list::<SnapshotTableSnapshot<i32>>::new(),
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        expect_eq!(
            table.get(_1),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"table.Get(k1)",
            c"1",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            29
        );
        expect_eq!(
            table.get(_2),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"table.Get(k2)",
            c"2",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            30
        );
        expect_eq!(
            table.get(_3),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"table.Get(k3)",
            c"3",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            31
        );
        expect_eq!(
            table.get(_4),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"table.Get(k4)",
            c"4",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            32
        );
        table.set(_1, 10);
        table.set(_2, 20);
        table.set(_4, 4);
        expect_eq!(
            table.get(_1),
            Ptr::to(&mut 10),
            i32,
            i32,
            c"table.Get(k1)",
            c"10",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            36
        );
        expect_eq!(
            table.get(_2),
            Ptr::to(&mut 20),
            i32,
            i32,
            c"table.Get(k2)",
            c"20",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            37
        );
        expect_eq!(
            table.get(_3),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"table.Get(k3)",
            c"3",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            38
        );
        expect_eq!(
            table.get(_4),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"table.Get(k4)",
            c"4",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            39
        );
        let s1 = table.seal();
        table.start_new_snapshot_initializer_list(
            initializer_list::<SnapshotTableSnapshot<i32>>::new(),
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        expect_eq!(
            table.get(_1),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"table.Get(k1)",
            c"1",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            43
        );
        expect_eq!(
            table.get(_2),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"table.Get(k2)",
            c"2",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            44
        );
        expect_eq!(
            table.get(_3),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"table.Get(k3)",
            c"3",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            45
        );
        expect_eq!(
            table.get(_4),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"table.Get(k4)",
            c"4",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            46
        );
        table.set(_1, 11);
        table.set(_3, 33);
        expect_eq!(
            table.get(_1),
            Ptr::to(&mut 11),
            i32,
            i32,
            c"table.Get(k1)",
            c"11",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            49
        );
        expect_eq!(
            table.get(_2),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"table.Get(k2)",
            c"2",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            50
        );
        expect_eq!(
            table.get(_3),
            Ptr::to(&mut 33),
            i32,
            i32,
            c"table.Get(k3)",
            c"33",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            51
        );
        expect_eq!(
            table.get(_4),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"table.Get(k4)",
            c"4",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            52
        );
        let s2 = table.seal();
        table.start_new_snapshot_snapshot_table_snapshot(s2, Ptr::to(&mut NoChangeCallback { _empty: 0 }));
        // Assignments of the same value are ignored.
        expect_eq!(
            table.get(_1),
            Ptr::to(&mut 11),
            i32,
            i32,
            c"table.Get(k1)",
            c"11",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            57
        );
        table.set(_1, 11);
        // Sealing an empty snapshot does not produce a new snapshot.
        expect_eq!(
            Ptr::to(&mut table.seal()),
            s2.p(),
            SnapshotTableSnapshot<i32>,
            SnapshotTableSnapshot<i32>,
            c"table.Seal()",
            c"s2",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            60
        );
        table.start_new_snapshot_initializer_list_closure(
            initializer_list::of(&[s1, s2]),
            move |key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
                  values: Vector<i32>|
                  -> i32 {
                if key.eq(_1) {
                    expect_eq!(
                        values.index(0),
                        Ptr::to(&mut 10),
                        i32,
                        i32,
                        c"values[0]",
                        c"10",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        65
                    );
                    expect_eq_2!(
                        values.index(1),
                        Ptr::to(&mut 11),
                        i32,
                        i32,
                        c"values[1]",
                        c"11",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        66
                    );
                } else if key.eq(_2) {
                    expect_eq!(
                        values.index(0),
                        Ptr::to(&mut 20),
                        i32,
                        i32,
                        c"values[0]",
                        c"20",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        68
                    );
                    expect_eq_2!(
                        values.index(1),
                        Ptr::to(&mut 2),
                        i32,
                        i32,
                        c"values[1]",
                        c"2",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        69
                    );
                } else if key.eq(_3) {
                    expect_eq!(
                        values.index(0),
                        Ptr::to(&mut 3),
                        i32,
                        i32,
                        c"values[0]",
                        c"3",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        71
                    );
                    expect_eq_2!(
                        values.index(1),
                        Ptr::to(&mut 33),
                        i32,
                        i32,
                        c"values[1]",
                        c"33",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        72
                    );
                } else {
                    expect_true_2!(
                        false,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        c"false",
                        74
                    );
                }
                (*values.index(0)).wrapping_add(*values.index(1))
            },
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        expect_eq!(
            table.get(_1),
            Ptr::to(&mut 21),
            i32,
            i32,
            c"table.Get(k1)",
            c"21",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            78
        );
        expect_eq!(
            table.get(_2),
            Ptr::to(&mut 22),
            i32,
            i32,
            c"table.Get(k2)",
            c"22",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            79
        );
        expect_eq!(
            table.get(_3),
            Ptr::to(&mut 36),
            i32,
            i32,
            c"table.Get(k3)",
            c"36",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            80
        );
        expect_eq!(
            table.get(_4),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"table.Get(k4)",
            c"4",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            81
        );
        table.set(_1, 40);
        expect_eq!(
            table.get(_1),
            Ptr::to(&mut 40),
            i32,
            i32,
            c"table.Get(k1)",
            c"40",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            83
        );
        expect_eq!(
            table.get(_2),
            Ptr::to(&mut 22),
            i32,
            i32,
            c"table.Get(k2)",
            c"22",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            84
        );
        expect_eq!(
            table.get(_3),
            Ptr::to(&mut 36),
            i32,
            i32,
            c"table.Get(k3)",
            c"36",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            85
        );
        expect_eq!(
            table.get(_4),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"table.Get(k4)",
            c"4",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            86
        );
        expect_eq!(
            table.get_predecessor_value(_1, 0),
            Ptr::to(&mut 10),
            i32,
            i32,
            c"table.GetPredecessorValue(k1, 0)",
            c"10",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            87
        );
        expect_eq!(
            table.get_predecessor_value(_1, 1),
            Ptr::to(&mut 11),
            i32,
            i32,
            c"table.GetPredecessorValue(k1, 1)",
            c"11",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            88
        );
        expect_eq!(
            table.get_predecessor_value(_2, 0),
            Ptr::to(&mut 20),
            i32,
            i32,
            c"table.GetPredecessorValue(k2, 0)",
            c"20",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            89
        );
        expect_eq!(
            table.get_predecessor_value(_2, 1),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"table.GetPredecessorValue(k2, 1)",
            c"2",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            90
        );
        expect_eq!(
            table.get_predecessor_value(_3, 0),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"table.GetPredecessorValue(k3, 0)",
            c"3",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            91
        );
        expect_eq!(
            table.get_predecessor_value(_3, 1),
            Ptr::to(&mut 33),
            i32,
            i32,
            c"table.GetPredecessorValue(k3, 1)",
            c"33",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            92
        );
        table.seal();
        table.start_new_snapshot_initializer_list(
            initializer_list::of(&[s1, s2]),
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        expect_eq!(
            table.get(_1),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"table.Get(k1)",
            c"1",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            96
        );
        expect_eq!(
            table.get(_2),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"table.Get(k2)",
            c"2",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            97
        );
        expect_eq!(
            table.get(_3),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"table.Get(k3)",
            c"3",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            98
        );
        expect_eq!(
            table.get(_4),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"table.Get(k4)",
            c"4",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            99
        );
        table.seal();
        table.start_new_snapshot_snapshot_table_snapshot(s2, Ptr::to(&mut NoChangeCallback { _empty: 0 }));
        expect_eq!(
            table.get(_1),
            Ptr::to(&mut 11),
            i32,
            i32,
            c"table.Get(k1)",
            c"11",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            103
        );
        expect_eq!(
            table.get(_2),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"table.Get(k2)",
            c"2",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            104
        );
        expect_eq!(
            table.get(_3),
            Ptr::to(&mut 33),
            i32,
            i32,
            c"table.Get(k3)",
            c"33",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            105
        );
        expect_eq!(
            table.get(_4),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"table.Get(k4)",
            c"4",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            106
        );
        table.set(_3, 30);
        expect_eq!(
            table.get(_3),
            Ptr::to(&mut 30),
            i32,
            i32,
            c"table.Get(k3)",
            c"30",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            108
        );
        let s4 = table.seal();
        table.start_new_snapshot_initializer_list_closure(
            initializer_list::of(&[s4, s2]),
            move |key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
                  values: Vector<i32>|
                  -> i32 {
                if key.eq(_3) {
                    expect_eq!(
                        values.index(0),
                        Ptr::to(&mut 30),
                        i32,
                        i32,
                        c"values[0]",
                        c"30",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        114
                    );
                    expect_eq_2!(
                        values.index(1),
                        Ptr::to(&mut 33),
                        i32,
                        i32,
                        c"values[1]",
                        c"33",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        115
                    );
                } else {
                    expect_true_2!(
                        false,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        c"false",
                        117
                    );
                }
                (*values.index(0)).wrapping_add(*values.index(1))
            },
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        expect_eq!(
            table.get(_1),
            Ptr::to(&mut 11),
            i32,
            i32,
            c"table.Get(k1)",
            c"11",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            121
        );
        expect_eq!(
            table.get(_2),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"table.Get(k2)",
            c"2",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            122
        );
        expect_eq!(
            table.get(_3),
            Ptr::to(&mut 63),
            i32,
            i32,
            c"table.Get(k3)",
            c"63",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            123
        );
        expect_eq!(
            table.get(_4),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"table.Get(k4)",
            c"4",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            124
        );
        expect_eq!(
            table.get_predecessor_value(_3, 0),
            Ptr::to(&mut 30),
            i32,
            i32,
            c"table.GetPredecessorValue(k3, 0)",
            c"30",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            125
        );
        expect_eq!(
            table.get_predecessor_value(_3, 1),
            Ptr::to(&mut 33),
            i32,
            i32,
            c"table.GetPredecessorValue(k3, 1)",
            c"33",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            126
        );
        table.seal();
        table.start_new_snapshot_snapshot_table_snapshot(s2, Ptr::to(&mut NoChangeCallback { _empty: 0 }));
        table.set(_1, 5);
        // Creating a new key while the SnapshotTable is already in use. This is the
        // same as creating the key at the beginning.
        let _5 = table.new_key::<42>(-1);
        expect_eq!(
            table.get(_5),
            Ptr::to(&mut -1),
            i32,
            i32,
            c"table.Get(k5)",
            c"-1",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            134
        );
        table.set(_5, 42);
        expect_eq!(
            table.get(_5),
            Ptr::to(&mut 42),
            i32,
            i32,
            c"table.Get(k5)",
            c"42",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            136
        );
        expect_eq!(
            table.get(_1),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"table.Get(k1)",
            c"5",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            137
        );
        let s6 = table.seal();
        // We're merging {s6} and {s1}, to make sure that {s1}'s behavior is correct
        // with regard to {k5}, which wasn't created yet when {s1} was sealed.
        table.start_new_snapshot_initializer_list_closure(
            initializer_list::of(&[s6, s1]),
            move |key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
                  values: Vector<i32>|
                  -> i32 {
                if key.eq(_1) {
                    expect_eq!(
                        values.index(1),
                        Ptr::to(&mut 10),
                        i32,
                        i32,
                        c"values[1]",
                        c"10",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        145
                    );
                    expect_eq_2!(
                        values.index(0),
                        Ptr::to(&mut 5),
                        i32,
                        i32,
                        c"values[0]",
                        c"5",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        146
                    );
                } else if key.eq(_2) {
                    expect_eq!(
                        values.index(1),
                        Ptr::to(&mut 20),
                        i32,
                        i32,
                        c"values[1]",
                        c"20",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        148
                    );
                    expect_eq_2!(
                        values.index(0),
                        Ptr::to(&mut 2),
                        i32,
                        i32,
                        c"values[0]",
                        c"2",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        149
                    );
                } else if key.eq(_3) {
                    expect_eq!(
                        values.index(1),
                        Ptr::to(&mut 3),
                        i32,
                        i32,
                        c"values[1]",
                        c"3",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        151
                    );
                    expect_eq_2!(
                        values.index(0),
                        Ptr::to(&mut 33),
                        i32,
                        i32,
                        c"values[0]",
                        c"33",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        152
                    );
                } else if key.eq(_5) {
                    expect_eq!(
                        values.index(0),
                        Ptr::to(&mut 42),
                        i32,
                        i32,
                        c"values[0]",
                        c"42",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        154
                    );
                    expect_eq!(
                        values.index(1),
                        Ptr::to(&mut -1),
                        i32,
                        i32,
                        c"values[1]",
                        c"-1",
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        155
                    );
                    return 127;
                } else {
                    expect_true_2!(
                        false,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                        c"false",
                        158
                    );
                }
                (*values.index(0)).wrapping_add(*values.index(1))
            },
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        expect_eq!(
            table.get(_1),
            Ptr::to(&mut 15),
            i32,
            i32,
            c"table.Get(k1)",
            c"15",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            162
        );
        expect_eq!(
            table.get(_2),
            Ptr::to(&mut 22),
            i32,
            i32,
            c"table.Get(k2)",
            c"22",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            163
        );
        expect_eq!(
            table.get(_3),
            Ptr::to(&mut 36),
            i32,
            i32,
            c"table.Get(k3)",
            c"36",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            164
        );
        expect_eq!(
            table.get(_4),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"table.Get(k4)",
            c"4",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            165
        );
        expect_eq!(
            table.get(_5),
            Ptr::to(&mut 127),
            i32,
            i32,
            c"table.Get(k5)",
            c"127",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            166
        );
        expect_eq!(
            table.get_predecessor_value(_1, 0),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"table.GetPredecessorValue(k1, 0)",
            c"5",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            167
        );
        expect_eq!(
            table.get_predecessor_value(_1, 1),
            Ptr::to(&mut 10),
            i32,
            i32,
            c"table.GetPredecessorValue(k1, 1)",
            c"10",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            168
        );
        expect_eq!(
            table.get_predecessor_value(_2, 0),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"table.GetPredecessorValue(k2, 0)",
            c"2",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            169
        );
        expect_eq!(
            table.get_predecessor_value(_2, 1),
            Ptr::to(&mut 20),
            i32,
            i32,
            c"table.GetPredecessorValue(k2, 1)",
            c"20",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            170
        );
        expect_eq!(
            table.get_predecessor_value(_3, 0),
            Ptr::to(&mut 33),
            i32,
            i32,
            c"table.GetPredecessorValue(k3, 0)",
            c"33",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            171
        );
        expect_eq!(
            table.get_predecessor_value(_3, 1),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"table.GetPredecessorValue(k3, 1)",
            c"3",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            172
        );
        expect_eq!(
            table.get_predecessor_value(_5, 0),
            Ptr::to(&mut 42),
            i32,
            i32,
            c"table.GetPredecessorValue(k5, 0)",
            c"42",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            173
        );
        expect_eq!(
            table.get_predecessor_value(_5, 1),
            Ptr::to(&mut -1),
            i32,
            i32,
            c"table.GetPredecessorValue(k5, 1)",
            c"-1",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            174
        );
        // We're not setting anything else, but the merges should produce entries in
        // the log.
        let s7 = table.seal();
        table.start_new_snapshot_snapshot_table_snapshot(s7, Ptr::to(&mut NoChangeCallback { _empty: 0 }));
        // We're checking that {s7} did indeed capture the merge entries, despite
        // that we didn't do any explicit Set.
        expect_eq!(
            table.get(_1),
            Ptr::to(&mut 15),
            i32,
            i32,
            c"table.Get(k1)",
            c"15",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            182
        );
        expect_eq!(
            table.get(_2),
            Ptr::to(&mut 22),
            i32,
            i32,
            c"table.Get(k2)",
            c"22",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            183
        );
        expect_eq!(
            table.get(_3),
            Ptr::to(&mut 36),
            i32,
            i32,
            c"table.Get(k3)",
            c"36",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            184
        );
        expect_eq!(
            table.get(_4),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"table.Get(k4)",
            c"4",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            185
        );
        expect_eq!(
            table.get(_5),
            Ptr::to(&mut 127),
            i32,
            i32,
            c"table.Get(k5)",
            c"127",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            186
        );
        table.seal();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SnapshotTableTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BasicTest".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    14,
                ))
                .0,
            ),
            get_type_id_snapshot_table_test(),
            SuiteApiResolver::<SnapshotTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(),
                14,
            ),
            SuiteApiResolver::<SnapshotTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(),
                14,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSnapshotTableTestBasicTestTest>(
                    TestFactoryImpl::<SnapshotTableTestBasicTestTest>::new_snapshot_table_test_basic_test_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SnapshotTableTestBasicTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SnapshotTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SNAPSHOT_TABLE_TEST_BASIC_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SnapshotTableTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SnapshotTableTestBasicTestTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestKeyDataTest {
    pub base: SnapshotTableTest,
}

rt::derives!(SnapshotTableTestKeyDataTest, base: SnapshotTableTest);

impl SnapshotTableTestKeyDataTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        rt::object!(table = SnapshotTableI32::construct(zone));
        let _1 = table.new_key_with_initial_value_2::<32>(SnapshotTableTestKeyDataTestTestBodyData { x: 5 }, 1);
        expect_eq_2!(
            _1.data().x.p(),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"k1.data().x",
            c"5",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            205
        );
    }
}

pub static SNAPSHOT_TABLE_TEST_KEY_DATA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_snapshot_table_test_key_data_test_test_info() {
    *SNAPSHOT_TABLE_TEST_KEY_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SnapshotTableTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"KeyData".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    190,
                ))
                .0,
            ),
            get_type_id_snapshot_table_test(),
            SuiteApiResolver::<SnapshotTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(),
                190,
            ),
            SuiteApiResolver::<SnapshotTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(),
                190,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSnapshotTableTestKeyDataTest>(
                    TestFactoryImpl::<SnapshotTableTestKeyDataTest>::new_snapshot_table_test_key_data_test(),
                ))
                .0,
            )
            .release()
            .cast(),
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
    pub unsafe fn construct(&self) {
        SnapshotTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SNAPSHOT_TABLE_TEST_KEY_DATA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SnapshotTableTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SnapshotTableTestKeyDataTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestChangeCallbackTest {
    pub base: SnapshotTableTest,
}

rt::derives!(SnapshotTableTestChangeCallbackTest, base: SnapshotTableTest);

impl SnapshotTableTestChangeCallbackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        rt::object!(table = SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::construct(zone));
        let mut _1 = table.new_key::<42>(1);
        table.start_new_snapshot_initializer_list(
            initializer_list::<SnapshotTableSnapshot<i32>>::new(),
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        table.set(_1, 5);
        let s1 = table.seal();
        let mut invoked: i32 = 0;
        table.start_new_snapshot_initializer_list_i32(initializer_list::new(), {
            let invoked = invoked.p();
            let _1 = _1.p();
            move |key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, old_value: i32, new_value: i32| {
                *invoked.m() = (*invoked).wrapping_add(1);
                expect_eq!(key.p(), _1, SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, c"key", c"k1", c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc", 224);
                expect_eq!(old_value.p(), Ptr::to(&mut 5), i32, i32, c"old_value", c"5", c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc", 225);
                expect_eq_2!(new_value.p(), Ptr::to(&mut 1), i32, i32, c"new_value", c"1", c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc", 226);
            }
        });
        expect_eq!(
            invoked.p(),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"invoked",
            c"1",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            228
        );
        table.set(_1, 7);
        let s2 = table.seal();
        invoked = 0;
        table.start_new_snapshot_initializer_list_closure_i32(initializer_list::of(&[s1, s2]), {
            let _1 = _1.p();
            move |key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, values: Vector<i32>| -> i32 {
                expect_eq!(key.p(), _1, SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, c"key", c"k1", c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc", 236);
                expect_eq!(values.index(0), Ptr::to(&mut 5), i32, i32, c"values[0]", c"5", c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc", 237);
                expect_eq!(values.index(1), Ptr::to(&mut 7), i32, i32, c"values[1]", c"7", c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc", 238);
                10
            }
        }, {
            let invoked = invoked.p();
            let _1 = _1.p();
            move |key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, old_value: i32, new_value: i32| {
                // We are invoked twice because the table is rolled back first and then
                // merged. But the only important invariant we should rely on is that
                // the updates collectively transform the table into the new state.
                let v = *invoked;
                *invoked.m() = v.wrapping_add(1);
                match v {
                    0 => {
                        expect_eq!(key.p(), _1, SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, c"key", c"k1", c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc", 247);
                        expect_eq!(old_value.p(), Ptr::to(&mut 7), i32, i32, c"old_value", c"7", c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc", 248);
                        expect_eq_2!(new_value.p(), Ptr::to(&mut 1), i32, i32, c"new_value", c"1", c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc", 249);
                    }
                    1 => {
                        expect_eq!(key.p(), _1, SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, c"key", c"k1", c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc", 252);
                        expect_eq!(old_value.p(), Ptr::to(&mut 1), i32, i32, c"old_value", c"1", c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc", 253);
                        expect_eq_2!(new_value.p(), Ptr::to(&mut 10), i32, i32, c"new_value", c"10", c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc", 254);
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
        });
        expect_eq!(
            invoked.p(),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"invoked",
            c"2",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            260
        );
        expect_eq_2!(
            table.get(_1),
            Ptr::to(&mut 10),
            i32,
            i32,
            c"table.Get(k1)",
            c"10",
            c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
            261
        );
    }
}

pub static SNAPSHOT_TABLE_TEST_CHANGE_CALLBACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_snapshot_table_test_change_callback_test_test_info() {
    *SNAPSHOT_TABLE_TEST_CHANGE_CALLBACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SnapshotTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeCallback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 208)).0), get_type_id_snapshot_table_test(), SuiteApiResolver::<SnapshotTableTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(), 208), SuiteApiResolver::<SnapshotTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(), 208), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSnapshotTableTestChangeCallbackTest>(TestFactoryImpl::<SnapshotTableTestChangeCallbackTest>::new_snapshot_table_test_change_callback_test())).0).release().cast())
    };
}

impl SnapshotTableTestChangeCallbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SnapshotTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SNAPSHOT_TABLE_TEST_CHANGE_CALLBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SnapshotTableTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SnapshotTableTestChangeCallbackTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableTestChangeTrackingSnapshotTableTest {
    pub base: SnapshotTableTest,
}

rt::derives!(SnapshotTableTestChangeTrackingSnapshotTableTest, base: SnapshotTableTest);

impl SnapshotTableTestChangeTrackingSnapshotTableTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        rt::object!(table = TestBodyTable::construct(zone));
        let _1 = table.new_key_test_body_table(TestBodyKeyData { id: 5 }, true);
        let _2 = table.new_key_test_body_table(TestBodyKeyData { id: 7 }, false);
        table.start_new_snapshot_initializer_list(
            initializer_list::<SnapshotTableSnapshot<bool, TestBodyKeyData>>::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!([i32; 1]);
                rt::temp!(t_2, SetI32AllocatorI32);
                t_2.p().construct_with_il(
                    initializer_list::<i32>::of({
                        t = [5];
                        t.p().raw()
                    }),
                    rt::zeroed!(less<i32>),
                );
                EqHelper::compare_set::<_, __tree_node_2<i32>>(
                    gtest_ar.p(),
                    c"table.active_keys".p(),
                    c"std::set<int>({5})".p(),
                    table.active_keys.p(),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(),
                        297,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        table.set(_2, true);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!([i32; 2]);
                rt::temp!(t_2, SetI32AllocatorI32);
                t_2.p().construct_with_il(
                    initializer_list::<i32>::of({
                        t = [5, 7];
                        t.p().raw()
                    }),
                    rt::zeroed!(less<i32>),
                );
                EqHelper::compare_set::<_, __tree_node_2<i32>>(
                    gtest_ar.p(),
                    c"table.active_keys".p(),
                    c"std::set<int>({5, 7})".p(),
                    table.active_keys.p(),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(),
                        299,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let s1 = table.seal();
        table.start_new_snapshot_initializer_list(
            initializer_list::<SnapshotTableSnapshot<bool, TestBodyKeyData>>::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!([i32; 1]);
                rt::temp!(t_2, SetI32AllocatorI32);
                t_2.p().construct_with_il(
                    initializer_list::<i32>::of({
                        t = [5];
                        t.p().raw()
                    }),
                    rt::zeroed!(less<i32>),
                );
                EqHelper::compare_set::<_, __tree_node_2<i32>>(
                    gtest_ar.p(),
                    c"table.active_keys".p(),
                    c"std::set<int>({5})".p(),
                    table.active_keys.p(),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(),
                        303,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        table.set(_1, false);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, SetI32AllocatorI32);
                t.p().construct_with_il(initializer_list::<i32>::new(), rt::zeroed!(less<i32>));
                EqHelper::compare_set::<_, __tree_node_2<i32>>(
                    gtest_ar.p(),
                    c"table.active_keys".p(),
                    c"std::set<int>({})".p(),
                    table.active_keys.p(),
                    t.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(),
                        305,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        table.set(_2, true);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!([i32; 1]);
                rt::temp!(t_2, SetI32AllocatorI32);
                t_2.p().construct_with_il(
                    initializer_list::<i32>::of({
                        t = [7];
                        t.p().raw()
                    }),
                    rt::zeroed!(less<i32>),
                );
                EqHelper::compare_set::<_, __tree_node_2<i32>>(
                    gtest_ar.p(),
                    c"table.active_keys".p(),
                    c"std::set<int>({7})".p(),
                    table.active_keys.p(),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(),
                        307,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let s2 = table.seal();
        table.start_new_snapshot_initializer_list_with_merge_fun::<i32>(
            initializer_list::of(&[s1, s2]),
            |key: SnapshotTableKeyBool, values: Vector<bool>| -> i32 {
                expect_eq!(
                    Ptr::to(&mut values.size()),
                    Ptr::to(&mut 2),
                    usize,
                    u32,
                    c"values.size()",
                    c"2u",
                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                    312
                );
                (*values.index(0) ^ *values.index(1)) as i32
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!([i32; 1]);
                rt::temp!(t_2, SetI32AllocatorI32);
                t_2.p().construct_with_il(
                    initializer_list::<i32>::of({
                        t = [5];
                        t.p().raw()
                    }),
                    rt::zeroed!(less<i32>),
                );
                EqHelper::compare_set::<_, __tree_node_2<i32>>(
                    gtest_ar.p(),
                    c"table.active_keys".p(),
                    c"std::set<int>({5})".p(),
                    table.active_keys.p(),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(),
                        315,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        table.seal();
        table.start_new_snapshot_initializer_list_with_merge_fun::<bool>(
            initializer_list::of(&[s1, s2]),
            |key: SnapshotTableKeyBool, values: Vector<bool>| -> bool {
                expect_eq!(
                    Ptr::to(&mut values.size()),
                    Ptr::to(&mut 2),
                    usize,
                    u32,
                    c"values.size()",
                    c"2u",
                    c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc",
                    320
                );
                *values.index(0) || *values.index(1)
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!([i32; 2]);
                rt::temp!(t_2, SetI32AllocatorI32);
                t_2.p().construct_with_il(
                    initializer_list::<i32>::of({
                        t = [5, 7];
                        t.p().raw()
                    }),
                    rt::zeroed!(less<i32>),
                );
                EqHelper::compare_set::<_, __tree_node_2<i32>>(
                    gtest_ar.p(),
                    c"table.active_keys".p(),
                    c"std::set<int>({5, 7})".p(),
                    table.active_keys.p(),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(),
                        323,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        table.seal();
    }
}

pub static SNAPSHOT_TABLE_TEST_CHANGE_TRACKING_SNAPSHOT_TABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_snapshot_table_test_change_tracking_snapshot_table_test_test_info() {
    *SNAPSHOT_TABLE_TEST_CHANGE_TRACKING_SNAPSHOT_TABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SnapshotTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeTrackingSnapshotTable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 264)).0), get_type_id_snapshot_table_test(), SuiteApiResolver::<SnapshotTableTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(), 264), SuiteApiResolver::<SnapshotTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/snapshot-table-unittest.cc".p(), 264), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSnapshotTableTestChangeTrackingSnapshotTableTest>(TestFactoryImpl::<SnapshotTableTestChangeTrackingSnapshotTableTest>::new_snapshot_table_test_change_tracking_snapshot_table_test())).0).release().cast())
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
    pub active_keys: SetI32AllocatorI32,
}

rt::derives!(TestBodyTable, base: ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData>);

impl TestBodyTable {
    #[inline]
    pub unsafe fn construct(&self, p1: Ptr<Zone>) {
        ChangeTrackingSnapshotTable::<Self, bool, TestBodyKeyData>::construct(self, p1);
        self.active_keys.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.active_keys.destroy_2();
        ChangeTrackingSnapshotTable::<Self, bool, TestBodyKeyData>::destroy::<32, 32>(self);
    }

    #[inline]
    pub unsafe fn on_new_key(&self, key: SnapshotTableKeyBool, value: bool) {
        if value {
            self.active_keys.insert_copy(key.data().id.p());
        }
    }

    #[inline]
    pub unsafe fn on_value_change(&self, key: SnapshotTableKeyBool, old_value: bool, new_value: bool) {
        if old_value && !new_value {
            self.active_keys.erase_value::<__tree_node_2<i32>>(key.data().id.p());
        } else if !old_value && new_value {
            self.active_keys.insert_copy(key.data().id.p());
        }
    }
}

impl rt::Destroy for TestBodyTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestBodyTable) { TestBodyTable::destroy(&*this) }
}

impl SnapshotTableTestChangeTrackingSnapshotTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SnapshotTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SNAPSHOT_TABLE_TEST_CHANGE_TRACKING_SNAPSHOT_TABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SnapshotTableTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SnapshotTableTestChangeTrackingSnapshotTableTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
