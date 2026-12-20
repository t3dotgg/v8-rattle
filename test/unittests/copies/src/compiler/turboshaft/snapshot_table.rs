// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h

use crate::lib::__iterator::reverse_iterator::{
    __Cr_op_ne_T_T_222_178e3, __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6, reverse_iterator,
};
use crate::lib::initializer_list::{std__initializer_list_Snapshot_6f237, std__initializer_list_Snapshot_fd8be};
use crate::src::base::iterator::{Reversed_Vector_LogEntry_ref, base_Reversed_T_104_4e1c9};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{
    VectorOf_265, base_VectorOf_T_usize_249_128b5, base_Vector_const_Snapshot_1e005, base_Vector_const_Snapshot_d349a,
    base_Vector_const_Snapshot_da176,
};
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducer, EmitProjectionReducer_1d92, EmitProjectionReducer_2ea3, EmitProjectionReducer_31bb,
    EmitProjectionReducer_3397, EmitProjectionReducer_4497, EmitProjectionReducer_5868, EmitProjectionReducer_6235,
    EmitProjectionReducer_6aec, EmitProjectionReducer_89b7, EmitProjectionReducer_a2c5, EmitProjectionReducer_a72d,
    EmitProjectionReducer_c39a, EmitProjectionReducer_dbf2,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::turboshaft_LateLoadEliminationReducer_5058f;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable_Table_bool_KeyData,
    ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_02e0,
    ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_140a,
    ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_1d70,
    ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_22e3,
    ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_5dca,
    ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_80a0,
    ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_8625,
    ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_913f,
    ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_a73b,
    ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_b9b5,
    ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_bcb9,
    ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_dede,
    ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_e49d,
    ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_ee6a,
    ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda,
    ChangeTrackingSnapshotTable_VariableTable_f1da,
    ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda, NoChangeCallback, NoKeyData,
    SnapshotTableKey, SnapshotTableKey_bool_KeyData, SnapshotTableKey_i32_NoKeyData,
    SnapshotTable_OpIndex_VariableData, SnapshotTable_OpIndex_VariableData_LogEntry, SnapshotTable_Snapshot,
    SnapshotTable_SnapshotData, SnapshotTable_bool_KeyData, SnapshotTable_bool_KeyData_LogEntry, SnapshotTable_i32,
    SnapshotTable_i32_Data, SnapshotTable_i32_LogEntry,
    turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122,
    turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981,
    turboshaft_SnapshotTableEntry_0c7b9, turboshaft_SnapshotTableEntry_13633,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194;
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer_2c3b_Bind_Lambda, VariableReducer_Bind_Lambda};
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::copies::base::logging::CmpLEImpl_usize_u32;
use crate::src::zone::zone_containers::{
    ZoneVector, ZoneVector_2125, ZoneVector_2cf1, internal_ZoneVector_SnapshotData_ptr_23e63,
    internal_ZoneVector_SnapshotData_ptr_7f860,
};
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTest_BasicTest_Test_TestBody_Lambda_112, SnapshotTableTest_BasicTest_Test_TestBody_Lambda_143,
    SnapshotTableTest_BasicTest_Test_TestBody_Lambda_63, SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222,
    SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_235,
    SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_ec23;

impl rt::Destroy for SnapshotTable_i32_Data {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotTable_i32_Data) { SnapshotTable_i32_Data::dtor::<32, 32>(this) }
}

impl rt::Destroy for SnapshotTable_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotTable_i32) { SnapshotTable_i32::dtor::<42, 42>(this) }
}

impl SnapshotTable_Snapshot<i32, NoKeyData> {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.data_ == other.data_ }
}

