// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/sidetable.h

use std::marker::PhantomData;
use crate::include::v8_maybe::New;
use crate::lib::algorithm::fill;
use crate::lib::functional::equal_to;
use crate::lib::optional::optional_3;
use crate::lib::utility::{pair, swap_mut_zone_vector};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::OperationStateLiveness;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTableKey, SnapshotTableSnapshot};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducerDeduplicator;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::maglev::maglev_kna_map;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMap, ZoneAbslFlatHashMapBlockIndex, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    FindOrPrepareInsertSmall, RawHashSetBlockIndex, RawHashSetIteratorZoneAllocator, ToSlot, Value_2, ne,
    ne_const_iterator, raw_hash_set,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::{Place as _, Ptr, Text as _};

/// This sidetable is a conceptually infinite mapping from Turboshaft operation
/// indices to values. It grows automatically and default-initializes the table
/// when accessed out-of-bounds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingSidetable<T, Key> {
    pub table: ZoneVector<T>,
    pub _of: PhantomData<Key>,
}

pub type GrowingSidetableSnapshotTableSnapshot =
    GrowingSidetable<optional_3<SnapshotTableSnapshot<OpIndex, VariableData>>, BlockIndex>;

pub type GrowingSidetableSnapshotTableSnapshot_2 =
    GrowingSidetable<optional_3<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>, BlockIndex>;

pub type GrowingSidetableType = GrowingSidetable<optional_3<SnapshotTableKey<Type, NoKeyData>>, OpIndex>;

impl GrowingSidetable<Type, OpIndex> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.table.construct_move(other.table.p()); }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.table.assign_move(other.table.p());
        self.p()
    }

    /// Reset by filling the table with the default value instead of shrinking to
    /// keep the memory for later phases.
    #[inline]
    pub unsafe fn reset_type(&self) {
        rt::local!(t, Type);
        fill(self.table.begin_mut(), self.table.end_mut(), {
            t.construct();
            t
        });
    }

    #[inline]
    pub unsafe fn with_size(size: usize, initial_value: Ptr<Type>, zone: Ptr<Zone>) -> Self {
        Self { table: ZoneVector::with_size_and_def(size, *initial_value, zone), _of: PhantomData }
    }
}

