// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/sidetable.h

use crate::lib::__algorithm::fill::{
    fill_4c46, fill_BlockIndex_ptr_BlockIndex, fill_OpIndex_ptr_OpIndex, fill_Type_ptr_Type,
};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::kNoSourcePosition;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::{ControlState, OperationState_Liveness};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::instruction_selection_phase::TurboshaftSpecialRPONumberer_BlockData;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LoadEliminationReplacement;
use crate::src::compiler::turboshaft::operations::SaturatedUint8;
use crate::src::compiler::turboshaft::random_rescheduling_phase::ReschedulingReducer_60b4_OpState;
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTable_ValueType_MaybeSnapshot, SnapshotTable_const_ValueNode_ptr_MaybeSnapshot,
};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f_Deduplicator;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::use_map::UseMap_PerOperationUses;
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_BlockState_613f7, __Cr_optional_Snapshot_1e592, __Cr_optional_Snapshot_355c8,
    __Cr_optional_Snapshot_bb3db, __Cr_optional_Snapshot_e2092, __Cr_optional_Snapshot_e77b4,
    __Cr_optional_Variable_574c0, optional_SnapshotTableKey_Type_NoKeyData,
};
use crate::src::copies::lib::__utility::swap::{
    swap_ZoneVector_BlockIndex, swap_ZoneVector_OpIndex, swap_ZoneVector_SourcePosition, swap_ZoneVector_Type,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    raw_hash_map_3545, raw_hash_map_6d5e,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_4cc20,
    container_internal_op_ne_iterator_ref_iterator_ref_5b856, raw_hash_set_8f82, raw_hash_set_8f82_const_iterator,
};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    IntVector, ZoneAbslFlatHashMap_OpIndex_5579, ZoneAbslFlatHashMap_OpIndex_5bef, ZoneVector_76ca,
    ZoneVector_BlockIndex, ZoneVector_Block_ptr, ZoneVector_ControlState, ZoneVector_Liveness,
    ZoneVector_LoadEliminationReplacement, ZoneVector_OpIndex, ZoneVector_OpState, ZoneVector_PerOperationUses,
    ZoneVector_SaturatedUint8, ZoneVector_SourcePosition, ZoneVector_Type, ZoneVector_bool,
    ZoneVector_const_BasicBlock_ptr, ZoneVector_const_Block_ptr, ZoneVector_optional_BlockState,
    ZoneVector_optional_Variable, ZoneVector_u8, ZoneVector_usize, ZoneVector_vector_pair_OpIndex_Type,
    internal_ZoneVector_BlockData_f17f8, internal_ZoneVector_MaybeSnapshot_60161,
    internal_ZoneVector_MaybeSnapshot_7831c, internal_ZoneVector_optional_Snapshot_0d9bb,
    internal_ZoneVector_optional_Snapshot_2c8a5, internal_ZoneVector_optional_Snapshot_6ad74,
    internal_ZoneVector_optional_Snapshot_c82a3, internal_ZoneVector_optional_Snapshot_f29ec,
};

