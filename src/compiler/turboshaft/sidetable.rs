// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/sidetable.h

use crate::lib::__algorithm::fill::__Cr_fill_T_T_T_57_ecb6f;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_SnapshotTableKey_Type_NoKeyData};
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_242e7;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::kNoSourcePosition;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::instruction_selection_phase::TurboshaftSpecialRPONumberer_BlockData;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationAnalyzer_Snapshot, LoadEliminationReplacement,
};
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryAnalyzer_BlockState;
use crate::src::compiler::turboshaft::operations::SaturatedUint8;
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTable_MaybeSnapshot, SnapshotTable_Snapshot, Variable};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f_Deduplicator;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::use_map::UseMap_PerOperationUses;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationAnalyzer_Snapshot;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap, ZoneAbslFlatHashMap_OpIndex_5579, ZoneAbslFlatHashMap_OpIndex_5bef, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{raw_hash_map_3545, raw_hash_map_6d5e};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5,
    container_internal_op_ne_iterator_ref_iterator_ref_258f9, raw_hash_set_8f82, raw_hash_set_8f82_const_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

/// This sidetable is a conceptually infinite mapping from Turboshaft operation
/// indices to values. It grows automatically and default-initializes the table
/// when accessed out-of-bounds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingSidetable<T, Key> {
    pub table_: ZoneVector<T>,
    pub _of: std::marker::PhantomData<Key>,
}

pub type GrowingSidetable_optional_Snapshot_BlockIndex =
    GrowingSidetable<__Cr_optional_15d95<SnapshotTable_Snapshot<Type>>, BlockIndex>;

pub type GrowingSidetable_MaybeSnapshot_BlockIndex =
    GrowingSidetable<SnapshotTable_MaybeSnapshot<*const ValueNode>, BlockIndex>;

impl GrowingSidetable<Type, OpIndex> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        ZoneVector::<Type>::internal_ctor_T_526a1(&raw mut (*this).table_, &raw mut (*p1).table_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ZoneVector::<Type>::internal_op_assign_T_d2e55(&raw mut (*this).table_, &raw mut (*p1).table_);
        this
    }

    #[inline]
    pub unsafe fn detail_op_index_OpIndex_ac026(this: *mut Self, index: OpIndex) -> *mut Type {
        let i = index.id() as usize;
        if i >= ZoneVector::<Type>::size(&raw const (*this).table_) {
            ZoneVector::<Type>::internal_resize_usize_3fb80(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector::<Type>::internal_resize_usize_3fb80(
                &raw mut (*this).table_,
                ZoneVector::<Type>::capacity(&raw const (*this).table_),
            );
        }
        ZoneVector::<Type>::op_index(&raw mut (*this).table_, i)
    }

    #[inline]
    pub unsafe fn detail_op_index_OpIndex_const_c2149(this: *const Self, index: OpIndex) -> *const Type {
        let i = index.id() as usize;
        if i >= ZoneVector::<Type>::size(&raw const (*(this as *mut Self)).table_) {
            ZoneVector::<Type>::internal_resize_usize_3fb80(
                &raw mut (*(this as *mut Self)).table_,
                Self::NextSize(this, i),
            );
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector::<Type>::internal_resize_usize_3fb80(
                &raw mut (*(this as *mut Self)).table_,
                ZoneVector::<Type>::capacity(&raw const (*(this as *mut Self)).table_),
            );
        }
        ZoneVector::<Type>::op_index(&raw mut (*(this as *mut Self)).table_, i)
    }

    /// Reset by filling the table with the default value instead of shrinking to
    /// keep the memory for later phases.
    #[inline]
    pub unsafe fn detail_Reset_51d97(this: *mut Self) {
        {
            rt::local!(t_1, Type);
            __Cr_fill_T_T_T_57_ecb6f::<Type>(
                ZoneVector::<Type>::begin(&raw mut (*this).table_),
                ZoneVector::<Type>::end(&raw mut (*this).table_),
                {
                    Type::ctor(t_1);
                    t_1
                },
            );
        }
    }

    #[inline]
    pub unsafe fn new_usize_Type_ref_Zone_ptr(size: usize, initial_value: *const Type, zone: *mut Zone) -> Self {
        Self {
            table_: ZoneVector::<Type>::internal_new_usize_T_Zone_ptr_9f577(size, *initial_value, zone),
            _of: std::marker::PhantomData,
        }
    }
}