impl<T: Copy> GrowingSidetable<T, BlockIndex> {
    #[inline]
    pub unsafe fn index(&self, index: BlockIndex) -> Ptr<T>
    where
        ZoneVector<T>: Resize,
    {
        // DCHECK(index.valid());
        let i = index.id() as usize;
        if i >= self.table.size() {
            <ZoneVector<T> as Resize>::resize(&self.table, self.next_size(i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            <ZoneVector<T> as Resize>::resize(&self.table, self.table.capacity());
        }
        self.table.index_mut(i)
    }
}

impl<T: Copy> GrowingSidetable<T, OpIndex> {
    #[inline]
    pub unsafe fn index(&self, index: OpIndex) -> Ptr<T>
    where
        ZoneVector<T>: Resize,
    {
        // DCHECK(index.valid());
        let i = index.id() as usize;
        if i >= self.table.size() {
            <ZoneVector<T> as Resize>::resize(&self.table, self.next_size(i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            <ZoneVector<T> as Resize>::resize(&self.table, self.table.capacity());
        }
        self.table.index_mut(i)
    }

    #[inline]
    pub unsafe fn index_op_index(&self, index: OpIndex) -> Ptr<T>
    where
        ZoneVector<T>: Resize,
    {
        // DCHECK(index.valid());
        let i = index.id() as usize;
        if i >= self.table.size() {
            <ZoneVector<T> as Resize>::resize(&self.table, self.next_size(i));
            // Make sure we also get access to potential over-allocation by
            // `resize()`.
            <ZoneVector<T> as Resize>::resize(&self.table, self.table.capacity());
        }
        self.table.index_mut(i)
    }

    #[inline]
    pub unsafe fn reset(&self)
    where
        T: New,
    {
        fill(self.table.begin_mut(), self.table.end_mut(), Ptr::to(&mut <T as New>::new()));
    }
}

impl GrowingSidetable<SourcePosition, OpIndex> {
    #[inline]
    pub unsafe fn reset_source_position(&self) {
        fill(
            self.table.begin_mut(),
            self.table.end_mut(),
            Ptr::to(&mut SourcePosition::new(NO_SOURCE_POSITION, SourcePosition::NOT_INLINED)),
        );
    }

    /// Returns `true` if the table never contained any values, even before
    /// `Reset()`.
    #[inline]
    pub unsafe fn empty(&self) -> bool { self.table.empty() }
}

impl<T: Copy, Key: Copy> GrowingSidetable<T, Key> {
    /// Constructors are protected: use GrowingBlockSidetable or
    /// GrowingOpIndexSidetable instead.
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { table: ZoneVector::new(zone), _of: PhantomData } }

    #[inline]
    // DCHECK_GE(out_of_bounds_index, table.size());
    pub unsafe fn next_size(&self, out_of_bounds_index: usize) -> usize {
        out_of_bounds_index.wrapping_add(out_of_bounds_index / 2).wrapping_add(32)
    }
}

impl<T: Copy, U: Copy> GrowingSidetable<optional_3<SnapshotTableSnapshot<T, U>>, BlockIndex> {
    #[inline]
    pub unsafe fn with_size(
        size: usize,
        initial_value: optional_3<SnapshotTableSnapshot<T, U>>,
        zone: Ptr<Zone>,
    ) -> Self {
        Self { table: ZoneVector::with_size_and_def(size, initial_value, zone), _of: PhantomData }
    }
}

pub trait Resize: Sized {
    unsafe fn resize(&self, new_size: usize);
}

/// A fixed-size sidetable mapping from `Key` to `T`.
/// Elements are default-initialized.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSidetable<T, Key> {
    pub table: ZoneVector<T>,
    pub _of: PhantomData<Key>,
}

impl FixedSidetable<OperationStateLiveness, OpIndex> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.table.construct_move(other.table.p()); }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.table.assign_move(other.table.p());
        self.p()
    }
}

impl<T: Copy> FixedSidetable<T, OpIndex> {
    #[inline]
    // DCHECK_LT(op.id(), table.size());
    pub unsafe fn index_mut(&self, op: OpIndex) -> Ptr<T> { self.table.index_mut(op.id() as usize) }

    #[inline]
    // DCHECK_LT(op.id(), table.size());
    pub unsafe fn index(&self, op: OpIndex) -> Ptr<T> { self.table.index(op.id() as usize) }
}

impl<T: Copy> FixedSidetable<T, BlockIndex> {
    #[inline]
    // DCHECK_LT(op.id(), table.size());
    pub unsafe fn index_mut(&self, op: BlockIndex) -> Ptr<T> { self.table.index_mut(op.id() as usize) }

    #[inline]
    // DCHECK_LT(op.id(), table.size());
    pub unsafe fn index(&self, op: BlockIndex) -> Ptr<T> { self.table.index(op.id() as usize) }
}

