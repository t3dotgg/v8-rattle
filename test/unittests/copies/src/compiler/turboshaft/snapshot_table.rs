// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h

use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{VectorOf_const_OpIndex, VectorOf_const_bool, base_Vector_const_Snapshot_d349a};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::snapshot_table::{
    NoChangeCallback, NoKeyData, SnapshotTable_OpIndex_VariableData, SnapshotTable_OpIndex_VariableData_LogEntry,
    SnapshotTable_OpIndex_VariableData_SnapshotData, Variable,
};
use crate::src::copies::base::iterator::{
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f,
};
use crate::src::copies::base::logging::CmpLEImpl_usize_u32;
use crate::src::copies::lib::__iterator::reverse_iterator::{
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406,
    __Cr_reverse_iterator_LogEntry_ptr_6c167, __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2, op_ne_5d13,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    IntVector, ZoneVector_2125, ZoneVector_OpIndex, ZoneVector_bool, internal_ZoneVector_SnapshotData_ptr_37c1f,
};
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTest_BasicTest_Test_TestBody_Lambda_112, SnapshotTableTest_BasicTest_Test_TestBody_Lambda_143,
    SnapshotTableTest_BasicTest_Test_TestBody_Lambda_63, SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222,
    SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_235,
    SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table, SnapshotTableTest_KeyData_Test_TestBody_Data,
};
use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::{
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_1916f,
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_b5ba0,
    __Cr_reverse_iterator_LogEntry_ptr_72bbd, __Cr_reverse_iterator_LogEntry_ptr_c1a6e,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149, __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6, op_ne_73ad,
    op_ne_87f6,
};
use crate::test_::unittests::copies::lib::deque::{
    deque_54c6, deque_64c9, deque_SnapshotData_5e71, deque_SnapshotData_8e98, deque_SnapshotData_c5c1, deque_fa0c,
};
use crate::test_::unittests::copies::lib::initializer_list::{
    std__initializer_list_Snapshot_6f237, std__initializer_list_Snapshot_fd8be,
};
use crate::test_::unittests::copies::src::base::iterator::{
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_6e5bf,
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_94e25,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_67821,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_b1b94,
};
use crate::test_::unittests::copies::src::base::vector::{
    VectorOf_const_i32, base_VectorOf_LogEntry_LogEntry_ptr_usize_249_23d66,
    base_VectorOf_LogEntry_LogEntry_ptr_usize_249_50ed4, base_VectorOf_Snapshot_initializer_list_Snapshot_265_44d1a,
    base_VectorOf_Snapshot_initializer_list_Snapshot_265_5c12a, base_Vector_LogEntry_0f1cb, base_Vector_LogEntry_e719f,
    base_Vector_const_Snapshot_1e005, base_Vector_const_Snapshot_da176,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::variable_reducer::{
    VariableReducer_0224_Bind_Lambda, VariableReducer_0224_VariableTable, VariableReducer_1869_Bind_Lambda,
    VariableReducer_1869_VariableTable, VariableReducer_1a2e_Bind_Lambda, VariableReducer_1a2e_VariableTable,
    VariableReducer_2860_Bind_Lambda, VariableReducer_2860_VariableTable, VariableReducer_2c3b_Bind_Lambda,
    VariableReducer_2c3b_VariableTable, VariableReducer_417c_Bind_Lambda, VariableReducer_417c_VariableTable,
    VariableReducer_52a2_Bind_Lambda, VariableReducer_52a2_VariableTable, VariableReducer_6216_Bind_Lambda,
    VariableReducer_6216_VariableTable, VariableReducer_8f4a_Bind_Lambda, VariableReducer_8f4a_VariableTable,
    VariableReducer_9aaa_Bind_Lambda, VariableReducer_9aaa_VariableTable, VariableReducer_b1f0_Bind_Lambda,
    VariableReducer_b1f0_VariableTable, VariableReducer_c366_Bind_Lambda, VariableReducer_c366_VariableTable,
    VariableReducer_c677_Bind_Lambda, VariableReducer_c677_VariableTable, VariableReducer_ec7f_Bind_Lambda,
    VariableReducer_ec7f_VariableTable, VariableReducer_fb8b_Bind_Lambda, VariableReducer_fb8b_VariableTable,
};
use crate::test_::unittests::copies::src::zone::zone_containers::{
    ZoneDeque_SnapshotTableEntry_bool_KeyData, ZoneDeque_SnapshotTableEntry_i32_Data,
    ZoneDeque_SnapshotTableEntry_i32_NoKeyData, ZoneVector_2cf1, ZoneVector_SnapshotTableEntry_i32_Data_ptr,
    ZoneVector_a38c, internal_ZoneDeque_SnapshotData_35bbf, internal_ZoneDeque_SnapshotData_651fe,
    internal_ZoneDeque_SnapshotData_c81f6, internal_ZoneVector_LogEntry_518d0, internal_ZoneVector_LogEntry_7166d,
    internal_ZoneVector_LogEntry_dc227, internal_ZoneVector_SnapshotData_ptr_23e63,
    internal_ZoneVector_SnapshotData_ptr_545ac, internal_ZoneVector_SnapshotData_ptr_7f860,
};

// Place `KeyData` in a superclass to benefit from empty-base optimization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntry_bool_KeyData {
    pub base: SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    pub value: bool,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntry_i32_Data {
    pub base: SnapshotTableTest_KeyData_Test_TestBody_Data,
    pub value: i32,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntry_i32_NoKeyData {
    pub value: i32,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

impl SnapshotTableEntry_bool_KeyData {
    #[inline]
    pub unsafe fn new(value: bool, data: SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData) -> Self {
        Self {
            base: data,
            value,
            merge_offset: Self::kNoMergeOffset,
            last_merged_predecessor: Self::kNoMergedPredecessor,
        }
    }
}

impl SnapshotTableEntry_i32_Data {
    #[inline]
    pub unsafe fn new(value: i32, data: SnapshotTableTest_KeyData_Test_TestBody_Data) -> Self {
        Self {
            base: data,
            value,
            merge_offset: Self::kNoMergeOffset,
            last_merged_predecessor: Self::kNoMergedPredecessor,
        }
    }
}

impl SnapshotTableEntry_i32_NoKeyData {
    #[inline]
    pub unsafe fn new(value: i32, data: NoKeyData) -> Self {
        Self { value, merge_offset: Self::kNoMergeOffset, last_merged_predecessor: Self::kNoMergedPredecessor }
    }
}

impl SnapshotTableEntry_bool_KeyData {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTableEntry_i32_Data {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTableEntry_i32_NoKeyData {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTableEntry_bool_KeyData {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTableEntry_i32_Data {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTableEntry_i32_NoKeyData {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

// A `SnapshotTableKey` identifies an entry in the `SnapshotTable`. For better
// performance, keys always have identity. The template parameter `KeyData` can
// be used to embed additional data in the keys. A Key is implemented as a
// pointer into the table, which also contains the `KeyData`. Therefore, keys
// have pointer-size and are cheap to copy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableKey_bool_KeyData {
    pub entry_: *mut SnapshotTableEntry_bool_KeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableKey_i32_Data {
    pub entry_: *mut SnapshotTableEntry_i32_Data,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableKey_i32_NoKeyData {
    pub entry_: *mut SnapshotTableEntry_i32_NoKeyData,
}

impl SnapshotTableKey_i32_NoKeyData {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }
}

impl SnapshotTableKey_bool_KeyData {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData {
        (*this).entry_ as *mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData
    }
}

impl SnapshotTableKey_i32_Data {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut SnapshotTableTest_KeyData_Test_TestBody_Data {
        (*this).entry_ as *mut SnapshotTableTest_KeyData_Test_TestBody_Data
    }
}

impl SnapshotTableKey_bool_KeyData {
    #[inline]
    pub unsafe fn new(entry: *mut SnapshotTableEntry_bool_KeyData) -> Self { Self { entry_: entry } }
}

impl SnapshotTableKey_i32_Data {
    #[inline]
    pub unsafe fn new(entry: *mut SnapshotTableEntry_i32_Data) -> Self { Self { entry_: entry } }
}

impl SnapshotTableKey_i32_NoKeyData {
    #[inline]
    pub unsafe fn new(entry: *mut SnapshotTableEntry_i32_NoKeyData) -> Self { Self { entry_: entry } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_bool_KeyData {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_SnapshotTableEntry_bool_KeyData,
    pub snapshots_: internal_ZoneDeque_SnapshotData_651fe,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_518d0,
    pub root_snapshot_: *mut SnapshotTable_bool_KeyData_SnapshotData,
    pub current_snapshot_: *mut SnapshotTable_bool_KeyData_SnapshotData,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_2cf1,
    pub merge_values_: ZoneVector_bool,
    pub path_: internal_ZoneVector_SnapshotData_ptr_23e63,
}

impl SnapshotTable_bool_KeyData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_651fe::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_SnapshotTableEntry_bool_KeyData::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_i32_Data {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_SnapshotTableEntry_i32_Data,
    pub snapshots_: internal_ZoneDeque_SnapshotData_c81f6,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_dc227,
    pub root_snapshot_: *mut SnapshotTable_i32_Data_SnapshotData,
    pub current_snapshot_: *mut SnapshotTable_i32_Data_SnapshotData,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_SnapshotTableEntry_i32_Data_ptr,
    pub merge_values_: IntVector,
    pub path_: internal_ZoneVector_SnapshotData_ptr_545ac,
}

impl rt::Destroy for SnapshotTable_i32_Data {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotTable_i32_Data) { SnapshotTable_i32_Data::dtor(this) }
}

impl SnapshotTable_i32_Data {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_c81f6::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_SnapshotTableEntry_i32_Data::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_i32 {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_SnapshotTableEntry_i32_NoKeyData,
    pub snapshots_: internal_ZoneDeque_SnapshotData_35bbf,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_7166d,
    pub root_snapshot_: *mut SnapshotTable_i32_SnapshotData,
    pub current_snapshot_: *mut SnapshotTable_i32_SnapshotData,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_a38c,
    pub merge_values_: IntVector,
    pub path_: internal_ZoneVector_SnapshotData_ptr_7f860,
}

impl rt::Destroy for SnapshotTable_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotTable_i32) { SnapshotTable_i32::dtor(this) }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_35bbf::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_SnapshotTableEntry_i32_NoKeyData::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_bool_KeyData_Snapshot {
    pub data_: *mut SnapshotTable_bool_KeyData_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_i32_Snapshot {
    pub data_: *mut SnapshotTable_i32_SnapshotData,
}

impl SnapshotTable_i32_Snapshot {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.data_ == other.data_ }
}

impl SnapshotTable_bool_KeyData_Snapshot {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_bool_KeyData_SnapshotData) -> Self { Self { data_: data } }
}

impl SnapshotTable_i32_Snapshot {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_i32_SnapshotData) -> Self { Self { data_: data } }
}

impl SnapshotTable_bool_KeyData {
    // A new Snapshot is based on a list of predecessor Snapshots. If no
    // predecessor is given, the new Snapshot is based on the initial state of the
    // table. A single predecessor Snapshot resets the table to exactly this
    // Snapshot. In the case of multiple Snapshots, a merge function is used to
    // unify values that were set since the last common ancestor snapshot.
    // The previous Snapshot needs to be closed using Seal() before another one
    // can be created.
    // The function `change_callback` is invoked for every atomic update to a
    // table entry as part of switching to the new snapshot and merging.
    // Note that the callback might be invoked multiple times for the same key,
    // because we first roll-back changes to the common ancestor and then apply
    // the merge function. The second update will have the new value of the first
    // update as old value. We should not rely on the exact sequence of updates,
    // only on the fact that the updates collectively transform the table into the
    // new state. The motivation for this feature are secondary indices that need
    // to be kept in sync with the main table.
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_aa8a7(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        change_callback: *const ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_4e2be(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_4d45e(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_f54ca(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_47899(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_2b52b(
            this,
            predecessors,
            change_callback,
        );
    }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_24dac(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_4f652(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_473b6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_25f93(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        change_callback: *const NoChangeCallback,
    ) {
        Self::MoveToNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_c6ced(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_798a1(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_ecbf1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_c4e51(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_7935d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_3b618(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_3ece8(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_d304e(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_ed2a4(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_0ae8d(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_9abae(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_fcc2f(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_c3324(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_c6885(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_0875c(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_d479e(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_4b038(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_2fa47(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_28a0a(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_ad8b7(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_e73b0(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_76466(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_4eaba(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_fa841(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_fb0e4(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_4e5a5(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_0bd59(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_d05f3(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_40112(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_d1711(
            this,
            predecessors,
            change_callback,
        );
    }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_fd8be,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_24dac(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_5c12a(predecessors),
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_fd8be,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_5c12a(predecessors),
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback(
        this: *mut Self,
        parent: SnapshotTable_i32_Snapshot,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
            this,
            std__initializer_list_Snapshot_fd8be {
                __begin_: &[parent] as *const [SnapshotTable_i32_Snapshot; 1] as *const SnapshotTable_i32_Snapshot,
                __size_: 1,
            },
            change_callback,
        );
    }
}

impl SnapshotTable_bool_KeyData {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_d8854(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        merge_fun: *const SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_4d45e(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_d32c6(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_24722(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        merge_fun: *const SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_47899(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_54800(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_d5408(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        merge_fun: *const SnapshotTableTest_BasicTest_Test_TestBody_Lambda_112,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_35bf6(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b5877(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        merge_fun: *const SnapshotTableTest_BasicTest_Test_TestBody_Lambda_143,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_dea31(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        merge_fun: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_235,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_473b6(
            this,
            predecessors,
            change_callback,
        );
        Self::MergePredecessors_Lambda_Lambda(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_f6748(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        merge_fun: *const SnapshotTableTest_BasicTest_Test_TestBody_Lambda_63,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_bc7b1(this, predecessors, merge_fun, change_callback);
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_da5c0(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_417c_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_28a0a(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_0d18b(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_5cf3a(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_1869_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_40112(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_d26ee(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_53e17(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_0224_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_0875c(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_cf7c8(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a7a9f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_6216_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_3ece8(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_8ac35(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c5db6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2c3b_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_4b038(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_5a41f(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_b205e(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_52a2_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_9abae(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_4975e(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a1e83(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_1a2e_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_4eaba(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_be4dd(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_48d16(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_8f4a_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_c3324(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_183b4(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_35b41(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_ec7f_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_c6ced(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_75875(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_01697(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_c677_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_fb0e4(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_318ec(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_9bf36(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_fb8b_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_7935d(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_9bea7(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_3ed57(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2860_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_ecbf1(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_dddc6(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_0f523(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_b1f0_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_e73b0(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_4bf03(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_665d9(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_9aaa_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_ed2a4(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_d6095(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_f6804(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_c366_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_0bd59(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_b857f(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_initializer_list_Snapshot_Lambda_ref_NoChangeCa_2bc40(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_fd8be,
        merge_fun: *const SnapshotTableTest_BasicTest_Test_TestBody_Lambda_112,
        change_callback: *const NoChangeCallback,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_d5408(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_5c12a(predecessors),
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_initializer_list_Snapshot_Lambda_ref_NoChangeCa_44934(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_fd8be,
        merge_fun: *const SnapshotTableTest_BasicTest_Test_TestBody_Lambda_143,
        change_callback: *const NoChangeCallback,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b5877(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_5c12a(predecessors),
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda_Lambda_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_fd8be,
        merge_fun: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_235,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241,
    ) {
        Self::StartNewSnapshot_Lambda_Lambda(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_5c12a(predecessors),
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_initializer_list_Snapshot_Lambda_ref_NoChangeCa_fc1fb(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_fd8be,
        merge_fun: *const SnapshotTableTest_BasicTest_Test_TestBody_Lambda_63,
        change_callback: *const NoChangeCallback,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_f6748(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_5c12a(predecessors),
            merge_fun,
            change_callback,
        );
    }
}

impl SnapshotTable_bool_KeyData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self) -> SnapshotTable_bool_KeyData_Snapshot {
        SnapshotTable_bool_KeyData_SnapshotData::Seal(
            (*this).current_snapshot_,
            internal_ZoneVector_LogEntry_518d0::size(&raw const (*this).log_),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector_2cf1::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2cf1::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = Self::kNoMergedPredecessor;
            (*entry).merge_offset = Self::kNoMergeOffset;
        }
        ZoneVector_bool::clear(&raw mut (*this).merge_values_);
        ZoneVector_2cf1::clear(&raw mut (*this).merging_entries_);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            deque_SnapshotData_8e98::pop_back(&raw mut (*this).snapshots_.base);
            (*this).current_snapshot_ = parent;
            return SnapshotTable_bool_KeyData_Snapshot::new(parent);
        }
        SnapshotTable_bool_KeyData_Snapshot::new((*this).current_snapshot_)
    }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn Seal(this: *mut Self) -> SnapshotTable_i32_Snapshot {
        SnapshotTable_i32_SnapshotData::Seal(
            (*this).current_snapshot_,
            internal_ZoneVector_LogEntry_7166d::size(&raw const (*this).log_),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector_a38c::begin(&raw mut (*this).merging_entries_),
            ZoneVector_a38c::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = Self::kNoMergedPredecessor;
            (*entry).merge_offset = Self::kNoMergeOffset;
        }
        IntVector::clear(&raw mut (*this).merge_values_);
        ZoneVector_a38c::clear(&raw mut (*this).merging_entries_);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            deque_SnapshotData_c5c1::pop_back(&raw mut (*this).snapshots_.base);
            (*this).current_snapshot_ = parent;
            return SnapshotTable_i32_Snapshot::new(parent);
        }
        SnapshotTable_i32_Snapshot::new((*this).current_snapshot_)
    }
}

impl SnapshotTable_bool_KeyData {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: SnapshotTableKey_bool_KeyData) -> *const bool {
        &raw const (*key.entry_).value
    }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: SnapshotTableKey_i32_NoKeyData) -> *const i32 {
        &raw const (*key.entry_).value
    }

    // Returns the value associated to {key} in its {predecessor_index}th
    // predecessor (where "predecessor" refers to the predecessors that were
    // passed to StartNewSnapshot when creating the current snapshot).
    // This function should only be used if the snapshot was started with a merge
    // function.
    // If {key} wasn't merged but was Set in the current snapshot, then
    // the newly set value will be returned rather than the predecessor value.
    #[inline]
    pub unsafe fn GetPredecessorValue(
        this: *mut Self,
        key: SnapshotTableKey_i32_NoKeyData,
        predecessor_index: i32,
    ) -> *const i32 {
        if (*key.entry_).merge_offset == Self::kNoMergeOffset {
            return Self::Get(this, key);
        }
        IntVector::op_index(
            &raw mut (*this).merge_values_,
            (*key.entry_).merge_offset.wrapping_add(predecessor_index as u32) as usize,
        )
    }
}

impl SnapshotTable_bool_KeyData {
    // {Set} returns whether the {new_value} is different from the previous value.
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: SnapshotTableKey_bool_KeyData, new_value: bool) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        internal_ZoneVector_LogEntry_518d0::push_back(
            &raw mut (*this).log_,
            &mut SnapshotTable_bool_KeyData_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
            },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: SnapshotTableKey_i32_NoKeyData, new_value: i32) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        internal_ZoneVector_LogEntry_7166d::push_back(
            &raw mut (*this).log_,
            &mut SnapshotTable_i32_LogEntry { table_entry: key.entry_, old_value: (*key.entry_).value, new_value },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl SnapshotTable_bool_KeyData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_SnapshotTableEntry_bool_KeyData::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_651fe::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_518d0::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_2cf1::new((*this).zone_);
        (*this).merge_values_ = ZoneVector_bool::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_23e63::new((*this).zone_);
        (*this).root_snapshot_ =
            Self::NewSnapshot(this, std::ptr::null_mut::<SnapshotTable_bool_KeyData_SnapshotData>());
        SnapshotTable_bool_KeyData_SnapshotData::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl SnapshotTable_i32_Data {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_SnapshotTableEntry_i32_Data::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_c81f6::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_dc227::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_SnapshotTableEntry_i32_Data_ptr::new((*this).zone_);
        (*this).merge_values_ = IntVector::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_545ac::new((*this).zone_);
        (*this).root_snapshot_ = Self::NewSnapshot(this, std::ptr::null_mut::<SnapshotTable_i32_Data_SnapshotData>());
        SnapshotTable_i32_Data_SnapshotData::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_SnapshotTableEntry_i32_NoKeyData::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_35bbf::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_7166d::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_a38c::new((*this).zone_);
        (*this).merge_values_ = IntVector::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_7f860::new((*this).zone_);
        (*this).root_snapshot_ = Self::NewSnapshot(this, std::ptr::null_mut::<SnapshotTable_i32_SnapshotData>());
        SnapshotTable_i32_SnapshotData::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl SnapshotTable_bool_KeyData {
    // The initial value is independent of the snapshot mechanism. Creating a key
    // with a certain initial value later has the same effect as creating the key
    // before all modifications to the table.
    // Keys have identity, and the data embedded in the key is mutable.
    #[inline]
    pub unsafe fn NewKey(
        this: *mut Self,
        data: SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
        initial_value: bool,
    ) -> SnapshotTableKey_bool_KeyData {
        SnapshotTableKey_bool_KeyData::new(deque_64c9::emplace_back_SnapshotTableEntry_bool_KeyData(
            &raw mut (*this).table_.base,
            &mut SnapshotTableEntry_bool_KeyData::new(initial_value, data),
        ))
    }
}

impl SnapshotTable_i32_Data {
    #[inline]
    pub unsafe fn NewKey(
        this: *mut Self,
        data: SnapshotTableTest_KeyData_Test_TestBody_Data,
        initial_value: i32,
    ) -> SnapshotTableKey_i32_Data {
        SnapshotTableKey_i32_Data::new(deque_fa0c::emplace_back_SnapshotTableEntry_i32_Data(
            &raw mut (*this).table_.base,
            &mut SnapshotTableEntry_i32_Data::new(initial_value, data),
        ))
    }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn NewKey_NoKeyData(
        this: *mut Self,
        data: NoKeyData,
        initial_value: i32,
    ) -> SnapshotTableKey_i32_NoKeyData {
        SnapshotTableKey_i32_NoKeyData::new(deque_54c6::emplace_back_SnapshotTableEntry_i32_NoKeyData(
            &raw mut (*this).table_.base,
            &mut SnapshotTableEntry_i32_NoKeyData::new(initial_value, data),
        ))
    }

    #[inline]
    pub unsafe fn NewKey(this: *mut Self, initial_value: i32) -> SnapshotTableKey_i32_NoKeyData {
        Self::NewKey_NoKeyData(this, NoKeyData { _empty: 0 }, initial_value)
    }
}

impl SnapshotTable_bool_KeyData {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTable_bool_KeyData_SnapshotData,
    ) -> *mut SnapshotTable_bool_KeyData_SnapshotData {
        deque_SnapshotData_8e98::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_518d0::size(&raw const (*this).log_),
        )
    }
}

impl SnapshotTable_i32_Data {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTable_i32_Data_SnapshotData,
    ) -> *mut SnapshotTable_i32_Data_SnapshotData {
        deque_SnapshotData_5e71::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_dc227::size(&raw const (*this).log_),
        )
    }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTable_i32_SnapshotData,
    ) -> *mut SnapshotTable_i32_SnapshotData {
        deque_SnapshotData_c5c1::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_7166d::size(&raw const (*this).log_),
        )
    }
}

impl SnapshotTable_bool_KeyData {
    #[inline]
    pub unsafe fn LogEntries(
        this: *mut Self,
        s: *mut SnapshotTable_bool_KeyData_SnapshotData,
    ) -> base_Vector_LogEntry_e719f {
        base_VectorOf_LogEntry_LogEntry_ptr_usize_249_23d66(
            internal_ZoneVector_LogEntry_518d0::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn LogEntries(this: *mut Self, s: *mut SnapshotTable_i32_SnapshotData) -> base_Vector_LogEntry_0f1cb {
        base_VectorOf_LogEntry_LogEntry_ptr_usize_249_50ed4(
            internal_ZoneVector_LogEntry_7166d::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

impl SnapshotTable_bool_KeyData {
    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_f575b(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_6e5bf(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_72bbd = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_72bbd = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_1916f(begin_1, end_1)
        {
            let entry: *const SnapshotTable_bool_KeyData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda::call(
                change_callback,
                SnapshotTableKey_bool_KeyData::new((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_72bbd::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_739b2(
        this: *mut Self,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_6e5bf(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_72bbd = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_72bbd = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_1916f(begin_1, end_1)
        {
            let entry: *const SnapshotTable_bool_KeyData_LogEntry = begin_1.op_deref();
            turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122::call(
                change_callback,
                SnapshotTableKey_bool_KeyData::new((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_72bbd::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_cc2d5(
        this: *mut Self,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_6e5bf(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_72bbd = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_72bbd = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_1916f(begin_1, end_1)
        {
            let entry: *const SnapshotTable_bool_KeyData_LogEntry = begin_1.op_deref();
            turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981::call(
                change_callback,
                SnapshotTableKey_bool_KeyData::new((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_72bbd::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_5bd60(
        this: *mut Self,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_94e25(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_b5ba0(begin_1, end_1)
        {
            let entry: *const SnapshotTable_i32_LogEntry = begin_1.op_deref();
            SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222::call(
                change_callback,
                SnapshotTableKey_i32_NoKeyData::new((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_c1a6e::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_744a5(
        this: *mut Self,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_94e25(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_b5ba0(begin_1, end_1)
        {
            let entry: *const SnapshotTable_i32_LogEntry = begin_1.op_deref();
            SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241::call(
                change_callback,
                SnapshotTableKey_i32_NoKeyData::new((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_c1a6e::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn RevertCurrentSnapshot_const_NoChangeCallback(
        this: *mut Self,
        change_callback: *const NoChangeCallback,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_94e25(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_b5ba0(begin_1, end_1)
        {
            let entry: *const SnapshotTable_i32_LogEntry = begin_1.op_deref();
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_c1a6e::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_14274(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_cef74(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_b939e(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_872de(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_74ccd(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_3c467(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_49956(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_2ee4a(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_0b325(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_405c9(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_99988(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_b7cc6(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_a3261(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_6828c(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_4e2a3(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl SnapshotTable_bool_KeyData {
    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_4fafe(
        this: *mut Self,
        snapshot: *mut SnapshotTable_bool_KeyData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda::call(
                change_callback,
                SnapshotTableKey_bool_KeyData::new((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_56c31(
        this: *mut Self,
        snapshot: *mut SnapshotTable_bool_KeyData_SnapshotData,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122::call(
                change_callback,
                SnapshotTableKey_bool_KeyData::new((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_9ccb0(
        this: *mut Self,
        snapshot: *mut SnapshotTable_bool_KeyData_SnapshotData,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981::call(
                change_callback,
                SnapshotTableKey_bool_KeyData::new((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl SnapshotTable_i32 {
    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_f1528(
        this: *mut Self,
        snapshot: *mut SnapshotTable_i32_SnapshotData,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222::call(
                change_callback,
                SnapshotTableKey_i32_NoKeyData::new((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_f492c(
        this: *mut Self,
        snapshot: *mut SnapshotTable_i32_SnapshotData,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241::call(
                change_callback,
                SnapshotTableKey_i32_NoKeyData::new((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn ReplaySnapshot_const_NoChangeCallback(
        this: *mut Self,
        snapshot: *mut SnapshotTable_i32_SnapshotData,
        change_callback: *const NoChangeCallback,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_64f3d(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_6d049(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_3d56b(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_8a1bd(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_0b4a8(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_24369(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_c7ba4(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_6c6f6(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_4caee(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_ee27e(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_cf4ea(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_afd73(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_ac4f8(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_0dfe4(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_48fcc(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl SnapshotTable_bool_KeyData {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTable_i32 {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTable_bool_KeyData {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTable_i32 {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_bool_KeyData_LogEntry {
    pub table_entry: *mut SnapshotTableEntry_bool_KeyData,
    pub old_value: bool,
    pub new_value: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_i32_Data_LogEntry {
    pub table_entry: *mut SnapshotTableEntry_i32_Data,
    pub old_value: i32,
    pub new_value: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_i32_LogEntry {
    pub table_entry: *mut SnapshotTableEntry_i32_NoKeyData,
    pub old_value: i32,
    pub new_value: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_bool_KeyData_SnapshotData {
    pub parent: *mut SnapshotTable_bool_KeyData_SnapshotData,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_i32_Data_SnapshotData {
    pub parent: *mut SnapshotTable_i32_Data_SnapshotData,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_i32_SnapshotData {
    pub parent: *mut SnapshotTable_i32_SnapshotData,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

impl SnapshotTable_bool_KeyData_SnapshotData {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl SnapshotTable_i32_Data_SnapshotData {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl SnapshotTable_i32_SnapshotData {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl SnapshotTable_bool_KeyData_SnapshotData {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl SnapshotTable_i32_Data_SnapshotData {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl SnapshotTable_i32_SnapshotData {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl SnapshotTable_bool_KeyData_SnapshotData {
    #[inline]
    pub unsafe fn CommonAncestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }
}

impl SnapshotTable_i32_SnapshotData {
    #[inline]
    pub unsafe fn CommonAncestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }
}

impl SnapshotTable_bool_KeyData_SnapshotData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl SnapshotTable_i32_Data_SnapshotData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl SnapshotTable_i32_SnapshotData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl SnapshotTable_bool_KeyData {
    pub unsafe fn RecordMergeValue(
        this: *mut Self,
        entry: *mut SnapshotTableEntry_bool_KeyData,
        value: *const bool,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == Self::kNoMergeOffset {
            let _cmp = CmpLEImpl_usize_u32(
                ZoneVector_bool::size(&raw const (*this).merge_values_).wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector_bool::size(&raw const (*this).merge_values_) as u32;
            ZoneVector_2cf1::push_back(&raw mut (*this).merging_entries_, &mut { entry });
            ZoneVector_bool::insert(
                &raw mut (*this).merge_values_,
                ZoneVector_bool::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector_bool::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl SnapshotTable_i32 {
    pub unsafe fn RecordMergeValue(
        this: *mut Self,
        entry: *mut SnapshotTableEntry_i32_NoKeyData,
        value: *const i32,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == Self::kNoMergeOffset {
            let _cmp = CmpLEImpl_usize_u32(
                IntVector::size(&raw const (*this).merge_values_).wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = IntVector::size(&raw const (*this).merge_values_) as u32;
            ZoneVector_a38c::push_back(&raw mut (*this).merging_entries_, &mut { entry });
            IntVector::insert(
                &raw mut (*this).merge_values_,
                IntVector::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *IntVector::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl SnapshotTable_bool_KeyData {
    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_4e2be(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        change_callback: *const ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda,
    ) -> *mut SnapshotTable_bool_KeyData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_bool_KeyData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_1e005 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_bool_KeyData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_bool_KeyData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_f575b(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_23e63::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_23e63::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_b1b94(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 = range_2.end();
        while op_ne_87f6(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_4fafe(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_bool_KeyData_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_f54ca(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122,
    ) -> *mut SnapshotTable_bool_KeyData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_bool_KeyData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_1e005 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_bool_KeyData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_bool_KeyData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_739b2(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_23e63::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_23e63::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_b1b94(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 = range_2.end();
        while op_ne_87f6(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_56c31(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_bool_KeyData_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_2b52b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981,
    ) -> *mut SnapshotTable_bool_KeyData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_bool_KeyData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_1e005 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_bool_KeyData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_bool_KeyData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_cc2d5(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_23e63::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_23e63::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_b1b94(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 = range_2.end();
        while op_ne_87f6(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_9ccb0(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_bool_KeyData_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl SnapshotTable_i32 {
    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_4f652(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222,
    ) -> *mut SnapshotTable_i32_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_i32_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_da176 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_i32_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = SnapshotTable_i32_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_5bd60(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_7f860::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_7f860::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_67821(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 = range_2.end();
        while op_ne_73ad(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_f1528(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_i32_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_25f93(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241,
    ) -> *mut SnapshotTable_i32_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_i32_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_da176 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_i32_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = SnapshotTable_i32_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_744a5(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_7f860::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_7f860::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_67821(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 = range_2.end();
        while op_ne_73ad(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_f492c(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_i32_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn MoveToNewSnapshot_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        change_callback: *const NoChangeCallback,
    ) -> *mut SnapshotTable_i32_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_i32_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_da176 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_i32_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = SnapshotTable_i32_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::RevertCurrentSnapshot_const_NoChangeCallback(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_7f860::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_7f860::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_67821(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 = range_2.end();
        while op_ne_73ad(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::ReplaySnapshot_const_NoChangeCallback(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_i32_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl SnapshotTable_OpIndex_VariableData {
    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_798a1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_14274(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_64f3d(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_c4e51(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_cef74(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_6d049(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_3b618(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_b939e(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_3d56b(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_d304e(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_872de(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_8a1bd(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_0ae8d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_74ccd(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_0b4a8(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_fcc2f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_3c467(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_24369(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_c6885(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_49956(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_c7ba4(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_d479e(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_2ee4a(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_6c6f6(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_2fa47(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_0b325(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_4caee(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_ad8b7(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_405c9(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_ee27e(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_76466(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_99988(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_cf4ea(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_fa841(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_b7cc6(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_afd73(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_4e5a5(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_a3261(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_ac4f8(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_d05f3(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_6828c(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_0dfe4(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_d1711(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_4e2a3(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_48fcc(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl SnapshotTable_bool_KeyData {
    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_d32c6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        merge_fun: *const SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_6e5bf(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_72bbd = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_72bbd = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_1916f(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_bool_KeyData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_72bbd::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2cf1::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2cf1::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_bool_KeyData::new(entry);
            let value: bool = SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311::call(
                merge_fun,
                key,
                VectorOf_const_bool(
                    ZoneVector_bool::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            ) != 0;
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122::call(change_callback, key, old_value, (*entry).value);
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_54800(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        merge_fun: *const SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_6e5bf(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_72bbd = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_72bbd = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_1916f(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_bool_KeyData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_72bbd::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2cf1::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2cf1::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_bool_KeyData::new(entry);
            let value = SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319::call(
                merge_fun,
                key,
                VectorOf_const_bool(
                    ZoneVector_bool::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981::call(change_callback, key, old_value, (*entry).value);
            }
        }
    }
}

impl SnapshotTable_i32 {
    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_35bf6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        merge_fun: *const SnapshotTableTest_BasicTest_Test_TestBody_Lambda_112,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_94e25(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_b5ba0(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_i32_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_c1a6e::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_a38c::begin(&raw mut (*this).merging_entries_),
            ZoneVector_a38c::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_i32_NoKeyData::new(entry);
            let value = SnapshotTableTest_BasicTest_Test_TestBody_Lambda_112::call(
                merge_fun,
                key,
                VectorOf_const_i32(
                    IntVector::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_dea31(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        merge_fun: *const SnapshotTableTest_BasicTest_Test_TestBody_Lambda_143,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_94e25(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_b5ba0(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_i32_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_c1a6e::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_a38c::begin(&raw mut (*this).merging_entries_),
            ZoneVector_a38c::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_i32_NoKeyData::new(entry);
            let value = SnapshotTableTest_BasicTest_Test_TestBody_Lambda_143::call(
                merge_fun,
                key,
                VectorOf_const_i32(
                    IntVector::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }

    pub unsafe fn MergePredecessors_Lambda_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        merge_fun: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_235,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_94e25(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_b5ba0(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_i32_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_c1a6e::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_a38c::begin(&raw mut (*this).merging_entries_),
            ZoneVector_a38c::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_i32_NoKeyData::new(entry);
            let value = SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_235::call(
                merge_fun,
                key,
                VectorOf_const_i32(
                    IntVector::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_bc7b1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        merge_fun: *const SnapshotTableTest_BasicTest_Test_TestBody_Lambda_63,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_94e25(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_c1a6e = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_b5ba0(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_i32_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_c1a6e::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_a38c::begin(&raw mut (*this).merging_entries_),
            ZoneVector_a38c::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_i32_NoKeyData::new(entry);
            let value = SnapshotTableTest_BasicTest_Test_TestBody_Lambda_63::call(
                merge_fun,
                key,
                VectorOf_const_i32(
                    IntVector::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }
}

impl SnapshotTable_OpIndex_VariableData {
    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_0d18b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_417c_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_417c_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_d26ee(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_1869_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_1869_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_cf7c8(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_0224_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_0224_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_8ac35(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_6216_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_6216_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_5a41f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2c3b_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_2c3b_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_4975e(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_52a2_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_52a2_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_be4dd(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_1a2e_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_1a2e_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_183b4(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_8f4a_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_8f4a_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_75875(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_ec7f_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_ec7f_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_318ec(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_c677_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_c677_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_9bea7(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_fb8b_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_fb8b_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_dddc6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2860_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_2860_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_4bf03(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_b1f0_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_b1f0_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_d6095(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_9aaa_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_9aaa_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_b857f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_c366_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_c366_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }
}

// ChangeTrackingSnapshotTable extends SnapshotTable by automatically invoking
// OnNewKey and OnValueChange on the subclass whenever the table state changes.
// This makes it easy to maintain consistent additional tables for faster lookup
// of the state of the snapshot table, similar to how secondary indices can
// speed-up lookups in database tables.
// For example usage, see TEST_F(SnapshotTableTest, ChangeTrackingSnapshotTable)
// in test/unittests/compiler/turboshaft/snapshot-table-unittest.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_Table_bool_KeyData {
    pub base: SnapshotTable_bool_KeyData,
}

impl ChangeTrackingSnapshotTable_Table_bool_KeyData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_bool_KeyData::ctor(this as *mut SnapshotTable_bool_KeyData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SnapshotTable_bool_KeyData::dtor(this as *mut SnapshotTable_bool_KeyData); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_f1da {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_f1da {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_140a {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_140a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_22e3 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_22e3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_bcb9 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_bcb9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_913f {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_913f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_1d70 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_1d70 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_02e0 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_02e0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_b9b5 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_b9b5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_dede {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_dede {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_8625 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_8625 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_5dca {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_5dca {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_a73b {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_a73b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_ee6a {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_ee6a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_80a0 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_80a0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_e49d {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_e49d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

impl ChangeTrackingSnapshotTable_Table_bool_KeyData {
    #[inline]
    pub unsafe fn StartNewSnapshot(this: *mut Self, predecessors: base_Vector_const_Snapshot_1e005) {
        SnapshotTable_bool_KeyData::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_aa8a7(
            this as *mut SnapshotTable_bool_KeyData,
            predecessors,
            &ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_Table_bool_KeyData,
}

impl ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: SnapshotTableKey_bool_KeyData, old_value: bool, new_value: bool) {
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table::OnValueChange(
            (*this).this_ as *mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_Table_bool_KeyData {
    #[inline]
    pub unsafe fn StartNewSnapshot_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_6f237,
    ) {
        Self::StartNewSnapshot(this, base_VectorOf_Snapshot_initializer_list_Snapshot_265_44d1a(predecessors));
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a57cc(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        merge_fun: *const SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311,
    ) {
        SnapshotTable_bool_KeyData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_d8854(this as *mut SnapshotTable_bool_KeyData, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122 { this_: this });
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_189f3(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        merge_fun: *const SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319,
    ) {
        SnapshotTable_bool_KeyData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_24722(this as *mut SnapshotTable_bool_KeyData, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981 { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_f1da {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_c366_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_f6804(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_140a {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2c3b_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c5db6(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_22e3 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_fb8b_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_9bf36(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bcb9 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_0224_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_53e17(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_913f {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_c677_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_01697(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_1d70 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_6216_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a7a9f(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_02e0 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_8f4a_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_48d16(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_b9b5 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_b1f0_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_0f523(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_dede {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_9aaa_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_665d9(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_8625 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2860_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_3ed57(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_5dca {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_417c_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_da5c0(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a73b {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_ec7f_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_35b41(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ee6a {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_1a2e_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a1e83(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_80a0 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_1869_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_5cf3a(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_e49d {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_52a2_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_b205e(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_1d70,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_5dca,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_dede,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_80a0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_8625,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_02e0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_ee6a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_22e3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_913f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_b9b5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_140a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_e49d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_bcb9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122 {
    pub this_: *mut ChangeTrackingSnapshotTable_Table_bool_KeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981 {
    pub this_: *mut ChangeTrackingSnapshotTable_Table_bool_KeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_a73b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_f1da,
}

impl turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: SnapshotTableKey_bool_KeyData, old_value: bool, new_value: bool) {
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table::OnValueChange(
            (*this).this_ as *mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
            key,
            old_value,
            new_value,
        );
    }
}

impl turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: SnapshotTableKey_bool_KeyData, old_value: bool, new_value: bool) {
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table::OnValueChange(
            (*this).this_ as *mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_c366_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_c366_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_2c3b_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_2c3b_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_fb8b_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_fb8b_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_0224_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_0224_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_c677_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_c677_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_6216_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_6216_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_8f4a_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_8f4a_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_b1f0_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_b1f0_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_9aaa_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_9aaa_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_2860_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_2860_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_417c_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_417c_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_ec7f_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_ec7f_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_1a2e_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_1a2e_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_1869_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_1869_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_52a2_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_52a2_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_Table_bool_KeyData {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_initializer_list_Snapshot_Lambda_ref_549_6c4b1(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_6f237,
        merge_fun: *const SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a57cc(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_44d1a(predecessors),
            merge_fun,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_initializer_list_Snapshot_Lambda_ref_549_f146c(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_6f237,
        merge_fun: *const SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_189f3(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_44d1a(predecessors),
            merge_fun,
        );
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, key: SnapshotTableKey_bool_KeyData, new_value: bool) {
        let old_value = *SnapshotTable_bool_KeyData::Get(this as *const SnapshotTable_bool_KeyData, key);
        if SnapshotTable_bool_KeyData::Set(this as *mut SnapshotTable_bool_KeyData, key, new_value) {
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table::OnValueChange(
                this as *mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
                key,
                old_value,
                *SnapshotTable_bool_KeyData::Get(this as *const SnapshotTable_bool_KeyData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_f1da {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_c366_VariableTable::OnValueChange(
                this as *mut VariableReducer_c366_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_140a {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_2c3b_VariableTable::OnValueChange(
                this as *mut VariableReducer_2c3b_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_22e3 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_fb8b_VariableTable::OnValueChange(
                this as *mut VariableReducer_fb8b_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bcb9 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_0224_VariableTable::OnValueChange(
                this as *mut VariableReducer_0224_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_913f {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_c677_VariableTable::OnValueChange(
                this as *mut VariableReducer_c677_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_1d70 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_6216_VariableTable::OnValueChange(
                this as *mut VariableReducer_6216_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_02e0 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_8f4a_VariableTable::OnValueChange(
                this as *mut VariableReducer_8f4a_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_b9b5 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_b1f0_VariableTable::OnValueChange(
                this as *mut VariableReducer_b1f0_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_dede {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_9aaa_VariableTable::OnValueChange(
                this as *mut VariableReducer_9aaa_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_8625 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_2860_VariableTable::OnValueChange(
                this as *mut VariableReducer_2860_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_5dca {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_417c_VariableTable::OnValueChange(
                this as *mut VariableReducer_417c_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a73b {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_ec7f_VariableTable::OnValueChange(
                this as *mut VariableReducer_ec7f_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ee6a {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_1a2e_VariableTable::OnValueChange(
                this as *mut VariableReducer_1a2e_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_80a0 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_1869_VariableTable::OnValueChange(
                this as *mut VariableReducer_1869_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_e49d {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_52a2_VariableTable::OnValueChange(
                this as *mut VariableReducer_52a2_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_Table_bool_KeyData {
    #[inline]
    pub unsafe fn NewKey(
        this: *mut Self,
        data: SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
        initial_value: bool,
    ) -> SnapshotTableKey_bool_KeyData {
        let key = SnapshotTable_bool_KeyData::NewKey(this as *mut SnapshotTable_bool_KeyData, data, initial_value);
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table::OnNewKey(
            this as *mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
            key,
            *SnapshotTable_bool_KeyData::Get(this as *const SnapshotTable_bool_KeyData, key),
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_f1da {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_140a {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_22e3 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bcb9 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_913f {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_1d70 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_02e0 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_b9b5 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_dede {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_8625 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_5dca {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a73b {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ee6a {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_80a0 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_e49d {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}