// This sidetable is a conceptually infinite mapping from Turboshaft operation
// indices to values. It grows automatically and default-initializes the table
// when accessed out-of-bounds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingSidetable_const_BasicBlock_ptr_BlockIndex {
    pub table_: ZoneVector_const_BasicBlock_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingSidetable_i32_BlockIndex {
    pub table_: IntVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_GrowingSidetable_optional_Snapshot_BlockIndex_c8bda {
    pub table_: internal_ZoneVector_optional_Snapshot_6ad74,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_GrowingSidetable_optional_Snapshot_BlockIndex_8d60d {
    pub table_: internal_ZoneVector_optional_Snapshot_0d9bb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_GrowingSidetable_optional_Snapshot_BlockIndex_13ce1 {
    pub table_: internal_ZoneVector_optional_Snapshot_f29ec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingSidetable_992a {
    pub table_: ZoneVector_76ca,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingSidetable_fae4 {
    pub table_: ZoneVector_vector_pair_OpIndex_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingSidetable_SourcePosition_OpIndex {
    pub table_: ZoneVector_SourcePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingSidetable_BlockIndex_OpIndex {
    pub table_: ZoneVector_BlockIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingSidetable_OpIndex_OpIndex {
    pub table_: ZoneVector_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingSidetable_MaybeSnapshot_BlockIndex {
    pub table_: internal_ZoneVector_MaybeSnapshot_60161,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingSidetable_Type_OpIndex {
    pub table_: ZoneVector_Type,
}

impl GrowingSidetable_Type_OpIndex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        ZoneVector_Type::ctor(&raw mut (*this).table_, &raw mut (*p1).table_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ZoneVector_Type::op_assign(&raw mut (*this).table_, &raw mut (*p1).table_);
        this
    }
}

impl GrowingSidetable_const_BasicBlock_ptr_BlockIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: BlockIndex) -> *mut *const BasicBlock {
        let i = index.id() as usize;
        if i >= ZoneVector_const_BasicBlock_ptr::size(&raw const (*this).table_) {
            ZoneVector_const_BasicBlock_ptr::resize(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector_const_BasicBlock_ptr::resize(
                &raw mut (*this).table_,
                ZoneVector_const_BasicBlock_ptr::capacity(&raw const (*this).table_),
            );
        }
        ZoneVector_const_BasicBlock_ptr::op_index(&raw mut (*this).table_, i)
    }
}

impl GrowingSidetable_i32_BlockIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: BlockIndex) -> *mut i32 {
        let i = index.id() as usize;
        if i >= IntVector::size(&raw const (*this).table_) {
            IntVector::resize(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            IntVector::resize(&raw mut (*this).table_, IntVector::capacity(&raw const (*this).table_));
        }
        IntVector::op_index(&raw mut (*this).table_, i)
    }
}

impl detail_GrowingSidetable_optional_Snapshot_BlockIndex_c8bda {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: BlockIndex) -> *mut __Cr_optional_Snapshot_1e592 {
        let i = index.id() as usize;
        if i >= internal_ZoneVector_optional_Snapshot_6ad74::size(&raw const (*this).table_) {
            internal_ZoneVector_optional_Snapshot_6ad74::resize(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            internal_ZoneVector_optional_Snapshot_6ad74::resize(
                &raw mut (*this).table_,
                internal_ZoneVector_optional_Snapshot_6ad74::capacity(&raw const (*this).table_),
            );
        }
        internal_ZoneVector_optional_Snapshot_6ad74::op_index(&raw mut (*this).table_, i)
    }
}

impl detail_GrowingSidetable_optional_Snapshot_BlockIndex_8d60d {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: BlockIndex) -> *mut __Cr_optional_Snapshot_e77b4 {
        let i = index.id() as usize;
        if i >= internal_ZoneVector_optional_Snapshot_0d9bb::size(&raw const (*this).table_) {
            internal_ZoneVector_optional_Snapshot_0d9bb::resize(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            internal_ZoneVector_optional_Snapshot_0d9bb::resize(
                &raw mut (*this).table_,
                internal_ZoneVector_optional_Snapshot_0d9bb::capacity(&raw const (*this).table_),
            );
        }
        internal_ZoneVector_optional_Snapshot_0d9bb::op_index(&raw mut (*this).table_, i)
    }
}

impl detail_GrowingSidetable_optional_Snapshot_BlockIndex_13ce1 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: BlockIndex) -> *mut __Cr_optional_Snapshot_bb3db {
        let i = index.id() as usize;
        if i >= internal_ZoneVector_optional_Snapshot_f29ec::size(&raw const (*this).table_) {
            internal_ZoneVector_optional_Snapshot_f29ec::resize(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            internal_ZoneVector_optional_Snapshot_f29ec::resize(
                &raw mut (*this).table_,
                internal_ZoneVector_optional_Snapshot_f29ec::capacity(&raw const (*this).table_),
            );
        }
        internal_ZoneVector_optional_Snapshot_f29ec::op_index(&raw mut (*this).table_, i)
    }
}

impl GrowingSidetable_992a {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut optional_SnapshotTableKey_Type_NoKeyData {
        let i = index.id() as usize;
        if i >= ZoneVector_76ca::size(&raw const (*this).table_) {
            ZoneVector_76ca::resize(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector_76ca::resize(&raw mut (*this).table_, ZoneVector_76ca::capacity(&raw const (*this).table_));
        }
        ZoneVector_76ca::op_index(&raw mut (*this).table_, i)
    }
}

impl GrowingSidetable_SourcePosition_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut SourcePosition {
        let i = index.id() as usize;
        if i >= ZoneVector_SourcePosition::size(&raw const (*this).table_) {
            ZoneVector_SourcePosition::resize(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector_SourcePosition::resize(
                &raw mut (*this).table_,
                ZoneVector_SourcePosition::capacity(&raw const (*this).table_),
            );
        }
        ZoneVector_SourcePosition::op_index(&raw mut (*this).table_, i)
    }
}

impl GrowingSidetable_BlockIndex_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut BlockIndex {
        let i = index.id() as usize;
        if i >= ZoneVector_BlockIndex::size(&raw const (*this).table_) {
            ZoneVector_BlockIndex::resize(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector_BlockIndex::resize(
                &raw mut (*this).table_,
                ZoneVector_BlockIndex::capacity(&raw const (*this).table_),
            );
        }
        ZoneVector_BlockIndex::op_index(&raw mut (*this).table_, i)
    }
}

impl GrowingSidetable_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut OpIndex {
        let i = index.id() as usize;
        if i >= ZoneVector_OpIndex::size(&raw const (*this).table_) {
            ZoneVector_OpIndex::resize(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector_OpIndex::resize(
                &raw mut (*this).table_,
                ZoneVector_OpIndex::capacity(&raw const (*this).table_),
            );
        }
        ZoneVector_OpIndex::op_index(&raw mut (*this).table_, i)
    }
}

impl GrowingSidetable_MaybeSnapshot_BlockIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: BlockIndex) -> *mut SnapshotTable_const_ValueNode_ptr_MaybeSnapshot {
        let i = index.id() as usize;
        if i >= internal_ZoneVector_MaybeSnapshot_60161::size(&raw const (*this).table_) {
            internal_ZoneVector_MaybeSnapshot_60161::resize(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            internal_ZoneVector_MaybeSnapshot_60161::resize(
                &raw mut (*this).table_,
                internal_ZoneVector_MaybeSnapshot_60161::capacity(&raw const (*this).table_),
            );
        }
        internal_ZoneVector_MaybeSnapshot_60161::op_index(&raw mut (*this).table_, i)
    }
}

impl GrowingSidetable_Type_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut Type {
        let i = index.id() as usize;
        if i >= ZoneVector_Type::size(&raw const (*this).table_) {
            ZoneVector_Type::resize(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector_Type::resize(&raw mut (*this).table_, ZoneVector_Type::capacity(&raw const (*this).table_));
        }
        ZoneVector_Type::op_index(&raw mut (*this).table_, i)
    }
}

impl GrowingSidetable_SourcePosition_OpIndex {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: OpIndex) -> *const SourcePosition {
        let i = index.id() as usize;
        if i >= ZoneVector_SourcePosition::size(&raw const (*(this as *mut Self)).table_) {
            ZoneVector_SourcePosition::resize(&raw mut (*(this as *mut Self)).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector_SourcePosition::resize(
                &raw mut (*(this as *mut Self)).table_,
                ZoneVector_SourcePosition::capacity(&raw const (*(this as *mut Self)).table_),
            );
        }
        ZoneVector_SourcePosition::op_index(&raw mut (*(this as *mut Self)).table_, i)
    }
}

impl GrowingSidetable_BlockIndex_OpIndex {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: OpIndex) -> *const BlockIndex {
        let i = index.id() as usize;
        if i >= ZoneVector_BlockIndex::size(&raw const (*(this as *mut Self)).table_) {
            ZoneVector_BlockIndex::resize(&raw mut (*(this as *mut Self)).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector_BlockIndex::resize(
                &raw mut (*(this as *mut Self)).table_,
                ZoneVector_BlockIndex::capacity(&raw const (*(this as *mut Self)).table_),
            );
        }
        ZoneVector_BlockIndex::op_index(&raw mut (*(this as *mut Self)).table_, i)
    }
}

impl GrowingSidetable_Type_OpIndex {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: OpIndex) -> *const Type {
        let i = index.id() as usize;
        if i >= ZoneVector_Type::size(&raw const (*(this as *mut Self)).table_) {
            ZoneVector_Type::resize(&raw mut (*(this as *mut Self)).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector_Type::resize(
                &raw mut (*(this as *mut Self)).table_,
                ZoneVector_Type::capacity(&raw const (*(this as *mut Self)).table_),
            );
        }
        ZoneVector_Type::op_index(&raw mut (*(this as *mut Self)).table_, i)
    }
}

impl GrowingSidetable_SourcePosition_OpIndex {
    // Reset by filling the table with the default value instead of shrinking to
    // keep the memory for later phases.
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        fill_4c46(
            ZoneVector_SourcePosition::begin(&raw mut (*this).table_),
            ZoneVector_SourcePosition::end(&raw mut (*this).table_),
            &SourcePosition::new(kNoSourcePosition, SourcePosition::kNotInlined),
        );
    }
}

impl GrowingSidetable_BlockIndex_OpIndex {
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        fill_BlockIndex_ptr_BlockIndex(
            ZoneVector_BlockIndex::begin(&raw mut (*this).table_),
            ZoneVector_BlockIndex::end(&raw mut (*this).table_),
            &BlockIndex::new(),
        );
    }
}

impl GrowingSidetable_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        fill_OpIndex_ptr_OpIndex(
            ZoneVector_OpIndex::begin(&raw mut (*this).table_),
            ZoneVector_OpIndex::end(&raw mut (*this).table_),
            &OpIndex::new(),
        );
    }
}

impl GrowingSidetable_Type_OpIndex {
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        {
            let mut t_1 = rt::room!(Type);
            fill_Type_ptr_Type(
                ZoneVector_Type::begin(&raw mut (*this).table_),
                ZoneVector_Type::end(&raw mut (*this).table_),
                {
                    Type::ctor(&raw mut t_1);
                    &raw mut t_1
                },
            );
        }
    }
}

impl GrowingSidetable_SourcePosition_OpIndex {
    // Returns `true` if the table never contained any values, even before
    // `Reset()`.
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        ZoneVector_SourcePosition::empty(&raw const (*(this as *mut Self)).table_)
    }
}