impl GrowingSidetable<*const BasicBlock, BlockIndex> {
    #[inline]
    pub unsafe fn detail_op_index_BlockIndex_cf6fb(this: *mut Self, index: BlockIndex) -> *mut *const BasicBlock {
        let i = index.id() as usize;
        if i >= ZoneVector::<*const BasicBlock>::size(&raw const (*this).table_) {
            ZoneVector::<*const BasicBlock>::internal_resize_usize_edcb1(
                &raw mut (*this).table_,
                Self::NextSize(this, i),
            );
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector::<*const BasicBlock>::internal_resize_usize_edcb1(
                &raw mut (*this).table_,
                ZoneVector::<*const BasicBlock>::capacity(&raw const (*this).table_),
            );
        }
        ZoneVector::<*const BasicBlock>::op_index(&raw mut (*this).table_, i)
    }
}

impl GrowingSidetable<i32, BlockIndex> {
    #[inline]
    pub unsafe fn detail_op_index_BlockIndex_2ef94(this: *mut Self, index: BlockIndex) -> *mut i32 {
        let i = index.id() as usize;
        if i >= ZoneVector::<i32>::size(&raw const (*this).table_) {
            ZoneVector::<i32>::internal_resize_usize_1c5bd(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector::<i32>::internal_resize_usize_1c5bd(
                &raw mut (*this).table_,
                ZoneVector::<i32>::capacity(&raw const (*this).table_),
            );
        }
        ZoneVector::<i32>::op_index(&raw mut (*this).table_, i)
    }
}

impl<T: Copy, U: Copy> GrowingSidetable<__Cr_optional_15d95<SnapshotTable_Snapshot<T, U>>, BlockIndex> {
    #[inline]
    pub unsafe fn detail_op_index_BlockIndex_8a14b(
        this: *mut Self,
        index: BlockIndex,
    ) -> *mut __Cr_optional_15d95<SnapshotTable_Snapshot<T, U>> {
        let i = index.id() as usize;
        if i >= ZoneVector::<__Cr_optional_15d95<SnapshotTable_Snapshot<T, U>>>::size(&raw const (*this).table_) {
            ZoneVector::<__Cr_optional_15d95<SnapshotTable_Snapshot<T, U>>>::internal_resize_usize_2c14d(
                &raw mut (*this).table_,
                Self::NextSize(this, i),
            );
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector::<__Cr_optional_15d95<SnapshotTable_Snapshot<T, U>>>::internal_resize_usize_2c14d(
                &raw mut (*this).table_,
                ZoneVector::<__Cr_optional_15d95<SnapshotTable_Snapshot<T, U>>>::capacity(&raw const (*this).table_),
            );
        }
        ZoneVector::<__Cr_optional_15d95<SnapshotTable_Snapshot<T, U>>>::op_index(&raw mut (*this).table_, i)
    }

