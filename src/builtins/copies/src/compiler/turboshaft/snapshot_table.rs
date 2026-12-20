// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h

use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{VectorOf_const_OpIndex, base_Vector_const_Snapshot_d349a};
use crate::src::builtins::copies::src::compiler::turboshaft::variable_reducer::{
    VariableReducer_9797_Bind_Lambda, VariableReducer_9797_VariableTable,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTable_OpIndex_VariableData, SnapshotTable_OpIndex_VariableData_LogEntry,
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
use crate::src::zone::zone_containers::{ZoneVector_2125, ZoneVector_OpIndex, internal_ZoneVector_SnapshotData_ptr_37c1f};

impl SnapshotTable_OpIndex_VariableData {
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
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_3676d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_b8198(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_0c5dc(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_9797_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_3676d(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_97ca6(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_e25ae(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda::call(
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
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_2718b(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_b8198(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda,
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
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_e25ae(this, change_callback);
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
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_2718b(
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

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_97ca6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_9797_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_9797_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda::call(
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
pub struct ChangeTrackingSnapshotTable_VariableTable_54a4 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_54a4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }

    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_9797_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_0c5dc(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_54a4,
}

impl ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_9797_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_9797_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_54a4 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_9797_VariableTable::OnValueChange(
                this as *mut VariableReducer_9797_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }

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