impl GrowingSidetable_const_BasicBlock_ptr_BlockIndex {
    // Constructors are protected: use GrowingBlockSidetable or
    // GrowingOpIndexSidetable instead.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { table_: ZoneVector_const_BasicBlock_ptr::new(zone) } }
}

impl GrowingSidetable_i32_BlockIndex {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { table_: IntVector::new(zone) } }
}

impl detail_GrowingSidetable_optional_Snapshot_BlockIndex_8d60d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { table_: internal_ZoneVector_optional_Snapshot_0d9bb::new(zone) }
    }
}

impl GrowingSidetable_992a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { table_: ZoneVector_76ca::new(zone) } }
}

impl GrowingSidetable_SourcePosition_OpIndex {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { table_: ZoneVector_SourcePosition::new(zone) } }
}

impl GrowingSidetable_BlockIndex_OpIndex {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { table_: ZoneVector_BlockIndex::new(zone) } }
}

impl GrowingSidetable_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { table_: ZoneVector_OpIndex::new(zone) } }
}

impl GrowingSidetable_MaybeSnapshot_BlockIndex {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { table_: internal_ZoneVector_MaybeSnapshot_60161::new(zone) } }
}

impl GrowingSidetable_Type_OpIndex {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { table_: ZoneVector_Type::new(zone) } }
}

impl detail_GrowingSidetable_optional_Snapshot_BlockIndex_c8bda {
    #[inline]
    pub unsafe fn new(size: usize, initial_value: __Cr_optional_Snapshot_1e592, zone: *mut Zone) -> Self {
        Self { table_: internal_ZoneVector_optional_Snapshot_6ad74::new(size, initial_value, zone) }
    }
}

impl detail_GrowingSidetable_optional_Snapshot_BlockIndex_13ce1 {
    #[inline]
    pub unsafe fn new(size: usize, initial_value: __Cr_optional_Snapshot_bb3db, zone: *mut Zone) -> Self {
        Self { table_: internal_ZoneVector_optional_Snapshot_f29ec::new(size, initial_value, zone) }
    }
}

impl GrowingSidetable_Type_OpIndex {
    #[inline]
    pub unsafe fn new_usize(size: usize, initial_value: *const Type, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_Type::new_usize(size, *initial_value, zone) }
    }
}

