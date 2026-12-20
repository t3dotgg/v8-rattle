// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/sidetable.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope::New;
use crate::lib::algorithm::fill;
use crate::lib::functional::equal_to;
use crate::lib::memory::{Construct_2, allocator_traits};
use crate::lib::optional::optional;
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::utility::{pair, piecewise_construct_t, swap_ref_6};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::OperationStateLiveness;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationAnalyzerSnapshot;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryAnalyzerBlockState;
use crate::src::compiler::turboshaft::operations::SaturatedUint8;
use crate::src::compiler::turboshaft::snapshot_table::{MaybeSnapshot, SnapshotTableKeyVariableData, SnapshotTableSnapshot};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducerDeduplicator;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationAnalyzerSnapshot;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{
    Resize, ZoneAbslFlatHashMap, ZoneAbslFlatHashMapBlockIndex,
    ZoneAbslFlatHashMapStringEscapeAnalysisReducerDeduplicator, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    FindOrPrepareInsertSmall, RawHashSetConstIteratorOpIndexBlockIndex, RawHashSetOpIndexPairZoneAllocatorBlockIndex,
    RawHashSetZoneAllocator, ToSlot, Value_2, ne_4, ne_const_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

/// This sidetable is a conceptually infinite mapping from Turboshaft operation
/// indices to values. It grows automatically and default-initializes the table
/// when accessed out-of-bounds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingSidetable<T, Key> {
    pub table: ZoneVector<T>,
    pub _of: std::marker::PhantomData<Key>,
}

pub type GrowingSidetableSnapshotTableSnapshot = GrowingSidetable<optional<SnapshotTableSnapshot<Type>>, BlockIndex>;

pub type GrowingSidetableMaybeSnapshot = GrowingSidetable<MaybeSnapshot<*const ValueNode>, BlockIndex>;

impl GrowingSidetable<Type, OpIndex> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        ZoneVector::<Type>::construct_move(&raw mut (*this).table, &raw mut (*p1).table);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        ZoneVector::<Type>::assign_move(&raw mut (*this).table, &raw mut (*p1).table);
        this
    }

    /// Reset by filling the table with the default value instead of shrinking to
    /// keep the memory for later phases.
    #[inline]
    pub unsafe fn reset_type(this: *mut Self) {
        {
            rt::local!(t, Type);
            fill::<*mut Type, Type>(
                ZoneVector::<Type>::begin(&raw mut (*this).table),
                ZoneVector::<Type>::end(&raw mut (*this).table),
                {
                    Type::construct(t);
                    t
                },
            );
        }
    }

    #[inline]
    pub unsafe fn with_size_type(size: usize, initial_value: *const Type, zone: *mut Zone) -> Self {
        Self { table: ZoneVector::<Type>::with_size_and_def(size, *initial_value, zone), _of: std::marker::PhantomData }
    }
}

