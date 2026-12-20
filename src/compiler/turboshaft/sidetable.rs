// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/sidetable.h

use crate::include::v8_maybe::{Destroy, New, NewWithZone};
use crate::lib::algorithm::fill;
use crate::lib::functional::equal_to;
use crate::lib::optional::{AssignMoveOperationStateLiveness, optional};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::utility::{pair, swap_mut_2};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::OperationStateLiveness;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::{SaturatedUint8, VariableData};
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTableKey, SnapshotTableSnapshot};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducerDeduplicator;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap, ZoneAbslFlatHashMapBlockIndex, ZoneAbslFlatHashMapStringEscapeAnalysisReducerDeduplicator,
    ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{EmplaceAt, raw_hash_map};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    FindOrPrepareInsertSmall, RawHashSetBlockIndex, RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex,
    RawHashSetIteratorZoneAllocator, ToSlot, Value_2, ne_2, ne_const_iterator, raw_hash_set,
    raw_hash_set_const_iterator,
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

pub type GrowingSidetableSnapshotTableSnapshot =
    GrowingSidetable<optional<SnapshotTableSnapshot<OpIndex, VariableData>>, BlockIndex>;

pub type GrowingSidetableSnapshotTableSnapshot_2 =
    GrowingSidetable<optional<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>, BlockIndex>;

pub type GrowingSidetableType = GrowingSidetable<optional<SnapshotTableKey<Type, NoKeyData>>, OpIndex>;

impl GrowingSidetable<Type, OpIndex> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        ZoneVector::<Type>::construct_move(&raw mut (*this).table, &raw mut (*other).table);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        ZoneVector::<Type>::assign_move(&raw mut (*this).table, &raw mut (*other).table);
        this
    }

    /// Reset by filling the table with the default value instead of shrinking to
    /// keep the memory for later phases.
    #[inline]
    pub unsafe fn reset_type(this: *mut Self) {
        {
            rt::local!(t, Type);
            fill::<*mut Type, Type>(
                ZoneVector::<Type>::begin_mut(&raw mut (*this).table),
                ZoneVector::<Type>::end_mut(&raw mut (*this).table),
                {
                    Type::construct(t);
                    t
                },
            );
        }
    }

    #[inline]
    pub unsafe fn with_size(size: usize, initial_value: *const Type, zone: *mut Zone) -> Self {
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
        ZoneVector::<T>::index_mut(&raw mut (*this).table, i)
    }
}

impl<T: Copy> GrowingSidetable<T, OpIndex> {
    #[inline]
    pub unsafe fn index(this: *mut Self, index: OpIndex) -> *mut T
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
        ZoneVector::<T>::index_mut(&raw mut (*this).table, i)
    }

    #[inline]
    pub unsafe fn index_op_index(this: *const Self, index: OpIndex) -> *const T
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
        ZoneVector::<T>::index_mut(&raw mut (*(this as *mut Self)).table, i)
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self)
    where
        T: New,
    {
        fill::<*mut T, T>(
            ZoneVector::<T>::begin_mut(&raw mut (*this).table),
            ZoneVector::<T>::end_mut(&raw mut (*this).table),
            &<T as New>::new(),
        );
    }
}

impl GrowingSidetable<SourcePosition, OpIndex> {
    #[inline]
    pub unsafe fn reset_source_position(this: *mut Self) {
        fill::<*mut SourcePosition, SourcePosition>(
            ZoneVector::<SourcePosition>::begin_mut(&raw mut (*this).table),
            ZoneVector::<SourcePosition>::end_mut(&raw mut (*this).table),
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

pub trait Resize: Sized {
    unsafe fn resize(this: *mut Self, new_size: usize);
}

/// A fixed-size sidetable mapping from `Key` to `T`.
/// Elements are default-initialized.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable<T, Key> {
    pub table: ZoneVector<T>,
    pub _of: std::marker::PhantomData<Key>,
}

impl FixedSidetable<OperationStateLiveness, OpIndex> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        ZoneVector::<OperationStateLiveness>::construct_move(&raw mut (*this).table, &raw mut (*other).table);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        ZoneVector::<OperationStateLiveness>::assign_move(&raw mut (*this).table, &raw mut (*other).table);
        this
    }
}