impl GrowingSidetable_const_BasicBlock_ptr_BlockIndex {
    #[inline]
    pub unsafe fn NextSize(this: *const Self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

impl GrowingSidetable_i32_BlockIndex {
    #[inline]
    pub unsafe fn NextSize(this: *const Self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

impl detail_GrowingSidetable_optional_Snapshot_BlockIndex_c8bda {
    #[inline]
    pub unsafe fn NextSize(this: *const Self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

impl detail_GrowingSidetable_optional_Snapshot_BlockIndex_8d60d {
    #[inline]
    pub unsafe fn NextSize(this: *const Self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

impl detail_GrowingSidetable_optional_Snapshot_BlockIndex_13ce1 {
    #[inline]
    pub unsafe fn NextSize(this: *const Self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

impl GrowingSidetable_992a {
    #[inline]
    pub unsafe fn NextSize(this: *const Self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

impl GrowingSidetable_SourcePosition_OpIndex {
    #[inline]
    pub unsafe fn NextSize(this: *const Self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

impl GrowingSidetable_BlockIndex_OpIndex {
    #[inline]
    pub unsafe fn NextSize(this: *const Self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

impl GrowingSidetable_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn NextSize(this: *const Self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

impl GrowingSidetable_MaybeSnapshot_BlockIndex {
    #[inline]
    pub unsafe fn NextSize(this: *const Self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

impl GrowingSidetable_Type_OpIndex {
    #[inline]
    pub unsafe fn NextSize(this: *const Self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

// A fixed-size sidetable mapping from `Key` to `T`.
// Elements are default-initialized.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_bool_OpIndex {
    pub table_: ZoneVector_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_const_Block_ptr_BlockIndex {
    pub table_: ZoneVector_const_Block_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_FixedSidetable_optional_Snapshot_BlockIndex_93324 {
    pub table_: internal_ZoneVector_optional_Snapshot_c82a3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_optional_BlockState_BlockIndex {
    pub table_: ZoneVector_optional_BlockState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_optional_Variable_OpIndex {
    pub table_: ZoneVector_optional_Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d {
    pub table_: internal_ZoneVector_optional_Snapshot_2c8a5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_u8_OpIndex {
    pub table_: ZoneVector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_usize_BlockIndex {
    pub table_: ZoneVector_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_Block_ptr_BlockIndex {
    pub table_: ZoneVector_Block_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_ControlState_BlockIndex {
    pub table_: ZoneVector_ControlState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_9e1a {
    pub table_: ZoneVector_LoadEliminationReplacement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_OpIndex_OpIndex {
    pub table_: ZoneVector_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_Liveness_OpIndex {
    pub table_: ZoneVector_Liveness,
}

impl FixedSidetable_Liveness_OpIndex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        ZoneVector_Liveness::ctor(&raw mut (*this).table_, &raw mut (*p1).table_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ZoneVector_Liveness::op_assign(&raw mut (*this).table_, &raw mut (*p1).table_);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_OpState_OpIndex {
    pub table_: ZoneVector_OpState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_SaturatedUint8_OpIndex {
    pub table_: ZoneVector_SaturatedUint8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_MaybeSnapshot_BlockIndex {
    pub table_: internal_ZoneVector_MaybeSnapshot_7831c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_BlockData_BlockIndex {
    pub table_: internal_ZoneVector_BlockData_f17f8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable_PerOperationUses_OpIndex {
    pub table_: ZoneVector_PerOperationUses,
}

impl FixedSidetable_bool_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: OpIndex) -> *mut bool {
        ZoneVector_bool::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_const_Block_ptr_BlockIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: BlockIndex) -> *mut *const Block {
        ZoneVector_const_Block_ptr::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl detail_FixedSidetable_optional_Snapshot_BlockIndex_93324 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: BlockIndex) -> *mut __Cr_optional_Snapshot_e2092 {
        internal_ZoneVector_optional_Snapshot_c82a3::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_optional_BlockState_BlockIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: BlockIndex) -> *mut __Cr_optional_BlockState_613f7 {
        ZoneVector_optional_BlockState::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_optional_Variable_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: OpIndex) -> *mut __Cr_optional_Variable_574c0 {
        ZoneVector_optional_Variable::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: BlockIndex) -> *mut __Cr_optional_Snapshot_355c8 {
        internal_ZoneVector_optional_Snapshot_2c8a5::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_u8_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: OpIndex) -> *mut u8 {
        ZoneVector_u8::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_usize_BlockIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: BlockIndex) -> *mut usize {
        ZoneVector_usize::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_Block_ptr_BlockIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: BlockIndex) -> *mut *mut Block {
        ZoneVector_Block_ptr::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_ControlState_BlockIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: BlockIndex) -> *mut ControlState {
        ZoneVector_ControlState::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_9e1a {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: OpIndex) -> *mut LoadEliminationReplacement {
        ZoneVector_LoadEliminationReplacement::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: OpIndex) -> *mut OpIndex {
        ZoneVector_OpIndex::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_Liveness_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: OpIndex) -> *mut OperationState_Liveness {
        ZoneVector_Liveness::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_OpState_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: OpIndex) -> *mut ReschedulingReducer_60b4_OpState {
        ZoneVector_OpState::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_SaturatedUint8_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: OpIndex) -> *mut SaturatedUint8 {
        ZoneVector_SaturatedUint8::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_MaybeSnapshot_BlockIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: BlockIndex) -> *mut SnapshotTable_ValueType_MaybeSnapshot {
        internal_ZoneVector_MaybeSnapshot_7831c::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_BlockData_BlockIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: BlockIndex) -> *mut TurboshaftSpecialRPONumberer_BlockData {
        internal_ZoneVector_BlockData_f17f8::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_PerOperationUses_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: OpIndex) -> *mut UseMap_PerOperationUses {
        ZoneVector_PerOperationUses::op_index(&raw mut (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_bool_OpIndex {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, op: OpIndex) -> *const bool {
        ZoneVector_bool::op_index_const(&raw const (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_const_Block_ptr_BlockIndex {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, op: BlockIndex) -> *const *const Block {
        ZoneVector_const_Block_ptr::op_index_const(&raw const (*this).table_, op.id() as usize)
    }
}

impl detail_FixedSidetable_optional_Snapshot_BlockIndex_93324 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, op: BlockIndex) -> *const __Cr_optional_Snapshot_e2092 {
        internal_ZoneVector_optional_Snapshot_c82a3::op_index_const(&raw const (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_optional_Variable_OpIndex {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, op: OpIndex) -> *const __Cr_optional_Variable_574c0 {
        ZoneVector_optional_Variable::op_index_const(&raw const (*this).table_, op.id() as usize)
    }
}

impl detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, op: BlockIndex) -> *const __Cr_optional_Snapshot_355c8 {
        internal_ZoneVector_optional_Snapshot_2c8a5::op_index_const(&raw const (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_usize_BlockIndex {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, op: BlockIndex) -> *const usize {
        ZoneVector_usize::op_index_const(&raw const (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_Block_ptr_BlockIndex {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, op: BlockIndex) -> *const *mut Block {
        ZoneVector_Block_ptr::op_index_const(&raw const (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_BlockData_BlockIndex {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, op: BlockIndex) -> *const TurboshaftSpecialRPONumberer_BlockData {
        internal_ZoneVector_BlockData_f17f8::op_index_const(&raw const (*this).table_, op.id() as usize)
    }
}

impl FixedSidetable_PerOperationUses_OpIndex {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, op: OpIndex) -> *const UseMap_PerOperationUses {
        ZoneVector_PerOperationUses::op_index_const(&raw const (*this).table_, op.id() as usize)
    }
}

impl detail_FixedSidetable_optional_Snapshot_BlockIndex_93324 {
    // Constructors are protected: use FixedBlockSidetable or
    // FixedOpIndexSidetable instead.
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { table_: internal_ZoneVector_optional_Snapshot_c82a3::new(size, zone) }
    }
}

impl FixedSidetable_optional_BlockState_BlockIndex {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_optional_BlockState::new(size, zone) }
    }
}

impl FixedSidetable_optional_Variable_OpIndex {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_optional_Variable::new(size, zone) }
    }
}

impl detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { table_: internal_ZoneVector_optional_Snapshot_2c8a5::new(size, zone) }
    }
}

impl FixedSidetable_u8_OpIndex {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_u8::new_usize_Zone_ptr(size, zone) }
    }
}

impl FixedSidetable_9e1a {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_LoadEliminationReplacement::new(size, zone) }
    }
}

impl FixedSidetable_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_OpIndex::new_usize_Zone_ptr(size, zone) }
    }
}

impl FixedSidetable_SaturatedUint8_OpIndex {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_SaturatedUint8::new(size, zone) }
    }
}

impl FixedSidetable_MaybeSnapshot_BlockIndex {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { table_: internal_ZoneVector_MaybeSnapshot_7831c::new(size, zone) }
    }
}

impl FixedSidetable_BlockData_BlockIndex {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { table_: internal_ZoneVector_BlockData_f17f8::new(size, zone) }
    }
}

impl FixedSidetable_PerOperationUses_OpIndex {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_PerOperationUses::new(size, zone) }
    }
}

impl FixedSidetable_bool_OpIndex {
    #[inline]
    pub unsafe fn new(size: usize, default_value: bool, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_bool::new_usize_bool_Zone_ptr(size, default_value, zone) }
    }
}

impl FixedSidetable_const_Block_ptr_BlockIndex {
    #[inline]
    pub unsafe fn new(size: usize, default_value: *const Block, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_const_Block_ptr::new_usize(size, default_value, zone) }
    }
}

impl FixedSidetable_usize_BlockIndex {
    #[inline]
    pub unsafe fn new(size: usize, default_value: usize, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_usize::new_usize_usize_Zone_ptr(size, default_value, zone) }
    }
}

impl FixedSidetable_Block_ptr_BlockIndex {
    #[inline]
    pub unsafe fn new(size: usize, default_value: *mut Block, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_Block_ptr::new_usize_Block_ptr_Zone_ptr(size, default_value, zone) }
    }
}

impl FixedSidetable_ControlState_BlockIndex {
    #[inline]
    pub unsafe fn new(size: usize, default_value: ControlState, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_ControlState::new(size, default_value, zone) }
    }
}

impl FixedSidetable_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn new_OpIndex_ref(size: usize, default_value: OpIndex, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_OpIndex::new_usize_OpIndex_Zone_ptr(size, default_value, zone) }
    }
}

impl FixedSidetable_Liveness_OpIndex {
    #[inline]
    pub unsafe fn new(size: usize, default_value: OperationState_Liveness, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_Liveness::new(size, default_value, zone) }
    }
}

impl FixedSidetable_OpState_OpIndex {
    #[inline]
    pub unsafe fn new(size: usize, default_value: ReschedulingReducer_60b4_OpState, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector_OpState::new(size, default_value, zone) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingBlockSidetable_const_BasicBlock_ptr {
    pub base: GrowingSidetable_const_BasicBlock_ptr_BlockIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingBlockSidetable_i32 {
    pub base: GrowingSidetable_i32_BlockIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e {
    pub base: detail_GrowingSidetable_optional_Snapshot_BlockIndex_c8bda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_GrowingBlockSidetable_optional_Snapshot_f04c1 {
    pub base: detail_GrowingSidetable_optional_Snapshot_BlockIndex_8d60d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_GrowingBlockSidetable_optional_Snapshot_e1137 {
    pub base: detail_GrowingSidetable_optional_Snapshot_BlockIndex_13ce1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingBlockSidetable_vector_pair_OpIndex_Type {
    pub base: GrowingSidetable_fae4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingBlockSidetable_MaybeSnapshot {
    pub base: GrowingSidetable_MaybeSnapshot_BlockIndex,
}

impl GrowingBlockSidetable_const_BasicBlock_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { base: GrowingSidetable_const_BasicBlock_ptr_BlockIndex::new(zone) }
    }
}

impl GrowingBlockSidetable_i32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { base: GrowingSidetable_i32_BlockIndex::new(zone) } }
}

impl turboshaft_GrowingBlockSidetable_optional_Snapshot_f04c1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { base: detail_GrowingSidetable_optional_Snapshot_BlockIndex_8d60d::new(zone) }
    }
}

impl GrowingBlockSidetable_MaybeSnapshot {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { base: GrowingSidetable_MaybeSnapshot_BlockIndex::new(zone) } }
}

impl turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e {
    #[inline]
    pub unsafe fn new(size: usize, initial_value: __Cr_optional_Snapshot_1e592, zone: *mut Zone) -> Self {
        Self { base: detail_GrowingSidetable_optional_Snapshot_BlockIndex_c8bda::new(size, initial_value, zone) }
    }
}

impl turboshaft_GrowingBlockSidetable_optional_Snapshot_e1137 {
    #[inline]
    pub unsafe fn new(size: usize, initial_value: __Cr_optional_Snapshot_bb3db, zone: *mut Zone) -> Self {
        Self { base: detail_GrowingSidetable_optional_Snapshot_BlockIndex_13ce1::new(size, initial_value, zone) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedBlockSidetable_const_Block_ptr {
    pub base: FixedSidetable_const_Block_ptr_BlockIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_FixedBlockSidetable_optional_Snapshot_a47ea {
    pub base: detail_FixedSidetable_optional_Snapshot_BlockIndex_93324,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedBlockSidetable_optional_BlockState {
    pub base: FixedSidetable_optional_BlockState_BlockIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_FixedBlockSidetable_optional_Snapshot_53c55 {
    pub base: detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedBlockSidetable_usize {
    pub base: FixedSidetable_usize_BlockIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedBlockSidetable_Block_ptr {
    pub base: FixedSidetable_Block_ptr_BlockIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedBlockSidetable_ControlState {
    pub base: FixedSidetable_ControlState_BlockIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedBlockSidetable_MaybeSnapshot {
    pub base: FixedSidetable_MaybeSnapshot_BlockIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedBlockSidetable_BlockData {
    pub base: FixedSidetable_BlockData_BlockIndex,
}

impl turboshaft_FixedBlockSidetable_optional_Snapshot_a47ea {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { base: detail_FixedSidetable_optional_Snapshot_BlockIndex_93324::new(size, zone) }
    }
}

impl FixedBlockSidetable_optional_BlockState {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { base: FixedSidetable_optional_BlockState_BlockIndex::new(size, zone) }
    }
}

impl turboshaft_FixedBlockSidetable_optional_Snapshot_53c55 {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { base: detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d::new(size, zone) }
    }
}

impl FixedBlockSidetable_MaybeSnapshot {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { base: FixedSidetable_MaybeSnapshot_BlockIndex::new(size, zone) }
    }
}

impl FixedBlockSidetable_BlockData {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        Self { base: FixedSidetable_BlockData_BlockIndex::new(size, zone) }
    }
}

impl FixedBlockSidetable_const_Block_ptr {
    #[inline]
    pub unsafe fn new(size: usize, initial_value: *const Block, zone: *mut Zone) -> Self {
        Self { base: FixedSidetable_const_Block_ptr_BlockIndex::new(size, initial_value, zone) }
    }
}

impl FixedBlockSidetable_usize {
    #[inline]
    pub unsafe fn new(size: usize, initial_value: usize, zone: *mut Zone) -> Self {
        Self { base: FixedSidetable_usize_BlockIndex::new(size, initial_value, zone) }
    }
}

impl FixedBlockSidetable_Block_ptr {
    #[inline]
    pub unsafe fn new(size: usize, initial_value: *mut Block, zone: *mut Zone) -> Self {
        Self { base: FixedSidetable_Block_ptr_BlockIndex::new(size, initial_value, zone) }
    }
}

impl FixedBlockSidetable_ControlState {
    #[inline]
    pub unsafe fn new(size: usize, initial_value: ControlState, zone: *mut Zone) -> Self {
        Self { base: FixedSidetable_ControlState_BlockIndex::new(size, initial_value, zone) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingOpIndexSidetable_fb2c {
    pub base: GrowingSidetable_992a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingOpIndexSidetable_SourcePosition {
    pub base: GrowingSidetable_SourcePosition_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingOpIndexSidetable_BlockIndex {
    pub base: GrowingSidetable_BlockIndex_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingOpIndexSidetable_OpIndex {
    pub base: GrowingSidetable_OpIndex_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingOpIndexSidetable_Type {
    pub base: GrowingSidetable_Type_OpIndex,
}

impl GrowingOpIndexSidetable_Type {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        GrowingSidetable_Type_OpIndex::ctor(
            this as *mut GrowingSidetable_Type_OpIndex,
            p1 as *mut GrowingSidetable_Type_OpIndex,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        GrowingSidetable_Type_OpIndex::op_assign(
            this as *mut GrowingSidetable_Type_OpIndex,
            p1 as *mut GrowingSidetable_Type_OpIndex,
        );
        this
    }
}

impl GrowingOpIndexSidetable_fb2c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, graph: *const Graph) -> Self {
        let this = Self { base: GrowingSidetable_992a::new(zone) };
        this
    }
}

impl GrowingOpIndexSidetable_SourcePosition {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, graph: *const Graph) -> Self {
        let this = Self { base: GrowingSidetable_SourcePosition_OpIndex::new(zone) };
        this
    }
}

impl GrowingOpIndexSidetable_BlockIndex {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, graph: *const Graph) -> Self {
        let this = Self { base: GrowingSidetable_BlockIndex_OpIndex::new(zone) };
        this
    }
}

impl GrowingOpIndexSidetable_OpIndex {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, graph: *const Graph) -> Self {
        let this = Self { base: GrowingSidetable_OpIndex_OpIndex::new(zone) };
        this
    }
}

impl GrowingOpIndexSidetable_Type {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, graph: *const Graph) -> Self {
        let this = Self { base: GrowingSidetable_Type_OpIndex::new(zone) };
        this
    }

    #[inline]
    pub unsafe fn new_usize(size: usize, initial_value: *const Type, zone: *mut Zone, graph: *const Graph) -> Self {
        let this = Self { base: GrowingSidetable_Type_OpIndex::new_usize(size, initial_value, zone) };
        this
    }
}

impl GrowingOpIndexSidetable_fb2c {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut optional_SnapshotTableKey_Type_NoKeyData {
        GrowingSidetable_992a::op_index(this as *mut GrowingSidetable_992a, index)
    }
}

impl GrowingOpIndexSidetable_SourcePosition {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut SourcePosition {
        GrowingSidetable_SourcePosition_OpIndex::op_index(this as *mut GrowingSidetable_SourcePosition_OpIndex, index)
    }
}

impl GrowingOpIndexSidetable_BlockIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut BlockIndex {
        GrowingSidetable_BlockIndex_OpIndex::op_index(this as *mut GrowingSidetable_BlockIndex_OpIndex, index)
    }
}

impl GrowingOpIndexSidetable_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut OpIndex {
        GrowingSidetable_OpIndex_OpIndex::op_index(this as *mut GrowingSidetable_OpIndex_OpIndex, index)
    }
}

impl GrowingOpIndexSidetable_Type {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut Type {
        GrowingSidetable_Type_OpIndex::op_index(this as *mut GrowingSidetable_Type_OpIndex, index)
    }
}

impl GrowingOpIndexSidetable_SourcePosition {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: OpIndex) -> *const SourcePosition {
        GrowingSidetable_SourcePosition_OpIndex::op_index_const(
            this as *const GrowingSidetable_SourcePosition_OpIndex,
            index,
        )
    }
}

impl GrowingOpIndexSidetable_BlockIndex {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: OpIndex) -> *const BlockIndex {
        GrowingSidetable_BlockIndex_OpIndex::op_index_const(this as *const GrowingSidetable_BlockIndex_OpIndex, index)
    }
}

impl GrowingOpIndexSidetable_Type {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: OpIndex) -> *const Type {
        GrowingSidetable_Type_OpIndex::op_index_const(this as *const GrowingSidetable_Type_OpIndex, index)
    }
}

impl GrowingOpIndexSidetable_SourcePosition {
    #[inline]
    pub unsafe fn SwapData(this: *mut Self, other: *mut Self) {
        swap_ZoneVector_SourcePosition(&raw mut (*this).base.table_, &raw mut (*other).base.table_);
    }
}

impl GrowingOpIndexSidetable_BlockIndex {
    #[inline]
    pub unsafe fn SwapData(this: *mut Self, other: *mut Self) {
        swap_ZoneVector_BlockIndex(&raw mut (*this).base.table_, &raw mut (*other).base.table_);
    }
}

impl GrowingOpIndexSidetable_OpIndex {
    #[inline]
    pub unsafe fn SwapData(this: *mut Self, other: *mut Self) {
        swap_ZoneVector_OpIndex(&raw mut (*this).base.table_, &raw mut (*other).base.table_);
    }
}

impl GrowingOpIndexSidetable_Type {
    #[inline]
    pub unsafe fn SwapData(this: *mut Self, other: *mut Self) {
        swap_ZoneVector_Type(&raw mut (*this).base.table_, &raw mut (*other).base.table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedOpIndexSidetable_bool {
    pub base: FixedSidetable_bool_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedOpIndexSidetable_optional_Variable {
    pub base: FixedSidetable_optional_Variable_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedOpIndexSidetable_u8 {
    pub base: FixedSidetable_u8_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedOpIndexSidetable_LoadEliminationReplacement {
    pub base: FixedSidetable_9e1a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedOpIndexSidetable_OpIndex {
    pub base: FixedSidetable_OpIndex_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedOpIndexSidetable_Liveness {
    pub base: FixedSidetable_Liveness_OpIndex,
}

impl FixedOpIndexSidetable_Liveness {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        FixedSidetable_Liveness_OpIndex::ctor(
            this as *mut FixedSidetable_Liveness_OpIndex,
            p1 as *mut FixedSidetable_Liveness_OpIndex,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        FixedSidetable_Liveness_OpIndex::op_assign(
            this as *mut FixedSidetable_Liveness_OpIndex,
            p1 as *mut FixedSidetable_Liveness_OpIndex,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedOpIndexSidetable_OpState {
    pub base: FixedSidetable_OpState_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedOpIndexSidetable_SaturatedUint8 {
    pub base: FixedSidetable_SaturatedUint8_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedOpIndexSidetable_PerOperationUses {
    pub base: FixedSidetable_PerOperationUses_OpIndex,
}

impl FixedOpIndexSidetable_optional_Variable {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone, graph: *const Graph) -> Self {
        Self { base: FixedSidetable_optional_Variable_OpIndex::new(size, zone) }
    }
}

impl FixedOpIndexSidetable_u8 {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone, graph: *const Graph) -> Self {
        Self { base: FixedSidetable_u8_OpIndex::new(size, zone) }
    }
}

impl FixedOpIndexSidetable_LoadEliminationReplacement {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone, graph: *const Graph) -> Self {
        Self { base: FixedSidetable_9e1a::new(size, zone) }
    }
}

impl FixedOpIndexSidetable_OpIndex {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone, graph: *const Graph) -> Self {
        Self { base: FixedSidetable_OpIndex_OpIndex::new(size, zone) }
    }
}

impl FixedOpIndexSidetable_SaturatedUint8 {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone, graph: *const Graph) -> Self {
        Self { base: FixedSidetable_SaturatedUint8_OpIndex::new(size, zone) }
    }
}

impl FixedOpIndexSidetable_PerOperationUses {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone, graph: *const Graph) -> Self {
        Self { base: FixedSidetable_PerOperationUses_OpIndex::new(size, zone) }
    }
}

impl FixedOpIndexSidetable_bool {
    #[inline]
    pub unsafe fn new(size: usize, default_value: bool, zone: *mut Zone, graph: *const Graph) -> Self {
        Self { base: FixedSidetable_bool_OpIndex::new(size, default_value, zone) }
    }
}

impl FixedOpIndexSidetable_OpIndex {
    #[inline]
    pub unsafe fn new_OpIndex_ref(size: usize, default_value: OpIndex, zone: *mut Zone, graph: *const Graph) -> Self {
        Self { base: FixedSidetable_OpIndex_OpIndex::new_OpIndex_ref(size, default_value, zone) }
    }
}

impl FixedOpIndexSidetable_Liveness {
    #[inline]
    pub unsafe fn new(
        size: usize,
        default_value: OperationState_Liveness,
        zone: *mut Zone,
        graph: *const Graph,
    ) -> Self {
        Self { base: FixedSidetable_Liveness_OpIndex::new(size, default_value, zone) }
    }
}

impl FixedOpIndexSidetable_OpState {
    #[inline]
    pub unsafe fn new(
        size: usize,
        default_value: ReschedulingReducer_60b4_OpState,
        zone: *mut Zone,
        graph: *const Graph,
    ) -> Self {
        Self { base: FixedSidetable_OpState_OpIndex::new(size, default_value, zone) }
    }
}

impl FixedOpIndexSidetable_bool {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut bool {
        FixedSidetable_bool_OpIndex::op_index(this as *mut FixedSidetable_bool_OpIndex, index)
    }
}

impl FixedOpIndexSidetable_optional_Variable {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut __Cr_optional_Variable_574c0 {
        FixedSidetable_optional_Variable_OpIndex::op_index(this as *mut FixedSidetable_optional_Variable_OpIndex, index)
    }
}

impl FixedOpIndexSidetable_u8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut u8 {
        FixedSidetable_u8_OpIndex::op_index(this as *mut FixedSidetable_u8_OpIndex, index)
    }
}

impl FixedOpIndexSidetable_LoadEliminationReplacement {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut LoadEliminationReplacement {
        FixedSidetable_9e1a::op_index(this as *mut FixedSidetable_9e1a, index)
    }
}

impl FixedOpIndexSidetable_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut OpIndex {
        FixedSidetable_OpIndex_OpIndex::op_index(this as *mut FixedSidetable_OpIndex_OpIndex, index)
    }
}

impl FixedOpIndexSidetable_Liveness {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut OperationState_Liveness {
        FixedSidetable_Liveness_OpIndex::op_index(this as *mut FixedSidetable_Liveness_OpIndex, index)
    }
}

impl FixedOpIndexSidetable_OpState {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut ReschedulingReducer_60b4_OpState {
        FixedSidetable_OpState_OpIndex::op_index(this as *mut FixedSidetable_OpState_OpIndex, index)
    }
}

impl FixedOpIndexSidetable_SaturatedUint8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut SaturatedUint8 {
        FixedSidetable_SaturatedUint8_OpIndex::op_index(this as *mut FixedSidetable_SaturatedUint8_OpIndex, index)
    }
}

impl FixedOpIndexSidetable_PerOperationUses {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut UseMap_PerOperationUses {
        FixedSidetable_PerOperationUses_OpIndex::op_index(this as *mut FixedSidetable_PerOperationUses_OpIndex, index)
    }
}

impl FixedOpIndexSidetable_bool {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: OpIndex) -> *const bool {
        FixedSidetable_bool_OpIndex::op_index_const(this as *const FixedSidetable_bool_OpIndex, index)
    }
}

impl FixedOpIndexSidetable_optional_Variable {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: OpIndex) -> *const __Cr_optional_Variable_574c0 {
        FixedSidetable_optional_Variable_OpIndex::op_index_const(
            this as *const FixedSidetable_optional_Variable_OpIndex,
            index,
        )
    }
}

impl FixedOpIndexSidetable_PerOperationUses {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: OpIndex) -> *const UseMap_PerOperationUses {
        FixedSidetable_PerOperationUses_OpIndex::op_index_const(
            this as *const FixedSidetable_PerOperationUses_OpIndex,
            index,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseOpIndexSideTable_BlockIndex {
    pub data_: ZoneAbslFlatHashMap_OpIndex_5bef,
}

impl SparseOpIndexSideTable_BlockIndex {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { data_: ZoneAbslFlatHashMap_OpIndex_5bef::new(&raw mut (*p1).data_) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ZoneAbslFlatHashMap_OpIndex_5bef::op_assign(&raw mut (*this).data_, &raw mut (*p1).data_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneAbslFlatHashMap_OpIndex_5bef::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseOpIndexSideTable_Deduplicator_ptr {
    pub data_: ZoneAbslFlatHashMap_OpIndex_5579,
}

impl SparseOpIndexSideTable_Deduplicator_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneAbslFlatHashMap_OpIndex_5579::dtor(&raw mut (*this).data_); }
}

impl SparseOpIndexSideTable_BlockIndex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, graph: *const Graph) {
        ZoneAbslFlatHashMap_OpIndex_5bef::ctor(&raw mut (*this).data_, zone, 0);
    }
}

impl SparseOpIndexSideTable_Deduplicator_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, graph: *const Graph) {
        ZoneAbslFlatHashMap_OpIndex_5579::ctor(&raw mut (*this).data_, zone, 0);
    }
}

impl SparseOpIndexSideTable_BlockIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut BlockIndex {
        raw_hash_map_6d5e::op_index_OpIndex_aae0(&raw mut (*this).data_.base.base, &raw const index)
    }
}

impl SparseOpIndexSideTable_Deduplicator_ptr {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut *mut StringEscapeAnalysisReducer_6c3f_Deduplicator {
        raw_hash_map_3545::op_index_OpIndex_bbc3(&raw mut (*this).data_.base.base, &raw const index)
    }
}

impl SparseOpIndexSideTable_BlockIndex {
    #[inline]
    pub unsafe fn contains(this: *const Self, index: OpIndex, value: *mut *const BlockIndex) -> bool {
        let it = raw_hash_set_8f82::find_OpIndex_const(&raw const (*this).data_.base.base.base, &raw const index);
        if container_internal_op_ne_const_iterator_ref_const_iterator_ref_4cc20(
            &raw const it,
            &raw_hash_set_8f82::end_const(&raw const (*this).data_.base.base.base),
        ) {
            if !value.is_null() {
                *value = &raw const (*raw_hash_set_8f82_const_iterator::op_arrow(&raw const it)).second;
            }
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, index: OpIndex) {
        let it = raw_hash_set_8f82::find_OpIndex(&raw mut (*this).data_.base.base.base, &raw const index);
        if container_internal_op_ne_iterator_ref_iterator_ref_5b856(
            &raw const it,
            &raw_hash_set_8f82::end(&raw mut (*this).data_.base.base.base),
        ) {
            raw_hash_set_8f82::erase(&raw mut (*this).data_.base.base.base, it);
        }
    }
}