impl SnapshotTable_bool_KeyData {
    /// A new Snapshot is based on a list of predecessor Snapshots. If no
    /// predecessor is given, the new Snapshot is based on the initial state of the
    /// table. A single predecessor Snapshot resets the table to exactly this
    /// Snapshot. In the case of multiple Snapshots, a merge function is used to
    /// unify values that were set since the last common ancestor snapshot.
    /// The previous Snapshot needs to be closed using Seal() before another one
    /// can be created.
    /// The function `change_callback` is invoked for every atomic update to a
    /// table entry as part of switching to the new snapshot and merging.
    /// Note that the callback might be invoked multiple times for the same key,
    /// because we first roll-back changes to the common ancestor and then apply
    /// the merge function. The second update will have the new value of the first
    /// update as old value. We should not rely on the exact sequence of updates,
    /// only on the fact that the updates collectively transform the table into the
    /// new state. The motivation for this feature are secondary indices that need
    /// to be kept in sync with the main table.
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
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_d8854(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        merge_fun: *const SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_44f37::<
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311,
        >(this, predecessors, change_callback);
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
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_44f37::<
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_54800(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    /// {Set} returns whether the {new_value} is different from the previous value.
    #[inline]
    pub unsafe fn Set_SnapshotTableKey_bool_KeyData(
        this: *mut Self,
        key: SnapshotTableKey_bool_KeyData,
        new_value: bool,
    ) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        ZoneVector::<SnapshotTable_bool_KeyData_LogEntry>::internal_push_back_T_ed28d(
            &raw mut (*this).log_,
            &mut SnapshotTable_bool_KeyData_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry_).value = new_value;
        true
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_f575b(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = Reversed_Vector_LogEntry_ref::<
            bool,
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
            turboshaft_SnapshotTableEntry_13633<
                bool,
                SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
            >,
        >(log_entries);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_bool_KeyData_LogEntry>(begin_1, end_1) {
            let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_bool_KeyData_LogEntry;
            ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda::call_SnapshotTableKey_bool_KeyData(
                change_callback,
                SnapshotTableKey_bool_KeyData::new_T((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut SnapshotTable_bool_KeyData_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_4fafe(
        this: *mut Self,
        snapshot: *mut SnapshotTable_SnapshotData<
            bool,
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
        >,
        change_callback: *const ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda::call_SnapshotTableKey_bool_KeyData(
                change_callback,
                SnapshotTableKey_bool_KeyData::new_T((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_4e2be(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        change_callback: *const ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda,
    ) -> *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>
    {
        let mut common_ancestor: *mut SnapshotTable_SnapshotData<
            bool,
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
        >;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_SnapshotData::<
                    bool,
                    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
                >::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = SnapshotTable_SnapshotData::<
            bool,
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
        >::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_f575b(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_23e63::internal_clear_b4641(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_23e63::internal_push_back_T_8c5cf(
                &raw mut (*this).path_,
                &raw const s,
            );
            s = (*s).parent;
        }
        let range_2 = base_Reversed_T_104_4e1c9::<
            *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
        >(&raw mut (*this).path_);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<
            *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
        >(begin_2, end_2)
        {
            let mut s = *begin_2.__Cr_op_deref_const_71233();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_4fafe(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149::__Cr_op_inc_a5871(&raw mut begin_2);
        }
        let new_snapshot = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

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
                    bool,
                    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
                    turboshaft_SnapshotTableEntry_13633<
                        bool,
                        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
                    >,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_bool_KeyData_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_bool_KeyData_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_cd89f(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_bool_KeyData_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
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
            let key = SnapshotTableKey_bool_KeyData::new_T(entry);
            let value = SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311::call(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<bool>(
                    ZoneVector::<bool>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            ) != 0;
            let old_value = (*entry).value;
            if Self::Set_SnapshotTableKey_bool_KeyData(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122::call_SnapshotTableKey_bool_KeyData(change_callback, key, old_value, (*entry).value);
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
                    bool,
                    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
                    turboshaft_SnapshotTableEntry_13633<
                        bool,
                        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
                    >,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_bool_KeyData_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_bool_KeyData_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_cd89f(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_bool_KeyData_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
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
            let key = SnapshotTableKey_bool_KeyData::new_T(entry);
            let value = SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319::call(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<bool>(
                    ZoneVector::<bool>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set_SnapshotTableKey_bool_KeyData(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981::call_SnapshotTableKey_bool_KeyData(change_callback, key, old_value, (*entry).value);
            }
        }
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
    pub unsafe fn StartNewSnapshot_Lambda_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_fd8be,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_24dac(
            this,
            VectorOf_265::<SnapshotTable_Snapshot<i32, NoKeyData>>(predecessors),
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_d5408(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        merge_fun: *const SnapshotTableTest_BasicTest_Test_TestBody_Lambda_112,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_35bf6(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b5877(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        merge_fun: *const SnapshotTableTest_BasicTest_Test_TestBody_Lambda_143,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_dea31(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_2b7e5(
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
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_7aa0c(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_f6748(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        merge_fun: *const SnapshotTableTest_BasicTest_Test_TestBody_Lambda_63,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_bc7b1(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_initializer_list_Snapshot_Lambda_ref_NoChangeCa_2bc40(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_fd8be,
        merge_fun: *const SnapshotTableTest_BasicTest_Test_TestBody_Lambda_112,
        change_callback: *const NoChangeCallback,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_d5408(
            this,
            VectorOf_265::<SnapshotTable_Snapshot<i32, NoKeyData>>(predecessors),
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
            VectorOf_265::<SnapshotTable_Snapshot<i32, NoKeyData>>(predecessors),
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
        Self::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_2b7e5(
            this,
            VectorOf_265::<SnapshotTable_Snapshot<i32, NoKeyData>>(predecessors),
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
            VectorOf_265::<SnapshotTable_Snapshot<i32, NoKeyData>>(predecessors),
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn Set_SnapshotTableKey_i32_NoKeyData(
        this: *mut Self,
        key: SnapshotTableKey_i32_NoKeyData,
        new_value: i32,
    ) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        ZoneVector::<SnapshotTable_i32_LogEntry>::internal_push_back_T_ed28d(
            &raw mut (*this).log_,
            &mut SnapshotTable_i32_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry_).value = new_value;
        true
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_5bd60(
        this: *mut Self,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 =
            Reversed_Vector_LogEntry_ref::<i32, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<i32>>(log_entries);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_i32_LogEntry>(begin_1, end_1) {
            let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_i32_LogEntry;
            SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222::call(
                change_callback,
                SnapshotTableKey_i32_NoKeyData::new_T((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut SnapshotTable_i32_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_744a5(
        this: *mut Self,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 =
            Reversed_Vector_LogEntry_ref::<i32, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<i32>>(log_entries);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_i32_LogEntry>(begin_1, end_1) {
            let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_i32_LogEntry;
            SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241::call(
                change_callback,
                SnapshotTableKey_i32_NoKeyData::new_T((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut SnapshotTable_i32_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_f1528(
        this: *mut Self,
        snapshot: *mut SnapshotTable_SnapshotData<i32, NoKeyData>,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222::call(
                change_callback,
                SnapshotTableKey_i32_NoKeyData::new_T((*entry).table_entry),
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
        snapshot: *mut SnapshotTable_SnapshotData<i32, NoKeyData>,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241::call(
                change_callback,
                SnapshotTableKey_i32_NoKeyData::new_T((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_4f652(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_222,
    ) -> *mut SnapshotTable_SnapshotData<i32, NoKeyData> {
        let mut common_ancestor: *mut SnapshotTable_SnapshotData<i32, NoKeyData>;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_SnapshotData::<i32, NoKeyData>::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_SnapshotData::<i32, NoKeyData>::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_5bd60(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_7f860::internal_clear_b4641(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_7f860::internal_push_back_T_8c5cf(
                &raw mut (*this).path_,
                &raw const s,
            );
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_T_104_4e1c9::<*mut SnapshotTable_SnapshotData<i32, NoKeyData>>(&raw mut (*this).path_);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut SnapshotTable_SnapshotData<i32, NoKeyData>>(begin_2, end_2) {
            let mut s = *begin_2.__Cr_op_deref_const_71233();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_f1528(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6::__Cr_op_inc_a5871(&raw mut begin_2);
        }
        let new_snapshot = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_25f93(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_da176,
        change_callback: *const SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_241,
    ) -> *mut SnapshotTable_SnapshotData<i32, NoKeyData> {
        let mut common_ancestor: *mut SnapshotTable_SnapshotData<i32, NoKeyData>;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_SnapshotData::<i32, NoKeyData>::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_SnapshotData::<i32, NoKeyData>::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_744a5(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_7f860::internal_clear_b4641(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_7f860::internal_push_back_T_8c5cf(
                &raw mut (*this).path_,
                &raw const s,
            );
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_T_104_4e1c9::<*mut SnapshotTable_SnapshotData<i32, NoKeyData>>(&raw mut (*this).path_);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut SnapshotTable_SnapshotData<i32, NoKeyData>>(begin_2, end_2) {
            let mut s = *begin_2.__Cr_op_deref_const_71233();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_f492c(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6::__Cr_op_inc_a5871(&raw mut begin_2);
        }
        let new_snapshot = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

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
                let range_1 = Reversed_Vector_LogEntry_ref::<i32, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<i32>>(
                    log_entries,
                );
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_i32_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_i32_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_i32_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<i32>>::begin(&raw mut (*this).merging_entries_),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<i32>>::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_i32_NoKeyData::new_T(entry);
            let value = SnapshotTableTest_BasicTest_Test_TestBody_Lambda_112::call(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<i32>(
                    ZoneVector::<i32>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            Self::Set_SnapshotTableKey_i32_NoKeyData(this, key, value);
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
                let range_1 = Reversed_Vector_LogEntry_ref::<i32, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<i32>>(
                    log_entries,
                );
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_i32_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_i32_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_i32_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<i32>>::begin(&raw mut (*this).merging_entries_),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<i32>>::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_i32_NoKeyData::new_T(entry);
            let value = SnapshotTableTest_BasicTest_Test_TestBody_Lambda_143::call(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<i32>(
                    ZoneVector::<i32>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            Self::Set_SnapshotTableKey_i32_NoKeyData(this, key, value);
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_7aa0c(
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
                let range_1 = Reversed_Vector_LogEntry_ref::<i32, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<i32>>(
                    log_entries,
                );
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_i32_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_i32_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_i32_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<i32>>::begin(&raw mut (*this).merging_entries_),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<i32>>::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_i32_NoKeyData::new_T(entry);
            let value = SnapshotTableTest_ChangeCallback_Test_TestBody_Lambda_235::call(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<i32>(
                    ZoneVector::<i32>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set_SnapshotTableKey_i32_NoKeyData(this, key, value) {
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
                let range_1 = Reversed_Vector_LogEntry_ref::<i32, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<i32>>(
                    log_entries,
                );
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_i32_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_i32_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_i32_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<i32>>::begin(&raw mut (*this).merging_entries_),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<i32>>::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_i32_NoKeyData::new_T(entry);
            let value = SnapshotTableTest_BasicTest_Test_TestBody_Lambda_63::call(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<i32>(
                    ZoneVector::<i32>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            Self::Set_SnapshotTableKey_i32_NoKeyData(this, key, value);
        }
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_da5c0(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<MachineLoweringReducer<EmitProjectionReducer_4497>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            MachineLoweringReducer<EmitProjectionReducer_4497>,
        >(this, predecessors, change_callback);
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
        merge_fun: *const VariableReducer_Bind_Lambda<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            StoreStoreEliminationReducer<EmitProjectionReducer_89b7>,
        >(this, predecessors, change_callback);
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
        merge_fun: *const VariableReducer_Bind_Lambda<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            DuplicationOptimizationReducer<EmitProjectionReducer_1d92>,
        >(this, predecessors, change_callback);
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
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer<ValueNumberingReducer_c194>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            EmitProjectionReducer<ValueNumberingReducer_c194>,
        >(this, predecessors, change_callback);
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
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>,
        >(this, predecessors, change_callback);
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
        merge_fun: *const VariableReducer_Bind_Lambda<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>,
        >(this, predecessors, change_callback);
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
        merge_fun: *const VariableReducer_Bind_Lambda<SelectLoweringReducer<EmitProjectionReducer_31bb>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            SelectLoweringReducer<EmitProjectionReducer_31bb>,
        >(this, predecessors, change_callback);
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
        merge_fun: *const VariableReducer_Bind_Lambda<
            InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>,
        >,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>,
        >(this, predecessors, change_callback);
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
        merge_fun: *const VariableReducer_Bind_Lambda<MachineOptimizationReducer<EmitProjectionReducer_c39a>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            MachineOptimizationReducer<EmitProjectionReducer_c39a>,
        >(this, predecessors, change_callback);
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
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_dbf2>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<EmitProjectionReducer_dbf2>(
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
        merge_fun: *const VariableReducer_Bind_Lambda<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            DeadCodeEliminationReducer<EmitProjectionReducer_6aec>,
        >(this, predecessors, change_callback);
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
        merge_fun: *const VariableReducer_Bind_Lambda<LoopPeelingReducer_ec23>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<LoopPeelingReducer_ec23>(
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
        merge_fun: *const VariableReducer_Bind_Lambda<
            turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
        >,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
        >(this, predecessors, change_callback);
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
        merge_fun: *const VariableReducer_Bind_Lambda<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            LoadStoreSimplificationReducer<EmitProjectionReducer_5868>,
        >(this, predecessors, change_callback);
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
        merge_fun: *const VariableReducer_Bind_Lambda<BranchEliminationReducer<EmitProjectionReducer_a72d>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            BranchEliminationReducer<EmitProjectionReducer_a72d>,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_b857f(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_0d18b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<MachineLoweringReducer<EmitProjectionReducer_4497>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<MachineLoweringReducer<EmitProjectionReducer_4497>>::turboshaft_call_Variable_Vector_const_OpIndex_const_2c688(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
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
        merge_fun: *const VariableReducer_Bind_Lambda<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>::turboshaft_call_Variable_Vector_const_OpIndex_const_db98f(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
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
        merge_fun: *const VariableReducer_Bind_Lambda<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_call_Variable_Vector_const_OpIndex_const_c5da2(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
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
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer<ValueNumberingReducer_c194>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<EmitProjectionReducer<ValueNumberingReducer_c194>>::turboshaft_call_Variable_Vector_const_OpIndex_const_2a295(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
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
            let value = VariableReducer_2c3b_Bind_Lambda::turboshaft_call_Variable_Vector_const_OpIndex_const_24cfd(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<OpIndex>(
                    ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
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
        merge_fun: *const VariableReducer_Bind_Lambda<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>::turboshaft_call_Variable_Vector_const_OpIndex_const_01147(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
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
        merge_fun: *const VariableReducer_Bind_Lambda<SelectLoweringReducer<EmitProjectionReducer_31bb>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<SelectLoweringReducer<EmitProjectionReducer_31bb>>::turboshaft_call_Variable_Vector_const_OpIndex_const_8655d(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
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
        merge_fun: *const VariableReducer_Bind_Lambda<
            InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>,
        >,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<
                InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>,
            >::turboshaft_call_Variable_Vector_const_OpIndex_const_a5799(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<OpIndex>(
                    ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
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
        merge_fun: *const VariableReducer_Bind_Lambda<MachineOptimizationReducer<EmitProjectionReducer_c39a>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<MachineOptimizationReducer<EmitProjectionReducer_c39a>>::turboshaft_call_Variable_Vector_const_OpIndex_const_90514(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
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
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_dbf2>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<EmitProjectionReducer_dbf2>::turboshaft_call_Variable_Vector_const_OpIndex_const_d7a2d(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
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
        merge_fun: *const VariableReducer_Bind_Lambda<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>::turboshaft_call_Variable_Vector_const_OpIndex_const_f0f6c(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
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
        merge_fun: *const VariableReducer_Bind_Lambda<LoopPeelingReducer_ec23>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<LoopPeelingReducer_ec23>::turboshaft_call_Variable_Vector_const_OpIndex_const_8fe4d(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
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
        merge_fun: *const VariableReducer_Bind_Lambda<
            turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
        >,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<
                turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
            >::turboshaft_call_Variable_Vector_const_OpIndex_const_e7851(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<OpIndex>(
                    ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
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
        merge_fun: *const VariableReducer_Bind_Lambda<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>::turboshaft_call_Variable_Vector_const_OpIndex_const_33ebb(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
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
        merge_fun: *const VariableReducer_Bind_Lambda<BranchEliminationReducer<EmitProjectionReducer_a72d>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::turboshaft_call_Variable_Vector_const_OpIndex_const_eda91(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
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

impl ChangeTrackingSnapshotTable_Table_bool_KeyData {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Vector_const_Snapshot_136f0(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
    ) {
        SnapshotTable_bool_KeyData::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_aa8a7(
            this as *mut SnapshotTable_bool_KeyData,
            predecessors,
            &ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_initializer_list_Snapshot_2a412(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_6f237,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_136f0(
            this,
            VectorOf_265::<
                SnapshotTable_Snapshot<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
            >(predecessors),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a57cc(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        merge_fun: *const SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311,
    ) {
        SnapshotTable_bool_KeyData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_d8854(this as *mut SnapshotTable_bool_KeyData, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122 { this_: this, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_189f3(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        merge_fun: *const SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319,
    ) {
        SnapshotTable_bool_KeyData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_24722(this as *mut SnapshotTable_bool_KeyData, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981 { this_: this, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_initializer_list_Snapshot_Lambda_ref_549_6c4b1(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_6f237,
        merge_fun: *const SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a57cc(
            this,
            VectorOf_265::<
                SnapshotTable_Snapshot<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
            >(predecessors),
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
            VectorOf_265::<
                SnapshotTable_Snapshot<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
            >(predecessors),
            merge_fun,
        );
    }

    #[inline]
    pub unsafe fn Set_SnapshotTableKey_bool_KeyData(
        this: *mut Self,
        key: SnapshotTableKey_bool_KeyData,
        new_value: bool,
    ) {
        let old_value =
            *SnapshotTable_bool_KeyData::turboshaft_Get_T_const_6e83d(this as *const SnapshotTable_bool_KeyData, key);
        if SnapshotTable_bool_KeyData::Set_SnapshotTableKey_bool_KeyData(
            this as *mut SnapshotTable_bool_KeyData,
            key,
            new_value,
        ) {
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table::OnValueChange(
                this as *mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
                key,
                old_value,
                *SnapshotTable_bool_KeyData::turboshaft_Get_T_const_6e83d(
                    this as *const SnapshotTable_bool_KeyData,
                    key,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn NewKey_KeyData_bool(
        this: *mut Self,
        data: SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
        initial_value: bool,
    ) -> SnapshotTableKey_bool_KeyData {
        let key = SnapshotTable_bool_KeyData::turboshaft_NewKey_T_T_035b5(
            this as *mut SnapshotTable_bool_KeyData,
            data,
            initial_value,
        );
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table::OnNewKey(
            this as *mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
            key,
            *SnapshotTable_bool_KeyData::turboshaft_Get_T_const_6e83d(this as *const SnapshotTable_bool_KeyData, key),
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda {
    #[inline]
    pub unsafe fn call_SnapshotTableKey_bool_KeyData(
        this: *const Self,
        key: SnapshotTableKey_bool_KeyData,
        old_value: bool,
        new_value: bool,
    ) {
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table::OnValueChange(
            (*this).this_ as *mut SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_f1da {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_298fa(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<BranchEliminationReducer<EmitProjectionReducer_a72d>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_f6804(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_140a {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_985e0(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2c3b_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c5db6(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_22e3 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_5b389(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_9bf36(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bcb9 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_5b6d3(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_53e17(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_913f {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_7da7c(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_dbf2>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_01697(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_1d70 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_53a3b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer<ValueNumberingReducer_c194>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a7a9f(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_02e0 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_4b496(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<
            InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>,
        >,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_48d16(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_b9b5 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_50535(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<
            turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
        >,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_0f523(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_dede {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_54e9f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_665d9(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_8625 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_998f1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoopPeelingReducer_ec23>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_3ed57(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_5dca {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_7b485(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<MachineLoweringReducer<EmitProjectionReducer_4497>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_da5c0(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a73b {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_8e895(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<MachineOptimizationReducer<EmitProjectionReducer_c39a>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_35b41(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ee6a {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_9e11d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<SelectLoweringReducer<EmitProjectionReducer_31bb>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a1e83(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_80a0 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_d59e5(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_5cf3a(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_e49d {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_d34ef(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_b205e(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}