impl<T: Copy> FixedSidetable<T, OpIndex> {
    #[inline]
    pub unsafe fn index_mut(this: *mut Self, op: OpIndex) -> *mut T {
        ZoneVector::<T>::index_mut(&raw mut (*this).table, op.id() as usize)
    }

    #[inline]
    pub unsafe fn index(this: *const Self, op: OpIndex) -> *const T {
        ZoneVector::<T>::index(&raw const (*this).table, op.id() as usize)
    }

    #[inline]
    pub unsafe fn with_default_value_2(size: usize, default_value: T, zone: *mut Zone) -> Self {
        Self { table: ZoneVector::<T>::with_size_and_def_2(size, default_value, zone), _of: std::marker::PhantomData }
    }
}

impl<T: Copy> FixedSidetable<T, BlockIndex> {
    #[inline]
    pub unsafe fn index_mut(this: *mut Self, op: BlockIndex) -> *mut T {
        ZoneVector::<T>::index_mut(&raw mut (*this).table, op.id() as usize)
    }

    #[inline]
    pub unsafe fn index(this: *const Self, op: BlockIndex) -> *const T {
        ZoneVector::<T>::index(&raw const (*this).table, op.id() as usize)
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
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        GrowingSidetable::<Type, OpIndex>::construct_move(
            this as *mut GrowingSidetable<Type, OpIndex>,
            other as *mut GrowingSidetable<Type, OpIndex>,
        );
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        GrowingSidetable::<Type, OpIndex>::assign_move(
            this as *mut GrowingSidetable<Type, OpIndex>,
            other as *mut GrowingSidetable<Type, OpIndex>,
        );
        this
    }

    #[inline]
    pub unsafe fn with_size(size: usize, initial_value: *const Type, zone: *mut Zone, graph: *const Graph) -> Self {
        let this = Self { base: GrowingSidetable::<Type, OpIndex>::with_size(size, initial_value, zone) };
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
    pub unsafe fn index_mut(this: *mut Self, index: OpIndex) -> *mut T
    where
        ZoneVector<T>: Resize,
    {
        GrowingSidetable::<T, OpIndex>::index(this as *mut GrowingSidetable<T, OpIndex>, index)
    }

    #[inline]
    pub unsafe fn index(this: *const Self, index: OpIndex) -> *const T
    where
        ZoneVector<T>: Resize,
    {
        GrowingSidetable::<T, OpIndex>::index_op_index(this as *const GrowingSidetable<T, OpIndex>, index)
    }

    #[inline]
    pub unsafe fn swap_data(this: *mut Self, other: *mut Self) {
        swap_mut_2::<ZoneVector<T>>(&raw mut (*this).base.table, &raw mut (*other).base.table);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedOpIndexSidetable<T> {
    pub base: FixedSidetable<T, OpIndex>,
}

impl FixedOpIndexSidetable<OperationStateLiveness> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        FixedSidetable::<OperationStateLiveness, OpIndex>::construct_move(
            this as *mut FixedSidetable<OperationStateLiveness, OpIndex>,
            other as *mut FixedSidetable<OperationStateLiveness, OpIndex>,
        );
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        FixedSidetable::<OperationStateLiveness, OpIndex>::assign_move(
            this as *mut FixedSidetable<OperationStateLiveness, OpIndex>,
            other as *mut FixedSidetable<OperationStateLiveness, OpIndex>,
        );
        this
    }
}

rt::forward!(FixedOpIndexSidetable<OperationStateLiveness> as ConstructMove<*mut FixedOpIndexSidetable<OperationStateLiveness>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = FixedOpIndexSidetable::<OperationStateLiveness>::construct_move);
rt::forward!(FixedOpIndexSidetable<OperationStateLiveness> as AssignMoveOperationStateLiveness: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = FixedOpIndexSidetable::<OperationStateLiveness>::assign_move);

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
    pub unsafe fn index_mut(this: *mut Self, index: OpIndex) -> *mut T {
        FixedSidetable::<T, OpIndex>::index_mut(this as *mut FixedSidetable<T, OpIndex>, index)
    }

