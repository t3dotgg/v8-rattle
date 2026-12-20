// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h

use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::src::base::iterator::Reversed_Vector_LogEntry_ref;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{base_VectorOf_T_usize_249_128b5, base_Vector_const_Snapshot_d349a};
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer_5904;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable_VariableTable_54a4,
    ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda, SnapshotTableKey,
    SnapshotTable_OpIndex_VariableData, SnapshotTable_OpIndex_VariableData_LogEntry,
    turboshaft_SnapshotTableEntry_13633,
};
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer_Bind_Lambda;
use crate::src::copies::base::logging::CmpLEImpl_usize_u32;
use crate::src::zone::zone_containers::{ZoneVector, ZoneVector_2125};

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_0c5dc(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_5904>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<EmitProjectionReducer_5904>(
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

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_97ca6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_5904>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values_` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values_`.
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = Reversed_Vector_LogEntry_ref::<
                    OpIndex,
                    VariableData,
                    turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_OpIndex_VariableData_LogEntry>(begin_1, end_1) {
                    let entry =
                        begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_OpIndex_VariableData_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_cd89f(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_OpIndex_VariableData_LogEntry>::__Cr_op_inc_a5871(
                        &raw mut begin_1,
                    );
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
            let key = SnapshotTableKey::<
                OpIndex,
                VariableData,
                turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
            >::new_T(entry);
            let value = VariableReducer_Bind_Lambda::<EmitProjectionReducer_5904>::turboshaft_call_Variable_Vector_const_OpIndex_const_2cf40(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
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

impl ChangeTrackingSnapshotTable_VariableTable_54a4 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_57362(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_5904>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_0c5dc(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}