impl<T: Copy> GrowingSidetable<T, BlockIndex> {
    #[inline]
    pub unsafe fn index(this: *mut Self, index: BlockIndex) -> *mut T
    where
        ZoneVector<T>: Resize,
    {
        let i = index.id() as usize;
        if i >= ZoneVector::<T>::size(&raw const (*this).table) {
            <ZoneVector<T> as Resize>::resize(&raw mut (*this).table, Self::next_size(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            <ZoneVector<T> as Resize>::resize(
                &raw mut (*this).table,
                ZoneVector::<T>::capacity(&raw const (*this).table),
            );
        }
        ZoneVector::<T>::index(&raw mut (*this).table, i)
    }
}

impl<T: Copy> GrowingSidetable<T, OpIndex> {
    #[inline]
    pub unsafe fn index_op_index(this: *mut Self, index: OpIndex) -> *mut T
    where
        ZoneVector<T>: Resize,
    {
        let i = index.id() as usize;
        if i >= ZoneVector::<T>::size(&raw const (*this).table) {
            <ZoneVector<T> as Resize>::resize(&raw mut (*this).table, Self::next_size(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            <ZoneVector<T> as Resize>::resize(
                &raw mut (*this).table,
                ZoneVector::<T>::capacity(&raw const (*this).table),
            );
        }
        ZoneVector::<T>::index(&raw mut (*this).table, i)
    }

    #[inline]
    pub unsafe fn index_op_index_2(this: *const Self, index: OpIndex) -> *const T
    where
        ZoneVector<T>: Resize,
    {
        let i = index.id() as usize;
        if i >= ZoneVector::<T>::size(&raw const (*(this as *mut Self)).table) {
            <ZoneVector<T> as Resize>::resize(&raw mut (*(this as *mut Self)).table, Self::next_size(this, i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            <ZoneVector<T> as Resize>::resize(
                &raw mut (*(this as *mut Self)).table,
                ZoneVector::<T>::capacity(&raw const (*(this as *mut Self)).table),
            );
        }
        ZoneVector::<T>::index(&raw mut (*(this as *mut Self)).table, i)
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self)
    where
        T: New,
    {
        fill::<*mut T, T>(
            ZoneVector::<T>::begin(&raw mut (*this).table),
            ZoneVector::<T>::end(&raw mut (*this).table),
            &<T as New>::new(),
        );
    }
}

impl GrowingSidetable<SourcePosition, OpIndex> {
    #[inline]
    pub unsafe fn reset_source_position(this: *mut Self) {
        fill::<*mut SourcePosition, SourcePosition>(
            ZoneVector::<SourcePosition>::begin(&raw mut (*this).table),
            ZoneVector::<SourcePosition>::end(&raw mut (*this).table),
            &SourcePosition::new(NO_SOURCE_POSITION, SourcePosition::NOT_INLINED),
        );
    }

    /// Returns `true` if the table never contained any values, even before
    /// `Reset()`.
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        ZoneVector::<SourcePosition>::empty(&raw const (*(this as *mut Self)).table)
    }
}

impl<T: Copy, Key: Copy> GrowingSidetable<T, Key> {
    /// Constructors are protected: use GrowingBlockSidetable or
    /// GrowingOpIndexSidetable instead.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { table: ZoneVector::<T>::new(zone), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn next_size(this: *const Self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

impl<T: Copy, U: Copy> GrowingSidetable<optional<SnapshotTableSnapshot<T, U>>, BlockIndex> {
    #[inline]
    pub unsafe fn with_size(
        size: usize,
        initial_value: optional<SnapshotTableSnapshot<T, U>>,
        zone: *mut Zone,
    ) -> Self {
        Self {
            table: ZoneVector::<optional<SnapshotTableSnapshot<T, U>>>::with_size_and_def(size, initial_value, zone),
            _of: std::marker::PhantomData,
        }
    }
}

/// A fixed-size sidetable mapping from `Key` to `T`.
/// Elements are default-initialized.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable<T, Key> {
    pub table: ZoneVector<T>,
    pub _of: std::marker::PhantomData<Key>,
}

pub type FixedSidetableLateLoadEliminationAnalyzerSnapshot =
    FixedSidetable<optional<LateLoadEliminationAnalyzerSnapshot>, BlockIndex>;

pub type FixedSidetableBlockState = FixedSidetable<optional<MemoryAnalyzerBlockState>, BlockIndex>;

pub type FixedSidetableVariable = FixedSidetable<optional<SnapshotTableKeyVariableData>, OpIndex>;

pub type FixedSidetableWasmLoadEliminationAnalyzerSnapshot =
    FixedSidetable<optional<WasmLoadEliminationAnalyzerSnapshot>, BlockIndex>;

impl FixedSidetable<OperationStateLiveness, OpIndex> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        ZoneVector::<OperationStateLiveness>::construct_move(&raw mut (*this).table, &raw mut (*p1).table);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        ZoneVector::<OperationStateLiveness>::assign_move(&raw mut (*this).table, &raw mut (*p1).table);
        this
    }
}

pub type FixedSidetableMaybeSnapshot = FixedSidetable<MaybeSnapshot<ValueType>, BlockIndex>;

impl<T: Copy> FixedSidetable<T, OpIndex> {
    #[inline]
    pub unsafe fn index_op_index(this: *mut Self, op: OpIndex) -> *mut T {
        ZoneVector::<T>::index(&raw mut (*this).table, op.id() as usize)
    }

    #[inline]
    pub unsafe fn index_const_op_index(this: *const Self, op: OpIndex) -> *const T {
        ZoneVector::<T>::index_const(&raw const (*this).table, op.id() as usize)
    }

    #[inline]
    pub unsafe fn with_default_value_2(size: usize, default_value: T, zone: *mut Zone) -> Self {
        Self { table: ZoneVector::<T>::with_size_and_def_2(size, default_value, zone), _of: std::marker::PhantomData }
    }
}

impl<T: Copy> FixedSidetable<T, BlockIndex> {
    #[inline]
    pub unsafe fn index(this: *mut Self, op: BlockIndex) -> *mut T {
        ZoneVector::<T>::index(&raw mut (*this).table, op.id() as usize)
    }

    #[inline]
    pub unsafe fn index_const(this: *const Self, op: BlockIndex) -> *const T {
        ZoneVector::<T>::index_const(&raw const (*this).table, op.id() as usize)
    }
}

impl<T: Copy, Key: Copy> FixedSidetable<T, Key> {
    /// Constructors are protected: use FixedBlockSidetable or
    /// FixedOpIndexSidetable instead.
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self
    where
        T: New,
    {
        Self { table: ZoneVector::<T>::with_size(size, zone), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_default_value(size: usize, default_value: T, zone: *mut Zone) -> Self {
        Self { table: ZoneVector::<T>::with_size_and_def(size, default_value, zone), _of: std::marker::PhantomData }
    }
}

impl FixedSidetable<u8, OpIndex> {
    #[inline]
    pub unsafe fn new_u8(size: usize, zone: *mut Zone) -> Self {
        Self { table: ZoneVector::<u8>::with_size_u8(size, zone), _of: std::marker::PhantomData }
    }
}

impl FixedSidetable<SaturatedUint8, OpIndex> {
    #[inline]
    pub unsafe fn new_saturated_uint8(size: usize, zone: *mut Zone) -> Self {
        Self {
            table: ZoneVector::<SaturatedUint8>::with_size_saturated_uint8(size, zone),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingBlockSidetable<T> {
    pub base: GrowingSidetable<T, BlockIndex>,
}

pub type GrowingBlockSidetableSnapshotTableSnapshot = GrowingBlockSidetable<optional<SnapshotTableSnapshot<Type>>>;

impl<T: Copy> GrowingBlockSidetable<T> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { base: GrowingSidetable::<T, BlockIndex>::new(zone) } }
}

impl<T: Copy, U: Copy> GrowingBlockSidetable<optional<SnapshotTableSnapshot<T, U>>> {
    #[inline]
    pub unsafe fn with_size(
        size: usize,
        initial_value: optional<SnapshotTableSnapshot<T, U>>,
        zone: *mut Zone,
    ) -> Self {
        Self {
            base: GrowingSidetable::<optional<SnapshotTableSnapshot<T, U>>, BlockIndex>::with_size(
                size,
                initial_value,
                zone,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedBlockSidetable<T> {
    pub base: FixedSidetable<T, BlockIndex>,
}

impl<T: Copy> FixedBlockSidetable<T> {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self
    where
        T: New,
    {
        Self { base: FixedSidetable::<T, BlockIndex>::new(size, zone) }
    }

    #[inline]
    pub unsafe fn with_initial_value(size: usize, initial_value: T, zone: *mut Zone) -> Self {
        Self { base: FixedSidetable::<T, BlockIndex>::with_default_value(size, initial_value, zone) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingOpIndexSidetable<T> {
    pub base: GrowingSidetable<T, OpIndex>,
}

impl GrowingOpIndexSidetable<Type> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        GrowingSidetable::<Type, OpIndex>::construct_move(
            this as *mut GrowingSidetable<Type, OpIndex>,
            p1 as *mut GrowingSidetable<Type, OpIndex>,
        );
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        GrowingSidetable::<Type, OpIndex>::assign_move(
            this as *mut GrowingSidetable<Type, OpIndex>,
            p1 as *mut GrowingSidetable<Type, OpIndex>,
        );
        this
    }

    #[inline]
    pub unsafe fn with_size(size: usize, initial_value: *const Type, zone: *mut Zone, graph: *const Graph) -> Self {
        let this = Self { base: GrowingSidetable::<Type, OpIndex>::with_size_type(size, initial_value, zone) };
        this
    }
}

impl<T: Copy> GrowingOpIndexSidetable<T> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, graph: *const Graph) -> Self {
        let this = Self { base: GrowingSidetable::<T, OpIndex>::new(zone) };
        this
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, index: OpIndex) -> *mut T
    where
        ZoneVector<T>: Resize,
    {
        GrowingSidetable::<T, OpIndex>::index_op_index(this as *mut GrowingSidetable<T, OpIndex>, index)
    }

    #[inline]
    pub unsafe fn index_const(this: *const Self, index: OpIndex) -> *const T
    where
        ZoneVector<T>: Resize,
    {
        GrowingSidetable::<T, OpIndex>::index_op_index_2(this as *const GrowingSidetable<T, OpIndex>, index)
    }

    #[inline]
    pub unsafe fn swap_data(this: *mut Self, other: *mut Self) {
        swap_ref_6::<ZoneVector<T>>(&raw mut (*this).base.table, &raw mut (*other).base.table);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedOpIndexSidetable<T> {
    pub base: FixedSidetable<T, OpIndex>,
}

impl FixedOpIndexSidetable<OperationStateLiveness> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        FixedSidetable::<OperationStateLiveness, OpIndex>::construct_move(
            this as *mut FixedSidetable<OperationStateLiveness, OpIndex>,
            p1 as *mut FixedSidetable<OperationStateLiveness, OpIndex>,
        );
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        FixedSidetable::<OperationStateLiveness, OpIndex>::assign_move(
            this as *mut FixedSidetable<OperationStateLiveness, OpIndex>,
            p1 as *mut FixedSidetable<OperationStateLiveness, OpIndex>,
        );
        this
    }
}

impl ConstructCopy<*mut FixedOpIndexSidetable<OperationStateLiveness>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for FixedOpIndexSidetable<OperationStateLiveness>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        FixedOpIndexSidetable::<OperationStateLiveness>::construct_move(this, p1)
    }
}

impl AssignMove<*mut FixedOpIndexSidetable<OperationStateLiveness>, (), ()>
    for FixedOpIndexSidetable<OperationStateLiveness>
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        FixedOpIndexSidetable::<OperationStateLiveness>::assign_move(this, p1)
    }
}

impl<T: Copy> FixedOpIndexSidetable<T> {
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone, graph: *const Graph) -> Self
    where
        T: New,
    {
        Self { base: FixedSidetable::<T, OpIndex>::new(size, zone) }
    }

    #[inline]
    pub unsafe fn with_default_value(size: usize, default_value: T, zone: *mut Zone, graph: *const Graph) -> Self {
        Self { base: FixedSidetable::<T, OpIndex>::with_default_value_2(size, default_value, zone) }
    }

    #[inline]
    pub unsafe fn with_default_value_2(size: usize, default_value: T, zone: *mut Zone, graph: *const Graph) -> Self {
        Self { base: FixedSidetable::<T, OpIndex>::with_default_value(size, default_value, zone) }
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, index: OpIndex) -> *mut T {
        FixedSidetable::<T, OpIndex>::index_op_index(this as *mut FixedSidetable<T, OpIndex>, index)
    }

    #[inline]
    pub unsafe fn index_const(this: *const Self, index: OpIndex) -> *const T {
        FixedSidetable::<T, OpIndex>::index_const_op_index(this as *const FixedSidetable<T, OpIndex>, index)
    }
}

impl FixedOpIndexSidetable<u8> {
    #[inline]
    pub unsafe fn new_u8(size: usize, zone: *mut Zone, graph: *const Graph) -> Self {
        Self { base: FixedSidetable::<u8, OpIndex>::new_u8(size, zone) }
    }
}

impl FixedOpIndexSidetable<SaturatedUint8> {
    #[inline]
    pub unsafe fn new_saturated_uint8(size: usize, zone: *mut Zone, graph: *const Graph) -> Self {
        Self { base: FixedSidetable::<SaturatedUint8, OpIndex>::new_saturated_uint8(size, zone) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseOpIndexSideTable<T> {
    pub data: ZoneAbslFlatHashMap<OpIndex, T, Hash<OpIndex>, equal_to<OpIndex>>,
    pub _of: std::marker::PhantomData<T>,
}

impl SparseOpIndexSideTable<BlockIndex> {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { data: ZoneAbslFlatHashMapBlockIndex::new_move(&raw mut (*p1).data), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        ZoneAbslFlatHashMapBlockIndex::assign_move(&raw mut (*this).data, &raw mut (*p1).data);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneAbslFlatHashMapBlockIndex::destroy_2(&raw mut (*this).data); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, graph: *const Graph) {
        ZoneAbslFlatHashMapBlockIndex::construct_2(&raw mut (*this).data, zone, 0);
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, index: OpIndex, value: *mut *const BlockIndex) -> bool {
        let it = RawHashSetOpIndexPairZoneAllocatorBlockIndex::find_const::<
            OpIndex,
            map_slot_type<OpIndex, BlockIndex>,
            FlatHashMapPolicyBase,
        >(&raw const (*this).data.base.base.base, &raw const index);
        if ne_const_iterator::<
            FlatHashMapPolicy<OpIndex, BlockIndex>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, BlockIndex>,
            map_slot_type<OpIndex, BlockIndex>,
        >(
            &raw const it,
            &RawHashSetOpIndexPairZoneAllocatorBlockIndex::end_const::<map_slot_type<OpIndex, BlockIndex>>(
                &raw const (*this).data.base.base.base,
            ),
        ) {
            if !value.is_null() {
                *value = &raw const (*RawHashSetConstIteratorOpIndexBlockIndex::arrow(&raw const it)).second;
            }
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, index: OpIndex) {
        let it = RawHashSetOpIndexPairZoneAllocatorBlockIndex::find::<
            OpIndex,
            map_slot_type<OpIndex, BlockIndex>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).data.base.base.base, &raw const index);
        if ne_4::<
            FlatHashMapPolicy<OpIndex, BlockIndex>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, BlockIndex>,
            map_slot_type<OpIndex, BlockIndex>,
        >(
            &raw const it,
            &RawHashSetOpIndexPairZoneAllocatorBlockIndex::end::<map_slot_type<OpIndex, BlockIndex>>(
                &raw mut (*this).data.base.base.base,
            ),
        ) {
            RawHashSetOpIndexPairZoneAllocatorBlockIndex::erase_raw_hash_set_iterator::<
                map_slot_type<OpIndex, BlockIndex>,
            >(&raw mut (*this).data.base.base.base, it);
        }
    }
}

impl SparseOpIndexSideTable<*mut StringEscapeAnalysisReducerDeduplicator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashMapStringEscapeAnalysisReducerDeduplicator::destroy(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, graph: *const Graph) {
        ZoneAbslFlatHashMapStringEscapeAnalysisReducerDeduplicator::construct(&raw mut (*this).data, zone, 0);
    }
}

impl modules_fuzztest::New<*mut SparseOpIndexSideTable<BlockIndex>, false, (), (), (), false>
    for SparseOpIndexSideTable<BlockIndex>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { SparseOpIndexSideTable::<BlockIndex>::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for SparseOpIndexSideTable<BlockIndex> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SparseOpIndexSideTable::<BlockIndex>::destroy(this) }
}

impl<T: Copy> SparseOpIndexSideTable<T> {
    #[inline]
    pub unsafe fn index(this: *mut Self, index: OpIndex) -> *mut T
    where
        RawHashSetZoneAllocator<
            FlatHashMapPolicy<OpIndex, T>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            ZoneAllocator<pair<OpIndex, T>>,
        >: FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, T>, ()> + ToSlot<map_slot_type<OpIndex, T>>,
        FlatHashMapPolicy<OpIndex, T>: Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>,
        allocator_traits<ZoneAllocator<pair<OpIndex, T>>>: Construct_2<
                *mut ZoneAllocator<pair<OpIndex, T>>,
                pair<OpIndex, T>,
                piecewise_construct_t,
                tuple<*const OpIndex>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*const OpIndex>,
                tuple_5,
            > + Construct_2<
                *mut ZoneAllocator<pair<OpIndex, T>>,
                pair<OpIndex, T>,
                piecewise_construct_t,
                tuple<*const OpIndex>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*const OpIndex>,
                tuple_5,
            >,
    {
        raw_hash_map::<FlatHashMapPolicy<OpIndex, T>, Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>::index_2(&raw mut (*this).data.base.base, &raw const index)
    }
}