    #[inline]
    pub unsafe fn index(this: *const Self, index: OpIndex) -> *const T {
        FixedSidetable::<T, OpIndex>::index(this as *const FixedSidetable<T, OpIndex>, index)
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
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { data: ZoneAbslFlatHashMapBlockIndex::new_move(&raw mut (*other).data), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        ZoneAbslFlatHashMapBlockIndex::assign_move(&raw mut (*this).data, &raw mut (*other).data);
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
        let it = RawHashSetBlockIndex::find::<OpIndex, map_slot_type<OpIndex, BlockIndex>, FlatHashMapPolicyBase>(
            &raw const (*this).data.base.base.base,
            &raw const index,
        );
        if ne_const_iterator::<RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex>(
            &raw const it,
            &RawHashSetBlockIndex::end::<map_slot_type<OpIndex, BlockIndex>>(&raw const (*this).data.base.base.base),
        ) {
            if !value.is_null() {
                *value = &raw const (*raw_hash_set_const_iterator::<
                    RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex,
                >::arrow::<OpIndex, BlockIndex>(&raw const it))
                .second;
            }
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, index: OpIndex) {
        let it = RawHashSetBlockIndex::find_mut::<OpIndex, map_slot_type<OpIndex, BlockIndex>, FlatHashMapPolicyBase>(
            &raw mut (*this).data.base.base.base,
            &raw const index,
        );
        if ne_2::<
            FlatHashMapPolicy<OpIndex, BlockIndex>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, BlockIndex>,
            map_slot_type<OpIndex, BlockIndex>,
        >(
            &raw const it,
            &RawHashSetBlockIndex::end_mut::<map_slot_type<OpIndex, BlockIndex>>(&raw mut (*this).data.base.base.base),
        ) {
            RawHashSetBlockIndex::erase_raw_hash_set_iterator::<map_slot_type<OpIndex, BlockIndex>>(
                &raw mut (*this).data.base.base.base,
                it,
            );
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

rt::forward!(SparseOpIndexSideTable<BlockIndex> as NewWithZone<*mut SparseOpIndexSideTable<BlockIndex>, (), false, (), (), false>: new(other: *mut Self) -> Self = SparseOpIndexSideTable::<BlockIndex>::new_move);
rt::forward!(SparseOpIndexSideTable<BlockIndex> as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = SparseOpIndexSideTable::<BlockIndex>::destroy);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> SparseOpIndexSideTable<T> {
    #[inline]
    pub unsafe fn index(this: *mut Self, index: OpIndex) -> *mut T
    where
        raw_hash_set<FlatHashMapPolicy<OpIndex, T>, Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>:
            FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, T>, ()>
                + ToSlot<map_slot_type<OpIndex, T>>
                + EmplaceAt<OpIndex, T, tuple_1<*const OpIndex>, tuple_0>,
        FlatHashMapPolicy<OpIndex, T>: Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>,
    {
        raw_hash_map::<
            raw_hash_set<
                FlatHashMapPolicy<OpIndex, T>,
                Hash<OpIndex>,
                equal_to<OpIndex>,
                ZoneAllocator<pair<OpIndex, T>>,
            >,
        >::index_flat_hash_map_policy::<
            OpIndex,
            T,
            RawHashSetIteratorZoneAllocator<
                FlatHashMapPolicy<OpIndex, T>,
                Hash<OpIndex>,
                equal_to<OpIndex>,
                ZoneAllocator<pair<OpIndex, T>>,
                map_slot_type<OpIndex, T>,
            >,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).data.base.base, &raw const index)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/sidetable.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