impl<T: Copy, Key: Copy> FixedSidetable<T, Key> {
    /// Constructors are protected: use FixedBlockSidetable or
    /// FixedOpIndexSidetable instead.
    #[inline]
    pub unsafe fn new(size: usize, zone: Ptr<Zone>) -> Self
    where
        T: New,
    {
        Self { table: ZoneVector::<T>::with_size(size, zone), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_default_value(size: usize, default_value: T, zone: Ptr<Zone>) -> Self {
        Self { table: ZoneVector::with_size_and_def(size, default_value, zone), _of: PhantomData }
    }
}

impl FixedSidetable<u8, OpIndex> {
    #[inline]
    pub unsafe fn new_u8(size: usize, zone: Ptr<Zone>) -> Self {
        Self { table: ZoneVector::<u8>::with_size_u8(size, zone), _of: PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingBlockSidetable<T> {
    pub base: GrowingSidetable<T, BlockIndex>,
}

rt::derives!([T: Copy] GrowingBlockSidetable<T>, base: GrowingSidetable<T, BlockIndex>);

impl<T: Copy> GrowingBlockSidetable<T> {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { base: GrowingSidetable::new(zone) } }
}

impl<T: Copy, U: Copy> GrowingBlockSidetable<optional_3<SnapshotTableSnapshot<T, U>>> {
    #[inline]
    pub unsafe fn with_size(
        size: usize,
        initial_value: optional_3<SnapshotTableSnapshot<T, U>>,
        zone: Ptr<Zone>,
    ) -> Self {
        Self {
            base: GrowingSidetable::<optional_3<SnapshotTableSnapshot<T, U>>, BlockIndex>::with_size(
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

rt::derives!([T: Copy] FixedBlockSidetable<T>, base: FixedSidetable<T, BlockIndex>);

impl<T: Copy> FixedBlockSidetable<T> {
    #[inline]
    pub unsafe fn new(size: usize, zone: Ptr<Zone>) -> Self
    where
        T: New,
    {
        Self { base: FixedSidetable::<T, BlockIndex>::new(size, zone) }
    }

    #[inline]
    pub unsafe fn with_initial_value(size: usize, initial_value: T, zone: Ptr<Zone>) -> Self {
        Self { base: FixedSidetable::with_default_value(size, initial_value, zone) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingOpIndexSidetable<T> {
    pub base: GrowingSidetable<T, OpIndex>,
}

rt::derives!([T: Copy] GrowingOpIndexSidetable<T>, base: GrowingSidetable<T, OpIndex>);

impl GrowingOpIndexSidetable<Type> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        GrowingSidetable::<Type, OpIndex>::construct_move(self, other.cast());
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        GrowingSidetable::<Type, OpIndex>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn with_size(size: usize, initial_value: Ptr<Type>, zone: Ptr<Zone>, graph: Ptr<Graph>) -> Self {
        let this = Self { base: GrowingSidetable::<Type, OpIndex>::with_size(size, initial_value, zone) };
        this
    }
}

impl<T: Copy> GrowingOpIndexSidetable<T> {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, graph: Ptr<Graph>) -> Self {
        let this = Self { base: GrowingSidetable::new(zone) };
        this
    }

    #[inline]
    // DCHECK(OpIndexBelongsToTableGraph(graph, index));
    pub unsafe fn index_mut(&self, index: OpIndex) -> Ptr<T>
    where
        ZoneVector<T>: Resize,
    {
        GrowingSidetable::<T, OpIndex>::index(self, index)
    }

    #[inline]
    // DCHECK(OpIndexBelongsToTableGraph(graph, index));
    pub unsafe fn index(&self, index: OpIndex) -> Ptr<T>
    where
        ZoneVector<T>: Resize,
    {
        GrowingSidetable::<T, OpIndex>::index_op_index(self, index)
    }

    #[inline]
    pub unsafe fn swap_data(&self, other: Ptr<Self>) { swap_mut_zone_vector(self.table.p(), other.table.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedOpIndexSidetable<T> {
    pub base: FixedSidetable<T, OpIndex>,
}

rt::derives!([T: Copy] FixedOpIndexSidetable<T>, base: FixedSidetable<T, OpIndex>);

impl FixedOpIndexSidetable<OperationStateLiveness> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        FixedSidetable::<OperationStateLiveness, OpIndex>::construct_move(self, other.cast());
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        FixedSidetable::<OperationStateLiveness, OpIndex>::assign_move(self, other.cast());
        self.p()
    }
}

impl<T: Copy> FixedOpIndexSidetable<T> {
    #[inline]
    pub unsafe fn new(size: usize, zone: Ptr<Zone>, graph: Ptr<Graph>) -> Self
    where
        T: New,
    {
        Self { base: FixedSidetable::<T, OpIndex>::new(size, zone) }
    }

    #[inline]
    pub unsafe fn with_default_value(size: usize, default_value: T, zone: Ptr<Zone>, graph: Ptr<Graph>) -> Self {
        Self { base: FixedSidetable::with_default_value(size, default_value, zone) }
    }

    #[inline]
    // DCHECK(OpIndexBelongsToTableGraph(graph, index));
    pub unsafe fn index_mut(&self, index: OpIndex) -> Ptr<T> { FixedSidetable::<T, OpIndex>::index_mut(self, index) }

    #[inline]
    // DCHECK(OpIndexBelongsToTableGraph(graph, index));
    pub unsafe fn index(&self, index: OpIndex) -> Ptr<T> { FixedSidetable::<T, OpIndex>::index(self, index) }
}

impl FixedOpIndexSidetable<u8> {
    #[inline]
    pub unsafe fn new_u8(size: usize, zone: Ptr<Zone>, graph: Ptr<Graph>) -> Self {
        Self { base: FixedSidetable::<u8, OpIndex>::new_u8(size, zone) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseOpIndexSideTable<T> {
    pub data: ZoneAbslFlatHashMap<OpIndex, T, Hash<OpIndex>, equal_to<OpIndex>>,
    pub _of: PhantomData<T>,
}

impl SparseOpIndexSideTable<BlockIndex> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { data: ZoneAbslFlatHashMapBlockIndex::new_move(other.data.p()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.data.assign_move(other.data.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.data.destroy_2(); }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, graph: Ptr<Graph>) { self.data.construct_zone(zone, 0); }

    #[inline]
    pub unsafe fn contains(&self, index: OpIndex, value: Ptr<Ptr<BlockIndex>>) -> bool {
        // DCHECK(OpIndexBelongsToTableGraph(graph, index));
        let it = RawHashSetBlockIndex::find::<OpIndex, map_slot_type<OpIndex, BlockIndex>>(&self.data, index.p());
        if ne_const_iterator(
            it.p(),
            Ptr::to(&mut RawHashSetBlockIndex::end::<map_slot_type<OpIndex, BlockIndex>>(&self.data)),
        ) {
            if !value.is_null() {
                *value.m() = it.arrow().second.p();
            }
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn remove(&self, index: OpIndex) {
        // DCHECK(OpIndexBelongsToTableGraph(graph, index));
        let it =
            RawHashSetBlockIndex::find_mut::<OpIndex, map_slot_type<OpIndex, BlockIndex>, ()>(&self.data, index.p());
        if ne(it.p(), Ptr::to(&mut RawHashSetBlockIndex::end_mut::<map_slot_type<OpIndex, BlockIndex>>(&self.data))) {
            RawHashSetBlockIndex::erase_raw_hash_set_iterator::<map_slot_type<OpIndex, BlockIndex>>(&self.data, it);
        }
    }
}

impl SparseOpIndexSideTable<Ptr<StringEscapeAnalysisReducerDeduplicator>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.data.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, graph: Ptr<Graph>) { self.data.construct(zone, 0); }
}

impl<T: Copy> SparseOpIndexSideTable<T> {
    #[inline]
    // DCHECK(OpIndexBelongsToTableGraph(graph, index));
    pub unsafe fn index(&self, index: OpIndex) -> Ptr<T>
    where
        raw_hash_set<FlatHashMapPolicy<OpIndex, T>, Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>:
            FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, T>> + ToSlot<map_slot_type<OpIndex, T>>,
        FlatHashMapPolicy<OpIndex, T>: Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>,
        pair<OpIndex, T>: maglev_kna_map::New<OpIndex, Ptr<OpIndex>> + maglev_kna_map::New<OpIndex, Ptr<OpIndex>>,
    {
        self.data.index_flat_hash_map_policy::<OpIndex, T, OpIndex, RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<OpIndex, T>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            ZoneAllocator<pair<OpIndex, T>>,
            map_slot_type<OpIndex, T>,
        >>(index.p())
    }
}