    #[inline]
    pub unsafe fn new_usize_optional_Snapshot_ref_Zone_ptr(
        size: usize,
        initial_value: __Cr_optional_15d95<SnapshotTable_Snapshot<T, U>>,
        zone: *mut Zone,
    ) -> Self {
        Self {
            table_:
                ZoneVector::<__Cr_optional_15d95<SnapshotTable_Snapshot<T, U>>>::internal_new_usize_T_Zone_ptr_9f577(
                    size,
                    initial_value,
                    zone,
                ),
            _of: std::marker::PhantomData,
        }
    }
}

impl GrowingSidetable<optional_SnapshotTableKey_Type_NoKeyData, OpIndex> {
    #[inline]
    pub unsafe fn detail_op_index_OpIndex_ca2b5(
        this: *mut Self,
        index: OpIndex,
    ) -> *mut optional_SnapshotTableKey_Type_NoKeyData {
        let i = index.id() as usize;
        if i >= ZoneVector::<optional_SnapshotTableKey_Type_NoKeyData>::size(&raw const (*this).table_) {
            ZoneVector::<optional_SnapshotTableKey_Type_NoKeyData>::internal_resize_usize_2c14d(
                &raw mut (*this).table_,
                Self::NextSize(this, i),
            );
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector::<optional_SnapshotTableKey_Type_NoKeyData>::internal_resize_usize_2c14d(
                &raw mut (*this).table_,
                ZoneVector::<optional_SnapshotTableKey_Type_NoKeyData>::capacity(&raw const (*this).table_),
            );
        }
        ZoneVector::<optional_SnapshotTableKey_Type_NoKeyData>::op_index(&raw mut (*this).table_, i)
    }
}

impl GrowingSidetable<SourcePosition, OpIndex> {
    #[inline]
    pub unsafe fn detail_op_index_OpIndex_8ce86(this: *mut Self, index: OpIndex) -> *mut SourcePosition {
        let i = index.id() as usize;
        if i >= ZoneVector::<SourcePosition>::size(&raw const (*this).table_) {
            ZoneVector::<SourcePosition>::internal_resize_usize_056fb(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector::<SourcePosition>::internal_resize_usize_056fb(
                &raw mut (*this).table_,
                ZoneVector::<SourcePosition>::capacity(&raw const (*this).table_),
            );
        }
        ZoneVector::<SourcePosition>::op_index(&raw mut (*this).table_, i)
    }

    #[inline]
    pub unsafe fn detail_op_index_OpIndex_const_7f06f(this: *const Self, index: OpIndex) -> *const SourcePosition {
        let i = index.id() as usize;
        if i >= ZoneVector::<SourcePosition>::size(&raw const (*(this as *mut Self)).table_) {
            ZoneVector::<SourcePosition>::internal_resize_usize_056fb(
                &raw mut (*(this as *mut Self)).table_,
                Self::NextSize(this, i),
            );
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector::<SourcePosition>::internal_resize_usize_056fb(
                &raw mut (*(this as *mut Self)).table_,
                ZoneVector::<SourcePosition>::capacity(&raw const (*(this as *mut Self)).table_),
            );
        }
        ZoneVector::<SourcePosition>::op_index(&raw mut (*(this as *mut Self)).table_, i)
    }

    #[inline]
    pub unsafe fn detail_Reset_9bd86(this: *mut Self) {
        __Cr_fill_T_T_T_57_ecb6f::<SourcePosition>(
            ZoneVector::<SourcePosition>::begin(&raw mut (*this).table_),
            ZoneVector::<SourcePosition>::end(&raw mut (*this).table_),
            &SourcePosition::new(kNoSourcePosition, SourcePosition::kNotInlined),
        );
    }

    /// Returns `true` if the table never contained any values, even before
    /// `Reset()`.
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        ZoneVector::<SourcePosition>::empty(&raw const (*(this as *mut Self)).table_)
    }
}

impl GrowingSidetable<BlockIndex, OpIndex> {
    #[inline]
    pub unsafe fn detail_op_index_OpIndex_4c77b(this: *mut Self, index: OpIndex) -> *mut BlockIndex {
        let i = index.id() as usize;
        if i >= ZoneVector::<BlockIndex>::size(&raw const (*this).table_) {
            ZoneVector::<BlockIndex>::internal_resize_usize_46dea(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector::<BlockIndex>::internal_resize_usize_46dea(
                &raw mut (*this).table_,
                ZoneVector::<BlockIndex>::capacity(&raw const (*this).table_),
            );
        }
        ZoneVector::<BlockIndex>::op_index(&raw mut (*this).table_, i)
    }

    #[inline]
    pub unsafe fn detail_op_index_OpIndex_const_4221c(this: *const Self, index: OpIndex) -> *const BlockIndex {
        let i = index.id() as usize;
        if i >= ZoneVector::<BlockIndex>::size(&raw const (*(this as *mut Self)).table_) {
            ZoneVector::<BlockIndex>::internal_resize_usize_46dea(
                &raw mut (*(this as *mut Self)).table_,
                Self::NextSize(this, i),
            );
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector::<BlockIndex>::internal_resize_usize_46dea(
                &raw mut (*(this as *mut Self)).table_,
                ZoneVector::<BlockIndex>::capacity(&raw const (*(this as *mut Self)).table_),
            );
        }
        ZoneVector::<BlockIndex>::op_index(&raw mut (*(this as *mut Self)).table_, i)
    }

    #[inline]
    pub unsafe fn detail_Reset_da08f(this: *mut Self) {
        __Cr_fill_T_T_T_57_ecb6f::<BlockIndex>(
            ZoneVector::<BlockIndex>::begin(&raw mut (*this).table_),
            ZoneVector::<BlockIndex>::end(&raw mut (*this).table_),
            &BlockIndex::new(),
        );
    }
}

impl GrowingSidetable<OpIndex, OpIndex> {
    #[inline]
    pub unsafe fn detail_op_index_OpIndex_30f1f(this: *mut Self, index: OpIndex) -> *mut OpIndex {
        let i = index.id() as usize;
        if i >= ZoneVector::<OpIndex>::size(&raw const (*this).table_) {
            ZoneVector::<OpIndex>::internal_resize_usize_cbf54(&raw mut (*this).table_, Self::NextSize(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector::<OpIndex>::internal_resize_usize_cbf54(
                &raw mut (*this).table_,
                ZoneVector::<OpIndex>::capacity(&raw const (*this).table_),
            );
        }
        ZoneVector::<OpIndex>::op_index(&raw mut (*this).table_, i)
    }

    #[inline]
    pub unsafe fn detail_Reset_40261(this: *mut Self) {
        __Cr_fill_T_T_T_57_ecb6f::<OpIndex>(
            ZoneVector::<OpIndex>::begin(&raw mut (*this).table_),
            ZoneVector::<OpIndex>::end(&raw mut (*this).table_),
            &OpIndex::new(),
        );
    }
}

impl GrowingSidetable_MaybeSnapshot_BlockIndex {
    #[inline]
    pub unsafe fn detail_op_index_BlockIndex_dad46(
        this: *mut Self,
        index: BlockIndex,
    ) -> *mut SnapshotTable_MaybeSnapshot<*const ValueNode> {
        let i = index.id() as usize;
        if i >= ZoneVector::<SnapshotTable_MaybeSnapshot<*const ValueNode>>::size(&raw const (*this).table_) {
            ZoneVector::<SnapshotTable_MaybeSnapshot<*const ValueNode>>::internal_resize_usize_7c709(
                &raw mut (*this).table_,
                Self::NextSize(this, i),
            );
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            ZoneVector::<SnapshotTable_MaybeSnapshot<*const ValueNode>>::internal_resize_usize_7c709(
                &raw mut (*this).table_,
                ZoneVector::<SnapshotTable_MaybeSnapshot<*const ValueNode>>::capacity(&raw const (*this).table_),
            );
        }
        ZoneVector::<SnapshotTable_MaybeSnapshot<*const ValueNode>>::op_index(&raw mut (*this).table_, i)
    }
}

impl<T: Copy, Key: Copy> GrowingSidetable<T, Key> {
    /// Constructors are protected: use GrowingBlockSidetable or
    /// GrowingOpIndexSidetable instead.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { table_: ZoneVector::<T>::new(zone), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn NextSize(this: *const Self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

/// A fixed-size sidetable mapping from `Key` to `T`.
/// Elements are default-initialized.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable<T, Key> {
    pub table_: ZoneVector<T>,
    pub _of: std::marker::PhantomData<Key>,
}

pub type detail_FixedSidetable_optional_Snapshot_BlockIndex_93324 =
    FixedSidetable<__Cr_optional_15d95<LateLoadEliminationAnalyzer_Snapshot>, BlockIndex>;

pub type FixedSidetable_optional_BlockState_BlockIndex =
    FixedSidetable<__Cr_optional_15d95<MemoryAnalyzer_BlockState>, BlockIndex>;

pub type FixedSidetable_optional_Variable_OpIndex = FixedSidetable<__Cr_optional_15d95<Variable>, OpIndex>;

pub type detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d =
    FixedSidetable<__Cr_optional_15d95<WasmLoadEliminationAnalyzer_Snapshot>, BlockIndex>;

impl FixedSidetable<u8, OpIndex> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        ZoneVector::<u8>::internal_ctor_T_526a1(&raw mut (*this).table_, &raw mut (*p1).table_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ZoneVector::<u8>::internal_op_assign_T_d2e55(&raw mut (*this).table_, &raw mut (*p1).table_);
        this
    }

    /// Constructors are protected: use FixedBlockSidetable or
    /// FixedOpIndexSidetable instead.
    #[inline]
    pub unsafe fn detail_new_usize_Zone_ptr_315ae(size: usize, zone: *mut Zone) -> Self {
        Self { table_: ZoneVector::<u8>::internal_new_usize_Zone_ptr_4a40c(size, zone), _of: std::marker::PhantomData }
    }
}

pub type FixedSidetable_MaybeSnapshot_BlockIndex = FixedSidetable<SnapshotTable_MaybeSnapshot<ValueType>, BlockIndex>;

impl<T: Copy> FixedSidetable<T, OpIndex> {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, op: OpIndex) -> *mut T {
        ZoneVector::<T>::op_index(&raw mut (*this).table_, op.id() as usize)
    }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, op: OpIndex) -> *const T {
        ZoneVector::<T>::op_index_const(&raw const (*this).table_, op.id() as usize)
    }

