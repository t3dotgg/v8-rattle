// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/store-store-elimination-reducer-inl.h

use crate::lib::algorithm::max_element;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::set::SetOpIndexZoneAllocator;
use crate::lib::utility::pair;
use crate::src::base::intrusive_set::IntrusiveSetIndex;
use crate::src::base::macros::make_uint64;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::template_meta_programming::list::List1WasmJSLoweringReducer;
use crate::src::base::vector::{Vector, vector_of, vector_of_initializer_list};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerMaglevAssertTypesReducer, AssemblerOpInterfaceMaglevAssertTypesReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::operations::{
    ConstantOp, ConstantOpKind, LoadOp, LoadOpKind, OPERATION_T_OPCODE, Opcode, StoreOp, should_skip_operation,
    successor_blocks,
};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::sidetable::GrowingBlockSidetable;
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, SnapshotTableKeyStoreObservability, SnapshotTableSnapshot,
    SnapshotTableStoreObservability,
};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMapStoreObservability, ZoneIntrusiveSet, ZoneMap, ZoneSetOpIndex, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBase;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{RawHashSetStoreObservability, ne};
use rt::{Place as _, Ptr, Text as _};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoreObservability {
    Unobservable = 0,
    GCObservable = 1,
    Observable = 2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeRedundantStoresKeyData {
    pub base: OpIndex,
    pub offset: i32,
    pub size: u8,
    pub active_keys_index: IntrusiveSetIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeRedundantStoresTable {
    pub base: ChangeTrackingSnapshotTable<MaybeRedundantStoresTable, StoreObservability, MaybeRedundantStoresKeyData>,
    pub graph: Ptr<Graph>,
    pub block_to_snapshot_mapping:
        GrowingBlockSidetable<optional_3<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>>,
    pub key_mapping: ZoneAbslFlatHashMapStoreObservability,
    /// In `active_keys`, we track the keys of all stores that arge gc-observable
    /// or unobservable. Keys that are mapped to the default value (observable) are
    /// removed from the `active_keys`.
    pub active_keys: ZoneIntrusiveSet<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>,
    pub current_block: Ptr<Block>,
    /// {successor_snapshots} and {temp_key_vector} are used as temporary vectors
    /// inside functions. We store them as members to avoid reallocation.
    pub successor_snapshots: ZoneVector<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>,
}

rt::derives!(MaybeRedundantStoresTable, base: ChangeTrackingSnapshotTable<MaybeRedundantStoresTable, StoreObservability, MaybeRedundantStoresKeyData>);

impl MaybeRedundantStoresTable {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.key_mapping.destroy();
        ChangeTrackingSnapshotTable::<Self, StoreObservability, MaybeRedundantStoresKeyData>::destroy::<12, 12>(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetActiveKeysIndex {
    pub _empty: u8,
}

impl GetActiveKeysIndex {
    #[inline]
    pub unsafe fn call(self, key: SnapshotTableKeyStoreObservability) -> Ptr<IntrusiveSetIndex> {
        key.data().active_keys_index.p()
    }
}

impl MaybeRedundantStoresTable {
    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>, zone: Ptr<Zone>) {
        ChangeTrackingSnapshotTable::<Self, StoreObservability, MaybeRedundantStoresKeyData>::construct(self, zone);
        self.m().graph = graph;
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::<
            optional_3<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>,
        >::new(zone);
        self.key_mapping.construct(zone, 0);
        self.active_keys.construct(zone, GetActiveKeysIndex { _empty: 0 });
        self.m().current_block = Ptr::null();
        self.m().successor_snapshots =
            ZoneVector::<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>::new(zone);
    }

    #[inline]
    pub unsafe fn on_value_change(
        &self,
        key: SnapshotTableKeyStoreObservability,
        old_value: StoreObservability,
        new_value: StoreObservability,
    ) {
        rt::dcheck!(old_value != new_value);
        if matches!(new_value, StoreObservability::Observable) {
            self.active_keys.remove(key);
        } else if matches!(old_value, StoreObservability::Observable) {
            self.active_keys.add(key);
        }
    }

    #[inline]
    pub unsafe fn begin_block(&self, block: Ptr<Block>) {
        // Seal the current block first.
        // DCHECK_NULL(current_block);
        if !self.is_sealed() {
            // If we bind a new block while the previous one is still unsealed, we
            // finalize it.
            self.seal(Ptr::null());
        }
        // Collect the snapshots of all successors.
        {
            rt::object!(SmallVector<Ptr<Block>, 4>, mut successors = successor_blocks(block.last_operation(self.graph)));
            self.successor_snapshots.clear();
            for at_1 in rt::each(successors.begin_mut(), successors.end_mut()) {
                let successor = *at_1;
                let successor_snapshot = *self.block_to_snapshot_mapping.index(successor.index());
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                // DCHECK_IMPLIES(!successor_snapshot.has_value(), successor->is_loop());
                if !successor_snapshot.base.base.base.base.base.has_value() {
                    continue;
                }
                self.successor_snapshots.push_back_copy(successor_snapshot.deref_mut_2());
            }
        }
        // Start a new snapshot for this block by merging information from
        // successors.
        self.start_new_snapshot_with_merge_fun(
            vector_of(self.successor_snapshots.p()).to_vector(),
            |key: SnapshotTableKeyStoreObservability, successors: Vector<StoreObservability>| -> StoreObservability {
                let new_observability = *max_element(successors.begin(), successors.end());
                new_observability
            },
        );
        self.m().current_block = block;
    }

    #[inline]
    pub unsafe fn get_observability(&self, base: OpIndex, offset: i32, size: u8) -> StoreObservability {
        let key = self.map_to_key(base, offset, size);
        if key.data().size < size {
            return StoreObservability::Observable;
        }
        *self.get(key)
    }

    #[inline]
    pub unsafe fn mark_store_as_unobservable(&self, base: OpIndex, offset: i32, size: u8) {
        // We can only shadow stores to the exact same `base`+`offset` and keep
        // everything else because they might or might not alias.
        let key = self.map_to_key(base, offset, size);
        // If the `size` we want to mark unobservable here is less than the size we
        // have seen for this key before, we do not overwrite the entire field, so
        // preceeding stores are not (fully) unobservable.
        if size < key.data().size {
            return;
        }
        self.set(key, StoreObservability::Unobservable);
    }

    #[inline]
    pub unsafe fn mark_potentially_aliasing_stores_as_observable(&self, base: OpIndex, offset: i32) {
        // For now, we consider all stores to the same offset as potentially
        // aliasing. We might improve this to eliminate more precisely, if we have
        // some sort of aliasing information.
        let begin = self.active_keys.begin();
        let end = self.active_keys.end();
        while begin.ne(end) {
            let key = begin.deref();
            if key.data().offset == offset {
                self.set(key, StoreObservability::Observable);
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn mark_all_stores_as_observable(&self) {
        let begin = self.active_keys.begin();
        let end = self.active_keys.end();
        while begin.ne(end) {
            let key = begin.deref();
            self.set(key, StoreObservability::Observable);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn invalidate_bases_in_range(&self, start: BlockIndex, end: BlockIndex) {
        let begin = self.active_keys.begin();
        let end_2 = self.active_keys.end();
        while begin.ne(end_2) {
            let key = begin.deref();
            let base_block = self.graph.block_of(key.data().base);
            if base_block.ge(start) && base_block.le(end) {
                self.set(key, StoreObservability::Observable);
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn mark_all_stores_as_gc_observable(&self) {
        let begin = self.active_keys.begin();
        let end = self.active_keys.end();
        while begin.ne(end) {
            let key = begin.deref();
            let current = *self.get(key);
            rt::dcheck!(!matches!(current, StoreObservability::Observable));
            if matches!(current, StoreObservability::Unobservable) {
                self.set(key, StoreObservability::GCObservable);
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn seal(&self, snapshot_has_changed: Ptr<bool>) {
        // DCHECK(!is_sealed());
        rt::dcheck!(!self.current_block.is_null());
        rt::dcheck!(self.current_block.index().valid());
        let snapshot = self.block_to_snapshot_mapping.index(self.current_block.index());
        if snapshot_has_changed.is_null() {
            snapshot.assign_value(SnapshotTableStoreObservability::seal(self));
        } else if !snapshot.base.base.base.base.base.has_value() {
            // Finishing a loop for the 1st time; we'll always reprocess it.
            rt::dcheck!(self.current_block.is_loop());
            *snapshot_has_changed.m() = true;
            snapshot.assign_value(SnapshotTableStoreObservability::seal(self));
        } else {
            // Finishing a loop for the 2nd time or more; we'll reprocess it only if
            // something is more observable than in the previous snapshot. Where it is
            // less observable, the loop was processed with a safe assumption, and
            // would be again: the merged snapshot is the same as before.
            rt::dcheck!(self.current_block.is_loop());
            let new_snapshot = SnapshotTableStoreObservability::seal(self);
            *snapshot_has_changed.m() = false;
            self.start_new_snapshot_with_merge_fun(
                vector_of_initializer_list(initializer_list::of(&[*snapshot.value_mut(), new_snapshot])),
                move |key: SnapshotTableKeyStoreObservability,
                      successors: Vector<StoreObservability>|
                      -> StoreObservability {
                    if *successors.index(1) as i32 > *successors.index(0) as i32 {
                        *snapshot_has_changed.m() = true;
                    }
                    *max_element(successors.begin(), successors.end())
                },
            );
            snapshot.assign_value(SnapshotTableStoreObservability::seal(self));
        }
        self.m().current_block = Ptr::null();
    }

    #[inline]
    pub unsafe fn map_to_key(&self, base: OpIndex, offset: i32, size: u8) -> SnapshotTableKeyStoreObservability {
        let mut p = pair::with_u1(base, offset);
        let it = RawHashSetStoreObservability::find_mut::<
            pair<OpIndex, i32>,
            map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>,
            FlatHashMapPolicyBase,
        >(&self.key_mapping, p.p());
        if ne(
            it.p(),
            Ptr::to(&mut RawHashSetStoreObservability::end_mut::<
                map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>,
            >(&self.key_mapping)),
        ) {
            return it.arrow().second;
        }
        let mut new_key = self.new_key::<12>(
            MaybeRedundantStoresKeyData { base, offset, size, active_keys_index: IntrusiveSetIndex::new() },
            StoreObservability::Observable,
        );
        RawHashSetStoreObservability::emplace::<Ptr<SnapshotTableKeyStoreObservability>, FlatHashMapPolicyBase>(
            &self.key_mapping,
            p.p(),
            new_key.p(),
        );
        new_key
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundantStoreAnalysis {
    pub graph: Ptr<Graph>,
    pub table: MaybeRedundantStoresTable,
    pub eliminable_stores: Ptr<ZoneSetOpIndex>,
    pub mergeable_store_pairs: Ptr<ZoneMap<OpIndex, usize, less<OpIndex>>>,
    pub last_field_initialization_store: OpIndex,
}

impl RedundantStoreAnalysis {
    #[inline]
    pub unsafe fn destroy(&self) { self.table.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>, phase_zone: Ptr<Zone>) {
        self.m().graph = graph;
        self.table.construct(graph, phase_zone);
        self.m().eliminable_stores = Ptr::null();
        self.m().mergeable_store_pairs = Ptr::null();
        self.m().last_field_initialization_store = OpIndex::invalid();
    }

    #[inline]
    pub unsafe fn run(
        &self,
        eliminable_stores: Ptr<ZoneSetOpIndex>,
        mergeable_store_pairs: Ptr<ZoneMap<OpIndex, usize, less<OpIndex>>>,
    ) {
        self.m().eliminable_stores = eliminable_stores;
        self.m().mergeable_store_pairs = mergeable_store_pairs;
        let mut processed = self.graph.block_count();
        while processed > 0 {
            let block_index = BlockIndex::with_id(processed - 1);
            let block = self.graph.get_block_index(block_index);
            self.process_block(block);
            // If this block is a loop header, check if this loop needs to be
            // revisited.
            if block.is_loop() {
                let back_edge = block.last_predecessor();
                rt::dcheck!(back_edge.index().ge(block_index));
                // Objects allocated inside the loop body belong to a specific loop
                // iteration and are distinct across iterations. We must invalidate
                // their store observability across the backedge so that stores to a
                // fresh object in one iteration are not incorrectly eliminated by
                // stores to an object from the next iteration.
                // Note that checking the BlockIndex range [block_index,
                // back_edge->index()] is a slight overapproximation since some blocks
                // in this range might not belong to the loop. However, this is
                // conservative and safe, and using LoopFinder here would be both more
                // complicated and significantly more expensive.
                self.table.invalidate_bases_in_range(block_index, back_edge.index());
                // DCHECK(!table.is_sealed());
                let mut needs_revisit = false;
                self.table.seal(needs_revisit.p());
                if needs_revisit {
                    // We need a +2 to process the backedge at the next iteration:
                    //   - the `--processed` at the end of the loop will undo a +1.
                    //   - `block_index` is computed with `processed - 1`, which will undo
                    //     another +1.
                    processed = back_edge.index().id().wrapping_add(BACKEDGE_ADJUST as u32);
                }
            }
            processed = processed.wrapping_sub(1);
        }
        self.m().eliminable_stores = Ptr::null();
        self.m().mergeable_store_pairs = Ptr::null();
    }
}

/// We need a +2 to process the backedge at the next iteration:
///   - the `--processed` at the end of the loop will undo a +1.
///   - `block_index` is computed with `processed - 1`, which will undo
///     another +1.
pub const BACKEDGE_ADJUST: i32 = 2;

impl RedundantStoreAnalysis {
    #[inline]
    pub unsafe fn process_block(&self, block: Ptr<Block>) {
        self.table.begin_block(block);
        let op_range = self.graph.operation_indices(block);
        let it = op_range.end();
        while it.ne(op_range.begin()) {
            it.dec();
            let index = it.deref();
            let op = self.graph.get(index);
            if should_skip_operation(op) {
                continue;
            }
            match op.opcode {
                Opcode::Store => {
                    let store = (*op).cast::<StoreOp>();
                    // TODO(nicohartmann@): Use the new effect flags to distinguish heap
                    // access once available.
                    let is_on_heap_store: bool = store.kind.tagged_base_bit();
                    let is_fixed_offset_store = !store.index().valid();
                    let size = store.stored_rep.size_in_bytes();
                    // For now we consider only stores of fixed offsets of objects on the
                    // heap.
                    if is_on_heap_store && is_fixed_offset_store {
                        // If we're revisiting a loop, then {eliminable_stores} and
                        // {mergeable_store_pairs} might contain {index} because a previous
                        // visit of the loop decided that it could be eliminated/merged; we
                        // remove it now and might add it back below if it can still be
                        // eliminated.
                        SetOpIndexZoneAllocator::erase_value(&*self.eliminable_stores, index.p());
                        self.mergeable_store_pairs.erase_value(index.p());
                        let mut is_eliminable_store = false;
                        match self.table.get_observability(store.base(), store.offset, size) {
                            StoreObservability::Unobservable => {
                                SetOpIndexZoneAllocator::insert_copy_2(&*self.eliminable_stores, index.p());
                                self.m().last_field_initialization_store = OpIndex::invalid();
                                is_eliminable_store = true;
                            }
                            StoreObservability::GCObservable => {
                                if store.maybe_initializing_or_transitioning {
                                    // We cannot eliminate this store, but we mark all following
                                    // stores to the same `base+offset` as unobservable.
                                    self.table.mark_store_as_unobservable(store.base(), store.offset, size);
                                } else {
                                    SetOpIndexZoneAllocator::insert_copy_2(&*self.eliminable_stores, index.p());
                                    self.m().last_field_initialization_store = OpIndex::invalid();
                                    is_eliminable_store = true;
                                }
                            }
                            StoreObservability::Observable => {
                                // We cannot eliminate this store, but we mark all following
                                // stores to the same `base+offset` as unobservable.
                                self.table.mark_store_as_unobservable(store.base(), store.offset, size);
                            }
                        }
                        // Try to merge 2 consecutive 32-bit stores into a single 64-bit
                        // one.
                        if !is_eliminable_store
                            && store.maybe_initializing_or_transitioning
                            && store.kind.eq(LoadOpKind::tagged_base())
                            && matches!(store.write_barrier, WriteBarrierKind::NoWriteBarrier)
                            && store.stored_rep.is_compressible_tagged()
                        {
                            if self.last_field_initialization_store.valid()
                                && self.graph.next_index(index).eq(self.last_field_initialization_store)
                            {
                                let store0 = store;
                                let store1 = (*self.graph.get(self.last_field_initialization_store)).cast::<StoreOp>();
                                rt::dcheck!(!store0.index().base.valid());
                                rt::dcheck!(!store1.index().base.valid());
                                let low = self.try_get_raw_uint32_constant(store0.value());
                                let high = self.try_get_raw_uint32_constant(store1.value());
                                // TODO(dmercadier): for now, we only apply this optimization
                                // when storing read-only values, because otherwise the GC will
                                // lose track of Handles when we convert them to a raw Word64.
                                // However, if we were to keep the reloc info up-to-date, then
                                // this might work for any object. To do this, we might need to
                                // delay this optimization to later (instruction selector for
                                // instance).
                                if store0.base().eq(store1.base())
                                    && high.has_value()
                                    && low.has_value()
                                    && store1.offset.wrapping_sub(store0.offset) == 4
                                {
                                    let merged = make_uint64(*high.deref_mut(), *low.deref_mut());
                                    self.mergeable_store_pairs
                                        .insert_pair_2(Ptr::to(&mut pair::with_u1(index, merged)));
                                    SetOpIndexZoneAllocator::insert_copy_2(
                                        &*self.eliminable_stores,
                                        self.last_field_initialization_store.p(),
                                    );
                                    self.m().last_field_initialization_store = OpIndex::invalid();
                                }
                            } else {
                                self.m().last_field_initialization_store = index;
                            }
                        }
                    }
                }
                Opcode::Load => {
                    let load = (*op).cast::<LoadOp>();
                    // TODO(nicohartmann@): Use the new effect flags to distinguish heap
                    // access once available.
                    let is_on_heap_load: bool = load.kind.tagged_base_bit();
                    let is_fixed_offset_load = !load.index().valid();
                    // For now we consider only loads of fields of objects on the heap.
                    if is_on_heap_load {
                        if is_fixed_offset_load {
                            self.table.mark_potentially_aliasing_stores_as_observable(load.base(), load.offset);
                        } else {
                            // A dynamically indexed load might alias any fixed offset.
                            self.table.mark_all_stores_as_observable();
                        }
                    }
                }
                _ => {
                    let effects = op.effects();
                    if effects.can_read_mutable_memory() {
                        self.table.mark_all_stores_as_observable();
                    } else if effects.requires_consistent_heap() {
                        self.table.mark_all_stores_as_gc_observable();
                    }
                }
            }
        }
    }

    /// If {index} is a non-movable constant (ie, either a Int32/Smi or a read-only
    /// HeapObject), then returns its value as a uint32_t.
    #[inline]
    pub unsafe fn try_get_raw_uint32_constant(&self, index: OpIndex) -> optional_2<u32> {
        let cst = self.graph.get(index).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
        if cst.is_null() {
            return optional_2::new();
        }
        match cst.kind {
            ConstantOpKind::Word32 => optional_2::from_value(cst.word32()),
            ConstantOpKind::Smi => optional_2::<u32>::from_value_usize(cst.smi().ptr()),
            ConstantOpKind::HeapObject | ConstantOpKind::CompressedHeapObject => {
                if HeapLayout::in_read_only_space(cst.handle().deref_heap_object()) {
                    optional_2::from_value(cst.handle().ptr() as u32)
                } else {
                    optional_2::<u32>::new()
                }
            }
            ConstantOpKind::Word64
            | ConstantOpKind::Float32
            | ConstantOpKind::Float64
            | ConstantOpKind::Number
            | ConstantOpKind::TaggedIndex
            | ConstantOpKind::External
            | ConstantOpKind::TrustedHeapObject
            | ConstantOpKind::RelocatableWasmCall
            | ConstantOpKind::RelocatableWasmStubCall
            | ConstantOpKind::RelocatableWasmIndirectCallTarget
            | ConstantOpKind::RelocatableWasmCanonicalSignatureId
            | ConstantOpKind::RelocatableWasmCodePointer => optional_2::<u32>::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducer<Next> {
    pub base: Next,
    pub analysis: RedundantStoreAnalysis,
    pub eliminable_stores: ZoneSetOpIndex,
    pub mergeable_store_pairs: ZoneMap<OpIndex, usize, less<OpIndex>>,
}

rt::derives!([Next: Copy] StoreStoreEliminationReducer<Next>, base: Next);

impl StoreStoreEliminationReducer<WasmJSLoweringReducer> {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmJSLoweringReducer::construct(self);
        self.analysis.construct(
            self.asm::<AssemblerMaglevAssertTypesReducer>().input_graph(),
            self.asm::<AssemblerMaglevAssertTypesReducer>().phase_zone(),
        );
        self.eliminable_stores.construct(self.asm::<AssemblerMaglevAssertTypesReducer>().phase_zone());
        self.mergeable_store_pairs.construct(self.asm::<AssemblerMaglevAssertTypesReducer>().phase_zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.mergeable_store_pairs.destroy();
        self.eliminable_stores.destroy();
        self.analysis.destroy();
        WasmJSLoweringReducer::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store(&self, ig_index: OpIndex, store: Ptr<StoreOp>) -> OpIndex {
        if should_skip_optimization_step() {
            return UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_store_store_op_2::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, MaglevAssertTypesReducer, StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>, AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>(self, ig_index, store);
        }
        if SetOpIndexZoneAllocator::count(&self.eliminable_stores, ig_index.p()) > 0 {
            return OpIndex::invalid();
        } else if self.mergeable_store_pairs.count(ig_index.p()) > 0 {
            // DCHECK(COMPRESS_POINTERS_BOOL);
            let value = rt::base_after!(
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMaglevAssertTypesReducer
            )
            .word64_constant(*self.mergeable_store_pairs.index_copy(ig_index.p()))
            .base;
            rt::base_after!(
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMaglevAssertTypesReducer
            )
            .store(
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    GraphVisitor<MaglevAssertTypesReducer>
                )
                .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerMaglevAssertTypesReducer>(
                    store.base(),
                    -1,
                ),
                value,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::uint64(),
                WriteBarrierKind::NoWriteBarrier,
                store.offset,
                false,
                TRUSTED_POINTER_NULL_TAG,
            );
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_store_store_op_2::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, MaglevAssertTypesReducer, StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>, AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>(self, ig_index, store)
    }
}

impl<Next: Copy> StoreStoreEliminationReducer<Next> {
    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }

    #[inline]
    pub unsafe fn analyze(&self) {
        if V8_FLAGS.turbo_store_elimination.to_value() {
            self.analysis.run(self.eliminable_stores.p(), self.mergeable_store_pairs.p());
        }
    }
}
