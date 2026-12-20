// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h

use crate::lib::__iterator::reverse_iterator::{
    __Cr_op_ne_T_T_222_178e3, __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2, __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89, __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d,
    reverse_iterator,
};
use crate::lib::__memory::allocator_destructor::__allocator_destructor;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_b539b;
use crate::lib::__split_buffer::{__Cr___split_buffer_f8d29, __split_buffer__ConstructTransaction};
use crate::lib::deque::__Cr_deque_ed089;
use crate::lib::initializer_list::{
    initializer_list, std__initializer_list_Snapshot_0004d, std__initializer_list_Snapshot_25195,
    std__initializer_list_Snapshot_5658b, std__initializer_list_Snapshot_cb2d3,
};
use crate::src::base::iterator::{Reversed_Vector_LogEntry_ref, base_Reversed_T_104_4e1c9};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{
    VectorOf_265, base_VectorOf_T_usize_249_128b5, base_VectorOf_T_usize_249_a1b3f, base_Vector_02473,
    base_Vector_const_Snapshot_16db9, base_Vector_const_Snapshot_215e4, base_Vector_const_Snapshot_413f4,
    base_Vector_const_Snapshot_7996d, base_Vector_const_Snapshot_c0b00, base_Vector_const_Snapshot_d349a,
    base_Vector_const_Snapshot_dcefe, base_Vector_const_Snapshot_df2df, base_Vector_const_Snapshot_e95c6,
    base_Vector_const_Snapshot_f9634, base_Vector_d161b,
};
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducer, EmitProjectionReducer_06b8, EmitProjectionReducer_1d91, EmitProjectionReducer_3688,
    EmitProjectionReducer_511d, EmitProjectionReducer_a479, EmitProjectionReducer_cfa1, EmitProjectionReducer_e842,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer_be4f;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer_813f;
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer_5e3e;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::{
    LateEscapeAnalysisReducer, LateEscapeAnalysisReducer_fa49,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    KeyData, LateLoadEliminationAnalyzer_BeginBlock_Lambda_807, LateLoadEliminationAnalyzer_BeginBlock_Lambda_821,
    LateLoadEliminationAnalyzer_BeginBlock_Lambda_847, LateLoadEliminationReducer_9dc1, MapMaskAndOr,
    MemoryContentTable, turboshaft_LateLoadEliminationReducer_19d5f, turboshaft_LateLoadEliminationReducer_5058f,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer_e641;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_c5ed;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{LoopStackCheckElisionReducer, LoopUnrollingReducer_c2d0};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer, MachineOptimizationReducer_4207, MachineOptimizationReducer_de0b,
};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer_48ed;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer_9a00;
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::select_lowering_reducer::{SelectLoweringReducer, SelectLoweringReducer_4c77};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{
    MaybeRedundantStoresKeyData, MaybeRedundantStoresTable, MaybeRedundantStoresTable_BeginBlock_Lambda,
    MaybeRedundantStoresTable_Seal_Lambda, StoreObservability, StoreStoreEliminationReducer,
};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f;
use crate::src::compiler::turboshaft::type_inference_analysis::TypeInferenceAnalysis_ProcessBlock_Lambda;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    TypeInferenceReducer_7c92_Bind_Lambda, TypeInferenceReducer_Bind_Lambda,
};
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer_5b99;
use crate::src::compiler::turboshaft::types::{Type, op_eq};
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer_5545, ValueNumberingReducer_5969, ValueNumberingReducer_ed69, ValueNumberingReducer_ee82,
};
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer_17bd_Bind_Lambda, VariableReducer_17bd_VariableTable, VariableReducer_2da5_Bind_Lambda,
    VariableReducer_2da5_VariableTable, VariableReducer_44b5_Bind_Lambda, VariableReducer_44b5_VariableTable,
    VariableReducer_60fb_Bind_Lambda, VariableReducer_60fb_VariableTable, VariableReducer_6376_Bind_Lambda,
    VariableReducer_6376_VariableTable, VariableReducer_71aa_Bind_Lambda, VariableReducer_71aa_VariableTable,
    VariableReducer_Bind_Lambda, VariableReducer_VariableTable, VariableReducer_e806_Bind_Lambda,
    VariableReducer_e806_VariableTable,
};
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::{
    WasmGCTypeAnalyzer_CreateMergeSnapshot_Lambda, WasmGCTypedOptimizationReducer_50fe,
};
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer_25a5;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{
    WasmLoadEliminationAnalyzer_BeginBlock_Lambda_672, WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691,
    WasmLoadEliminationReducer, WasmMemoryContentTable,
};
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecReducer_77c2;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleReducer_c6d1;
use crate::src::copies::base::logging::CmpLEImpl_usize_u32;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1829;
use crate::src::maglev::turbolev_escape_analysis::{FieldValuesTracker_CreateSnapshotFor_Lambda_1033, ObjectField};
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
use crate::src::zone::zone_containers::{
    ZoneDeque, ZoneVector, ZoneVector_2125, ZoneVector_5c76, ZoneVector_8677, ZoneVector_ae0c, ZoneVector_d6ac,
    internal_ZoneVector_SnapshotData_ptr_1bd21, internal_ZoneVector_SnapshotData_ptr_37c1f,
    internal_ZoneVector_SnapshotData_ptr_43f88, internal_ZoneVector_SnapshotData_ptr_4be35,
    internal_ZoneVector_SnapshotData_ptr_ec6e5,
};
#[cfg(feature = "builtins")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer_5904;
#[cfg(feature = "unittests")]
use crate::lib::__iterator::reverse_iterator::__Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149;
#[cfg(feature = "unittests")]
use crate::src::base::vector::base_Vector_const_Snapshot_1e005;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducer_1d92, EmitProjectionReducer_31bb, EmitProjectionReducer_3397, EmitProjectionReducer_4497,
    EmitProjectionReducer_5868, EmitProjectionReducer_6235, EmitProjectionReducer_6aec, EmitProjectionReducer_89b7,
    EmitProjectionReducer_a2c5, EmitProjectionReducer_a72d, EmitProjectionReducer_c39a, EmitProjectionReducer_dbf2,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer_2c3b_Bind_Lambda, VariableReducer_2c3b_VariableTable,
};
#[cfg(feature = "unittests")]
use crate::src::zone::zone_containers::internal_ZoneVector_SnapshotData_ptr_23e63;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table, SnapshotTableTest_KeyData_Test_TestBody_Data,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_ec23;

// A `SnapshotTable` stores a mapping from keys to values and creates snapshots,
// which capture the current state efficiently and allow us to return to a
// previous snapshot later. It is optimized for the case where we switch between
// similar snapshots with a closeby common ancestor.
//
// Complexity:
//   creating a snapshot   linear in the number of `Set` operations between the
//                         current state and the common ancestor of all
//                         predecessors and the current state, plus the `Set`
//                         operations from the common ancestor to all
//                         predecessors.
//   Get()                      O(1)
//   Set()                      O(1) + operator== for Value
//   Seal()                     O(1)
//   NewKey()                   O(1)
//   GetPredecessorValue()      O(1)

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoKeyData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoChangeCallback {
    pub _empty: u8,
}

/// Place `KeyData` in a superclass to benefit from empty-base optimization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTableEntry_13633<Value, KeyData> {
    pub base: KeyData,
    pub value: Value,
    /// `merge_offset` is the offset in `merge_values_` where we store the
    /// merged values. It is used during merging (to know what to merge) and when
    /// calling GetPredecessorValue.
    pub merge_offset: u32,
    /// Used during merging: the index of the predecessor for which we last
    /// recorded a value. This allows us to only use the last value for a given
    /// predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTableEntry_0c7b9<Value> {
    pub value: Value,
    /// `merge_offset` is the offset in `merge_values_` where we store the
    /// merged values. It is used during merging (to know what to merge) and when
    /// calling GetPredecessorValue.
    pub merge_offset: u32,
    /// Used during merging: the index of the predecessor for which we last
    /// recorded a value. This allows us to only use the last value for a given
    /// predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

impl<Value: Copy, KeyData: Copy> turboshaft_SnapshotTableEntry_13633<Value, KeyData> {
    #[inline]
    pub unsafe fn new(value: Value, data: KeyData) -> Self {
        Self {
            base: data,
            value,
            merge_offset: turboshaft_kNoMergeOffset_db710,
            last_merged_predecessor: turboshaft_kNoMergedPredecessor_fd0a0,
        }
    }
}

impl<Value: Copy> turboshaft_SnapshotTableEntry_0c7b9<Value> {
    #[inline]
    pub unsafe fn new(value: Value, data: NoKeyData) -> Self {
        Self {
            value,
            merge_offset: turboshaft_kNoMergeOffset_db710,
            last_merged_predecessor: turboshaft_kNoMergedPredecessor_fd0a0,
        }
    }
}

pub const turboshaft_kNoMergeOffset_db710: u32 = u32::MAX;

pub const turboshaft_kNoMergedPredecessor_fd0a0: u32 = u32::MAX;

/// A `SnapshotTableKey` identifies an entry in the `SnapshotTable`. For better
/// performance, keys always have identity. The template parameter `KeyData` can
/// be used to embed additional data in the keys. A Key is implemented as a
/// pointer into the table, which also contains the `KeyData`. Therefore, keys
/// have pointer-size and are cheap to copy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableKey<Value, KeyData, T> {
    pub entry_: *mut T,
    pub _of: std::marker::PhantomData<(Value, KeyData)>,
}

#[cfg(feature = "unittests")]
pub type SnapshotTableKey_bool_KeyData = SnapshotTableKey<
    bool,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

pub type SnapshotTableKey_bool_NoKeyData = SnapshotTableKey<bool, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<bool>>;

pub type SnapshotTableKey_const_ValueNode_ptr_NoKeyData =
    SnapshotTableKey<*const ValueNode, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>>;

#[cfg(feature = "unittests")]
pub type SnapshotTableKey_i32_Data = SnapshotTableKey<
    i32,
    SnapshotTableTest_KeyData_Test_TestBody_Data,
    turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

pub type SnapshotTableKey_i32_NoKeyData = SnapshotTableKey<i32, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<i32>>;

pub type SnapshotTableKey_MapMaskAndOr_NoKeyData =
    SnapshotTableKey<MapMaskAndOr, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>>;

pub type turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 =
    SnapshotTableKey<OpIndex, KeyData, turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

pub type turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 = SnapshotTableKey<
    OpIndex,
    crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

pub type SnapshotTableKey_0019 = SnapshotTableKey<
    StoreObservability,
    MaybeRedundantStoresKeyData,
    turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
>;

pub type SnapshotTableKey_Type_NoKeyData = SnapshotTableKey<Type, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Type>>;

pub type SnapshotTableKey_ValueNode_ptr_NoKeyData =
    SnapshotTableKey<*mut ValueNode, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>>;

pub type Key =
    SnapshotTableKey<*mut ValueNode, ObjectField, turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

pub type SnapshotTableKey_ValueType_NoKeyData =
    SnapshotTableKey<ValueType, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<ValueType>>;