    #[inline]
    pub unsafe fn detail_new_usize_T_Zone_ptr_48005(size: usize, default_value: T, zone: *mut Zone) -> Self {
        Self {
            table_: ZoneVector::<T>::internal_new_usize_T_Zone_ptr_47b1f(size, default_value, zone),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> FixedSidetable<T, BlockIndex> {
    #[inline]
    pub unsafe fn op_index_BlockIndex(this: *mut Self, op: BlockIndex) -> *mut T {
        ZoneVector::<T>::op_index(&raw mut (*this).table_, op.id() as usize)
    }

    #[inline]
    pub unsafe fn op_index_BlockIndex_const(this: *const Self, op: BlockIndex) -> *const T {
        ZoneVector::<T>::op_index_const(&raw const (*this).table_, op.id() as usize)
    }
}

impl<T: Copy, Key: Copy> FixedSidetable<__Cr_optional_15d95<T>, Key> {
    #[inline]
    pub unsafe fn detail_new_usize_Zone_ptr_39597(size: usize, zone: *mut Zone) -> Self {
        Self {
            table_: ZoneVector::<__Cr_optional_15d95<T>>::internal_new_usize_Zone_ptr_6e65f(size, zone),
            _of: std::marker::PhantomData,
        }
    }
}

impl FixedSidetable<LoadEliminationReplacement, OpIndex> {
    #[inline]
    pub unsafe fn detail_new_usize_Zone_ptr_e3475(size: usize, zone: *mut Zone) -> Self {
        Self {
            table_: ZoneVector::<LoadEliminationReplacement>::internal_new_usize_Zone_ptr_ff422(size, zone),
            _of: std::marker::PhantomData,
        }
    }
}

impl FixedSidetable<OpIndex, OpIndex> {
    #[inline]
    pub unsafe fn detail_new_usize_Zone_ptr_9fe31(size: usize, zone: *mut Zone) -> Self {
        Self {
            table_: ZoneVector::<OpIndex>::internal_new_usize_Zone_ptr_6d6f8(size, zone),
            _of: std::marker::PhantomData,
        }
    }
}

impl FixedSidetable<SaturatedUint8, OpIndex> {
    #[inline]
    pub unsafe fn detail_new_usize_Zone_ptr_e9ea7(size: usize, zone: *mut Zone) -> Self {
        Self {
            table_: ZoneVector::<SaturatedUint8>::internal_new_usize_Zone_ptr_ba60f(size, zone),
            _of: std::marker::PhantomData,
        }
    }
}

impl FixedSidetable_MaybeSnapshot_BlockIndex {
    #[inline]
    pub unsafe fn detail_new_usize_Zone_ptr_b2fdf(size: usize, zone: *mut Zone) -> Self {
        Self {
            table_: ZoneVector::<SnapshotTable_MaybeSnapshot<ValueType>>::internal_new_usize_Zone_ptr_2ebf7(size, zone),
            _of: std::marker::PhantomData,
        }
    }
}

impl FixedSidetable<TurboshaftSpecialRPONumberer_BlockData, BlockIndex> {
    #[inline]
    pub unsafe fn detail_new_usize_Zone_ptr_eec67(size: usize, zone: *mut Zone) -> Self {
        Self {
            table_: ZoneVector::<TurboshaftSpecialRPONumberer_BlockData>::internal_new_usize_Zone_ptr_7dc34(size, zone),
            _of: std::marker::PhantomData,
        }
    }
}

impl FixedSidetable<UseMap_PerOperationUses, OpIndex> {
    #[inline]
    pub unsafe fn detail_new_usize_Zone_ptr_ffe73(size: usize, zone: *mut Zone) -> Self {
        Self {
            table_: ZoneVector::<UseMap_PerOperationUses>::internal_new_usize_Zone_ptr_b9530(size, zone),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, Key: Copy> FixedSidetable<T, Key> {
    #[inline]
    pub unsafe fn detail_new_usize_T_Zone_ptr_e8fab(size: usize, default_value: T, zone: *mut Zone) -> Self {
        Self {
            table_: ZoneVector::<T>::internal_new_usize_T_Zone_ptr_9f577(size, default_value, zone),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingBlockSidetable<T> {
    pub base: GrowingSidetable<T, BlockIndex>,
}

pub type GrowingBlockSidetable_optional_Snapshot =
    GrowingBlockSidetable<__Cr_optional_15d95<SnapshotTable_Snapshot<Type>>>;

impl<T: Copy> GrowingBlockSidetable<T> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { base: GrowingSidetable::<T, BlockIndex>::new(zone) } }
}

impl<T: Copy, U: Copy> GrowingBlockSidetable<__Cr_optional_15d95<SnapshotTable_Snapshot<T, U>>> {
    #[inline]
    pub unsafe fn new_usize(
        size: usize,
        initial_value: __Cr_optional_15d95<SnapshotTable_Snapshot<T, U>>,
        zone: *mut Zone,
    ) -> Self {
        Self { base: GrowingSidetable::<__Cr_optional_15d95<SnapshotTable_Snapshot<T, U>>, BlockIndex>::new_usize_optional_Snapshot_ref_Zone_ptr(size, initial_value, zone) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedBlockSidetable<T> {
    pub base: FixedSidetable<T, BlockIndex>,
}

impl<T: Copy> FixedBlockSidetable<__Cr_optional_15d95<T>> {
    #[inline]
    pub unsafe fn turboshaft_new_usize_Zone_ptr_b5543(size: usize, zone: *mut Zone) -> Self {
        Self { base: FixedSidetable::<__Cr_optional_15d95<T>, BlockIndex>::detail_new_usize_Zone_ptr_39597(size, zone) }
    }
}

impl FixedBlockSidetable<SnapshotTable_MaybeSnapshot<ValueType>> {
    #[inline]
    pub unsafe fn turboshaft_new_usize_Zone_ptr_15e38(size: usize, zone: *mut Zone) -> Self {
        Self { base: FixedSidetable_MaybeSnapshot_BlockIndex::detail_new_usize_Zone_ptr_b2fdf(size, zone) }
    }
}

impl FixedBlockSidetable<TurboshaftSpecialRPONumberer_BlockData> {
    #[inline]
    pub unsafe fn turboshaft_new_usize_Zone_ptr_b923c(size: usize, zone: *mut Zone) -> Self {
        Self {
            base: FixedSidetable::<TurboshaftSpecialRPONumberer_BlockData, BlockIndex>::detail_new_usize_Zone_ptr_eec67(
                size, zone,
            ),
        }
    }
}

impl<T: Copy> FixedBlockSidetable<T> {
    #[inline]
    pub unsafe fn new_T(size: usize, initial_value: T, zone: *mut Zone) -> Self {
        Self { base: FixedSidetable::<T, BlockIndex>::detail_new_usize_T_Zone_ptr_e8fab(size, initial_value, zone) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingOpIndexSidetable<T> {
    pub base: GrowingSidetable<T, OpIndex>,
}

impl GrowingOpIndexSidetable<Type> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        GrowingSidetable::<Type, OpIndex>::ctor(
            this as *mut GrowingSidetable<Type, OpIndex>,
            p1 as *mut GrowingSidetable<Type, OpIndex>,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        GrowingSidetable::<Type, OpIndex>::op_assign(
            this as *mut GrowingSidetable<Type, OpIndex>,
            p1 as *mut GrowingSidetable<Type, OpIndex>,
        );
        this
    }

    #[inline]
    pub unsafe fn new_usize(size: usize, initial_value: *const Type, zone: *mut Zone, graph: *const Graph) -> Self {
        let this =
            Self { base: GrowingSidetable::<Type, OpIndex>::new_usize_Type_ref_Zone_ptr(size, initial_value, zone) };
        this
    }

    #[inline]
    pub unsafe fn turboshaft_op_index_OpIndex_dd375(this: *mut Self, index: OpIndex) -> *mut Type {
        GrowingSidetable::<Type, OpIndex>::detail_op_index_OpIndex_ac026(
            this as *mut GrowingSidetable<Type, OpIndex>,
            index,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_op_index_OpIndex_const_d5513(this: *const Self, index: OpIndex) -> *const Type {
        GrowingSidetable::<Type, OpIndex>::detail_op_index_OpIndex_const_c2149(
            this as *const GrowingSidetable<Type, OpIndex>,
            index,
        )
    }
}

impl<T: Copy> GrowingOpIndexSidetable<T> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, graph: *const Graph) -> Self {
        let this = Self { base: GrowingSidetable::<T, OpIndex>::new(zone) };
        this
    }

    #[inline]
    pub unsafe fn SwapData(this: *mut Self, other: *mut Self) {
        __Cr_swap_T_T_41_242e7::<T>(&raw mut (*this).base.table_, &raw mut (*other).base.table_);
    }
}

impl GrowingOpIndexSidetable<optional_SnapshotTableKey_Type_NoKeyData> {
    #[inline]
    pub unsafe fn turboshaft_op_index_OpIndex_645f7(
        this: *mut Self,
        index: OpIndex,
    ) -> *mut optional_SnapshotTableKey_Type_NoKeyData {
        GrowingSidetable::<optional_SnapshotTableKey_Type_NoKeyData, OpIndex>::detail_op_index_OpIndex_ca2b5(
            this as *mut GrowingSidetable<optional_SnapshotTableKey_Type_NoKeyData, OpIndex>,
            index,
        )
    }
}

impl GrowingOpIndexSidetable<SourcePosition> {
    #[inline]
    pub unsafe fn turboshaft_op_index_OpIndex_1f0bc(this: *mut Self, index: OpIndex) -> *mut SourcePosition {
        GrowingSidetable::<SourcePosition, OpIndex>::detail_op_index_OpIndex_8ce86(
            this as *mut GrowingSidetable<SourcePosition, OpIndex>,
            index,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_op_index_OpIndex_const_67144(this: *const Self, index: OpIndex) -> *const SourcePosition {
        GrowingSidetable::<SourcePosition, OpIndex>::detail_op_index_OpIndex_const_7f06f(
            this as *const GrowingSidetable<SourcePosition, OpIndex>,
            index,
        )
    }
}

impl GrowingOpIndexSidetable<BlockIndex> {
    #[inline]
    pub unsafe fn turboshaft_op_index_OpIndex_c31f4(this: *mut Self, index: OpIndex) -> *mut BlockIndex {
        GrowingSidetable::<BlockIndex, OpIndex>::detail_op_index_OpIndex_4c77b(
            this as *mut GrowingSidetable<BlockIndex, OpIndex>,
            index,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_op_index_OpIndex_const_ed6d6(this: *const Self, index: OpIndex) -> *const BlockIndex {
        GrowingSidetable::<BlockIndex, OpIndex>::detail_op_index_OpIndex_const_4221c(
            this as *const GrowingSidetable<BlockIndex, OpIndex>,
            index,
        )
    }
}

impl GrowingOpIndexSidetable<OpIndex> {
    #[inline]
    pub unsafe fn turboshaft_op_index_OpIndex_579d8(this: *mut Self, index: OpIndex) -> *mut OpIndex {
        GrowingSidetable::<OpIndex, OpIndex>::detail_op_index_OpIndex_30f1f(
            this as *mut GrowingSidetable<OpIndex, OpIndex>,
            index,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedOpIndexSidetable<T> {
    pub base: FixedSidetable<T, OpIndex>,
}

impl FixedOpIndexSidetable<u8> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        FixedSidetable::<u8, OpIndex>::ctor(
            this as *mut FixedSidetable<u8, OpIndex>,
            p1 as *mut FixedSidetable<u8, OpIndex>,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        FixedSidetable::<u8, OpIndex>::op_assign(
            this as *mut FixedSidetable<u8, OpIndex>,
            p1 as *mut FixedSidetable<u8, OpIndex>,
        );
        this
    }

    #[inline]
    pub unsafe fn turboshaft_new_usize_Zone_ptr_Graph_ptr_53349(
        size: usize,
        zone: *mut Zone,
        graph: *const Graph,
    ) -> Self {
        Self { base: FixedSidetable::<u8, OpIndex>::detail_new_usize_Zone_ptr_315ae(size, zone) }
    }
}

impl FixedOpIndexSidetable<__Cr_optional_15d95<Variable>> {
    #[inline]
    pub unsafe fn turboshaft_new_usize_Zone_ptr_Graph_ptr_23678(
        size: usize,
        zone: *mut Zone,
        graph: *const Graph,
    ) -> Self {
        Self { base: FixedSidetable_optional_Variable_OpIndex::detail_new_usize_Zone_ptr_39597(size, zone) }
    }
}

impl FixedOpIndexSidetable<LoadEliminationReplacement> {
    #[inline]
    pub unsafe fn turboshaft_new_usize_Zone_ptr_Graph_ptr_0868d(
        size: usize,
        zone: *mut Zone,
        graph: *const Graph,
    ) -> Self {
        Self {
            base: FixedSidetable::<LoadEliminationReplacement, OpIndex>::detail_new_usize_Zone_ptr_e3475(size, zone),
        }
    }
}

impl FixedOpIndexSidetable<OpIndex> {
    #[inline]
    pub unsafe fn turboshaft_new_usize_Zone_ptr_Graph_ptr_28f35(
        size: usize,
        zone: *mut Zone,
        graph: *const Graph,
    ) -> Self {
        Self { base: FixedSidetable::<OpIndex, OpIndex>::detail_new_usize_Zone_ptr_9fe31(size, zone) }
    }
}

impl FixedOpIndexSidetable<SaturatedUint8> {
    #[inline]
    pub unsafe fn turboshaft_new_usize_Zone_ptr_Graph_ptr_d3faf(
        size: usize,
        zone: *mut Zone,
        graph: *const Graph,
    ) -> Self {
        Self { base: FixedSidetable::<SaturatedUint8, OpIndex>::detail_new_usize_Zone_ptr_e9ea7(size, zone) }
    }
}

impl FixedOpIndexSidetable<UseMap_PerOperationUses> {
    #[inline]
    pub unsafe fn turboshaft_new_usize_Zone_ptr_Graph_ptr_3f992(
        size: usize,
        zone: *mut Zone,
        graph: *const Graph,
    ) -> Self {
        Self { base: FixedSidetable::<UseMap_PerOperationUses, OpIndex>::detail_new_usize_Zone_ptr_ffe73(size, zone) }
    }
}

impl<T: Copy> FixedOpIndexSidetable<T> {
    #[inline]
    pub unsafe fn turboshaft_new_usize_T_Zone_ptr_Graph_ptr_50e0d(
        size: usize,
        default_value: T,
        zone: *mut Zone,
        graph: *const Graph,
    ) -> Self {
        Self { base: FixedSidetable::<T, OpIndex>::detail_new_usize_T_Zone_ptr_48005(size, default_value, zone) }
    }

    #[inline]
    pub unsafe fn turboshaft_new_usize_T_Zone_ptr_Graph_ptr_6cb33(
        size: usize,
        default_value: T,
        zone: *mut Zone,
        graph: *const Graph,
    ) -> Self {
        Self { base: FixedSidetable::<T, OpIndex>::detail_new_usize_T_Zone_ptr_e8fab(size, default_value, zone) }
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: OpIndex) -> *mut T {
        FixedSidetable::<T, OpIndex>::op_index(this as *mut FixedSidetable<T, OpIndex>, index)
    }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: OpIndex) -> *const T {
        FixedSidetable::<T, OpIndex>::op_index_const(this as *const FixedSidetable<T, OpIndex>, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseOpIndexSideTable<T> {
    pub data_: ZoneAbslFlatHashMap<OpIndex, T, Hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>,
    pub _of: std::marker::PhantomData<T>,
}

impl SparseOpIndexSideTable<BlockIndex> {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { data_: ZoneAbslFlatHashMap_OpIndex_5bef::new(&raw mut (*p1).data_), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ZoneAbslFlatHashMap_OpIndex_5bef::op_assign(&raw mut (*this).data_, &raw mut (*p1).data_);
        this
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_8d9b7(this: *mut Self) {
        ZoneAbslFlatHashMap_OpIndex_5bef::internal_dtor_7e014(&raw mut (*this).data_);
    }

    #[inline]
    pub unsafe fn turboshaft_ctor_Zone_ptr_Graph_ptr_26066(this: *mut Self, zone: *mut Zone, graph: *const Graph) {
        ZoneAbslFlatHashMap_OpIndex_5bef::internal_ctor_Zone_ptr_usize_02409(&raw mut (*this).data_, zone, 0);
    }

    #[inline]
    pub unsafe fn turboshaft_op_index_OpIndex_9b91a(this: *mut Self, index: OpIndex) -> *mut BlockIndex {
        raw_hash_map_6d5e::op_index_OpIndex_aae0(&raw mut (*this).data_.base.base, &raw const index)
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, index: OpIndex, value: *mut *const BlockIndex) -> bool {
        let it =
            raw_hash_set_8f82::find_OpIndex_ref_const_3522(&raw const (*this).data_.base.base.base, &raw const index);
        if container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5::<
            FlatHashMapPolicy<OpIndex, BlockIndex>,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair<OpIndex, BlockIndex>,
            map_slot_type<OpIndex, BlockIndex>,
        >(
            &raw const it,
            &raw_hash_set_8f82::end_const::<map_slot_type<OpIndex, BlockIndex>>(
                &raw const (*this).data_.base.base.base,
            ),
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
        let it = raw_hash_set_8f82::find_OpIndex_ref_3509(&raw mut (*this).data_.base.base.base, &raw const index);
        if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy<OpIndex, BlockIndex>,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair<OpIndex, BlockIndex>,
            map_slot_type<OpIndex, BlockIndex>,
        >(
            &raw const it,
            &raw_hash_set_8f82::end::<map_slot_type<OpIndex, BlockIndex>>(&raw mut (*this).data_.base.base.base),
        ) {
            raw_hash_set_8f82::erase::<map_slot_type<OpIndex, BlockIndex>>(&raw mut (*this).data_.base.base.base, it);
        }
    }
}

impl SparseOpIndexSideTable<*mut StringEscapeAnalysisReducer_6c3f_Deduplicator> {
    #[inline]
    pub unsafe fn turboshaft_dtor_f4172(this: *mut Self) {
        ZoneAbslFlatHashMap_OpIndex_5579::internal_dtor_eb45f(&raw mut (*this).data_);
    }

    #[inline]
    pub unsafe fn turboshaft_ctor_Zone_ptr_Graph_ptr_59df8(this: *mut Self, zone: *mut Zone, graph: *const Graph) {
        ZoneAbslFlatHashMap_OpIndex_5579::internal_ctor_Zone_ptr_usize_6cfa2(&raw mut (*this).data_, zone, 0);
    }

    #[inline]
    pub unsafe fn turboshaft_op_index_OpIndex_a8d00(
        this: *mut Self,
        index: OpIndex,
    ) -> *mut *mut StringEscapeAnalysisReducer_6c3f_Deduplicator {
        raw_hash_map_3545::op_index_OpIndex_bbc3(&raw mut (*this).data_.base.base, &raw const index)
    }
}