impl<Value: Copy, KeyData: Copy, T: Copy> SnapshotTableKey<Value, KeyData, T> {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }

    #[inline]
    pub unsafe fn new() -> Self { Self { entry_: std::ptr::null_mut::<T>(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn new_T(entry: *mut T) -> Self { Self { entry_: entry, _of: std::marker::PhantomData } }
}

impl<Value: Copy, KeyData: Copy> SnapshotTableKey<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>> {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut KeyData { (*this).entry_ as *mut KeyData }

    #[inline]
    pub unsafe fn valid(self) -> bool { !self.entry_.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable<Value, KeyData, T> {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque<T>,
    pub snapshots_: ZoneDeque<SnapshotTable_SnapshotData<Value, KeyData>>,
    /// While logically each snapshot has its own log, we allocate the memory as a
    /// single global log with each snapshot pointing to a section of it to reduce
    /// the number of allocations.
    pub log_: ZoneVector<SnapshotTable_LogEntry<Value, KeyData, T>>,
    pub root_snapshot_: *mut SnapshotTable_SnapshotData<Value, KeyData>,
    pub current_snapshot_: *mut SnapshotTable_SnapshotData<Value, KeyData>,
    /// The following members are only used temporarily during a merge operation
    /// or when creating a new snapshot.
    /// They are declared here to recycle the memory, avoiding repeated
    /// Zone-allocation.
    pub merging_entries_: ZoneVector<*mut T>,
    pub merge_values_: ZoneVector<Value>,
    pub path_: ZoneVector<*mut SnapshotTable_SnapshotData<Value, KeyData>>,
    pub _of: std::marker::PhantomData<KeyData>,
}

#[cfg(feature = "unittests")]
pub type SnapshotTable_bool_KeyData = SnapshotTable<
    bool,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

impl<Value: Copy, KeyData: Copy, T: Copy> SnapshotTable<Value, KeyData, T> {
    #[inline]
    pub unsafe fn dtor<const N: usize, const M: isize>(this: *mut Self) {
        ZoneDeque::<SnapshotTable_SnapshotData<Value, KeyData>>::dtor::<16, 16>(&raw mut (*this).snapshots_);
        ZoneDeque::<T>::dtor::<N, M>(&raw mut (*this).table_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone)
    where
        __split_buffer__ConstructTransaction<
            *mut SnapshotTable_SnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<Value, KeyData>>,
            __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut SnapshotTable_SnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<Value, KeyData>>>,
            SnapshotTable_SnapshotData<Value, KeyData>,
        >: rt::Destroy,
    {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque::<T>::new_Zone_ptr((*this).zone_);
        (*this).snapshots_ = ZoneDeque::<SnapshotTable_SnapshotData<Value, KeyData>>::new_Zone_ptr((*this).zone_);
        (*this).log_ = ZoneVector::<SnapshotTable_LogEntry<Value, KeyData, T>>::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector::<*mut T>::new((*this).zone_);
        (*this).merge_values_ = ZoneVector::<Value>::new((*this).zone_);
        (*this).path_ = ZoneVector::<*mut SnapshotTable_SnapshotData<Value, KeyData>>::new((*this).zone_);
        (*this).root_snapshot_ =
            Self::NewSnapshot(this, std::ptr::null_mut::<SnapshotTable_SnapshotData<Value, KeyData>>());
        SnapshotTable_SnapshotData::<Value, KeyData>::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }

    /// Returns true if {current_snapshot_} is sealed.
    #[inline]
    pub unsafe fn IsSealed(this: *mut Self) -> bool {
        SnapshotTable_SnapshotData::<Value, KeyData>::IsSealed((*this).current_snapshot_)
    }

    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTable_SnapshotData<Value, KeyData>,
    ) -> *mut SnapshotTable_SnapshotData<Value, KeyData>
    where
        __split_buffer__ConstructTransaction<
            *mut SnapshotTable_SnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<Value, KeyData>>,
            __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut SnapshotTable_SnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<Value, KeyData>>>,
            SnapshotTable_SnapshotData<Value, KeyData>,
        >: rt::Destroy,
    {
        __Cr_deque_ed089::<SnapshotTable_SnapshotData<Value, KeyData>>::emplace_back_SnapshotData_ptr_ref(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut ZoneVector::<SnapshotTable_LogEntry<Value, KeyData, T>>::size(&raw const (*this).log_),
        )
    }

    #[inline]
    pub unsafe fn LogEntries(
        this: *mut Self,
        s: *mut SnapshotTable_SnapshotData<Value, KeyData>,
    ) -> base_Vector_02473<SnapshotTable_LogEntry<Value, KeyData, T>> {
        base_VectorOf_T_usize_249_a1b3f::<SnapshotTable_LogEntry<Value, KeyData, T>>(
            ZoneVector::<SnapshotTable_LogEntry<Value, KeyData, T>>::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

pub type SnapshotTable_bool = SnapshotTable<bool, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<bool>>;

pub type SnapshotTable_const_ValueNode_ptr =
    SnapshotTable<*const ValueNode, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>>;

#[cfg(feature = "unittests")]
pub type SnapshotTable_i32_Data = SnapshotTable<
    i32,
    SnapshotTableTest_KeyData_Test_TestBody_Data,
    turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

pub type SnapshotTable_i32 = SnapshotTable<i32, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<i32>>;

pub type SnapshotTable_MapMaskAndOr =
    SnapshotTable<MapMaskAndOr, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>>;

pub type turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b =
    SnapshotTable<OpIndex, KeyData, turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

pub type SnapshotTable_OpIndex_VariableData =
    SnapshotTable<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

pub type turboshaft_SnapshotTable_OpIndex_KeyData_219c9 = SnapshotTable<
    OpIndex,
    crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

pub type SnapshotTable_8e6a = SnapshotTable<
    StoreObservability,
    MaybeRedundantStoresKeyData,
    turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
>;

pub type SnapshotTable_Type = SnapshotTable<Type, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Type>>;

pub type SnapshotTable_ValueNode_ptr =
    SnapshotTable<*mut ValueNode, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>>;

pub type FieldValuesTable =
    SnapshotTable<*mut ValueNode, ObjectField, turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

pub type SnapshotTable_ValueType = SnapshotTable<ValueType, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<ValueType>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_Snapshot<Value, KeyData> {
    pub data_: *mut SnapshotTable_SnapshotData<Value, KeyData>,
    pub _of: std::marker::PhantomData<(Value, KeyData)>,
}

impl<Value: Copy, KeyData: Copy> SnapshotTable_Snapshot<Value, KeyData> {
    #[inline]
    pub unsafe fn new_SnapshotData_ref(data: *mut SnapshotTable_SnapshotData<Value, KeyData>) -> Self {
        Self { data_: data, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_SnapshotData<Value, KeyData>) -> Self {
        Self { data_: data, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_MaybeSnapshot<Value, KeyData> {
    pub data_: *mut SnapshotTable_SnapshotData<Value, KeyData>,
    pub _of: std::marker::PhantomData<(Value, KeyData)>,
}

impl<Value: Copy, KeyData: Copy> SnapshotTable_MaybeSnapshot<Value, KeyData> {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }

    #[inline]
    pub unsafe fn value(self) -> SnapshotTable_Snapshot<Value, KeyData> {
        SnapshotTable_Snapshot::<Value, KeyData>::new(self.data_)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            data_: std::ptr::null_mut::<SnapshotTable_SnapshotData<Value, KeyData>>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_Snapshot(snapshot: SnapshotTable_Snapshot<Value, KeyData>) -> Self {
        Self { data_: snapshot.data_, _of: std::marker::PhantomData }
    }
}

impl SnapshotTable_MaybeSnapshot<*const ValueNode, NoKeyData> {
    #[inline]
    pub unsafe fn Set(this: *mut Self, snapshot: SnapshotTable_Snapshot<*const ValueNode, NoKeyData>) {
        (*this).data_ = snapshot.data_;
    }
}

#[cfg(feature = "unittests")]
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
    pub unsafe fn turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_44f37<T: Copy>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
            bool,
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
            T,
        >,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Vector_const_Snapshot_Lambda_ref_428_48837::<T>(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_Lambda_ref_300_fab8d<T: Copy>(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
            bool,
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
            T,
        >,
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
            ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544::<
                SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
                bool,
                SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
                T,
            >::call_SnapshotTableKey_bool_KeyData(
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
    pub unsafe fn turboshaft_ReplaySnapshot_SnapshotData_ptr_Lambda_ref_314_e928f<T: Copy>(
        this: *mut Self,
        snapshot: *mut SnapshotTable_SnapshotData<
            bool,
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
        >,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
            bool,
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
            T,
        >,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544::<
                SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
                bool,
                SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
                T,
            >::call_SnapshotTableKey_bool_KeyData(
                change_callback,
                SnapshotTableKey_bool_KeyData::new_T((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Vector_const_Snapshot_Lambda_ref_428_48837<T: Copy>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_1e005,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
            bool,
            SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
            T,
        >,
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
            Self::turboshaft_RevertCurrentSnapshot_Lambda_ref_300_fab8d::<T>(this, change_callback);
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
            Self::turboshaft_ReplaySnapshot_SnapshotData_ptr_Lambda_ref_314_e928f::<T>(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149::__Cr_op_inc_a5871(&raw mut begin_2);
        }
        let new_snapshot = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl<Value: Copy> SnapshotTable<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>> {
    #[inline]
    pub unsafe fn StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(
        this: *mut Self,
        predecessors: base_Vector_d161b<SnapshotTable_Snapshot<Value, NoKeyData>>,
        change_callback: *const NoChangeCallback,
    ) where
        __split_buffer__ConstructTransaction<
            *mut SnapshotTable_SnapshotData<Value, NoKeyData>,
            RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<Value, NoKeyData>>,
            __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<Value, NoKeyData>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut SnapshotTable_SnapshotData<Value, NoKeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<Value, NoKeyData>>>,
            SnapshotTable_SnapshotData<Value, NoKeyData>,
        >: rt::Destroy,
    {
        Self::MoveToNewSnapshot_NoChangeCallback_ref(this, predecessors, change_callback);
    }

    #[inline]
    pub unsafe fn StartNewSnapshot_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: initializer_list<SnapshotTable_Snapshot<Value, NoKeyData>>,
        change_callback: *const NoChangeCallback,
    ) where
        __split_buffer__ConstructTransaction<
            *mut SnapshotTable_SnapshotData<Value, NoKeyData>,
            RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<Value, NoKeyData>>,
            __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<Value, NoKeyData>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut SnapshotTable_SnapshotData<Value, NoKeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<Value, NoKeyData>>>,
            SnapshotTable_SnapshotData<Value, NoKeyData>,
        >: rt::Destroy,
    {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(
            this,
            VectorOf_265::<SnapshotTable_Snapshot<Value, NoKeyData>>(predecessors),
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn StartNewSnapshot(
        this: *mut Self,
        parent: SnapshotTable_Snapshot<Value, NoKeyData>,
        change_callback: *const NoChangeCallback,
    ) where
        __split_buffer__ConstructTransaction<
            *mut SnapshotTable_SnapshotData<Value, NoKeyData>,
            RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<Value, NoKeyData>>,
            __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<Value, NoKeyData>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut SnapshotTable_SnapshotData<Value, NoKeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<Value, NoKeyData>>>,
            SnapshotTable_SnapshotData<Value, NoKeyData>,
        >: rt::Destroy,
    {
        Self::StartNewSnapshot_initializer_list_Snapshot(
            this,
            initializer_list::<SnapshotTable_Snapshot<Value, NoKeyData>> {
                __begin_: &[parent] as *const [SnapshotTable_Snapshot<Value, NoKeyData>; 1]
                    as *const SnapshotTable_Snapshot<Value, NoKeyData>,
                __size_: 1,
            },
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Seal_94597(this: *mut Self) -> SnapshotTable_Snapshot<Value, NoKeyData> {
        SnapshotTable_SnapshotData::<Value, NoKeyData>::Seal(
            (*this).current_snapshot_,
            ZoneVector::<SnapshotTable_LogEntry<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>>>::size(
                &raw const (*this).log_,
            ),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<Value>>::begin(&raw mut (*this).merging_entries_),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<Value>>::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = turboshaft_kNoMergedPredecessor_e1da5;
            (*entry).merge_offset = turboshaft_kNoMergeOffset_1e07f;
        }
        ZoneVector::<Value>::internal_clear_b4641(&raw mut (*this).merge_values_);
        ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<Value>>::internal_clear_b4641(
            &raw mut (*this).merging_entries_,
        );
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            __Cr_deque_ed089::<SnapshotTable_SnapshotData<Value, NoKeyData>>::pop_back::<16>(
                &raw mut (*this).snapshots_.base,
            );
            (*this).current_snapshot_ = parent;
            return SnapshotTable_Snapshot::<Value, NoKeyData>::new_SnapshotData_ref(parent);
        }
        SnapshotTable_Snapshot::<Value, NoKeyData>::new_SnapshotData_ref((*this).current_snapshot_)
    }

    #[inline]
    pub unsafe fn turboshaft_Get_T_const_c099d(
        this: *const Self,
        key: SnapshotTableKey<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>>,
    ) -> *const Value {
        &raw const (*key.entry_).value
    }

    /// Returns the value associated to {key} in its {predecessor_index}th
    /// predecessor (where "predecessor" refers to the predecessors that were
    /// passed to StartNewSnapshot when creating the current snapshot).
    /// This function should only be used if the snapshot was started with a merge
    /// function.
    /// If {key} wasn't merged but was Set in the current snapshot, then
    /// the newly set value will be returned rather than the predecessor value.
    #[inline]
    pub unsafe fn turboshaft_GetPredecessorValue_T_i32_3cf25(
        this: *mut Self,
        key: SnapshotTableKey<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>>,
        predecessor_index: i32,
    ) -> *const Value {
        if (*key.entry_).merge_offset == turboshaft_kNoMergeOffset_1e07f {
            return Self::turboshaft_Get_T_const_c099d(this, key);
        }
        ZoneVector::<Value>::op_index(
            &raw mut (*this).merge_values_,
            (*key.entry_).merge_offset.wrapping_add(predecessor_index as u32) as usize,
        )
    }

    /// The initial value is independent of the snapshot mechanism. Creating a key
    /// with a certain initial value later has the same effect as creating the key
    /// before all modifications to the table.
    /// Keys have identity, and the data embedded in the key is mutable.
    #[inline]
    pub unsafe fn turboshaft_NewKey_NoKeyData_T_ad137<const N: usize>(
        this: *mut Self,
        data: NoKeyData,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>>
    where
        __split_buffer__ConstructTransaction<
            *mut turboshaft_SnapshotTableEntry_0c7b9<Value>,
            RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<Value>>,
            __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_0c7b9<Value>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut turboshaft_SnapshotTableEntry_0c7b9<Value>,
            __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<Value>>>,
            turboshaft_SnapshotTableEntry_0c7b9<Value>,
        >: rt::Destroy,
    {
        SnapshotTableKey::<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>>::new_T(
            __Cr_deque_ed089::<turboshaft_SnapshotTableEntry_0c7b9<Value>>::__Cr_emplace_back_T_1636_fe345::<N>(
                &raw mut (*this).table_.base,
                &mut turboshaft_SnapshotTableEntry_0c7b9::<Value>::new(initial_value, data),
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_NewKey_NoKeyData_T_c58b9<const N: usize>(
        this: *mut Self,
        data: NoKeyData,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>>
    where
        __split_buffer__ConstructTransaction<
            *mut turboshaft_SnapshotTableEntry_0c7b9<Value>,
            RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<Value>>,
            __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_0c7b9<Value>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut turboshaft_SnapshotTableEntry_0c7b9<Value>,
            __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<Value>>>,
            turboshaft_SnapshotTableEntry_0c7b9<Value>,
        >: rt::Destroy,
    {
        SnapshotTableKey::<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>>::new_T(
            __Cr_deque_ed089::<turboshaft_SnapshotTableEntry_0c7b9<Value>>::__Cr_emplace_back_T_1636_b7905::<N>(
                &raw mut (*this).table_.base,
                &mut turboshaft_SnapshotTableEntry_0c7b9::<Value>::new(initial_value, data),
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_NewKey_T_ba651<const N: usize>(
        this: *mut Self,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>>
    where
        __split_buffer__ConstructTransaction<
            *mut turboshaft_SnapshotTableEntry_0c7b9<Value>,
            RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<Value>>,
            __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_0c7b9<Value>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut turboshaft_SnapshotTableEntry_0c7b9<Value>,
            __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<Value>>>,
            turboshaft_SnapshotTableEntry_0c7b9<Value>,
        >: rt::Destroy,
    {
        Self::turboshaft_NewKey_NoKeyData_T_ad137::<N>(this, NoKeyData { _empty: 0 }, initial_value)
    }

    #[inline]
    pub unsafe fn turboshaft_NewKey_T_88b99<const N: usize>(
        this: *mut Self,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>>
    where
        __split_buffer__ConstructTransaction<
            *mut turboshaft_SnapshotTableEntry_0c7b9<Value>,
            RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<Value>>,
            __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_0c7b9<Value>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut turboshaft_SnapshotTableEntry_0c7b9<Value>,
            __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<Value>>>,
            turboshaft_SnapshotTableEntry_0c7b9<Value>,
        >: rt::Destroy,
    {
        Self::turboshaft_NewKey_NoKeyData_T_c58b9::<N>(this, NoKeyData { _empty: 0 }, initial_value)
    }

    #[inline]
    pub unsafe fn RevertCurrentSnapshot_NoChangeCallback_ref(
        this: *mut Self,
        change_callback: *const NoChangeCallback,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 =
            Reversed_Vector_LogEntry_ref::<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>>(log_entries);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<
            SnapshotTable_LogEntry<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>>,
        >(begin_1, end_1)
        {
            let entry = begin_1.__Cr_op_deref_const_71233()
                as *const SnapshotTable_LogEntry<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>>;
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut SnapshotTable_LogEntry<Value, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Value>>>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn ReplaySnapshot_NoChangeCallback_ref(
        this: *mut Self,
        snapshot: *mut SnapshotTable_SnapshotData<Value, NoKeyData>,
        change_callback: *const NoChangeCallback,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    pub unsafe fn turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
        this: *mut Self,
        entry: *mut turboshaft_SnapshotTableEntry_0c7b9<Value>,
        value: *const Value,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == turboshaft_kNoMergeOffset_1e07f {
            // Allocate space for the merge values. All the merge values are initialized
            // to the value from the parent snapshot. This way, we get the right value
            // for predecessors that did not change the value.
            let _cmp = CmpLEImpl_usize_u32(
                ZoneVector::<Value>::size(&raw const (*this).merge_values_).wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector::<Value>::size(&raw const (*this).merge_values_) as u32;
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<Value>>::internal_push_back_T_ed28d(
                &raw mut (*this).merging_entries_,
                &mut { entry },
            );
            ZoneVector::<Value>::insert(
                &raw mut (*this).merge_values_,
                ZoneVector::<Value>::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector::<Value>::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }

    pub unsafe fn MoveToNewSnapshot_NoChangeCallback_ref(
        this: *mut Self,
        predecessors: base_Vector_d161b<SnapshotTable_Snapshot<Value, NoKeyData>>,
        change_callback: *const NoChangeCallback,
    ) -> *mut SnapshotTable_SnapshotData<Value, NoKeyData>
    where
        __split_buffer__ConstructTransaction<
            *mut SnapshotTable_SnapshotData<Value, NoKeyData>,
            RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<Value, NoKeyData>>,
            __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<Value, NoKeyData>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut SnapshotTable_SnapshotData<Value, NoKeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<Value, NoKeyData>>>,
            SnapshotTable_SnapshotData<Value, NoKeyData>,
        >: rt::Destroy,
    {
        let mut common_ancestor: *mut SnapshotTable_SnapshotData<Value, NoKeyData>;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_SnapshotData::<Value, NoKeyData>::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_SnapshotData::<Value, NoKeyData>::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::RevertCurrentSnapshot_NoChangeCallback_ref(this, change_callback);
        }
        // Replay to common_ancestor.
        ZoneVector::<*mut SnapshotTable_SnapshotData<Value, NoKeyData>>::internal_clear_b4641(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            ZoneVector::<*mut SnapshotTable_SnapshotData<Value, NoKeyData>>::internal_push_back_T_8c5cf(
                &raw mut (*this).path_,
                &raw const s,
            );
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_T_104_4e1c9::<*mut SnapshotTable_SnapshotData<Value, NoKeyData>>(&raw mut (*this).path_);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut SnapshotTable_SnapshotData<Value, NoKeyData>>(begin_2, end_2) {
            let mut s = *begin_2.__Cr_op_deref_const_71233();
            Self::ReplaySnapshot_NoChangeCallback_ref(this, s, change_callback);
            reverse_iterator::<*mut *mut SnapshotTable_SnapshotData<Value, NoKeyData>>::__Cr_op_inc_a5871(
                &raw mut begin_2,
            );
        }
        let new_snapshot = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_68b41(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        change_callback: *const ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_b59d7(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c1832(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<true>,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_e8509::<true>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_8e663(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_40ce8(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<false>,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_e8509::<false>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_efc83(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_e2e72(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 =
            Reversed_Vector_LogEntry_ref::<OpIndex, KeyData, turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>(
                log_entries,
            );
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3>(begin_1, end_1) {
            let entry =
                begin_1.__Cr_op_deref_const_71233() as *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3;
            ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_4bb8a(change_callback, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_T((*entry).table_entry), (*entry).new_value, (*entry).old_value);
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3>::__Cr_op_inc_a5871(
                &raw mut begin_1,
            );
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_1fc15(
        this: *mut Self,
        snapshot: *mut SnapshotTable_SnapshotData<OpIndex, KeyData>,
        change_callback: *const ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_4bb8a(change_callback, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_T((*entry).table_entry), (*entry).old_value, (*entry).new_value);
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_b59d7(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        change_callback: *const ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda,
    ) -> *mut SnapshotTable_SnapshotData<OpIndex, KeyData> {
        let mut common_ancestor: *mut SnapshotTable_SnapshotData<OpIndex, KeyData>;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_SnapshotData::<OpIndex, KeyData>::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_SnapshotData::<OpIndex, KeyData>::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_e2e72(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_4be35::internal_clear_b4641(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_4be35::internal_push_back_T_8c5cf(
                &raw mut (*this).path_,
                &raw const s,
            );
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_T_104_4e1c9::<*mut SnapshotTable_SnapshotData<OpIndex, KeyData>>(&raw mut (*this).path_);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut SnapshotTable_SnapshotData<OpIndex, KeyData>>(begin_2, end_2) {
            let mut s = *begin_2.__Cr_op_deref_const_71233();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_1fc15(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d::__Cr_op_inc_a5871(&raw mut begin_2);
        }
        let new_snapshot = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_8e663(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<true>,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37,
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
                    KeyData,
                    turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3>(
                    begin_1, end_1,
                ) {
                    let entry = begin_1.__Cr_op_deref_const_71233()
                        as *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_cd89f(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3>::__Cr_op_inc_a5871(
                        &raw mut begin_1,
                    );
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_8677::begin(&raw mut (*this).merging_entries_),
            ZoneVector_8677::end(&raw mut (*this).merging_entries_),
        ) {
            let key = turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_T(entry);
            let value = LateLoadEliminationAnalyzer_BeginBlock_Lambda_847::<true>::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_Vector_const_O_358d9(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_841f7(change_callback, key, old_value, (*entry).value);
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_efc83(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<false>,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82,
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
                    KeyData,
                    turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3>(
                    begin_1, end_1,
                ) {
                    let entry = begin_1.__Cr_op_deref_const_71233()
                        as *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_cd89f(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3>::__Cr_op_inc_a5871(
                        &raw mut begin_1,
                    );
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_8677::begin(&raw mut (*this).merging_entries_),
            ZoneVector_8677::end(&raw mut (*this).merging_entries_),
        ) {
            let key = turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_T(entry);
            let value = LateLoadEliminationAnalyzer_BeginBlock_Lambda_847::<false>::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_Vector_const_O_09947(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_841f7(change_callback, key, old_value, (*entry).value);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_e8509<const N: bool>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            MemoryContentTable,
            OpIndex,
            KeyData,
            LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<N>,
        >,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Vector_const_Snapshot_Lambda_ref_428_99151::<N>(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_Lambda_ref_300_7135d<const N: bool>(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            MemoryContentTable,
            OpIndex,
            KeyData,
            LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<N>,
        >,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 =
            Reversed_Vector_LogEntry_ref::<OpIndex, KeyData, turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>(
                log_entries,
            );
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3>(begin_1, end_1) {
            let entry =
                begin_1.__Cr_op_deref_const_71233() as *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3;
            ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544::<
                MemoryContentTable,
                OpIndex,
                KeyData,
                LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<N>,
            >::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_841f7(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_T((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3>::__Cr_op_inc_a5871(
                &raw mut begin_1,
            );
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_SnapshotData_ptr_Lambda_ref_314_ba4bd<const N: bool>(
        this: *mut Self,
        snapshot: *mut SnapshotTable_SnapshotData<OpIndex, KeyData>,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            MemoryContentTable,
            OpIndex,
            KeyData,
            LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<N>,
        >,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544::<
                MemoryContentTable,
                OpIndex,
                KeyData,
                LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<N>,
            >::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_841f7(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_T((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Vector_const_Snapshot_Lambda_ref_428_99151<const N: bool>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            MemoryContentTable,
            OpIndex,
            KeyData,
            LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<N>,
        >,
    ) -> *mut SnapshotTable_SnapshotData<OpIndex, KeyData> {
        let mut common_ancestor: *mut SnapshotTable_SnapshotData<OpIndex, KeyData>;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_SnapshotData::<OpIndex, KeyData>::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_SnapshotData::<OpIndex, KeyData>::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_Lambda_ref_300_7135d::<N>(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_4be35::internal_clear_b4641(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_4be35::internal_push_back_T_8c5cf(
                &raw mut (*this).path_,
                &raw const s,
            );
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_T_104_4e1c9::<*mut SnapshotTable_SnapshotData<OpIndex, KeyData>>(&raw mut (*this).path_);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut SnapshotTable_SnapshotData<OpIndex, KeyData>>(begin_2, end_2) {
            let mut s = *begin_2.__Cr_op_deref_const_71233();
            Self::turboshaft_ReplaySnapshot_SnapshotData_ptr_Lambda_ref_314_ba4bd::<N>(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d::__Cr_op_inc_a5871(&raw mut begin_2);
        }
        let new_snapshot = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_30d89(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_f91c1(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_6d7c9(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<TypedOptimizationsReducer_5b99>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<TypedOptimizationsReducer_5b99>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_1b88d(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_9e756(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_e806_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_5545>>,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_e9668(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_7c5cb(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2da5_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            turboshaft_LateLoadEliminationReducer_19d5f<EmitProjectionReducer<ValueNumberingReducer_5969>>,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a55c2(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_30bcd(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<AssertTypesReducer_be4f>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<AssertTypesReducer_be4f>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_cf397(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_18fab(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_cfa1>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<EmitProjectionReducer_cfa1>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_1cc32(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a6142(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoopOptimizationReducer_e641>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<LoopOptimizationReducer_e641>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a221a(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_5d4e5(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_c7476(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e84d9(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_e842>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<EmitProjectionReducer_e842>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_324ec(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_ab33b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_6376_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_1d91>>,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_33e73(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_22c67(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<WasmShuffleReducer_c6d1>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<WasmShuffleReducer_c6d1>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_18b07(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_b8241(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<MachineOptimizationReducer_4207>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<MachineOptimizationReducer_4207>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_635f8(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_d97f1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_06b8>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<EmitProjectionReducer_06b8>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_ead1e(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_0d8a4(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_71aa_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer_3688>>,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_c485b(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_eb424(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<WasmRevecReducer_77c2>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<WasmRevecReducer_77c2>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_2da70(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_5a1e1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_391f0(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a4719(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<BlockInstrumentationReducer_813f>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<BlockInstrumentationReducer_813f>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_572ba(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_280ff(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_3554d(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_3a01e(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_17bd_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_09906(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e8ff7(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<IfElseCascadeToSwitchReducer_84c6>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<IfElseCascadeToSwitchReducer_84c6>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a22d5(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_389db(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LateEscapeAnalysisReducer_fa49>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<LateEscapeAnalysisReducer_fa49>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_5122d(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_223ed(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<MachineOptimizationReducer_de0b>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<MachineOptimizationReducer_de0b>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_9125e(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c6c6d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<MaglevAssertTypesReducer_48ed>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<MaglevAssertTypesReducer_48ed>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_814b3(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e9e7a(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_60fb_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducer_9a00>>,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_2fbe6(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_12847(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<WasmInJSInliningReducer_25a5>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<WasmInJSInliningReducer_25a5>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_7e9ee(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_b5a9f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer<ValueNumberingReducer_ed69>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            EmitProjectionReducer<ValueNumberingReducer_ed69>,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_f9cbc(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e66b2(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_a479>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<EmitProjectionReducer_a479>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_e1e23(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a199f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoopPeelingReducer_c5ed>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<LoopPeelingReducer_c5ed>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_faefb(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c28f6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_44b5_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<
            RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_ee82>>,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_8cb75(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_9daa1(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = Reversed_Vector_LogEntry_ref::<
            OpIndex,
            VariableData,
            turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
        >(log_entries);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_OpIndex_VariableData_LogEntry>(begin_1, end_1) {
            let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_OpIndex_VariableData_LogEntry;
            ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda::call(change_callback, SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::new_T((*entry).table_entry), (*entry).new_value, (*entry).old_value);
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut SnapshotTable_OpIndex_VariableData_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_e5d0a(
        this: *mut Self,
        snapshot: *mut SnapshotTable_SnapshotData<OpIndex, VariableData>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda::call(change_callback, SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::new_T((*entry).table_entry), (*entry).old_value, (*entry).new_value);
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_f91c1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda,
    ) -> *mut SnapshotTable_SnapshotData<OpIndex, VariableData> {
        let mut common_ancestor: *mut SnapshotTable_SnapshotData<OpIndex, VariableData>;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_SnapshotData::<OpIndex, VariableData>::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = SnapshotTable_SnapshotData::<OpIndex, VariableData>::CommonAncestor(
            common_ancestor,
            (*this).current_snapshot_,
        );
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_9daa1(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::internal_clear_b4641(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::internal_push_back_T_8c5cf(
                &raw mut (*this).path_,
                &raw const s,
            );
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_T_104_4e1c9::<*mut SnapshotTable_SnapshotData<OpIndex, VariableData>>(&raw mut (*this).path_);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut SnapshotTable_SnapshotData<OpIndex, VariableData>>(begin_2, end_2) {
            let mut s = *begin_2.__Cr_op_deref_const_71233();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_e5d0a(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::__Cr_op_inc_a5871(&raw mut begin_2);
        }
        let new_snapshot = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_1b88d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<TypedOptimizationsReducer_5b99>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<TypedOptimizationsReducer_5b99>::turboshaft_call_Variable_Vector_const_OpIndex_const_5d783(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_e9668(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_e806_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_e806_Bind_Lambda::turboshaft_call_Variable_Vector_const_OpIndex_const_146dd(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<OpIndex>(
                    ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a55c2(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2da5_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_2da5_Bind_Lambda::turboshaft_call_Variable_Vector_const_OpIndex_const_0b0fa(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<OpIndex>(
                    ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_cf397(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<AssertTypesReducer_be4f>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<AssertTypesReducer_be4f>::turboshaft_call_Variable_Vector_const_OpIndex_const_447b5(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_1cc32(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_cfa1>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<EmitProjectionReducer_cfa1>::turboshaft_call_Variable_Vector_const_OpIndex_const_9c214(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a221a(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoopOptimizationReducer_e641>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<LoopOptimizationReducer_e641>::turboshaft_call_Variable_Vector_const_OpIndex_const_46e83(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_c7476(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>::turboshaft_call_Variable_Vector_const_OpIndex_const_4eb99(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_324ec(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_e842>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<EmitProjectionReducer_e842>::turboshaft_call_Variable_Vector_const_OpIndex_const_bb691(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_33e73(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_6376_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_6376_Bind_Lambda::turboshaft_call_Variable_Vector_const_OpIndex_const_79302(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<OpIndex>(
                    ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_18b07(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<WasmShuffleReducer_c6d1>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<WasmShuffleReducer_c6d1>::turboshaft_call_Variable_Vector_const_OpIndex_const_51748(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_635f8(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<MachineOptimizationReducer_4207>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<MachineOptimizationReducer_4207>::turboshaft_call_Variable_Vector_const_OpIndex_const_333f1(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_ead1e(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_06b8>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<EmitProjectionReducer_06b8>::turboshaft_call_Variable_Vector_const_OpIndex_const_d6488(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_c485b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_71aa_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_71aa_Bind_Lambda::turboshaft_call_Variable_Vector_const_OpIndex_const_49884(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<OpIndex>(
                    ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_2da70(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<WasmRevecReducer_77c2>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<WasmRevecReducer_77c2>::turboshaft_call_Variable_Vector_const_OpIndex_const_867a6(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_391f0(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::turboshaft_call_Variable_Vector_const_OpIndex_const_62398(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_572ba(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<BlockInstrumentationReducer_813f>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<BlockInstrumentationReducer_813f>::turboshaft_call_Variable_Vector_const_OpIndex_const_db881(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_3554d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>::turboshaft_call_Variable_Vector_const_OpIndex_const_b6c94(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_09906(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_17bd_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_17bd_Bind_Lambda::turboshaft_call_Variable_Vector_const_OpIndex_const_b5714(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<OpIndex>(
                    ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a22d5(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<IfElseCascadeToSwitchReducer_84c6>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_call_Variable_Vector_const_OpIndex_const_f3489(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_5122d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LateEscapeAnalysisReducer_fa49>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<LateEscapeAnalysisReducer_fa49>::turboshaft_call_Variable_Vector_const_OpIndex_const_ccd09(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_9125e(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<MachineOptimizationReducer_de0b>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<MachineOptimizationReducer_de0b>::turboshaft_call_Variable_Vector_const_OpIndex_const_4ca0a(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_814b3(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<MaglevAssertTypesReducer_48ed>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<MaglevAssertTypesReducer_48ed>::turboshaft_call_Variable_Vector_const_OpIndex_const_9f793(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_2fbe6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_60fb_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_60fb_Bind_Lambda::turboshaft_call_Variable_Vector_const_OpIndex_const_4ab43(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<OpIndex>(
                    ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_7e9ee(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<WasmInJSInliningReducer_25a5>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<WasmInJSInliningReducer_25a5>::turboshaft_call_Variable_Vector_const_OpIndex_const_9bd60(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_f9cbc(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer<ValueNumberingReducer_ed69>>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_call_Variable_Vector_const_OpIndex_const_426fc(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_e1e23(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_a479>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<EmitProjectionReducer_a479>::turboshaft_call_Variable_Vector_const_OpIndex_const_aad54(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_faefb(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoopPeelingReducer_c5ed>,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_Bind_Lambda::<LoopPeelingReducer_c5ed>::turboshaft_call_Variable_Vector_const_OpIndex_const_31a3c(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_8cb75(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_44b5_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda,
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
            let value = VariableReducer_44b5_Bind_Lambda::turboshaft_call_Variable_Vector_const_OpIndex_const_f79e4(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<OpIndex>(
                    ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f<T: Copy>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            VariableReducer_VariableTable<T>,
            OpIndex,
            VariableData,
            VariableReducer_Bind_Lambda<T>,
        >,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Vector_const_Snapshot_Lambda_ref_428_ad613::<T>(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177<T: Copy>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<T>,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            VariableReducer_VariableTable<T>,
            OpIndex,
            VariableData,
            VariableReducer_Bind_Lambda<T>,
        >,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_6d46f::<T>(
            this,
            predecessors,
            change_callback,
        );
        Self::MergePredecessors::<T>(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_Lambda_ref_300_784bd<T: Copy>(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            VariableReducer_VariableTable<T>,
            OpIndex,
            VariableData,
            VariableReducer_Bind_Lambda<T>,
        >,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = Reversed_Vector_LogEntry_ref::<
            OpIndex,
            VariableData,
            turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
        >(log_entries);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_OpIndex_VariableData_LogEntry>(begin_1, end_1) {
            let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_OpIndex_VariableData_LogEntry;
            ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544::<VariableReducer_VariableTable<T>, OpIndex, VariableData, VariableReducer_Bind_Lambda<T>>::call(change_callback, SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::new_T((*entry).table_entry), (*entry).new_value, (*entry).old_value);
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut SnapshotTable_OpIndex_VariableData_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_SnapshotData_ptr_Lambda_ref_314_2fd15<T: Copy>(
        this: *mut Self,
        snapshot: *mut SnapshotTable_SnapshotData<OpIndex, VariableData>,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            VariableReducer_VariableTable<T>,
            OpIndex,
            VariableData,
            VariableReducer_Bind_Lambda<T>,
        >,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544::<VariableReducer_VariableTable<T>, OpIndex, VariableData, VariableReducer_Bind_Lambda<T>>::call(change_callback, SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::new_T((*entry).table_entry), (*entry).old_value, (*entry).new_value);
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Vector_const_Snapshot_Lambda_ref_428_ad613<T: Copy>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            VariableReducer_VariableTable<T>,
            OpIndex,
            VariableData,
            VariableReducer_Bind_Lambda<T>,
        >,
    ) -> *mut SnapshotTable_SnapshotData<OpIndex, VariableData> {
        let mut common_ancestor: *mut SnapshotTable_SnapshotData<OpIndex, VariableData>;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_SnapshotData::<OpIndex, VariableData>::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = SnapshotTable_SnapshotData::<OpIndex, VariableData>::CommonAncestor(
            common_ancestor,
            (*this).current_snapshot_,
        );
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_Lambda_ref_300_784bd::<T>(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::internal_clear_b4641(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::internal_push_back_T_8c5cf(
                &raw mut (*this).path_,
                &raw const s,
            );
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_T_104_4e1c9::<*mut SnapshotTable_SnapshotData<OpIndex, VariableData>>(&raw mut (*this).path_);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut SnapshotTable_SnapshotData<OpIndex, VariableData>>(begin_2, end_2) {
            let mut s = *begin_2.__Cr_op_deref_const_71233();
            Self::turboshaft_ReplaySnapshot_SnapshotData_ptr_Lambda_ref_314_2fd15::<T>(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::__Cr_op_inc_a5871(&raw mut begin_2);
        }
        let new_snapshot = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn MergePredecessors<T: Copy>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<T>,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            VariableReducer_VariableTable<T>,
            OpIndex,
            VariableData,
            VariableReducer_Bind_Lambda<T>,
        >,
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
            let value = VariableReducer_Bind_Lambda::<T>::turboshaft_call_Variable_Vector_const_OpIndex_const_e246b(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<OpIndex>(
                    ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544::<
                    VariableReducer_VariableTable<T>,
                    OpIndex,
                    VariableData,
                    VariableReducer_Bind_Lambda<T>,
                >::call(change_callback, key, old_value, (*entry).value);
            }
        }
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_79ca5(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        change_callback: *const ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_23b60(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_7a411(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<true>,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_c1553::<true>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_948f0(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_d08ff(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<false>,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_c1553::<false>(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_97ca9(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_18057(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = Reversed_Vector_LogEntry_ref::<
            OpIndex,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
            turboshaft_SnapshotTableEntry_13633<
                OpIndex,
                crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
            >,
        >(log_entries);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c>(begin_1, end_1) {
            let entry =
                begin_1.__Cr_op_deref_const_71233() as *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c;
            ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_15e7a(change_callback, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_T((*entry).table_entry), (*entry).new_value, (*entry).old_value);
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c>::__Cr_op_inc_a5871(
                &raw mut begin_1,
            );
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_71af8(
        this: *mut Self,
        snapshot: *mut SnapshotTable_SnapshotData<
            OpIndex,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
        >,
        change_callback: *const ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_15e7a(change_callback, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_T((*entry).table_entry), (*entry).old_value, (*entry).new_value);
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_23b60(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        change_callback: *const ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda,
    ) -> *mut SnapshotTable_SnapshotData<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    > {
        let mut common_ancestor: *mut SnapshotTable_SnapshotData<
            OpIndex,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
        >;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_SnapshotData::<
                    OpIndex,
                    crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
                >::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = SnapshotTable_SnapshotData::<
            OpIndex,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
        >::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_18057(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_ec6e5::internal_clear_b4641(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_ec6e5::internal_push_back_T_8c5cf(
                &raw mut (*this).path_,
                &raw const s,
            );
            s = (*s).parent;
        }
        let range_2 = base_Reversed_T_104_4e1c9::<
            *mut SnapshotTable_SnapshotData<
                OpIndex,
                crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
            >,
        >(&raw mut (*this).path_);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<
            *mut SnapshotTable_SnapshotData<
                OpIndex,
                crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
            >,
        >(begin_2, end_2)
        {
            let mut s = *begin_2.__Cr_op_deref_const_71233();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_71af8(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df::__Cr_op_inc_a5871(&raw mut begin_2);
        }
        let new_snapshot = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_948f0(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<true>,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb,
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
                    crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
                    turboshaft_SnapshotTableEntry_13633<
                        OpIndex,
                        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
                    >,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c>(
                    begin_1, end_1,
                ) {
                    let entry = begin_1.__Cr_op_deref_const_71233()
                        as *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_cd89f(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c>::__Cr_op_inc_a5871(
                        &raw mut begin_1,
                    );
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_ae0c::begin(&raw mut (*this).merging_entries_),
            ZoneVector_ae0c::end(&raw mut (*this).merging_entries_),
        ) {
            let key = turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_T(entry);
            let value = WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691::<true>::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_Vector_const_O_bacdc(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_93067(change_callback, key, old_value, (*entry).value);
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_97ca9(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<false>,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f,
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
                    crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
                    turboshaft_SnapshotTableEntry_13633<
                        OpIndex,
                        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
                    >,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c>(
                    begin_1, end_1,
                ) {
                    let entry = begin_1.__Cr_op_deref_const_71233()
                        as *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_cd89f(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c>::__Cr_op_inc_a5871(
                        &raw mut begin_1,
                    );
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_ae0c::begin(&raw mut (*this).merging_entries_),
            ZoneVector_ae0c::end(&raw mut (*this).merging_entries_),
        ) {
            let key = turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_T(entry);
            let value = WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691::<false>::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_Vector_const_O_313e6(merge_fun, key, base_VectorOf_T_usize_249_128b5::<OpIndex>(ZoneVector::<OpIndex>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_93067(change_callback, key, old_value, (*entry).value);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_c1553<const N: bool>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            WasmMemoryContentTable,
            OpIndex,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
            WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<N>,
        >,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Vector_const_Snapshot_Lambda_ref_428_2efb7::<N>(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_Lambda_ref_300_1ebc5<const N: bool>(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            WasmMemoryContentTable,
            OpIndex,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
            WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<N>,
        >,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = Reversed_Vector_LogEntry_ref::<
            OpIndex,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
            turboshaft_SnapshotTableEntry_13633<
                OpIndex,
                crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
            >,
        >(log_entries);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c>(begin_1, end_1) {
            let entry =
                begin_1.__Cr_op_deref_const_71233() as *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c;
            ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544::<
                WasmMemoryContentTable,
                OpIndex,
                crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
                WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<N>,
            >::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_93067(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_T((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c>::__Cr_op_inc_a5871(
                &raw mut begin_1,
            );
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_SnapshotData_ptr_Lambda_ref_314_c55c5<const N: bool>(
        this: *mut Self,
        snapshot: *mut SnapshotTable_SnapshotData<
            OpIndex,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
        >,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            WasmMemoryContentTable,
            OpIndex,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
            WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<N>,
        >,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544::<
                WasmMemoryContentTable,
                OpIndex,
                crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
                WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<N>,
            >::turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_93067(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_T((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Vector_const_Snapshot_Lambda_ref_428_2efb7<const N: bool>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            WasmMemoryContentTable,
            OpIndex,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
            WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<N>,
        >,
    ) -> *mut SnapshotTable_SnapshotData<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    > {
        let mut common_ancestor: *mut SnapshotTable_SnapshotData<
            OpIndex,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
        >;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_SnapshotData::<
                    OpIndex,
                    crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
                >::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = SnapshotTable_SnapshotData::<
            OpIndex,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
        >::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_Lambda_ref_300_1ebc5::<N>(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_ec6e5::internal_clear_b4641(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_ec6e5::internal_push_back_T_8c5cf(
                &raw mut (*this).path_,
                &raw const s,
            );
            s = (*s).parent;
        }
        let range_2 = base_Reversed_T_104_4e1c9::<
            *mut SnapshotTable_SnapshotData<
                OpIndex,
                crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
            >,
        >(&raw mut (*this).path_);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<
            *mut SnapshotTable_SnapshotData<
                OpIndex,
                crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
            >,
        >(begin_2, end_2)
        {
            let mut s = *begin_2.__Cr_op_deref_const_71233();
            Self::turboshaft_ReplaySnapshot_SnapshotData_ptr_Lambda_ref_314_c55c5::<N>(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df::__Cr_op_inc_a5871(&raw mut begin_2);
        }
        let new_snapshot = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_605e7<T: Copy>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            MaybeRedundantStoresTable,
            StoreObservability,
            MaybeRedundantStoresKeyData,
            T,
        >,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Vector_const_Snapshot_Lambda_ref_428_979dd::<T>(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_Lambda_ref_300_d2a7f<T: Copy>(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            MaybeRedundantStoresTable,
            StoreObservability,
            MaybeRedundantStoresKeyData,
            T,
        >,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = Reversed_Vector_LogEntry_ref::<
            StoreObservability,
            MaybeRedundantStoresKeyData,
            turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
        >(log_entries);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_8e6a_LogEntry>(begin_1, end_1) {
            let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_8e6a_LogEntry;
            ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544::<
                MaybeRedundantStoresTable,
                StoreObservability,
                MaybeRedundantStoresKeyData,
                T,
            >::call_SnapshotTableKey_0019(
                change_callback,
                SnapshotTableKey_0019::new_T((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut SnapshotTable_8e6a_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_SnapshotData_ptr_Lambda_ref_314_22129<T: Copy>(
        this: *mut Self,
        snapshot: *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            MaybeRedundantStoresTable,
            StoreObservability,
            MaybeRedundantStoresKeyData,
            T,
        >,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544::<
                MaybeRedundantStoresTable,
                StoreObservability,
                MaybeRedundantStoresKeyData,
                T,
            >::call_SnapshotTableKey_0019(
                change_callback,
                SnapshotTableKey_0019::new_T((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Vector_const_Snapshot_Lambda_ref_428_979dd<T: Copy>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        change_callback: *const ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
            MaybeRedundantStoresTable,
            StoreObservability,
            MaybeRedundantStoresKeyData,
            T,
        >,
    ) -> *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData> {
        let mut common_ancestor: *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_SnapshotData::<StoreObservability, MaybeRedundantStoresKeyData>::CommonAncestor(
                        common_ancestor,
                        s.data_,
                    );
            }
        }
        let go_back_to = SnapshotTable_SnapshotData::<StoreObservability, MaybeRedundantStoresKeyData>::CommonAncestor(
            common_ancestor,
            (*this).current_snapshot_,
        );
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_Lambda_ref_300_d2a7f::<T>(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_43f88::internal_clear_b4641(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_43f88::internal_push_back_T_8c5cf(
                &raw mut (*this).path_,
                &raw const s,
            );
            s = (*s).parent;
        }
        let range_2 = base_Reversed_T_104_4e1c9::<
            *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
        >(&raw mut (*this).path_);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>(
            begin_2, end_2,
        ) {
            let mut s = *begin_2.__Cr_op_deref_const_71233();
            Self::turboshaft_ReplaySnapshot_SnapshotData_ptr_Lambda_ref_314_22129::<T>(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89::__Cr_op_inc_a5871(&raw mut begin_2);
        }
        let new_snapshot = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_df2df,
        change_callback: *const NoChangeCallback,
    ) {
        Self::MoveToNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
    }

    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_5658b,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(
            this,
            VectorOf_265::<SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(predecessors),
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback(
        this: *mut Self,
        parent: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
            this,
            std__initializer_list_Snapshot_5658b {
                __begin_: &[parent] as *const [SnapshotTable_Snapshot<*mut ValueNode, ObjectField>; 1]
                    as *const SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
                __size_: 1,
            },
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_93f4b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_df2df,
        merge_fun: *const FieldValuesTracker_CreateSnapshotFor_Lambda_1033,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_0a5cb(this, predecessors, merge_fun, change_callback);
    }

    /// {Set} returns whether the {new_value} is different from the previous value.
    #[inline]
    pub unsafe fn Set_Key(this: *mut Self, key: Key, new_value: *mut ValueNode) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        ZoneVector::<FieldValuesTable_LogEntry>::internal_push_back_T_ed28d(
            &raw mut (*this).log_,
            &mut FieldValuesTable_LogEntry {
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
    pub unsafe fn RevertCurrentSnapshot_const_NoChangeCallback(
        this: *mut Self,
        change_callback: *const NoChangeCallback,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = Reversed_Vector_LogEntry_ref::<
            *mut ValueNode,
            ObjectField,
            turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>,
        >(log_entries);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<FieldValuesTable_LogEntry>(begin_1, end_1) {
            let entry = begin_1.__Cr_op_deref_const_71233() as *const FieldValuesTable_LogEntry;
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut FieldValuesTable_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn ReplaySnapshot_const_NoChangeCallback(
        this: *mut Self,
        snapshot: *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>,
        change_callback: *const NoChangeCallback,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    pub unsafe fn MoveToNewSnapshot_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_df2df,
        change_callback: *const NoChangeCallback,
    ) -> *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField> {
        let mut common_ancestor: *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_SnapshotData::<*mut ValueNode, ObjectField>::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = SnapshotTable_SnapshotData::<*mut ValueNode, ObjectField>::CommonAncestor(
            common_ancestor,
            (*this).current_snapshot_,
        );
        while (*this).current_snapshot_ != go_back_to {
            Self::RevertCurrentSnapshot_const_NoChangeCallback(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_1bd21::internal_clear_b4641(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_1bd21::internal_push_back_T_8c5cf(
                &raw mut (*this).path_,
                &raw const s,
            );
            s = (*s).parent;
        }
        let range_2 = base_Reversed_T_104_4e1c9::<*mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>(
            &raw mut (*this).path_,
        );
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>(begin_2, end_2) {
            let mut s = *begin_2.__Cr_op_deref_const_71233();
            Self::ReplaySnapshot_const_NoChangeCallback(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110::__Cr_op_inc_a5871(&raw mut begin_2);
        }
        let new_snapshot = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_0a5cb(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_df2df,
        merge_fun: *const FieldValuesTracker_CreateSnapshotFor_Lambda_1033,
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
                let range_1 = Reversed_Vector_LogEntry_ref::<
                    *mut ValueNode,
                    ObjectField,
                    turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<FieldValuesTable_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const FieldValuesTable_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_cd89f(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut FieldValuesTable_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_5c76::begin(&raw mut (*this).merging_entries_),
            ZoneVector_5c76::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Key::new_T(entry);
            let value = FieldValuesTracker_CreateSnapshotFor_Lambda_1033::call(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<*mut ValueNode>(
                    ZoneVector::<*mut ValueNode>::op_index(
                        &raw mut (*this).merge_values_,
                        (*entry).merge_offset as usize,
                    ),
                    predecessor_count as usize,
                ),
            );
            Self::Set_Key(this, key, value);
        }
    }
}

impl SnapshotTable_bool {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_e0eba(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_807<false>,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_fd03d(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_7bed4(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_807<true>,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_ee6f1(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_00471(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_Lambda_672<false>,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b12d9(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b851f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_Lambda_672<true>,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_314bc(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn Set_SnapshotTableKey_bool_NoKeyData(
        this: *mut Self,
        key: SnapshotTableKey_bool_NoKeyData,
        new_value: bool,
    ) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        ZoneVector::<SnapshotTable_bool_LogEntry>::internal_push_back_T_ed28d(
            &raw mut (*this).log_,
            &mut SnapshotTable_bool_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry_).value = new_value;
        true
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_fd03d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_807<false>,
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
                let range_1 = Reversed_Vector_LogEntry_ref::<bool, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<bool>>(
                    log_entries,
                );
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_bool_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_bool_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_bool_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<bool>>::begin(&raw mut (*this).merging_entries_),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<bool>>::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_bool_NoKeyData::new_T(entry);
            let value = LateLoadEliminationAnalyzer_BeginBlock_Lambda_807::<false>::turboshaft_call_SnapshotTableKey_bool_NoKeyData_Vector_const_bo_28e93(merge_fun, key, base_VectorOf_T_usize_249_128b5::<bool>(ZoneVector::<bool>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            Self::Set_SnapshotTableKey_bool_NoKeyData(this, key, value);
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_ee6f1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_807<true>,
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
                let range_1 = Reversed_Vector_LogEntry_ref::<bool, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<bool>>(
                    log_entries,
                );
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_bool_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_bool_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_bool_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<bool>>::begin(&raw mut (*this).merging_entries_),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<bool>>::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_bool_NoKeyData::new_T(entry);
            let value = LateLoadEliminationAnalyzer_BeginBlock_Lambda_807::<true>::turboshaft_call_SnapshotTableKey_bool_NoKeyData_Vector_const_bo_32125(merge_fun, key, base_VectorOf_T_usize_249_128b5::<bool>(ZoneVector::<bool>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            Self::Set_SnapshotTableKey_bool_NoKeyData(this, key, value);
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b12d9(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_Lambda_672<false>,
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
                let range_1 = Reversed_Vector_LogEntry_ref::<bool, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<bool>>(
                    log_entries,
                );
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_bool_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_bool_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_bool_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<bool>>::begin(&raw mut (*this).merging_entries_),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<bool>>::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_bool_NoKeyData::new_T(entry);
            let value = WasmLoadEliminationAnalyzer_BeginBlock_Lambda_672::<false>::turboshaft_call_SnapshotTableKey_bool_NoKeyData_Vector_const_bo_2ebd8(merge_fun, key, base_VectorOf_T_usize_249_128b5::<bool>(ZoneVector::<bool>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            Self::Set_SnapshotTableKey_bool_NoKeyData(this, key, value);
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_314bc(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_Lambda_672<true>,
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
                let range_1 = Reversed_Vector_LogEntry_ref::<bool, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<bool>>(
                    log_entries,
                );
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_bool_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_bool_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_bool_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<bool>>::begin(&raw mut (*this).merging_entries_),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<bool>>::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_bool_NoKeyData::new_T(entry);
            let value = WasmLoadEliminationAnalyzer_BeginBlock_Lambda_672::<true>::turboshaft_call_SnapshotTableKey_bool_NoKeyData_Vector_const_bo_f2069(merge_fun, key, base_VectorOf_T_usize_249_128b5::<bool>(ZoneVector::<bool>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            Self::Set_SnapshotTableKey_bool_NoKeyData(this, key, value);
        }
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_dfa20(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_413f4,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_821<true>,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b4930(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_c2d2b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_413f4,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_821<false>,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_637ea(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn Set_SnapshotTableKey_MapMaskAndOr_NoKeyData(
        this: *mut Self,
        key: SnapshotTableKey_MapMaskAndOr_NoKeyData,
        new_value: MapMaskAndOr,
    ) -> bool {
        if (*key.entry_).value.op_eq(new_value) {
            return false;
        }
        ZoneVector::<SnapshotTable_MapMaskAndOr_LogEntry>::internal_push_back_T_ed28d(
            &raw mut (*this).log_,
            &mut SnapshotTable_MapMaskAndOr_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry_).value = new_value;
        true
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b4930(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_413f4,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_821<true>,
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
                let range_1 = Reversed_Vector_LogEntry_ref::<
                    MapMaskAndOr,
                    NoKeyData,
                    turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_MapMaskAndOr_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_MapMaskAndOr_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_MapMaskAndOr_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>>::begin(
                &raw mut (*this).merging_entries_,
            ),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>>::end(
                &raw mut (*this).merging_entries_,
            ),
        ) {
            let key = SnapshotTableKey_MapMaskAndOr_NoKeyData::new_T(entry);
            let value = LateLoadEliminationAnalyzer_BeginBlock_Lambda_821::<true>::turboshaft_call_SnapshotTableKey_MapMaskAndOr_NoKeyData_Vector__6d66a(merge_fun, key, base_VectorOf_T_usize_249_128b5::<MapMaskAndOr>(ZoneVector::<MapMaskAndOr>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            Self::Set_SnapshotTableKey_MapMaskAndOr_NoKeyData(this, key, value);
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_637ea(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_413f4,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_821<false>,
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
                let range_1 = Reversed_Vector_LogEntry_ref::<
                    MapMaskAndOr,
                    NoKeyData,
                    turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_MapMaskAndOr_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_MapMaskAndOr_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_MapMaskAndOr_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>>::begin(
                &raw mut (*this).merging_entries_,
            ),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>>::end(
                &raw mut (*this).merging_entries_,
            ),
        ) {
            let key = SnapshotTableKey_MapMaskAndOr_NoKeyData::new_T(entry);
            let value = LateLoadEliminationAnalyzer_BeginBlock_Lambda_821::<false>::turboshaft_call_SnapshotTableKey_MapMaskAndOr_NoKeyData_Vector__fca60(merge_fun, key, base_VectorOf_T_usize_249_128b5::<MapMaskAndOr>(ZoneVector::<MapMaskAndOr>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            Self::Set_SnapshotTableKey_MapMaskAndOr_NoKeyData(this, key, value);
        }
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_325f6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        merge_fun: *const MaybeRedundantStoresTable_BeginBlock_Lambda,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_605e7::<
            MaybeRedundantStoresTable_BeginBlock_Lambda,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a19ae(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_f08cc(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        merge_fun: *const MaybeRedundantStoresTable_Seal_Lambda,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_152_605e7::<
            MaybeRedundantStoresTable_Seal_Lambda,
        >(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_f67f0(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn Set_SnapshotTableKey_0019(
        this: *mut Self,
        key: SnapshotTableKey_0019,
        new_value: StoreObservability,
    ) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        ZoneVector::<SnapshotTable_8e6a_LogEntry>::internal_push_back_T_ed28d(
            &raw mut (*this).log_,
            &mut SnapshotTable_8e6a_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry_).value = new_value;
        true
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a19ae(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        merge_fun: *const MaybeRedundantStoresTable_BeginBlock_Lambda,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c,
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
                    StoreObservability,
                    MaybeRedundantStoresKeyData,
                    turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_8e6a_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_8e6a_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_cd89f(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_8e6a_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_d6ac::begin(&raw mut (*this).merging_entries_),
            ZoneVector_d6ac::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_0019::new_T(entry);
            let value = MaybeRedundantStoresTable_BeginBlock_Lambda::call(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<StoreObservability>(
                    ZoneVector::<i32>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set_SnapshotTableKey_0019(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c::call_SnapshotTableKey_0019(change_callback, key, old_value, (*entry).value);
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_f67f0(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        merge_fun: *const MaybeRedundantStoresTable_Seal_Lambda,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d,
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
                    StoreObservability,
                    MaybeRedundantStoresKeyData,
                    turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_8e6a_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_8e6a_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_cd89f(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_8e6a_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_d6ac::begin(&raw mut (*this).merging_entries_),
            ZoneVector_d6ac::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_0019::new_T(entry);
            let value = MaybeRedundantStoresTable_Seal_Lambda::call(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<StoreObservability>(
                    ZoneVector::<i32>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set_SnapshotTableKey_0019(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d::call_SnapshotTableKey_0019(change_callback, key, old_value, (*entry).value);
            }
        }
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_NoChangeCallba<const N: bool>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceAnalysis_ProcessBlock_Lambda<N>,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::MergePredecessors_NoChangeCallback_ref::<N>(this, predecessors, merge_fun, change_callback);
    }

    pub unsafe fn MergePredecessors_NoChangeCallback_ref<const N: bool>(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceAnalysis_ProcessBlock_Lambda<N>,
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
                let range_1 = Reversed_Vector_LogEntry_ref::<Type, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Type>>(
                    log_entries,
                );
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_Type_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_Type_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_Type_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<Type>>::begin(&raw mut (*this).merging_entries_),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<Type>>::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_Type_NoKeyData::new_T(entry);
            let value = TypeInferenceAnalysis_ProcessBlock_Lambda::<N>::call(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<Type>(
                    ZoneVector::<Type>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            SnapshotTable_Type::Set_SnapshotTableKey_Type_NoKeyData(this, key, value);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_23a69(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceReducer_Bind_Lambda<EmitProjectionReducer_511d>,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_d02ef(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_1e646(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceReducer_7c92_Bind_Lambda,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_e6798(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn Set_SnapshotTableKey_Type_NoKeyData(
        this: *mut Self,
        key: SnapshotTableKey_Type_NoKeyData,
        new_value: Type,
    ) -> bool {
        if op_eq(&raw const (*key.entry_).value, &raw const new_value) {
            return false;
        }
        ZoneVector::<SnapshotTable_Type_LogEntry>::internal_push_back_T_ed28d(
            &raw mut (*this).log_,
            &mut SnapshotTable_Type_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry_).value = new_value;
        true
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_d02ef(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceReducer_Bind_Lambda<EmitProjectionReducer_511d>,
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
                let range_1 = Reversed_Vector_LogEntry_ref::<Type, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Type>>(
                    log_entries,
                );
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_Type_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_Type_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_Type_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<Type>>::begin(&raw mut (*this).merging_entries_),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<Type>>::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_Type_NoKeyData::new_T(entry);
            let value = TypeInferenceReducer_Bind_Lambda::<EmitProjectionReducer_511d>::turboshaft_call_SnapshotTableKey_Type_NoKeyData_Vector_const_Ty_f641e(merge_fun, key, base_VectorOf_T_usize_249_128b5::<Type>(ZoneVector::<Type>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            Self::Set_SnapshotTableKey_Type_NoKeyData(this, key, value);
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_e6798(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceReducer_7c92_Bind_Lambda,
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
                let range_1 = Reversed_Vector_LogEntry_ref::<Type, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Type>>(
                    log_entries,
                );
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_Type_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_Type_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_Type_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<Type>>::begin(&raw mut (*this).merging_entries_),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<Type>>::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_Type_NoKeyData::new_T(entry);
            let value = TypeInferenceReducer_7c92_Bind_Lambda::turboshaft_call_SnapshotTableKey_Type_NoKeyData_Vector_const_Ty_5fc45(merge_fun, key, base_VectorOf_T_usize_249_128b5::<Type>(ZoneVector::<Type>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize), predecessor_count as usize));
            Self::Set_SnapshotTableKey_Type_NoKeyData(this, key, value);
        }
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_af356(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_f9634,
        merge_fun: *const MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1829,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_7f401(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn Set_SnapshotTableKey_ValueNode_ptr_NoKeyData(
        this: *mut Self,
        key: SnapshotTableKey_ValueNode_ptr_NoKeyData,
        new_value: *mut ValueNode,
    ) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        ZoneVector::<SnapshotTable_ValueNode_ptr_LogEntry>::internal_push_back_T_ed28d(
            &raw mut (*this).log_,
            &mut SnapshotTable_ValueNode_ptr_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry_).value = new_value;
        true
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_7f401(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_f9634,
        merge_fun: *const MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1829,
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
                let range_1 = Reversed_Vector_LogEntry_ref::<
                    *mut ValueNode,
                    NoKeyData,
                    turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_ValueNode_ptr_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_ValueNode_ptr_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_ValueNode_ptr_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>>::begin(
                &raw mut (*this).merging_entries_,
            ),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>>::end(
                &raw mut (*this).merging_entries_,
            ),
        ) {
            let key = SnapshotTableKey_ValueNode_ptr_NoKeyData::new_T(entry);
            let value = MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1829::call(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<*mut ValueNode>(
                    ZoneVector::<*mut ValueNode>::op_index(
                        &raw mut (*this).merge_values_,
                        (*entry).merge_offset as usize,
                    ),
                    predecessor_count as usize,
                ),
            );
            Self::Set_SnapshotTableKey_ValueNode_ptr_NoKeyData(this, key, value);
        }
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_ef887(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_215e4,
        merge_fun: *const WasmGCTypeAnalyzer_CreateMergeSnapshot_Lambda,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot_NoChangeCallback_ref_152(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_cd935(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn Set_SnapshotTableKey_ValueType_NoKeyData(
        this: *mut Self,
        key: SnapshotTableKey_ValueType_NoKeyData,
        new_value: ValueType,
    ) -> bool {
        if (*key.entry_).value.op_eq(new_value) {
            return false;
        }
        ZoneVector::<SnapshotTable_ValueType_LogEntry>::internal_push_back_T_ed28d(
            &raw mut (*this).log_,
            &mut SnapshotTable_ValueType_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry_).value = new_value;
        true
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_cd935(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_215e4,
        merge_fun: *const WasmGCTypeAnalyzer_CreateMergeSnapshot_Lambda,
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
                let range_1 = Reversed_Vector_LogEntry_ref::<
                    ValueType,
                    NoKeyData,
                    turboshaft_SnapshotTableEntry_0c7b9<ValueType>,
                >(log_entries);
                let mut begin_1 = range_1.base_begin_const_9c209();
                let end_1 = range_1.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<SnapshotTable_ValueType_LogEntry>(begin_1, end_1) {
                    let entry = begin_1.__Cr_op_deref_const_71233() as *const SnapshotTable_ValueType_LogEntry;
                    Self::turboshaft_RecordMergeValue_T_T_u32_u32_2f1c1(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTable_ValueType_LogEntry>::__Cr_op_inc_a5871(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<ValueType>>::begin(&raw mut (*this).merging_entries_),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_0c7b9<ValueType>>::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_ValueType_NoKeyData::new_T(entry);
            let value = WasmGCTypeAnalyzer_CreateMergeSnapshot_Lambda::call(
                merge_fun,
                key,
                base_VectorOf_T_usize_249_128b5::<ValueType>(
                    ZoneVector::<ValueType>::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            Self::Set_SnapshotTableKey_ValueType_NoKeyData(this, key, value);
        }
    }
}

impl<Value: Copy, KeyData: Copy> SnapshotTable<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>> {
    #[inline]
    pub unsafe fn turboshaft_Seal_6d017(this: *mut Self) -> SnapshotTable_Snapshot<Value, KeyData> {
        SnapshotTable_SnapshotData::<Value, KeyData>::Seal((*this).current_snapshot_, ZoneVector::<SnapshotTable_LogEntry<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>>::size(&raw const (*this).log_));
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>>::begin(
                &raw mut (*this).merging_entries_,
            ),
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>>::end(
                &raw mut (*this).merging_entries_,
            ),
        ) {
            (*entry).last_merged_predecessor = turboshaft_kNoMergedPredecessor_e1da5;
            (*entry).merge_offset = turboshaft_kNoMergeOffset_1e07f;
        }
        ZoneVector::<Value>::internal_clear_b4641(&raw mut (*this).merge_values_);
        ZoneVector::<*mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>>::internal_clear_b4641(
            &raw mut (*this).merging_entries_,
        );
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            __Cr_deque_ed089::<SnapshotTable_SnapshotData<Value, KeyData>>::pop_back::<16>(
                &raw mut (*this).snapshots_.base,
            );
            (*this).current_snapshot_ = parent;
            return SnapshotTable_Snapshot::<Value, KeyData>::new_SnapshotData_ref(parent);
        }
        SnapshotTable_Snapshot::<Value, KeyData>::new_SnapshotData_ref((*this).current_snapshot_)
    }

    #[inline]
    pub unsafe fn turboshaft_Get_T_const_6e83d(
        this: *const Self,
        key: SnapshotTableKey<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>,
    ) -> *const Value {
        &raw const (*key.entry_).value
    }

    #[inline]
    pub unsafe fn turboshaft_GetPredecessorValue_T_i32_fc4f7(
        this: *mut Self,
        key: SnapshotTableKey<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>,
        predecessor_index: i32,
    ) -> *const Value {
        if (*key.entry_).merge_offset == turboshaft_kNoMergeOffset_1e07f {
            return Self::turboshaft_Get_T_const_6e83d(this, key);
        }
        ZoneVector::<Value>::op_index(
            &raw mut (*this).merge_values_,
            (*key.entry_).merge_offset.wrapping_add(predecessor_index as u32) as usize,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_NewKey_T_T_035b5(
        this: *mut Self,
        data: KeyData,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>
    where
        __split_buffer__ConstructTransaction<
            *mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>,
            RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>>,
            __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_13633<Value, KeyData>>>,
            turboshaft_SnapshotTableEntry_13633<Value, KeyData>,
        >: rt::Destroy,
    {
        SnapshotTableKey::<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>::new_T(
            __Cr_deque_ed089::<turboshaft_SnapshotTableEntry_13633<Value, KeyData>>::__Cr_emplace_back_T_1636_fe345::<32>(
                &raw mut (*this).table_.base,
                &mut turboshaft_SnapshotTableEntry_13633::<Value, KeyData>::new(initial_value, data),
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_NewKey_T_T_32c3f<const N: usize>(
        this: *mut Self,
        data: KeyData,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>
    where
        __split_buffer__ConstructTransaction<
            *mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>,
            RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>>,
            __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_13633<Value, KeyData>>>,
            turboshaft_SnapshotTableEntry_13633<Value, KeyData>,
        >: rt::Destroy,
    {
        SnapshotTableKey::<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>::new_T(
            __Cr_deque_ed089::<turboshaft_SnapshotTableEntry_13633<Value, KeyData>>::__Cr_emplace_back_T_1636_b7905::<N>(
                &raw mut (*this).table_.base,
                &mut turboshaft_SnapshotTableEntry_13633::<Value, KeyData>::new(initial_value, data),
            ),
        )
    }

    pub unsafe fn turboshaft_RecordMergeValue_T_T_u32_u32_cd89f(
        this: *mut Self,
        entry: *mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>,
        value: *const Value,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == turboshaft_kNoMergeOffset_1e07f {
            // Allocate space for the merge values. All the merge values are initialized
            // to the value from the parent snapshot. This way, we get the right value
            // for predecessors that did not change the value.
            let _cmp = CmpLEImpl_usize_u32(
                ZoneVector::<Value>::size(&raw const (*this).merge_values_).wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector::<Value>::size(&raw const (*this).merge_values_) as u32;
            ZoneVector::<*mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>>::internal_push_back_T_ed28d(
                &raw mut (*this).merging_entries_,
                &mut { entry },
            );
            ZoneVector::<Value>::insert(
                &raw mut (*this).merge_values_,
                ZoneVector::<Value>::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector::<Value>::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn Set_SnapshotTableKey_const_ValueNode_ptr_NoKeyData(
        this: *mut Self,
        key: SnapshotTableKey_const_ValueNode_ptr_NoKeyData,
        new_value: *const ValueNode,
    ) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        ZoneVector::<SnapshotTable_const_ValueNode_ptr_LogEntry>::internal_push_back_T_ed28d(
            &raw mut (*this).log_,
            &mut SnapshotTable_const_ValueNode_ptr_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl<KeyData: Copy> SnapshotTable<OpIndex, KeyData, turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>> {
    #[inline]
    pub unsafe fn Set(
        this: *mut Self,
        key: SnapshotTableKey<OpIndex, KeyData, turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>,
        new_value: OpIndex,
    ) -> bool {
        if (*key.entry_).value.op_eq(new_value) {
            return false;
        }
        ZoneVector::<SnapshotTable_LogEntry<OpIndex, KeyData, turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>>::internal_push_back_T_ed28d(&raw mut (*this).log_, &mut SnapshotTable_LogEntry::<OpIndex, KeyData, turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>> { table_entry: key.entry_, old_value: (*key.entry_).value, new_value, _of: std::marker::PhantomData });
        (*key.entry_).value = new_value;
        true
    }
}

pub const turboshaft_kNoMergeOffset_1e07f: u32 = u32::MAX;

pub const turboshaft_kNoMergedPredecessor_e1da5: u32 = u32::MAX;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_LogEntry<Value, KeyData, T> {
    pub table_entry: *mut T,
    pub old_value: Value,
    pub new_value: Value,
    pub _of: std::marker::PhantomData<KeyData>,
}

#[cfg(feature = "unittests")]
pub type SnapshotTable_bool_KeyData_LogEntry = SnapshotTable_LogEntry<
    bool,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

pub type SnapshotTable_bool_LogEntry =
    SnapshotTable_LogEntry<bool, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<bool>>;

pub type SnapshotTable_const_ValueNode_ptr_LogEntry =
    SnapshotTable_LogEntry<*const ValueNode, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>>;

#[cfg(feature = "unittests")]
pub type SnapshotTable_i32_Data_LogEntry = SnapshotTable_LogEntry<
    i32,
    SnapshotTableTest_KeyData_Test_TestBody_Data,
    turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

pub type SnapshotTable_i32_LogEntry = SnapshotTable_LogEntry<i32, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<i32>>;

pub type SnapshotTable_MapMaskAndOr_LogEntry =
    SnapshotTable_LogEntry<MapMaskAndOr, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>>;

pub type turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 =
    SnapshotTable_LogEntry<OpIndex, KeyData, turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

pub type SnapshotTable_OpIndex_VariableData_LogEntry =
    SnapshotTable_LogEntry<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

pub type turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c = SnapshotTable_LogEntry<
    OpIndex,
    crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

pub type SnapshotTable_8e6a_LogEntry = SnapshotTable_LogEntry<
    StoreObservability,
    MaybeRedundantStoresKeyData,
    turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
>;

pub type SnapshotTable_Type_LogEntry =
    SnapshotTable_LogEntry<Type, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<Type>>;

pub type SnapshotTable_ValueNode_ptr_LogEntry =
    SnapshotTable_LogEntry<*mut ValueNode, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>>;

pub type FieldValuesTable_LogEntry = SnapshotTable_LogEntry<
    *mut ValueNode,
    ObjectField,
    turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>,
>;

pub type SnapshotTable_ValueType_LogEntry =
    SnapshotTable_LogEntry<ValueType, NoKeyData, turboshaft_SnapshotTableEntry_0c7b9<ValueType>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_SnapshotData<Value, KeyData> {
    pub parent: *mut SnapshotTable_SnapshotData<Value, KeyData>,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
    pub _of: std::marker::PhantomData<(Value, KeyData)>,
}

pub const kInvalidOffset: usize = usize::MAX;

impl<Value: Copy, KeyData: Copy> SnapshotTable_SnapshotData<Value, KeyData> {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: kInvalidOffset, _of: std::marker::PhantomData };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }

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

    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }

    #[inline]
    pub unsafe fn IsSealed(this: *const Self) -> bool { (*this).log_end != kInvalidOffset }
}

/// ChangeTrackingSnapshotTable extends SnapshotTable by automatically invoking
/// OnNewKey and OnValueChange on the subclass whenever the table state changes.
/// This makes it easy to maintain consistent additional tables for faster lookup
/// of the state of the snapshot table, similar to how secondary indices can
/// speed-up lookups in database tables.
/// For example usage, see TEST_F(SnapshotTableTest, ChangeTrackingSnapshotTable)
/// in test/unittests/compiler/turboshaft/snapshot-table-unittest.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable<Derived, Value, KeyData> {
    pub base: SnapshotTable<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>,
    pub _of: std::marker::PhantomData<Derived>,
}

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_Table_bool_KeyData = ChangeTrackingSnapshotTable<
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
    bool,
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
>;

impl<Derived: Copy, Value: Copy, KeyData: Copy> ChangeTrackingSnapshotTable<Derived, Value, KeyData> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone)
    where
        __split_buffer__ConstructTransaction<
            *mut SnapshotTable_SnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<Value, KeyData>>,
            __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut SnapshotTable_SnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<Value, KeyData>>>,
            SnapshotTable_SnapshotData<Value, KeyData>,
        >: rt::Destroy,
    {
        SnapshotTable::<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>::ctor(
            this as *mut SnapshotTable<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>,
            p1,
        );
    }

    #[inline]
    pub unsafe fn dtor<const N: usize, const M: isize>(this: *mut Self) {
        SnapshotTable::<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>::dtor::<N, M>(
            this as *mut SnapshotTable<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>,
        );
    }

    #[inline]
    pub unsafe fn NewKey<const N: usize>(
        this: *mut Self,
        data: KeyData,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>
    where
        __split_buffer__ConstructTransaction<
            *mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>,
            RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>>,
            __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut turboshaft_SnapshotTableEntry_13633<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_13633<Value, KeyData>>>,
            turboshaft_SnapshotTableEntry_13633<Value, KeyData>,
        >: rt::Destroy,
    {
        let key = SnapshotTable::<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>::turboshaft_NewKey_T_T_32c3f::<N>(this as *mut SnapshotTable<Value, KeyData, turboshaft_SnapshotTableEntry_13633<Value, KeyData>>, data, initial_value);
        key
    }
}

pub type ChangeTrackingSnapshotTable_eb02 =
    ChangeTrackingSnapshotTable<MaybeRedundantStoresTable, StoreObservability, MaybeRedundantStoresKeyData>;

pub type ChangeTrackingSnapshotTable_24f2 = ChangeTrackingSnapshotTable<MemoryContentTable, OpIndex, KeyData>;

pub type ChangeTrackingSnapshotTable_VariableTable_2643 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<AssertTypesReducer_be4f>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_4a28 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<BlockInstrumentationReducer_813f>, OpIndex, VariableData>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_f1da = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<BranchEliminationReducer<EmitProjectionReducer_a72d>>,
    OpIndex,
    VariableData,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_140a =
    ChangeTrackingSnapshotTable<VariableReducer_2c3b_VariableTable, OpIndex, VariableData>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_22e3 = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>,
    OpIndex,
    VariableData,
>;

pub type ChangeTrackingSnapshotTable_VariableTable_ad6a =
    ChangeTrackingSnapshotTable<VariableReducer_17bd_VariableTable, OpIndex, VariableData>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_bcb9 = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>,
    OpIndex,
    VariableData,
>;

#[cfg(feature = "builtins")]
pub type ChangeTrackingSnapshotTable_VariableTable_54a4 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<EmitProjectionReducer_5904>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_db39 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<EmitProjectionReducer_cfa1>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_cca1 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<EmitProjectionReducer_e842>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_ec9e =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<EmitProjectionReducer_06b8>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_0ed4 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<EmitProjectionReducer_a479>, OpIndex, VariableData>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_913f =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<EmitProjectionReducer_dbf2>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_801d = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<EmitProjectionReducer<ValueNumberingReducer_ed69>>,
    OpIndex,
    VariableData,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_1d70 = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<EmitProjectionReducer<ValueNumberingReducer_c194>>,
    OpIndex,
    VariableData,
>;

pub type ChangeTrackingSnapshotTable_VariableTable_8d08 = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<IfElseCascadeToSwitchReducer_84c6>,
    OpIndex,
    VariableData,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_02e0 = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>,
    OpIndex,
    VariableData,
>;

pub type ChangeTrackingSnapshotTable_VariableTable_a88b =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<LateEscapeAnalysisReducer_fa49>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_2a62 =
    ChangeTrackingSnapshotTable<VariableReducer_60fb_VariableTable, OpIndex, VariableData>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_b9b5 = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>,
    OpIndex,
    VariableData,
>;

pub type ChangeTrackingSnapshotTable_VariableTable_76bf =
    ChangeTrackingSnapshotTable<VariableReducer_2da5_VariableTable, OpIndex, VariableData>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_dede = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>,
    OpIndex,
    VariableData,
>;

pub type ChangeTrackingSnapshotTable_VariableTable_da33 =
    ChangeTrackingSnapshotTable<VariableReducer_6376_VariableTable, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_688f =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<LoopOptimizationReducer_e641>, OpIndex, VariableData>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_8625 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<LoopPeelingReducer_ec23>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_0662 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<LoopPeelingReducer_c5ed>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_35ce = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>,
    OpIndex,
    VariableData,
>;

pub type ChangeTrackingSnapshotTable_VariableTable_bacf = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
    OpIndex,
    VariableData,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_5dca = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<MachineLoweringReducer<EmitProjectionReducer_4497>>,
    OpIndex,
    VariableData,
>;

pub type ChangeTrackingSnapshotTable_VariableTable_4206 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<MachineOptimizationReducer_4207>, OpIndex, VariableData>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_a73b = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<MachineOptimizationReducer<EmitProjectionReducer_c39a>>,
    OpIndex,
    VariableData,
>;

pub type ChangeTrackingSnapshotTable_VariableTable_937e =
    ChangeTrackingSnapshotTable<VariableReducer_e806_VariableTable, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_ca29 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<MachineOptimizationReducer_de0b>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_9f26 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<MaglevAssertTypesReducer_48ed>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_b62e =
    ChangeTrackingSnapshotTable<VariableReducer_44b5_VariableTable, OpIndex, VariableData>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_ee6a = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<SelectLoweringReducer<EmitProjectionReducer_31bb>>,
    OpIndex,
    VariableData,
>;

pub type ChangeTrackingSnapshotTable_VariableTable_bf93 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<SelectLoweringReducer_4c77>, OpIndex, VariableData>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_80a0 = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>,
    OpIndex,
    VariableData,
>;

pub type ChangeTrackingSnapshotTable_VariableTable_d2b5 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<TypedOptimizationsReducer_5b99>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_a790 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<WasmInJSInliningReducer_25a5>, OpIndex, VariableData>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_e49d = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>,
    OpIndex,
    VariableData,
>;

pub type ChangeTrackingSnapshotTable_VariableTable_f16b = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>,
    OpIndex,
    VariableData,
>;

pub type ChangeTrackingSnapshotTable_VariableTable_23fe =
    ChangeTrackingSnapshotTable<VariableReducer_71aa_VariableTable, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_88c8 = ChangeTrackingSnapshotTable<
    VariableReducer_VariableTable<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>,
    OpIndex,
    VariableData,
>;

pub type ChangeTrackingSnapshotTable_VariableTable_7b85 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<WasmRevecReducer_77c2>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_VariableTable_c906 =
    ChangeTrackingSnapshotTable<VariableReducer_VariableTable<WasmShuffleReducer_c6d1>, OpIndex, VariableData>;

pub type ChangeTrackingSnapshotTable_cc27 = ChangeTrackingSnapshotTable<
    WasmMemoryContentTable,
    OpIndex,
    crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
>;

impl ChangeTrackingSnapshotTable_24f2 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Vector_const_Snapshot_e3944(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_68b41(this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b, predecessors, &ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda { this_: this, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_initializer_list_Snapshot_36d5b(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_0004d,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_e3944(
            this,
            VectorOf_265::<SnapshotTable_Snapshot<OpIndex, KeyData>>(predecessors),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Snapshot_8ae30(
        this: *mut Self,
        parent: SnapshotTable_Snapshot<OpIndex, KeyData>,
    ) {
        Self::turboshaft_StartNewSnapshot_initializer_list_Snapshot_36d5b(
            this,
            std__initializer_list_Snapshot_0004d {
                __begin_: &[parent] as *const [SnapshotTable_Snapshot<OpIndex, KeyData>; 1]
                    as *const SnapshotTable_Snapshot<OpIndex, KeyData>,
                __size_: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a9aee(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<true>,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c1832(this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37 { this_: this, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a85c3(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<false>,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_40ce8(this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82 { this_: this, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_627d5(
        this: *mut Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        new_value: OpIndex,
    ) {
        let old_value = *turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_Get_T_const_6e83d(
            this as *const turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
            key,
        );
        if turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::Set(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
            key,
            new_value,
        ) {
            MemoryContentTable::OnValueChange(
                this as *mut MemoryContentTable,
                key,
                old_value,
                *turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_Get_T_const_6e83d(
                    this as *const turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
                    key,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn turboshaft_NewKey_KeyData_OpIndex_f7f88(
        this: *mut Self,
        data: KeyData,
        initial_value: OpIndex,
    ) -> turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 {
        let key = turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_NewKey_T_T_32c3f::<8>(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
            data,
            initial_value,
        );
        MemoryContentTable::OnNewKey(
            this as *mut MemoryContentTable,
            key,
            *turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_Get_T_const_6e83d(
                this as *const turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
                key,
            ),
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bacf {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Vector_const_Snapshot_3c6f8(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_30d89(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, &ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda { this_: this, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_initializer_list_Snapshot_17d23(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_cb2d3,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_3c6f8(
            this,
            VectorOf_265::<SnapshotTable_Snapshot<OpIndex, VariableData>>(predecessors),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Snapshot_723d0(
        this: *mut Self,
        parent: SnapshotTable_Snapshot<OpIndex, VariableData>,
    ) {
        Self::turboshaft_StartNewSnapshot_initializer_list_Snapshot_17d23(
            this,
            std__initializer_list_Snapshot_cb2d3 {
                __begin_: &[parent] as *const [SnapshotTable_Snapshot<OpIndex, VariableData>; 1]
                    as *const SnapshotTable_Snapshot<OpIndex, VariableData>,
                __size_: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_7b280(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_280ff(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_cc27 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Vector_const_Snapshot_459a6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_79ca5(this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_219c9, predecessors, &ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda { this_: this, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_initializer_list_Snapshot_21fc5(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_25195,
    ) {
        Self::turboshaft_StartNewSnapshot_Vector_const_Snapshot_459a6(
            this,
            VectorOf_265::<
                SnapshotTable_Snapshot<
                    OpIndex,
                    crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
                >,
            >(predecessors),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Snapshot_7af27(
        this: *mut Self,
        parent: SnapshotTable_Snapshot<
            OpIndex,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
        >,
    ) {
        Self::turboshaft_StartNewSnapshot_initializer_list_Snapshot_21fc5(
            this,
            std__initializer_list_Snapshot_25195 {
                __begin_: &[parent]
                    as *const [SnapshotTable_Snapshot<
                        OpIndex,
                        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
                    >; 1]
                    as *const SnapshotTable_Snapshot<
                        OpIndex,
                        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
                    >,
                __size_: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_d8db4(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<true>,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_7a411(this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_219c9, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb { this_: this, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_bbd89(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<false>,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_d08ff(this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_219c9, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f { this_: this, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_99638(
        this: *mut Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        new_value: OpIndex,
    ) {
        let old_value = *turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_Get_T_const_6e83d(
            this as *const turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
            key,
        );
        if turboshaft_SnapshotTable_OpIndex_KeyData_219c9::Set(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
            key,
            new_value,
        ) {
            WasmMemoryContentTable::OnValueChange(
                this as *mut WasmMemoryContentTable,
                key,
                old_value,
                *turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_Get_T_const_6e83d(
                    this as *const turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
                    key,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn turboshaft_NewKey_KeyData_OpIndex_5ca9f(
        this: *mut Self,
        data: crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
        initial_value: OpIndex,
    ) -> turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 {
        let key = turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_NewKey_T_T_32c3f::<8>(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
            data,
            initial_value,
        );
        WasmMemoryContentTable::OnNewKey(
            this as *mut WasmMemoryContentTable,
            key,
            *turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_Get_T_const_6e83d(
                this as *const turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
                key,
            ),
        );
        key
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_529<Derived, Value, KeyData> {
    pub this_: *mut ChangeTrackingSnapshotTable<Derived, Value, KeyData>,
    pub _of: std::marker::PhantomData<Derived>,
}

pub type ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_529<
        WasmMemoryContentTable,
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_529<
        VariableReducer_VariableTable<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
        OpIndex,
        VariableData,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_529<
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
        bool,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    >;

pub type ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_529<MemoryContentTable, OpIndex, KeyData>;

impl ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_4bb8a(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        MemoryContentTable::OnValueChange((*this).this_ as *mut MemoryContentTable, key, old_value, new_value);
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        VariableReducer_VariableTable::<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>::OnValueChange(
            (*this).this_
                as *mut VariableReducer_VariableTable<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_15e7a(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        WasmMemoryContentTable::OnValueChange((*this).this_ as *mut WasmMemoryContentTable, key, old_value, new_value);
    }
}

impl ChangeTrackingSnapshotTable_eb02 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_241bb(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        merge_fun: *const MaybeRedundantStoresTable_BeginBlock_Lambda,
    ) {
        SnapshotTable_8e6a::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_325f6(this as *mut SnapshotTable_8e6a, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c { this_: this, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_7e680(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        merge_fun: *const MaybeRedundantStoresTable_Seal_Lambda,
    ) {
        SnapshotTable_8e6a::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_f08cc(this as *mut SnapshotTable_8e6a, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d { this_: this, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn Set_SnapshotTableKey_0019(
        this: *mut Self,
        key: SnapshotTableKey_0019,
        new_value: StoreObservability,
    ) {
        let old_value = *SnapshotTable_8e6a::turboshaft_Get_T_const_6e83d(this as *const SnapshotTable_8e6a, key);
        if SnapshotTable_8e6a::Set_SnapshotTableKey_0019(this as *mut SnapshotTable_8e6a, key, new_value) {
            MaybeRedundantStoresTable::OnValueChange(
                this as *mut MaybeRedundantStoresTable,
                key,
                old_value,
                *SnapshotTable_8e6a::turboshaft_Get_T_const_6e83d(this as *const SnapshotTable_8e6a, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_2643 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_8af18(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<AssertTypesReducer_be4f>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_30bcd(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_4a28 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_87947(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<BlockInstrumentationReducer_813f>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a4719(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ad6a {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_709cc(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_17bd_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_3a01e(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_db39 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_c23c6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_cfa1>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_18fab(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_cca1 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_460eb(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_e842>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e84d9(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ec9e {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_57712(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_06b8>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_d97f1(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_0ed4 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_e7239(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer_a479>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e66b2(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_801d {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_bb5b8(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<EmitProjectionReducer<ValueNumberingReducer_ed69>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_b5a9f(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_8d08 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_b8718(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<IfElseCascadeToSwitchReducer_84c6>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e8ff7(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a88b {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_313b1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LateEscapeAnalysisReducer_fa49>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_389db(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_2a62 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a6874(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_60fb_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e9e7a(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_76bf {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_ae1d3(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2da5_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_7c5cb(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_da33 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_6f936(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_6376_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_ab33b(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_688f {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_3bae4(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoopOptimizationReducer_e641>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a6142(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_0662 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_e8ab2(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoopPeelingReducer_c5ed>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a199f(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_35ce {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_3eeb4(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_5a1e1(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_4206 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_0fb31(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<MachineOptimizationReducer_4207>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_b8241(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_937e {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a0ef9(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_e806_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_9e756(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ca29 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_3e110(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<MachineOptimizationReducer_de0b>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_223ed(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_9f26 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_44a15(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<MaglevAssertTypesReducer_48ed>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c6c6d(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_b62e {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_860da(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_44b5_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c28f6(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl<T: Copy> ChangeTrackingSnapshotTable<VariableReducer_VariableTable<T>, OpIndex, VariableData> {
    #[inline]
    pub unsafe fn StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_538(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<T>,
    ) {
        SnapshotTable_OpIndex_VariableData::StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177::<T>(
            this as *mut SnapshotTable_OpIndex_VariableData,
            predecessors,
            merge_fun,
            &ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544::<
                VariableReducer_VariableTable<T>,
                OpIndex,
                VariableData,
                VariableReducer_Bind_Lambda<T>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn Set(
        this: *mut Self,
        key: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_value: OpIndex,
    ) {
        let old_value = *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(
            this as *const SnapshotTable_OpIndex_VariableData,
            key,
        );
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_VariableTable::<T>::OnValueChange(
                this as *mut VariableReducer_VariableTable<T>,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(
                    this as *const SnapshotTable_OpIndex_VariableData,
                    key,
                ),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_d2b5 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_cb6d5(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<TypedOptimizationsReducer_5b99>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_6d7c9(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a790 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_cd871(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<WasmInJSInliningReducer_25a5>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_12847(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_f16b {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_f3829(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_5d4e5(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_23fe {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_7efa7(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_71aa_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_0d8a4(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_7b85 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_f5897(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<WasmRevecReducer_77c2>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_eb424(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_c906 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_7183c(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_Bind_Lambda<WasmShuffleReducer_c6d1>,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_22c67(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda { this_: this, _of: std::marker::PhantomData });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<Derived, Value, KeyData, MergeFun> {
    pub this_: *mut ChangeTrackingSnapshotTable<Derived, Value, KeyData>,
    pub _of: std::marker::PhantomData<(Derived, MergeFun)>,
}

pub type ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<WasmShuffleReducer_c6d1>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<WasmShuffleReducer_c6d1>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<WasmInJSInliningReducer_25a5>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<WasmInJSInliningReducer_25a5>,
    >;

pub type turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        WasmMemoryContentTable,
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
        WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<false>,
    >;

pub type turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        WasmMemoryContentTable,
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
        WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<true>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_1d70_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<EmitProjectionReducer<ValueNumberingReducer_c194>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<EmitProjectionReducer<ValueNumberingReducer_c194>>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_5dca_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<MachineLoweringReducer<EmitProjectionReducer_4497>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<MachineLoweringReducer<EmitProjectionReducer_4497>>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<EmitProjectionReducer_a479>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<EmitProjectionReducer_a479>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<TypedOptimizationsReducer_5b99>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<TypedOptimizationsReducer_5b99>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_dede_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_88c8_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_80a0_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_2da5_VariableTable,
        OpIndex,
        VariableData,
        VariableReducer_2da5_Bind_Lambda,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_60fb_VariableTable,
        OpIndex,
        VariableData,
        VariableReducer_60fb_Bind_Lambda,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<MaglevAssertTypesReducer_48ed>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<MaglevAssertTypesReducer_48ed>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_8625_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<LoopPeelingReducer_ec23>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<LoopPeelingReducer_ec23>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_02e0_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_ee6a_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<SelectLoweringReducer<EmitProjectionReducer_31bb>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<SelectLoweringReducer<EmitProjectionReducer_31bb>>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<LoopOptimizationReducer_e641>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<LoopOptimizationReducer_e641>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_22e3_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_71aa_VariableTable,
        OpIndex,
        VariableData,
        VariableReducer_71aa_Bind_Lambda,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_913f_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<EmitProjectionReducer_dbf2>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<EmitProjectionReducer_dbf2>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_b9b5_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<EmitProjectionReducer_06b8>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<EmitProjectionReducer_06b8>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<MachineOptimizationReducer_de0b>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<MachineOptimizationReducer_de0b>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_bf93_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<SelectLoweringReducer_4c77>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<SelectLoweringReducer_4c77>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_140a_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_2c3b_VariableTable,
        OpIndex,
        VariableData,
        VariableReducer_2c3b_Bind_Lambda,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_6376_VariableTable,
        OpIndex,
        VariableData,
        VariableReducer_6376_Bind_Lambda,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<AssertTypesReducer_be4f>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<AssertTypesReducer_be4f>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<WasmRevecReducer_77c2>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<WasmRevecReducer_77c2>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_e806_VariableTable,
        OpIndex,
        VariableData,
        VariableReducer_e806_Bind_Lambda,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<LoopPeelingReducer_c5ed>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<LoopPeelingReducer_c5ed>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_e49d_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<LateEscapeAnalysisReducer_fa49>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<LateEscapeAnalysisReducer_fa49>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_bcb9_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<IfElseCascadeToSwitchReducer_84c6>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<IfElseCascadeToSwitchReducer_84c6>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_44b5_VariableTable,
        OpIndex,
        VariableData,
        VariableReducer_44b5_Bind_Lambda,
    >;

#[cfg(feature = "unittests")]
pub type turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_0c122 =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
        bool,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_311,
    >;

#[cfg(feature = "unittests")]
pub type turboshaft_ChangeTrackingSnapshotTable_Table_bool_KeyData_StartNewSnapshot_Lambda_Lambda_544_a3981 =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
        bool,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Lambda_319,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<EmitProjectionReducer<ValueNumberingReducer_ed69>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<EmitProjectionReducer<ValueNumberingReducer_ed69>>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_a73b_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<MachineOptimizationReducer<EmitProjectionReducer_c39a>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<MachineOptimizationReducer<EmitProjectionReducer_c39a>>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<BlockInstrumentationReducer_813f>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<BlockInstrumentationReducer_813f>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<MachineOptimizationReducer_4207>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<MachineOptimizationReducer_4207>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<EmitProjectionReducer_e842>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<EmitProjectionReducer_e842>,
    >;

pub type turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82 =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        MemoryContentTable,
        OpIndex,
        KeyData,
        LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<false>,
    >;

pub type turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37 =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        MemoryContentTable,
        OpIndex,
        KeyData,
        LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<true>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<EmitProjectionReducer_cfa1>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<EmitProjectionReducer_cfa1>,
    >;

pub type ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_17bd_VariableTable,
        OpIndex,
        VariableData,
        VariableReducer_17bd_Bind_Lambda,
    >;

#[cfg(feature = "builtins")]
pub type ChangeTrackingSnapshotTable_VariableTable_54a4_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<EmitProjectionReducer_5904>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<EmitProjectionReducer_5904>,
    >;

pub type turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        MaybeRedundantStoresTable,
        StoreObservability,
        MaybeRedundantStoresKeyData,
        MaybeRedundantStoresTable_BeginBlock_Lambda,
    >;

pub type turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        MaybeRedundantStoresTable,
        StoreObservability,
        MaybeRedundantStoresKeyData,
        MaybeRedundantStoresTable_Seal_Lambda,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTable_VariableTable_f1da_StartNewSnapshot_Lambda_Lambda =
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<BranchEliminationReducer<EmitProjectionReducer_a72d>>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<BranchEliminationReducer<EmitProjectionReducer_a72d>>,
    >;

#[cfg(feature = "unittests")]
impl<MergeFun: Copy>
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_Table,
        bool,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
        MergeFun,
    >
{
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

impl<MergeFun: Copy>
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        MaybeRedundantStoresTable,
        StoreObservability,
        MaybeRedundantStoresKeyData,
        MergeFun,
    >
{
    #[inline]
    pub unsafe fn call_SnapshotTableKey_0019(
        this: *const Self,
        key: SnapshotTableKey_0019,
        old_value: StoreObservability,
        new_value: StoreObservability,
    ) {
        MaybeRedundantStoresTable::OnValueChange(
            (*this).this_ as *mut MaybeRedundantStoresTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl<const N: bool>
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        MemoryContentTable,
        OpIndex,
        KeyData,
        LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<N>,
    >
{
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_841f7(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        MemoryContentTable::OnValueChange((*this).this_ as *mut MemoryContentTable, key, old_value, new_value);
    }
}

impl<T: Copy>
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        VariableReducer_VariableTable<T>,
        OpIndex,
        VariableData,
        VariableReducer_Bind_Lambda<T>,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        VariableReducer_VariableTable::<T>::OnValueChange(
            (*this).this_ as *mut VariableReducer_VariableTable<T>,
            key,
            old_value,
            new_value,
        );
    }
}

impl<const N: bool>
    ChangeTrackingSnapshotTable_StartNewSnapshot_Lambda_544<
        WasmMemoryContentTable,
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
        WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<N>,
    >
{
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_OpIndex_KeyData_OpIndex_ref_Op_93067(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        WasmMemoryContentTable::OnValueChange((*this).this_ as *mut WasmMemoryContentTable, key, old_value, new_value);
    }
}

impl<Derived: Copy, KeyData: Copy> ChangeTrackingSnapshotTable<Derived, OpIndex, KeyData> {
    #[inline]
    pub unsafe fn SetNoNotify(
        this: *mut Self,
        key: SnapshotTableKey<OpIndex, KeyData, turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>,
        new_value: OpIndex,
    ) {
        SnapshotTable::<OpIndex, KeyData, turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>::Set(
            this as *mut SnapshotTable<OpIndex, KeyData, turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>,
            key,
            new_value,
        );
    }
}
