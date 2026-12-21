// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/late-load-elimination-reducer.cc, src/compiler/turboshaft/late-load-elimination-reducer.h

use crate::builtin_definitions::builtin;
use crate::imports::cout;
use crate::include::v8_maybe::New;
use crate::lib::map;
use crate::lib::map::MapOpIndexMap;
use crate::lib::optional::{OptionalDestructBaseTrue, __optional_storage_base, optional_3};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::tree::{TreeNodeOpIndex, __tree_const_iterator};
use crate::lib::utility::pair;
use crate::opaque::__value_type;
use crate::src::base::container_utils::{all_equal, all_of};
use crate::src::base::doubly_threaded_list::{DoublyThreadedList, Next, NonEmpty, Prev};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::check;
use crate::src::base::template_meta_programming::list::{List1AssemblerOpInterface, List1GraphVisitor, List1_2};
use crate::src::base::vector::{Vector, vector_of};
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::representations;
use crate::src::compiler::turboshaft::analyzer_iterator::AnalyzerIterator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor, ReduceAssumeMap, ReduceAssumeMap_2};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{None_, OpIndex, OptionalOpIndex, Untagged, V, eq, print_optional_op_index};
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::{
    Destroy, LateEscapeAnalysisReducerValueNumberingReducer,
};
use crate::src::compiler::turboshaft::loop_finder::{ConfigFlags, LoopFinder};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopStackCheckElisionReducerReducerBase;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, AssumeMapOp, AtomicRMWOp, CallOp, ChangeOp, ConstantOp, ConstantOpKind, FrameStateOp, GotoOp, LoadOp,
    LoadTrustedPointerOp, OPERATION_T_OPCODE, OP_MASK_T_MASK_18446744069414584575, OP_MASK_T_MASK_72057589742960895,
    OpMaskT, Opcode, Operation, OperationT, SaturatedUint8, StoreOp, TaggedBitcastOp, WordBinopOp, print_op_index,
    should_skip_operation, try_get_builtin_id,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, eq_memory_representation, print_memory_representation,
};
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedOpIndexSidetable};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey, SnapshotTableKeyOpIndex,
    SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::snapshot_table_opindex::SparseOpIndexSnapshotTable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMapBaseData, ZoneAbslFlatHashMapOpIndexDoublyThreadedList,
    ZoneAbslFlatHashMapOpIndexSnapshotTableKey, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBaseData, RawHashSetOpIndexDoublyThreadedList, RawHashSetOpIndexSnapshotTableKey, ne,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{AbslHashValue, HashStateBase, MixingHashState};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapMaskAndOr {
    pub or: usize,
    pub and: usize,
}

impl MapMaskAndOr {
    #[inline]
    pub unsafe fn new() -> Self { Self { or: 0, and: u64::MAX as usize } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.or == other.or && self.and == other.and }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }
}

#[inline]
pub unsafe fn is_empty(minmax: MapMaskAndOr) -> bool { minmax.or == 0 && minmax.and as u64 == u64::MAX }

#[inline]
pub unsafe fn compute_map_hash(map: MapRef) -> usize {
    // `map.hash_value()` is probably not a good enough hash, since most user maps
    // will have the same upper bits, so we re-hash. We're using xorshift64* (from
    // "An experimental exploration of Marsaglia’s xorshift generators, scrambled"
    // by Vigna in ACM Transactions on Mathematical Software, Volume 42).
    let mut hash = map.hash_value();
    hash ^= hash >> 12;
    hash ^= hash << 25;
    hash ^= hash >> 27;
    hash.wrapping_mul(0x2545f4914f6cdd1d)
}

#[inline]
pub unsafe fn compute_min_max_hash(maps: ZoneCompactSet<MapRef>) -> MapMaskAndOr {
    let mut minmax = MapMaskAndOr::new();
    let begin = maps.begin();
    let end = maps.end();
    while begin.ne(end) {
        let map = begin.deref();
        let hash = compute_map_hash(map);
        minmax.or |= hash;
        minmax.and &= hash;
        begin.inc();
    }
    minmax
}

#[inline]
pub unsafe fn combine_min_max(a: MapMaskAndOr, b: MapMaskAndOr) -> MapMaskAndOr {
    MapMaskAndOr { or: a.or | b.or, and: a.and & b.and }
}

/// Returns true if {a} and {b} could have a map in common.
#[inline]
pub unsafe fn could_have_same_map(a: MapMaskAndOr, b: MapMaskAndOr) -> bool {
    (a.and & b.or) == a.and && (b.and & a.or) == b.and
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAddress {
    pub base: OpIndex,
    pub index: OptionalOpIndex,
    pub offset: i32,
    pub element_size_log2: u8,
    pub representation: MemoryRepresentation,
}

impl MemoryAddress {
    #[inline]
    pub unsafe fn new(
        base: OpIndex,
        index: OptionalOpIndex,
        offset: i32,
        element_size_log2: u8,
        representation: MemoryRepresentation,
    ) -> Self {
        Self { base, index, offset, element_size_log2, representation: Self::canonicalize(representation) }
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.base.eq(other.base)
            && eq(self.index, other.index)
            && self.offset == other.offset
            && self.element_size_log2 == other.element_size_log2
            && eq_memory_representation(self.representation, other.representation)
    }
}

#[inline]
pub unsafe fn absl_hash_value(h: MixingHashState, mem: Ptr<MemoryAddress>) -> MixingHashState {
    HashStateBase::combine_with_value_op_index_optional_op_index(
        h,
        mem.base,
        mem.index,
        mem.offset.p(),
        mem.element_size_log2.p(),
        Ptr::to(&mut mem.representation.value()),
    )
}

impl MemoryAddress {
    /// We want to be able to eliminate loads with different tagged/compressed
    /// representations. Therefore we canonicalize the representation before
    /// creating a MemoryAddress.
    #[inline]
    pub unsafe fn canonicalize(repr: MemoryRepresentation) -> MemoryRepresentation {
        match repr.to_memory_representation_enum() {
            13 | 12 => MemoryRepresentation::any_tagged(),
            16 | 15 => MemoryRepresentation::any_uncompressed_tagged(),
            _ => repr,
        }
    }
}

rt::forward!(MixingHashState as AbslHashValue<Ptr<MemoryAddress>>: absl_hash_value(h: Self, mem: Ptr<MemoryAddress>) -> Self = absl_hash_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyData {
    pub mem: MemoryAddress,
    /// Pointers to the previous and the next Keys at the same base.
    pub prev_same_base: Ptr<SnapshotTableKeyOpIndex>,
    pub next_same_base: SnapshotTableKeyOpIndex,
    /// Pointers to either the next/previous Keys at the same offset.
    pub prev_same_offset: Ptr<SnapshotTableKeyOpIndex>,
    pub next_same_offset: SnapshotTableKeyOpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetListTraits {
    pub _empty: u8,
}

impl OffsetListTraits {
    #[inline]
    pub unsafe fn prev(t: SnapshotTableKeyOpIndex) -> Ptr<Ptr<SnapshotTableKeyOpIndex>> {
        t.data().prev_same_offset.p()
    }

    #[inline]
    pub unsafe fn next(t: SnapshotTableKeyOpIndex) -> Ptr<SnapshotTableKeyOpIndex> { t.data().next_same_offset.p() }

    #[inline]
    pub unsafe fn non_empty(t: SnapshotTableKeyOpIndex) -> bool { t.valid() }
}

rt::forward!(OffsetListTraits as Prev<SnapshotTableKeyOpIndex>: prev(t: SnapshotTableKeyOpIndex) -> Ptr<Ptr<SnapshotTableKeyOpIndex>> = Self::prev);
rt::forward!(OffsetListTraits as Next<SnapshotTableKeyOpIndex>: next(t: SnapshotTableKeyOpIndex) -> Ptr<SnapshotTableKeyOpIndex> = Self::next);
rt::forward!(OffsetListTraits as NonEmpty<SnapshotTableKeyOpIndex>: non_empty(t: SnapshotTableKeyOpIndex) -> bool = Self::non_empty);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseListTraits {
    pub _empty: u8,
}

impl BaseListTraits {
    #[inline]
    pub unsafe fn prev(t: SnapshotTableKeyOpIndex) -> Ptr<Ptr<SnapshotTableKeyOpIndex>> { t.data().prev_same_base.p() }

    #[inline]
    pub unsafe fn next(t: SnapshotTableKeyOpIndex) -> Ptr<SnapshotTableKeyOpIndex> { t.data().next_same_base.p() }

    #[inline]
    pub unsafe fn non_empty(t: SnapshotTableKeyOpIndex) -> bool { t.valid() }
}

rt::forward!(BaseListTraits as Prev<SnapshotTableKeyOpIndex>: prev(t: SnapshotTableKeyOpIndex) -> Ptr<Ptr<SnapshotTableKeyOpIndex>> = Self::prev);
rt::forward!(BaseListTraits as Next<SnapshotTableKeyOpIndex>: next(t: SnapshotTableKeyOpIndex) -> Ptr<SnapshotTableKeyOpIndex> = Self::next);
rt::forward!(BaseListTraits as NonEmpty<SnapshotTableKeyOpIndex>: non_empty(t: SnapshotTableKeyOpIndex) -> bool = Self::non_empty);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseData {
    /// List of every value at this base that has an offset rather than an index.
    pub with_offsets: DoublyThreadedList<SnapshotTableKeyOpIndex, BaseListTraits>,
    /// List of every value at this base that has a valid index.
    pub with_indices: DoublyThreadedList<SnapshotTableKeyOpIndex, BaseListTraits>,
}

impl BaseData {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.with_offsets.construct_move(other.with_offsets.p());
        self.with_indices.construct_move(other.with_indices.p());
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            with_offsets: DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::new(),
            with_indices: DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationReplacement {
    pub kind: LoadEliminationReplacementKind,
    pub replacement: OpIndex,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoadEliminationReplacementKind {
    /// We don't replace the operation
    None,
    /// We load eliminate a load operation
    LoadElimination,
    /// The following replacements are used for the special case optimization:
    /// truncate_word64_to_word32(
    ///     bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(load(x, Tagged)))
    /// =>
    /// load(x, Int32)
    /// Turn a tagged load into a direct int32 load.
    TaggedLoadToInt32Load,
    /// Remove this (now unused) bitcast.
    TaggedBitcastElimination,
    /// Replace truncation by the updated load.
    Int32TruncationElimination,
}

impl LoadEliminationReplacement {
    #[inline]
    pub unsafe fn new() -> Self { Self { kind: LoadEliminationReplacementKind::None, replacement: OpIndex::new() } }

    #[inline]
    pub unsafe fn none() -> Self { Self::new() }

    #[inline]
    // DCHECK(replacement.valid());
    pub unsafe fn load_elimination(replacement: OpIndex) -> Self {
        Self::with_kind(LoadEliminationReplacementKind::LoadElimination, replacement)
    }

    #[inline]
    pub unsafe fn tagged_load_to_int32_load() -> Self {
        Self::with_kind(LoadEliminationReplacementKind::TaggedLoadToInt32Load, OpIndex::new())
    }

    #[inline]
    pub unsafe fn tagged_bitcast_elimination() -> Self {
        Self::with_kind(LoadEliminationReplacementKind::TaggedBitcastElimination, OpIndex::new())
    }

    #[inline]
    pub unsafe fn int32_truncation_elimination(replacement: OpIndex) -> Self {
        Self::with_kind(LoadEliminationReplacementKind::Int32TruncationElimination, replacement)
    }

    #[inline]
    pub unsafe fn is_load_elimination(self) -> bool {
        matches!(self.kind, LoadEliminationReplacementKind::LoadElimination)
    }

    #[inline]
    pub unsafe fn is_tagged_load_to_int32_load(self) -> bool {
        matches!(self.kind, LoadEliminationReplacementKind::TaggedLoadToInt32Load)
    }

    #[inline]
    pub unsafe fn is_tagged_bitcast_elimination(self) -> bool {
        matches!(self.kind, LoadEliminationReplacementKind::TaggedBitcastElimination)
    }

    #[inline]
    pub unsafe fn is_int32_truncation_elimination(self) -> bool {
        matches!(self.kind, LoadEliminationReplacementKind::Int32TruncationElimination)
    }

    #[inline]
    pub unsafe fn replacement(self) -> OpIndex { self.replacement }

    #[inline]
    pub unsafe fn with_kind(kind: LoadEliminationReplacementKind, replacement: OpIndex) -> Self {
        Self { kind, replacement }
    }
}

rt::forward!(LoadEliminationReplacement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryContentTable {
    pub base: ChangeTrackingSnapshotTable<MemoryContentTable, OpIndex, KeyData>,
    pub non_aliasing_objects: Ptr<SparseOpIndexSnapshotTable<bool>>,
    pub object_maps: Ptr<SparseOpIndexSnapshotTable<MapMaskAndOr>>,
    pub replacements: Ptr<FixedOpIndexSidetable<LoadEliminationReplacement>>,
    /// A map containing all of the keys, for fast lookup of a specific
    /// MemoryAddress.
    pub all_keys: ZoneAbslFlatHashMapOpIndexSnapshotTableKey,
    /// Map from base OpIndex to keys associated with this base.
    pub base_keys: ZoneAbslFlatHashMapBaseData,
    /// Map from offsets to keys associated with this offset.
    pub offset_keys: ZoneAbslFlatHashMapOpIndexDoublyThreadedList,
    /// List of all of the keys that have a valid index.
    pub index_keys: DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>,
}

rt::derives!(MemoryContentTable, base: ChangeTrackingSnapshotTable<MemoryContentTable, OpIndex, KeyData>);

impl MemoryContentTable {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.offset_keys.destroy();
        self.base_keys.destroy();
        self.all_keys.destroy();
        ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::destroy::<8, 8>(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        non_aliasing_objects: Ptr<SparseOpIndexSnapshotTable<bool>>,
        object_maps: Ptr<SparseOpIndexSnapshotTable<MapMaskAndOr>>,
        replacements: Ptr<FixedOpIndexSidetable<LoadEliminationReplacement>>,
    ) {
        ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::construct(self, zone);
        self.m().non_aliasing_objects = non_aliasing_objects;
        self.m().object_maps = object_maps;
        self.m().replacements = replacements;
        self.all_keys.construct(zone, 0);
        self.base_keys.construct(zone, 0);
        self.offset_keys.construct(zone, 0);
        self.m().index_keys = DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::new();
    }

    #[inline]
    pub unsafe fn on_new_key(&self, key: SnapshotTableKeyOpIndex, value: OpIndex) {
        if value.valid() {
            self.add_key_in_base_offset_maps(key);
        }
    }

    #[inline]
    pub unsafe fn on_value_change(&self, key: SnapshotTableKeyOpIndex, old_value: OpIndex, new_value: OpIndex) {
        rt::dcheck!(old_value.ne(new_value));
        if old_value.valid() && !new_value.valid() {
            self.remove_key_from_base_offset_maps(key);
        } else if new_value.valid() && !old_value.valid() {
            self.add_key_in_base_offset_maps(key);
            // DCHECK_EQ(new_value.valid(), old_value.valid());
        }
    }

    /// Invalidate all previous known memory that could alias with {store}.
    #[inline]
    pub unsafe fn invalidate(&self, store: Ptr<StoreOp>) {
        self.invalidate_op_index(store.base(), store.index(), store.offset);
    }

    #[inline]
    pub unsafe fn invalidate_op_index(&self, mut base: OpIndex, index: OptionalOpIndex, offset: i32) {
        base = self.resolve_base(base);
        if self.non_aliasing_objects.get(base) {
            // Since {base} is non-aliasing, it's enough to just iterate the values at
            // this base.
            let base_keys = RawHashSetBaseData::find_mut::<OpIndex, map_slot_type<OpIndex, BaseData>, ()>(
                &self.base_keys,
                base.p(),
            );
            if raw_hash_set::eq(
                base_keys.p(),
                Ptr::to(&mut RawHashSetBaseData::end_mut::<map_slot_type<OpIndex, BaseData>>(&self.base_keys)),
            ) {
                return;
            }
            let mut it = base_keys.arrow().second.with_offsets.begin();
            while !it.eq(base_keys.arrow().second.with_offsets.end()) {
                let key = it.deref();
                // DCHECK_EQ(key.data().mem.base, base);
                // DCHECK(!key.data().mem.index.valid());
                if index.valid() || offset == key.data().mem.offset {
                    // Overwrites {key}.
                    it = base_keys.arrow().second.with_offsets.remove_at::<BaseListTraits, ()>(it.p());
                    self.set(key, OpIndex::invalid());
                } else {
                    it.inc::<BaseListTraits>();
                }
            }
            // Invalidating all of the value with valid Index at base {base}.
            let mut it = base_keys.arrow().second.with_indices.begin();
            while !it.eq(base_keys.arrow().second.with_indices.end()) {
                let key = it.deref();
                // DCHECK(key.data().mem.index.valid());
                it = base_keys.arrow().second.with_indices.remove_at::<BaseListTraits, ()>(it.p());
                self.set(key, OpIndex::invalid());
            }
        } else {
            // {base} could alias with other things, so we iterate the whole state.
            if index.valid() {
                self.invalidate_maybe_aliasing(OptionalOpIndex::from_op_index(base));
                return;
            }
            // Invalidating all of the values with valid Index.
            // TODO(dmercadier): we could keep keys that don't alias here, but that
            // would require doing a map lookup on the base of each key. A better
            // alternative would probably be to have 2 {non_alias_index_keys} and
            // {maybe_alias_index_keys} tables instead of just {index_keys}. This
            // has the downside that when a base stops being non-alias, all of its
            // indexed memory cells have to be moved. This could be worked around by
            // having these 2 tables contain BaseData.with_indices values instead of
            // Keys, so that a whole BaseData.with_indices can be removed in a single
            // operation from the global {non_alias_index_keys}.
            let mut it = self.index_keys.begin();
            while !it.eq(self.index_keys.end()) {
                let key = it.deref();
                it = self.index_keys.remove_at::<OffsetListTraits, ()>(it.p());
                self.set(key, OpIndex::invalid());
            }
            self.invalidate_at_offset(offset, base);
        }
    }

    /// Invalidates all Keys that are not known as non-aliasing.
    #[inline]
    pub unsafe fn invalidate_maybe_aliasing(&self, base: OptionalOpIndex) {
        let base_maps: MapMaskAndOr = if base.has_value() {
            self.object_maps.get(base.value())
        } else {
            MapMaskAndOr { or: 0, and: u64::MAX as usize }
        };
        // We find current active keys through {base_keys} so that we can bail out
        // for whole buckets non-aliasing bases (if we had gone through
        // {offset_keys} instead, then for each key we would've had to check
        // whether it was non-aliasing or not).
        let begin = RawHashSetBaseData::begin_mut::<map_slot_type<OpIndex, BaseData>>(&self.base_keys);
        let end = RawHashSetBaseData::end_mut::<map_slot_type<OpIndex, BaseData>>(&self.base_keys);
        while ne(begin.p(), end.p()) {
            'next: {
                let base_keys = begin.deref();
                let other_base = base_keys.first;
                if self.non_aliasing_objects.get(other_base) {
                    break 'next;
                }
                if base.has_value() && !self.bases_could_alias_op_index(base.value(), base_maps, other_base) {
                    break 'next;
                }
                let mut it = base_keys.second.with_offsets.begin();
                while !it.eq(base_keys.second.with_offsets.end()) {
                    let key = it.deref();
                    // It's important to remove with remove_at before Setting the key to
                    // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                    // which will invalidate {it}.
                    it = base_keys.second.with_offsets.remove_at::<BaseListTraits, ()>(it.p());
                    self.set(key, OpIndex::invalid());
                }
                let mut it = base_keys.second.with_indices.begin();
                while !it.eq(base_keys.second.with_indices.end()) {
                    let key = it.deref();
                    it = base_keys.second.with_indices.remove_at::<BaseListTraits, ()>(it.p());
                    self.set(key, OpIndex::invalid());
                }
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn invalidate_everything(&self) {
        let begin = RawHashSetBaseData::begin_mut::<map_slot_type<OpIndex, BaseData>>(&self.base_keys);
        let end = RawHashSetBaseData::end_mut::<map_slot_type<OpIndex, BaseData>>(&self.base_keys);
        while ne(begin.p(), end.p()) {
            let base_keys = begin.deref();
            let mut it = base_keys.second.with_offsets.begin();
            while !it.eq(base_keys.second.with_offsets.end()) {
                let key = it.deref();
                // It's important to remove with remove_at before Setting the key to
                // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                // which will invalidate {it}.
                it = base_keys.second.with_offsets.remove_at::<BaseListTraits, ()>(it.p());
                self.set(key, OpIndex::invalid());
            }
            let mut it = base_keys.second.with_indices.begin();
            while !it.eq(base_keys.second.with_indices.end()) {
                let key = it.deref();
                it = base_keys.second.with_indices.remove_at::<BaseListTraits, ()>(it.p());
                self.set(key, OpIndex::invalid());
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn find(&self, load: Ptr<LoadOp>) -> OpIndex {
        let base = self.resolve_base(load.base());
        let index = load.index();
        let offset = load.offset;
        let element_size_log2 = if index.valid() { load.element_size_log2 as i32 } else { 0i32 } as u8;
        let mem = MemoryAddress::new(base, index, offset, element_size_log2, load.loaded_rep);
        let key = RawHashSetOpIndexSnapshotTableKey::find_mut_memory_address(&self.all_keys, mem.p());
        if raw_hash_set::eq(
            key.p(),
            Ptr::to(&mut RawHashSetOpIndexSnapshotTableKey::end_mut::<
                map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
            >(&self.all_keys)),
        ) {
            return OpIndex::invalid();
        }
        *self.get(key.arrow().second)
    }

    #[inline]
    pub unsafe fn insert(&self, store: Ptr<StoreOp>) {
        if eq_memory_representation(store.stored_rep, MemoryRepresentation::trusted_pointer()) {
            // We do not track stores of trusted pointers in MemoryContentTable
            // because LoadTrustedPointerOp expects any entry with
            // MemoryRepresentation::trusted_pointer() to be a LoadTrustedPointerOp.
            return;
        }
        let base = self.resolve_base(store.base());
        let index = store.index();
        let offset = store.offset;
        let element_size_log2 = if index.valid() { store.element_size_log2 as i32 } else { 0i32 } as u8;
        let value = store.value();
        if store.kind.is_immutable() {
            self.insert_immutable(base, index, offset, element_size_log2, store.stored_rep, value);
        } else {
            self.insert_op_index(base, index, offset, element_size_log2, store.stored_rep, value);
        }
    }

    #[inline]
    pub unsafe fn insert_load_op(&self, load: Ptr<LoadOp>, load_idx: OpIndex) {
        let base = self.resolve_base(load.base());
        let index = load.index();
        let offset = load.offset;
        let element_size_log2 = if index.valid() { load.element_size_log2 as i32 } else { 0i32 } as u8;
        if load.kind.is_immutable() {
            self.insert_immutable(base, index, offset, element_size_log2, load.loaded_rep, load_idx);
        } else {
            self.insert_op_index(base, index, offset, element_size_log2, load.loaded_rep, load_idx);
        }
    }

    #[inline]
    pub unsafe fn find_load_trusted_pointer_op(&self, load: Ptr<LoadTrustedPointerOp>) -> OpIndex {
        let base = self.resolve_base(load.base().base);
        let offset = load.offset;
        let element_size_log2: u8 = 0; // Unused;
        let mem = MemoryAddress::new(
            base,
            OptionalOpIndex::from_op_index(OpIndex::invalid()),
            offset,
            element_size_log2,
            MemoryRepresentation::trusted_pointer(),
        );
        let key = RawHashSetOpIndexSnapshotTableKey::find_mut_memory_address(&self.all_keys, mem.p());
        if raw_hash_set::eq(
            key.p(),
            Ptr::to(&mut RawHashSetOpIndexSnapshotTableKey::end_mut::<
                map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
            >(&self.all_keys)),
        ) {
            return OpIndex::invalid();
        }
        *self.get(key.arrow().second)
    }

    #[inline]
    pub unsafe fn insert_load_trusted_pointer_op(&self, load: Ptr<LoadTrustedPointerOp>, load_idx: OpIndex) {
        let base = self.resolve_base(load.base().base);
        let offset = load.offset;
        let element_size_log2: u8 = 0; // Unused;
        if load.kind.is_immutable() {
            self.insert_immutable(
                base,
                OptionalOpIndex::from_op_index(OpIndex::invalid()),
                offset,
                element_size_log2,
                MemoryRepresentation::trusted_pointer(),
                load_idx,
            );
        } else {
            self.insert_op_index(
                base,
                OptionalOpIndex::from_op_index(OpIndex::invalid()),
                offset,
                element_size_log2,
                MemoryRepresentation::trusted_pointer(),
                load_idx,
            );
        }
    }

    #[inline]
    pub unsafe fn invalidate_potential_loaded_string_maps(&self) {
        let map_offset = offset_of!(HeapObject, map) as i32;
        let offset_keys = RawHashSetOpIndexDoublyThreadedList::find_mut::<
            i32,
            map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            (),
        >(&self.offset_keys, map_offset.p());
        if raw_hash_set::eq(
            offset_keys.p(),
            Ptr::to(&mut RawHashSetOpIndexDoublyThreadedList::end_mut::<
                map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            >(&self.offset_keys)),
        ) {
            return;
        }
        let mut it = offset_keys.arrow().second.begin();
        while !it.eq(offset_keys.arrow().second.end()) {
            let key = it.deref();
            // DCHECK_EQ(MAP_OFFSET, key.data().mem.offset);
            // TODO(dmercadier): check known maps for key.data().mem.base and don't
            // invalidate if maps cannot be string maps.
            it = offset_keys.arrow().second.remove_at::<OffsetListTraits, ()>(it.p());
            self.set(key, OpIndex::invalid());
        }
    }

    /// To avoid pathological execution times, we cap the maximum number of
    /// keys we track. This is safe, because *not* tracking objects (even
    /// though we could) only makes us miss out on possible optimizations.
    /// TODO(dmercadier/jkummerow): Find a more elegant solution to keep
    /// execution time in check. One example of a test case can be found in
    /// crbug.com/v8/14370.
    pub const MAX_KEYS: usize = 10000;

    #[inline]
    pub unsafe fn insert_op_index(
        &self,
        base: OpIndex,
        index: OptionalOpIndex,
        offset: i32,
        element_size_log2: u8,
        representation: MemoryRepresentation,
        value: OpIndex,
    ) {
        rt::dcheck!(base.eq(self.resolve_base(base)));
        let mem = MemoryAddress::new(base, index, offset, element_size_log2, representation);
        let existing_key = RawHashSetOpIndexSnapshotTableKey::find_mut_memory_address(&self.all_keys, mem.p());
        if ne(
            existing_key.p(),
            Ptr::to(&mut RawHashSetOpIndexSnapshotTableKey::end_mut::<
                map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
            >(&self.all_keys)),
        ) {
            self.set(existing_key.arrow().second, value);
            return;
        }
        if RawHashSetOpIndexSnapshotTableKey::size(&self.all_keys) > Self::MAX_KEYS {
            if V8_FLAGS.trace_turbo_bailouts.to_value() {
                print_str(cout.p(), c"Bailing out in Late Load Elimination because of kMaxKeys [1]\n".p());
            }
            return;
        }
        // Creating a new key.
        let key = self.new_key_memory_content_table(
            KeyData {
                mem,
                prev_same_base: Ptr::null(),
                next_same_base: SnapshotTableKeyOpIndex::new(),
                prev_same_offset: Ptr::null(),
                next_same_offset: SnapshotTableKeyOpIndex::new(),
            },
            OpIndex::new(),
        );
        RawHashSetOpIndexSnapshotTableKey::insert_move::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(
            &self.all_keys,
            Ptr::to(&mut pair::with_u1(mem, key)),
        );
        self.set(key, value);
    }

    #[inline]
    pub unsafe fn insert_immutable(
        &self,
        base: OpIndex,
        index: OptionalOpIndex,
        offset: i32,
        element_size_log2: u8,
        representation: MemoryRepresentation,
        value: OpIndex,
    ) {
        rt::dcheck!(base.eq(self.resolve_base(base)));
        let mem = MemoryAddress::new(base, index, offset, element_size_log2, representation);
        let existing_key = RawHashSetOpIndexSnapshotTableKey::find_mut_memory_address(&self.all_keys, mem.p());
        if ne(
            existing_key.p(),
            Ptr::to(&mut RawHashSetOpIndexSnapshotTableKey::end_mut::<
                map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
            >(&self.all_keys)),
        ) {
            self.set_no_notify(existing_key.arrow().second, value);
            return;
        }
        if RawHashSetOpIndexSnapshotTableKey::size(&self.all_keys) > Self::MAX_KEYS {
            if V8_FLAGS.trace_turbo_bailouts.to_value() {
                print_str(cout.p(), c"Bailing out in Late Load Elimination because of kMaxKeys [2]\n".p());
            }
            return;
        }
        // Creating a new key.
        let key = self.new_key_memory_content_table(
            KeyData {
                mem,
                prev_same_base: Ptr::null(),
                next_same_base: SnapshotTableKeyOpIndex::new(),
                prev_same_offset: Ptr::null(),
                next_same_offset: SnapshotTableKeyOpIndex::new(),
            },
            OpIndex::new(),
        );
        RawHashSetOpIndexSnapshotTableKey::insert_move::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(
            &self.all_keys,
            Ptr::to(&mut pair::with_u1(mem, key)),
        );
        // Call `set_no_notify` to avoid calls to `on_new_key` and `OnValueChanged`.
        self.set_no_notify(key, value);
    }

    #[inline]
    pub unsafe fn invalidate_at_offset(&self, offset: i32, base: OpIndex) {
        let base_maps = self.object_maps.get(base);
        let offset_keys = RawHashSetOpIndexDoublyThreadedList::find_mut::<
            i32,
            map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            (),
        >(&self.offset_keys, offset.p());
        if raw_hash_set::eq(
            offset_keys.p(),
            Ptr::to(&mut RawHashSetOpIndexDoublyThreadedList::end_mut::<
                map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            >(&self.offset_keys)),
        ) {
            return;
        }
        let mut it = offset_keys.arrow().second.begin();
        while !it.eq(offset_keys.arrow().second.end()) {
            let key = it.deref();
            // DCHECK_EQ(offset, key.data().mem.offset);
            // It can overwrite previous stores to any base (except non-aliasing
            // ones).
            if self.non_aliasing_objects.get(key.data().mem.base) {
                it.inc::<OffsetListTraits>();
                continue;
            }
            if !self.bases_could_alias(base, base_maps, key) {
                it.inc::<OffsetListTraits>();
                continue;
            }
            it = offset_keys.arrow().second.remove_at::<OffsetListTraits, ()>(it.p());
            self.set(key, OpIndex::invalid());
        }
    }

    #[inline]
    pub unsafe fn bases_could_alias(
        &self,
        base: OpIndex,
        base_maps: MapMaskAndOr,
        other: SnapshotTableKeyOpIndex,
    ) -> bool {
        self.bases_could_alias_op_index(base, base_maps, other.data().mem.base)
    }

    #[inline]
    pub unsafe fn bases_could_alias_op_index(&self, base: OpIndex, base_maps: MapMaskAndOr, other: OpIndex) -> bool {
        if is_empty(base_maps) {
            return true;
        }
        let other_maps: MapMaskAndOr = if other.eq(base) { base_maps } else { self.object_maps.get(other) };
        if is_empty(other_maps) {
            return true;
        }
        could_have_same_map(base_maps, other_maps)
    }

    #[inline]
    pub unsafe fn resolve_base(&self, mut base: OpIndex) -> OpIndex {
        while self.replacements.index_mut(base).is_load_elimination() {
            base = self.replacements.index_mut(base).replacement();
        }
        base
    }

    #[inline]
    pub unsafe fn add_key_in_base_offset_maps(&self, key: SnapshotTableKeyOpIndex) {
        // Inserting in {base_keys}.
        let base = key.data().mem.base;
        let base_keys =
            RawHashSetBaseData::find_mut::<OpIndex, map_slot_type<OpIndex, BaseData>, ()>(&self.base_keys, base.p());
        if ne(
            base_keys.p(),
            Ptr::to(&mut RawHashSetBaseData::end_mut::<map_slot_type<OpIndex, BaseData>>(&self.base_keys)),
        ) {
            if key.data().mem.index.valid() {
                base_keys.arrow().second.with_indices.push_front::<BaseListTraits>(key);
            } else {
                base_keys.arrow().second.with_offsets.push_front::<BaseListTraits>(key);
            }
        } else {
            let mut data = BaseData::new();
            if key.data().mem.index.valid() {
                data.with_indices.push_front::<BaseListTraits>(key);
            } else {
                data.with_offsets.push_front::<BaseListTraits>(key);
            }
            rt::local!(t, pair<OpIndex, BaseData>);
            RawHashSetBaseData::insert_move::<map_slot_type<OpIndex, BaseData>>(&self.base_keys, {
                t.construct_with_u1(base, data.p());
                t
            });
        }
        if key.data().mem.index.valid() {
            // Inserting in {index_keys}.
            self.index_keys.push_front::<OffsetListTraits>(key);
        } else {
            // Inserting in {offset_keys}.
            let offset = key.data().mem.offset;
            let offset_keys = RawHashSetOpIndexDoublyThreadedList::find_mut::<
                i32,
                map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
                (),
            >(&self.offset_keys, offset.p());
            if ne(
                offset_keys.p(),
                Ptr::to(&mut RawHashSetOpIndexDoublyThreadedList::end_mut::<
                    map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
                >(&self.offset_keys)),
            ) {
                offset_keys.arrow().second.push_front::<OffsetListTraits>(key);
            } else {
                let mut list = DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::new();
                list.push_front::<OffsetListTraits>(key);
                rt::local!(t, pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>);
                RawHashSetOpIndexDoublyThreadedList::insert_move::<
                    map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
                >(&self.offset_keys, {
                    t.construct_with_u1(offset, list.p());
                    t
                });
            }
        }
    }

    #[inline]
    pub unsafe fn remove_key_from_base_offset_maps(&self, key: SnapshotTableKeyOpIndex) {
        // Removing from {base_keys}.
        DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::remove(key);
        DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::remove(key);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationAnalyzer {
    pub data: Ptr<PipelineData>,
    pub graph: Ptr<Graph>,
    pub phase_zone: Ptr<Zone>,
    pub broker: Ptr<JSHeapBroker>,
    pub raw_base_assumption: RawBaseAssumption,
    pub replacements: FixedOpIndexSidetable<LoadEliminationReplacement>,
    /// We map: Load-index -> Change-index -> Bitcast-index
    pub int32_truncated_loads: MapOpIndexMap,
    /// TODO(dmercadier): {non_aliasing_objects} tends to be weak for
    /// backing-stores, because they are often stored into an object right after
    /// being created, and often don't have other aliases throughout their
    /// lifetime. It would be more useful to have a more precise tracking of
    /// aliases. Storing a non-aliasing object into a potentially-aliasing one
    /// probably always means that the former becomes potentially-aliasing.
    /// However, storing a non-aliasing object into another non-aliasing object
    /// should be reasonably not-too-hard to track.
    pub non_aliasing_objects: SparseOpIndexSnapshotTable<bool>,
    pub object_maps: SparseOpIndexSnapshotTable<MapMaskAndOr>,
    pub memory: MemoryContentTable,
    pub block_to_snapshot_mapping: FixedBlockSidetable<optional_3<LateLoadEliminationAnalyzerSnapshot>>,
    /// {predecessor_alias_napshots}, {predecessor_maps_snapshots} and
    /// {predecessor_memory_snapshots} are used as temporary vectors when starting
    /// to process a block. We store them as members to avoid reallocation.
    pub predecessor_alias_snapshots: ZoneVector<SnapshotTableSnapshot<bool>>,
    pub predecessor_maps_snapshots: ZoneVector<SnapshotTableSnapshot<MapMaskAndOr>>,
    pub predecessor_memory_snapshots: ZoneVector<SnapshotTableSnapshot<OpIndex, KeyData>>,
}

impl LateLoadEliminationAnalyzer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.memory.destroy();
        self.object_maps.destroy::<21, 21>();
        self.non_aliasing_objects.destroy::<42, 42>();
        self.int32_truncated_loads.destroy();
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RawBaseAssumption {
    NoInnerPointer,
    MaybeInnerPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationAnalyzerSnapshot {
    pub alias_snapshot: SnapshotTableSnapshot<bool>,
    pub maps_snapshot: SnapshotTableSnapshot<MapMaskAndOr>,
    pub memory_snapshot: SnapshotTableSnapshot<OpIndex, KeyData>,
}

impl LateLoadEliminationAnalyzer {
    #[inline]
    pub unsafe fn construct(
        &self,
        data: Ptr<PipelineData>,
        graph: Ptr<Graph>,
        phase_zone: Ptr<Zone>,
        broker: Ptr<JSHeapBroker>,
        raw_base_assumption: RawBaseAssumption,
    ) {
        self.m().data = data;
        self.m().graph = graph;
        self.m().phase_zone = phase_zone;
        self.m().broker = broker;
        self.m().raw_base_assumption = raw_base_assumption;
        self.m().replacements =
            FixedOpIndexSidetable::<LoadEliminationReplacement>::new(graph.op_id_count() as usize, phase_zone, graph);
        self.int32_truncated_loads.construct();
        self.non_aliasing_objects.construct(phase_zone);
        self.object_maps.construct(phase_zone);
        self.memory.construct(phase_zone, self.non_aliasing_objects.p(), self.object_maps.p(), self.replacements.p());
        self.m().block_to_snapshot_mapping =
            FixedBlockSidetable::<optional_3<LateLoadEliminationAnalyzerSnapshot>>::new(
                graph.block_count() as usize,
                phase_zone,
            );
        self.m().predecessor_alias_snapshots = ZoneVector::<SnapshotTableSnapshot<bool>>::new(phase_zone);
        self.m().predecessor_maps_snapshots = ZoneVector::<SnapshotTableSnapshot<MapMaskAndOr>>::new(phase_zone);
        self.m().predecessor_memory_snapshots = ZoneVector::<SnapshotTableSnapshot<OpIndex, KeyData>>::new(phase_zone);
    }

    #[inline]
    pub unsafe fn get_replacement(&self, index: OpIndex) -> LoadEliminationReplacement {
        *self.replacements.index_mut(index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducer<Next> {
    pub base: Next,
    pub raw_base_assumption: RawBaseAssumption,
    pub analyzer: LateLoadEliminationAnalyzer,
}

rt::derives!([Next: Copy] LateLoadEliminationReducer<Next>, base: Next);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerMachineOptimizationReducer<T> {
    pub base: T,
    pub broker: Ptr<JSHeapBroker>,
    pub matcher: Ptr<OperationMatcher>,
    /// Only wasm needs NaNs to be deterministic.
    pub ensure_deterministic_nan: bool,
    pub raw_base_assumption: RawBaseAssumption,
    pub analyzer: LateLoadEliminationAnalyzer,
}

rt::derives!([T: Copy] LateLoadEliminationReducerMachineOptimizationReducer<T>, base: T);

impl
    LateLoadEliminationReducerMachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        self.p()
            .cast::<MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >,
                >,
            >>()
            .construct();
        self.m().raw_base_assumption = if matches!(
            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().data().pipeline_kind(),
            TurboshaftPipelineKind::CSA
        ) {
            RawBaseAssumption::MaybeInnerPointer
        } else {
            RawBaseAssumption::NoInnerPointer
        };
        self.analyzer.construct(
            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().data(),
            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().modifiable_input_graph(),
            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().phase_zone(),
            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().data().broker(),
            self.raw_base_assumption,
        );
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load(&self, ig_index: OpIndex, load: Ptr<LoadOp>) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            let replacement = self.analyzer.get_replacement(ig_index);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(), AssemblerData, GraphVisitor<LoopStackCheckElisionReducerReducerBase>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(replacement_ig_index, -1);
                // The replacement might itself be a load that int32-truncated.
                // DCHECK_EQ(Asm().output_graph().Get(replacement_idx).outputs_rep()[0], RegisterRepresentation::word32());
                // DCHECK(Asm() .output_graph() .Get(replacement_idx) .outputs_rep()[0]
                //     .AllowImplicitRepresentationChangeTo(load.outputs_rep()[0],
                //     Asm().output_graph().IsCreatedFromTurbofan(), Asm().output_graph().IsTurbolev()));
                self.analyzer.get_replacement(replacement_ig_index).is_tagged_load_to_int32_load();
                return replacement_idx;
            } else if replacement.is_tagged_load_to_int32_load() {
                // DCHECK_EQ(result_rep, RegisterRepresentation::Tagged());
                let loaded_rep = MemoryRepresentation::int32();
                let result_rep = RegisterRepresentation::word32();
                return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer).load_optional_op_index_register_representation(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(), AssemblerData, GraphVisitor<LoopStackCheckElisionReducerReducerBase>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(load.base(), -1), rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(), AssemblerData, GraphVisitor<LoopStackCheckElisionReducerReducerBase>).map_to_new_graph_optional_op_index::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(load.index(), -1), load.kind, loaded_rep, result_rep, load.offset, load.element_size_log2);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph_load::<
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            List1_2,
            LoopStackCheckElisionReducerReducerBase,
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
            >,
            (),
            (),
        >(self, ig_index, load)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change(&self, ig_index: OpIndex, change: Ptr<ChangeOp>) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            let replacement = self.analyzer.get_replacement(ig_index);
            if replacement.is_int32_truncation_elimination() {
                // DCHECK(is_int32_truncated_load_pattern(Asm().input_graph(), ig_index, change));
                return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(), AssemblerData, GraphVisitor<LoopStackCheckElisionReducerReducerBase>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(replacement.replacement(), -1);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph_change::<
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            List1_2,
            LoopStackCheckElisionReducerReducerBase,
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
            >,
            (),
            (),
        >(self, ig_index, change)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast(
        &self,
        ig_index: OpIndex,
        bitcast: Ptr<TaggedBitcastOp>,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            let replacement = self.analyzer.get_replacement(ig_index);
            if replacement.is_tagged_bitcast_elimination() {
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph_tagged_bitcast::<
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            List1_2,
            LoopStackCheckElisionReducerReducerBase,
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
            >,
            (),
            (),
        >(self, ig_index, bitcast)
    }

    #[inline]
    pub unsafe fn reduce_assume_map(&self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_trusted_pointer(
        &self,
        ig_index: V<Object>,
        load: Ptr<LoadTrustedPointerOp>,
    ) -> V<Object> {
        if V8_FLAGS.turboshaft_trusted_load_elimination.to_value() {
            let replacement = self.analyzer.get_replacement(ig_index.base);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(), AssemblerData, GraphVisitor<LoopStackCheckElisionReducerReducerBase>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(replacement_ig_index, -1);
                return V::from_op_index(replacement_idx);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph_load_trusted_pointer::<
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            List1_2,
            LoopStackCheckElisionReducerReducerBase,
        >(self, ig_index.base, load))
    }
}

impl<T: Copy> LateLoadEliminationReducerMachineOptimizationReducer<T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        MachineOptimizationReducer<T>: Destroy,
    {
        self.analyzer.destroy();
        <MachineOptimizationReducer<T> as Destroy>::destroy(&self.p().cast::<MachineOptimizationReducer<T>>());
    }

    #[inline]
    pub unsafe fn asm<U: Copy>(&self) -> Ptr<U> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }

    #[inline]
    pub unsafe fn analyze(&self) {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            self.analyzer.run();
        }
    }
}

impl
    LateLoadEliminationReducerMachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        self.p()
            .cast::<MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >>()
            .construct();
        self.m().raw_base_assumption = if matches!(
            self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().data().pipeline_kind(),
            TurboshaftPipelineKind::CSA
        ) {
            RawBaseAssumption::MaybeInnerPointer
        } else {
            RawBaseAssumption::NoInnerPointer
        };
        self.analyzer.construct(
            self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().data(),
            self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().modifiable_input_graph(),
            self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().phase_zone(),
            self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().data().broker(),
            self.raw_base_assumption,
        );
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load(&self, ig_index: OpIndex, load: Ptr<LoadOp>) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            let replacement = self.analyzer.get_replacement(ig_index);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, GraphVisitor<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(replacement_ig_index, -1);
                // The replacement might itself be a load that int32-truncated.
                // DCHECK_EQ(Asm().output_graph().Get(replacement_idx).outputs_rep()[0], RegisterRepresentation::word32());
                // DCHECK(Asm() .output_graph() .Get(replacement_idx) .outputs_rep()[0]
                //     .AllowImplicitRepresentationChangeTo(load.outputs_rep()[0],
                //     Asm().output_graph().IsCreatedFromTurbofan(), Asm().output_graph().IsTurbolev()));
                self.analyzer.get_replacement(replacement_ig_index).is_tagged_load_to_int32_load();
                return replacement_idx;
            } else if replacement.is_tagged_load_to_int32_load() {
                // DCHECK_EQ(result_rep, RegisterRepresentation::Tagged());
                let loaded_rep = MemoryRepresentation::int32();
                let result_rep = RegisterRepresentation::word32();
                return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).load_optional_op_index_register_representation(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, GraphVisitor<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(load.base(), -1), rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, GraphVisitor<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>>).map_to_new_graph_optional_op_index::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(load.index(), -1), load.kind, loaded_rep, result_rep, load.offset, load.element_size_log2);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph_load::<
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            List1AssemblerOpInterface,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            (),
            (),
        >(self, ig_index, load)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change(&self, ig_index: OpIndex, change: Ptr<ChangeOp>) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            let replacement = self.analyzer.get_replacement(ig_index);
            if replacement.is_int32_truncation_elimination() {
                // DCHECK(is_int32_truncated_load_pattern(Asm().input_graph(), ig_index, change));
                return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, GraphVisitor<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(replacement.replacement(), -1);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph_change::<
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            List1AssemblerOpInterface,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            (),
            (),
        >(self, ig_index, change)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast(
        &self,
        ig_index: OpIndex,
        bitcast: Ptr<TaggedBitcastOp>,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            let replacement = self.analyzer.get_replacement(ig_index);
            if replacement.is_tagged_bitcast_elimination() {
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph_tagged_bitcast::<
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            List1AssemblerOpInterface,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            (),
            (),
        >(self, ig_index, bitcast)
    }

    #[inline]
    pub unsafe fn reduce_assume_map(&self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_trusted_pointer(
        &self,
        ig_index: V<Object>,
        load: Ptr<LoadTrustedPointerOp>,
    ) -> V<Object> {
        if V8_FLAGS.turboshaft_trusted_load_elimination.to_value() {
            let replacement = self.analyzer.get_replacement(ig_index.base);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, GraphVisitor<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(replacement_ig_index, -1);
                return V::from_op_index(replacement_idx);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph_load_trusted_pointer::<
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            List1AssemblerOpInterface,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
        >(self, ig_index.base, load))
    }
}

impl LateLoadEliminationReducer<WasmCodeCoverageReducer> {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCodeCoverageReducer::construct(self);
        self.m().raw_base_assumption = if matches!(
            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().data().pipeline_kind(),
            TurboshaftPipelineKind::CSA
        ) {
            RawBaseAssumption::MaybeInnerPointer
        } else {
            RawBaseAssumption::NoInnerPointer
        };
        self.analyzer.construct(
            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().data(),
            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().modifiable_input_graph(),
            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().phase_zone(),
            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().data().broker(),
            self.raw_base_assumption,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.analyzer.destroy();
        WasmCodeCoverageReducer::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load(&self, ig_index: OpIndex, load: Ptr<LoadOp>) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            let replacement = self.analyzer.get_replacement(ig_index);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(replacement_ig_index, -1);
                // The replacement might itself be a load that int32-truncated.
                // DCHECK_EQ(Asm().output_graph().Get(replacement_idx).outputs_rep()[0], RegisterRepresentation::word32());
                // DCHECK(Asm() .output_graph() .Get(replacement_idx) .outputs_rep()[0]
                //     .AllowImplicitRepresentationChangeTo(load.outputs_rep()[0],
                //     Asm().output_graph().IsCreatedFromTurbofan(), Asm().output_graph().IsTurbolev()));
                self.analyzer.get_replacement(replacement_ig_index).is_tagged_load_to_int32_load();
                return replacement_idx;
            } else if replacement.is_tagged_load_to_int32_load() {
                // DCHECK_EQ(result_rep, RegisterRepresentation::Tagged());
                let loaded_rep = MemoryRepresentation::int32();
                let result_rep = RegisterRepresentation::word32();
                return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).load_optional_op_index_register_representation(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(load.base(), -1), rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>).map_to_new_graph_optional_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(load.index(), -1), load.kind, loaded_rep, result_rep, load.offset, load.element_size_log2);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_load::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
            LateEscapeAnalysisReducerValueNumberingReducer,
            MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
        >(self, ig_index, load)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change(&self, ig_index: OpIndex, change: Ptr<ChangeOp>) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            let replacement = self.analyzer.get_replacement(ig_index);
            if replacement.is_int32_truncation_elimination() {
                // DCHECK(is_int32_truncated_load_pattern(Asm().input_graph(), ig_index, change));
                return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(replacement.replacement(), -1);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_change::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
            LateEscapeAnalysisReducerValueNumberingReducer,
            MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
        >(self, ig_index, change)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast(
        &self,
        ig_index: OpIndex,
        bitcast: Ptr<TaggedBitcastOp>,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            let replacement = self.analyzer.get_replacement(ig_index);
            if replacement.is_tagged_bitcast_elimination() {
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_tagged_bitcast::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
            LateEscapeAnalysisReducerValueNumberingReducer,
            MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
        >(self, ig_index, bitcast)
    }

    #[inline]
    pub unsafe fn reduce_assume_map(&self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_trusted_pointer(
        &self,
        ig_index: V<Object>,
        load: Ptr<LoadTrustedPointerOp>,
    ) -> V<Object> {
        if V8_FLAGS.turboshaft_trusted_load_elimination.to_value() {
            let replacement = self.analyzer.get_replacement(ig_index.base);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(replacement_ig_index, -1);
                return V::from_op_index(replacement_idx);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_load_trusted_pointer::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
            LateEscapeAnalysisReducerValueNumberingReducer,
        >(self, ig_index.base, load))
    }
}

impl<Next: Copy> LateLoadEliminationReducer<Next> {
    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }

    #[inline]
    pub unsafe fn analyze(&self) {
        if V8_FLAGS.turboshaft_load_elimination.to_value() {
            self.analyzer.run();
        }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>> as ReduceAssumeMap_2: reduce_assume_map(&self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> = Self::reduce_assume_map);
rt::forward!(LateLoadEliminationReducerMachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>> as ReduceAssumeMap: reduce_assume_map(&self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> = Self::reduce_assume_map);
rt::forward!(LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>> as ReduceAssumeMap: reduce_assume_map(&self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> = Self::reduce_assume_map);
rt::forward!(LateLoadEliminationReducer<WasmCodeCoverageReducer> as ReduceAssumeMap_2: reduce_assume_map(&self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> = Self::reduce_assume_map);

pub unsafe fn print_memory_address(os: Ptr<ostream>, mem: Ptr<MemoryAddress>) -> Ptr<ostream> {
    print_str(
        print_memory_representation(
            print_str(
                print_str(
                    print_str(
                        print_optional_op_index(
                            print_str(
                                print_op_index(print_str(os, c"MemoryAddress{base=".p()), mem.base),
                                c", index=".p(),
                            ),
                            mem.index,
                        ),
                        c", offset=".p(),
                    )
                    .shl_i32(mem.offset),
                    c", elem_size_log2=".p(),
                )
                .shl_u32(mem.element_size_log2 as u32),
                c", repr=".p(),
            ),
            mem.representation,
        ),
        c"}".p(),
    )
}

impl LateLoadEliminationAnalyzer {
    pub unsafe fn run(&self) {
        rt::object!(
            loop_finder = LoopFinder::construct(self.phase_zone, self.graph, EnumSet::<ConfigFlags, i8>::new())
        );
        rt::object!(iterator = AnalyzerIterator::construct(self.phase_zone, self.graph, loop_finder));
        let mut compute_start_snapshot = true;
        while iterator.has_next() {
            let block = iterator.next();
            self.process_block(block, compute_start_snapshot);
            compute_start_snapshot = true;
            // Consider re-processing for loops.
            let last =
                block.last_operation_mut(self.graph).try_cast_mut::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>();
            if !last.is_null() {
                if last.destination.is_loop() && last.destination.last_predecessor() == block {
                    let loop_header = last.destination;
                    // {block} is the backedge of a loop. We recompute the loop header's
                    // initial snapshots, and if they differ from its original snapshot,
                    // then we revisit the loop.
                    if self.begin_block_for_loop_revisit(loop_header) {
                        // We set the snapshot of the loop's 1st predecessor to the newly
                        // computed snapshot. It's not quite correct, but this predecessor
                        // is guaranteed to end with a Goto, and we are now visiting the
                        // loop, which means that we don't really care about this
                        // predecessor anymore.
                        // The reason for saving this snapshot is to prevent infinite
                        // looping, since the next time we reach this point, the backedge
                        // snapshot could still invalidate things from the forward edge
                        // snapshot. By restricting the forward edge snapshot, we prevent
                        // this.
                        let loop_1st_pred = loop_header.last_predecessor().neighboring_predecessor();
                        self.finish_block(loop_1st_pred);
                        // And we start a new fresh snapshot from this predecessor.
                        let pred_snapshots = *self.block_to_snapshot_mapping.index_mut(loop_1st_pred.index());
                        self.non_aliasing_objects.start_new_snapshot_snapshot_table_snapshot(
                            pred_snapshots.arrow_mut_2().alias_snapshot,
                            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
                        );
                        self.object_maps.start_new_snapshot_snapshot_table_snapshot(
                            pred_snapshots.arrow_mut_2().maps_snapshot,
                            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
                        );
                        self.memory
                            .start_new_snapshot_snapshot_table_snapshot(pred_snapshots.arrow_mut_2().memory_snapshot);
                        iterator.mark_loop_for_revisit();
                        compute_start_snapshot = false;
                    } else {
                        self.seal_and_discard();
                    }
                }
            }
        }
        let total_use_counts = FixedOpIndexSidetable::<SaturatedUint8>::new(
            self.graph.op_id_count() as usize,
            self.phase_zone,
            self.graph,
        );
        // Incorpoare load elimination decisions into int32-truncation data.
        let it = self.int32_truncated_loads.begin_mut();
        while map::ne(it, self.int32_truncated_loads.end_mut()) {
            let load_idx = it.arrow().first;
            let truncations = it.arrow().second.p();
            let replacement = self.get_replacement(load_idx);
            // We distinguish a few different cases.
            if !replacement.is_load_elimination() {
                // Case 1: This load is not going to be eliminated.
                total_use_counts.index_mut(load_idx).add_assign(self.graph.get_mut(load_idx).saturated_use_count);
                // Check if all uses we know so far, are all truncating uses.
                if total_use_counts.index_mut(load_idx).is_saturated()
                    || total_use_counts.index_mut(load_idx).get_unsaturated() as usize > truncations.size()
                {
                    // We do know that we cannot int32-truncate this load, so eliminate
                    // it from the candidates.
                    self.int32_truncated_loads.erase_tree_iterator(it.post_inc(0));
                    continue;
                }
                // Otherwise, keep this candidate.
                it.inc();
            } else {
                let replaced_by_idx = replacement.replacement();
                let replaced_by = self.graph.get_mut(replaced_by_idx);
                if !replaced_by.is::<{ OperationT::<LoadOp>::OPCODE as u8 }>() {
                    // Case 2: This load is replaced by a non-load (e.g. by the value
                    // stored that the load would read). This load cannot be truncated
                    // (because we are not going to have a load anymore), so eliminate it
                    // from the candidates.
                    self.int32_truncated_loads.erase_tree_iterator(it.post_inc(0));
                } else {
                    // Case 3: This load is replaced by another load, so the truncating
                    // and the total uses have to be merged into the replacing use.
                    let it2 = self.int32_truncated_loads.find_mut(replaced_by_idx.p());
                    if map::eq(it2, self.int32_truncated_loads.end_mut()) {
                        // Case 3a: The replacing load is not tracked, so we assume it has
                        // non-truncating uses, so we can also ignore this load.
                        self.int32_truncated_loads.erase_tree_iterator(it.post_inc(0));
                    } else {
                        // Case 3b: The replacing load might have be a candidate for int32
                        // truncation, we merge the information into that load.
                        total_use_counts
                            .index_mut(replaced_by_idx)
                            .add_assign(self.graph.get_mut(load_idx).saturated_use_count);
                        it2.arrow().second.insert_small_map_iterator(truncations.begin_mut(), truncations.end_mut());
                        self.int32_truncated_loads.erase_tree_iterator(it.post_inc(0));
                    }
                }
            }
        }
        // We have prepared everything and now extract the necessary replacement
        // information.
        let begin = self.int32_truncated_loads.begin_mut();
        let end = self.int32_truncated_loads.end_mut();
        while map::ne(begin, end) {
            'next: {
                let parts = begin.deref();
                let load_idx = parts.first.p();
                let int32_truncations = parts.second.p();
                if int32_truncations.empty() {
                    break 'next;
                }
                if total_use_counts.index_mut(*load_idx).is(int32_truncations.size() as i32) {
                    // All uses of this load are int32-truncating loads, so we replace them.
                    // DCHECK(get_replacement(load_idx).is_none() || get_replacement(load_idx).is_tagged_load_to_int32_load());
                    let begin_2 = int32_truncations.begin();
                    let end_2 = int32_truncations.end();
                    while !begin_2
                        .eq::<__tree_const_iterator<__value_type<OpIndex, OpIndex>, Ptr<TreeNodeOpIndex>>>(end_2.p())
                    {
                        let pair { first: change_idx, second: bitcast_idx } = *begin_2.deref();
                        *self.replacements.index_mut(change_idx).m() =
                            LoadEliminationReplacement::int32_truncation_elimination(*load_idx);
                        *self.replacements.index_mut(bitcast_idx).m() =
                            LoadEliminationReplacement::tagged_bitcast_elimination();
                        *self.replacements.index_mut(*load_idx).m() =
                            LoadEliminationReplacement::tagged_load_to_int32_load();
                        begin_2.inc();
                    }
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn process_block(&self, block: Ptr<Block>, compute_start_snapshot: bool) {
        if compute_start_snapshot {
            self.begin_block_no_for_loop_revisit(block);
        }
        if block.is_loop() && self.backedge_has_snapshot(block) {
            // Update the associated snapshot for the forward edge with the merged
            // snapshot information from the forward- and backward edge.
            // This will make sure that when evaluating whether a loop needs to be
            // revisited, the inner loop compares the merged state with the backedge
            // preventing us from exponential revisits for loops where the backedge
            // invalidates loads which are eliminatable on the forward edge.
            self.store_loop_snapshot_in_forward_predecessor(block);
        }
        let range = self.graph.operation_indices(block);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let op_idx = begin.deref();
                let op = self.graph.get_mut(op_idx);
                if should_skip_optimization_step() {
                    break 'next;
                }
                if should_skip_operation(op) {
                    break 'next;
                }
                match op.opcode {
                    Opcode::LoadTrustedPointer => {
                        if V8_FLAGS.turboshaft_trusted_load_elimination.to_value() {
                            self.process_trusted_load(op_idx, (*op).cast_mut::<LoadTrustedPointerOp>());
                        }
                    }
                    Opcode::Load => {
                        // Eliminate load or update state
                        self.process_load(op_idx, (*op).cast_mut::<LoadOp>());
                    }
                    Opcode::Store => {
                        // Update state (+ maybe invalidate aliases)
                        self.process_store(op_idx, (*op).cast_mut::<StoreOp>());
                    }
                    Opcode::Allocate => {
                        // Create new non-alias
                        self.process_allocate(op_idx, (*op).cast_mut::<AllocateOp>());
                    }
                    Opcode::Call => {
                        // Invalidate state (+ maybe invalidate aliases)
                        self.process_call(op_idx, (*op).cast_mut::<CallOp>());
                    }
                    Opcode::AssumeMap => {
                        // Update known maps
                        self.process_assume_map(op_idx, (*op).cast_mut::<AssumeMapOp>());
                    }
                    Opcode::Change => {
                        // Check for tagged -> word32 load replacement
                        self.process_change(op_idx, (*op).cast_mut::<ChangeOp>());
                    }
                    Opcode::WordBinop => {
                        // A word_binop should never invalidate aliases (since the only time when
                        // it should take a non-aliasing object as input is for Smi checks).
                        self.dcheck_word_binop(op_idx, (*op).cast_mut::<WordBinopOp>());
                    }
                    Opcode::FrameState
                    | Opcode::DeoptimizeIf
                    | Opcode::Comparison
                    | Opcode::TrapIf
                    | Opcode::WasmTrap => {
                        // We explicitly break for these opcodes so that we don't call
                        // invalidate_all_non_aliasing_inputs on their inputs, since they don't
                        // really create aliases. (and also, they don't write so it's
                        // fine to break)
                        rt::dcheck!(!op.effects().can_write());
                    }
                    Opcode::Deoptimize | Opcode::Return => {
                        // We explicitly break for these opcodes so that we don't call
                        // invalidate_all_non_aliasing_inputs on their inputs, since they are block
                        // terminators without successors, meaning that it's not useful for the
                        // rest of the analysis to invalidate anything here.
                        // DCHECK(op.is_block_terminator() && successor_blocks(op).empty());
                    }
                    Opcode::AtomicRMW => {
                        self.process_atomic_rmw(op_idx, (*op).cast_mut::<AtomicRMWOp>());
                    }
                    Opcode::CatchBlockBegin => {
                        // Throwing an exception can have arbitrary side effects (e.g., via
                        // debugger pause-on-exception), even when the throwing operation itself
                        // does not have `can_write` effects on its non-throwing path.
                        self.memory.invalidate_maybe_aliasing(OptionalOpIndex::nullopt());
                    }
                    Opcode::Retain
                    | Opcode::DidntThrow
                    | Opcode::CheckException
                    | Opcode::AtomicWord32Pair
                    | Opcode::MemoryBarrier
                    | Opcode::Parameter
                    | Opcode::DebugBreak
                    | Opcode::JSStackCheck
                    | Opcode::WasmStackCheck
                    | Opcode::Simd128LaneMemory
                    | Opcode::GlobalSet
                    | Opcode::ArraySet
                    | Opcode::StructSet
                    | Opcode::SetStackPointer
                    | Opcode::MemoryCopy
                    | Opcode::MemoryFill
                    | Opcode::WasmIncCoverageCounter
                    | Opcode::WasmFXArgBuffer => {}
                    _ => {
                        // Operations that `can_write` should invalidate the state. All such
                        // operations should be already handled above, which means that we don't
                        // need a `if (can_write) { invalidate(); }` here.
                        check!(!op.effects().can_write(), c"!op.Effects().can_write()");
                        self.invalidate_all_non_aliasing_inputs(op);
                    }
                }
                let t = op.effects();
                if t.can_allocate_bit() {
                    // String maps can be invalidated by the GC. Unfortunately, there is no
                    // way to know if a particular load at offset 0 loads a string map or not.
                    // So, to be safe, we invalidate every load at offset 0 whenever we see an
                    // allocation.
                    self.memory.invalidate_potential_loaded_string_maps();
                    self.wipe_all_maps();
                }
            }
            begin.inc();
        }
        self.finish_block(block);
    }
}

/// Returns true if replacing a Load with a RegisterRepresentation
/// {expected_reg_rep} and MemoryRepresentation of {expected_loaded_repr} with an
/// operation with RegisterRepresentation {actual} is valid. For instance,
/// replacing an operation that returns a Float64 by one that returns a Word64 is
/// not valid. Similarly, replacing a Tagged with an untagged value is probably
/// not valid because of the GC.
pub unsafe fn rep_is_compatible(
    actual: RegisterRepresentation,
    expected_reg_repr: RegisterRepresentation,
    expected_loaded_repr: MemoryRepresentation,
) -> bool {
    if expected_loaded_repr.size_in_bytes()
        != MemoryRepresentation::from_register_representation(actual, true).size_in_bytes()
    {
        // The replacement was truncated when being stored or should be truncated
        // (or sign-extended) during the load. Since we don't have enough
        // truncations operators in Turboshaft (eg, we don't have Int32 to Int8
        // truncation), we just prevent load elimination in this case.

        // TODO(dmercadier): add more truncations operators to Turboshaft, and
        // insert the correct truncation when there is a mismatch between
        // {expected_loaded_repr} and {actual}.

        return false;
    }
    // Ideally, this should be a DCHECK, since MemoryRepresentation is part of
    // MemoryAddress, and compatible MemoryRepresentations imply compatible
    // RegisterRerpesentations. However, Turbofan sometimes creates an
    // Int64Constant/Int32Constant to represent a Smi, and then stores it with
    // Tagged MemoryRepresentation; thus we reach this point with incompatible
    // RegisterRepresentations.
    // TODO(manoskouk): Make this into a DCHECK in process_load when possible.
    representations::eq(expected_reg_repr.base, actual.base)
}

impl LateLoadEliminationAnalyzer {
    pub unsafe fn process_load(&self, op_idx: OpIndex, load: Ptr<LoadOp>) {
        if load.kind.is_atomic() && V8_FLAGS.wasm_shared.to_value() {
            self.memory.invalidate_everything();
            return;
        }
        if !load.kind.load_eliminable() {
            return;
        }
        if load.kind.is_atomic() {
            self.memory.invalidate_op_index(load.base(), load.index(), load.offset);
            return;
        }
        // We need to insert the load into the truncation mapping as a key, because
        // all loads need to be revisited during processing.
        self.int32_truncated_loads.index_copy(op_idx.p());
        let existing = self.memory.find(load);
        if existing.valid() {
            let replacement = self.graph.get_mut(existing);
            // DCHECK_EQ(replacement.outputs_rep().size(), 1);
            // DCHECK_EQ(load.outputs_rep().size(), 1);
            if rep_is_compatible(*replacement.outputs_rep().index(0), *load.outputs_rep().index(0), load.loaded_rep) {
                *self.replacements.index_mut(op_idx).m() = LoadEliminationReplacement::load_elimination(existing);
                return;
            }
        }
        // Reset the replacement of {op_idx} to Invalid, in case a previous visit of a
        // loop has set it to something else.
        *self.replacements.index_mut(op_idx).m() = LoadEliminationReplacement::none();
        // TODO(dmercadier): if we precisely track maps, then we could know from the
        // map what we are loading in some cases. For instance, if the elements_kind
        // of the map is *_DOUBLE_ELEMENTS, then a load at offset
        // JSObject::ELEMENTS_OFFSET always load a FixedDoubleArray, with map
        // fixed_double_array_map.

        let base = self.graph.get_mut(load.base()).try_cast_mut::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
        if !base.is_null() && matches!(base.kind, ConstantOpKind::External) {
            return;
        }
        self.memory.insert_load_op(load, op_idx);
    }

    pub unsafe fn process_trusted_load(&self, op_idx: OpIndex, load: Ptr<LoadTrustedPointerOp>) {
        // We need to insert the load into the truncation mapping as a key, because
        // all loads need to be revisited during processing.
        self.int32_truncated_loads.index_copy(op_idx.p());
        let existing = self.memory.find_load_trusted_pointer_op(load);
        if existing.valid() {
            // All trusted loads have the same representation and they can't alias with
            // any other loads.
            // DCHECK(replacement.Is<LoadTrustedPointerOp>());
            // DCHECK_EQ(replacement.outputs_rep(), load.outputs_rep());
            *self.replacements.index_mut(op_idx).m() = LoadEliminationReplacement::load_elimination(existing);
            return;
        }
        // Reset the replacement of {op_idx} to Invalid, in case a previous visit of a
        // loop has set it to something else.
        *self.replacements.index_mut(op_idx).m() = LoadEliminationReplacement::none();
        self.memory.insert_load_trusted_pointer_op(load, op_idx);
    }

    pub unsafe fn process_store(&self, op_idx: OpIndex, store: Ptr<StoreOp>) {
        if store.memory_order().has_value() && V8_FLAGS.wasm_shared.to_value() {
            // The conservative approach (easier to implement, but eliminates less): we
            // need to invalidate all addresses that could be loaded afterwards with a
            // SeqCst Load.
            self.memory.invalidate_everything();
            // TODO(manoskouk): The optimized approach (harder to implement, but
            // eliminates more): We need to add a field allow_seq_cst_replacement to
            // keys. We set this field to true in the beginning.  Only if this field is
            // true should a seq_cst load be eliminated. The DisallowSeqCstReplacement
            // should iterate all valid keys, and set their allow_seq_cst_replacement
            // bit to false.

            // Updating aliases if the value stored was known as non-aliasing.
            self.invalidate_if_alias(store.value());
            return;
        }
        // If we have a raw base and we allow those to be inner pointers, we can
        // overwrite arbitrary values and need to invalidate anything that is
        // potentially aliasing.
        let invalidate_maybe_aliasing =
            !store.kind.tagged_base_bit() && matches!(self.raw_base_assumption, RawBaseAssumption::MaybeInnerPointer);
        if invalidate_maybe_aliasing {
            self.memory.invalidate_maybe_aliasing(OptionalOpIndex::from_op_index(store.base()));
        }
        if !store.kind.load_eliminable() {
            return;
        }
        // Updating the known stored values.
        if !invalidate_maybe_aliasing {
            self.memory.invalidate(store);
        }
        self.memory.insert(store);
        // Updating aliases if the value stored was known as non-aliasing.
        let value = store.value();
        if self.non_aliasing_objects.has_key_for(value) {
            self.non_aliasing_objects.set(value, false);
        }
        // If we just stored a map, invalidate all object_maps.
        if store.offset as usize == offset_of!(HeapObject, map) && !store.index().valid() {
            self.wipe_all_maps();
        }
    }

    pub unsafe fn wipe_all_maps(&self) {
        let begin = self.object_maps.begin();
        let end = self.object_maps.end();
        while ne(begin.p(), end.p()) {
            let it = *begin.deref();
            <SnapshotTable<MapMaskAndOr>>::set(
                &self.object_maps,
                it.second,
                MapMaskAndOr { or: 0, and: u64::MAX as usize },
            );
            begin.inc();
        }
    }

    pub unsafe fn process_atomic_rmw(&self, op_idx: OpIndex, store: Ptr<AtomicRMWOp>) {
        if !V8_FLAGS.wasm_shared.to_value() {
            if representations::eq(store.base_rep.base, RegisterRepresentation::word_ptr().base) {
                return;
            }
            self.memory.invalidate_maybe_aliasing(OptionalOpIndex::from_op_index(store.base().base));
            return;
        }
        self.memory.invalidate_everything();
        // Updating aliases if the value stored was known as non-aliasing.
        self.invalidate_if_alias(store.value());
    }

    /// Since we only loosely keep track of what can or can't alias, we assume that
    /// anything that was guaranteed to not alias with anything (because it's in
    /// {non_aliasing_objects}) can alias with anything when coming back from the
    /// call if it was an argument of the call.
    pub unsafe fn process_call(&self, op_idx: OpIndex, op: Ptr<CallOp>) {
        let callee = self.graph.get_mut(op.callee().base);
        // Some builtins do not create aliases and do not invalidate existing
        // memory, and some even return fresh objects. For such cases, we don't
        // invalidate the state, and record the non-alias if any.
        let builtin_id = try_get_builtin_id(callee.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(), self.broker);
        if builtin_id.to_bool() {
            match *builtin_id.deref_mut() {
                builtin::CreateShallowObjectLiteral => {
                    // This builtin creates a fresh non-aliasing object.
                    self.non_aliasing_objects.set(op_idx, true);
                    return;
                }
                _ => {}
            }
        }
        // Not a builtin call, or not a builtin that we know doesn't invalidate
        // memory.
        self.invalidate_all_non_aliasing_inputs(op.base.base.p());
        // Keep in mind that "can_write" really means "can write to already allocated
        // memory" and excludes writes to memory that the call itself allocates.
        // Hence, invalidate_all_non_aliasing_inputs must be called before this can_write
        // bailout, to account for the fact that some builtins may create fresh
        // objects that copy their inputs, thus creating aliases.
        if !op.effects().can_write() {
            return;
        }
        // The call could modify arbitrary memory, so we invalidate every
        // potentially-aliasing object.
        self.memory.invalidate_maybe_aliasing(OptionalOpIndex::nullopt());
        // This call could transition objects, thus invalidating their maps.
        // TODO(dmercadier): we should only wipe unstable maps here, except that we
        // don't know which maps are stable or not because we compact maps in
        // MapMaskAndOr. I'm really not sure how much benefits this MapMaskAndOr
        // structure brings, so we could instead consider to record exact maps, in
        // which case we'd be able to only invalidate unstable ones.
        self.wipe_all_maps();
    }

    /// The only time an Allocate should flow into a word_binop is for Smi checks
    /// (which, by the way, should be removed by MachineOptimizationReducer (since
    /// Allocate never returns a Smi), but there is no guarantee that this happens
    /// before load elimination). So, there is no need to invalidate non-aliases, and
    /// we just DCHECK in this function that indeed, nothing else than a Smi check
    /// happens on non-aliasing objects.
    pub unsafe fn dcheck_word_binop(&self, op_idx: OpIndex, binop: Ptr<WordBinopOp>) {}

    pub unsafe fn invalidate_all_non_aliasing_inputs(&self, op: Ptr<Operation>) {
        let range = op.inputs();
        for input in rt::values(range.begin(), range.end()) {
            self.invalidate_if_alias(input);
        }
    }

    pub unsafe fn invalidate_if_alias(&self, op_idx: OpIndex) {
        let key = self.non_aliasing_objects.try_get_key_for(op_idx);
        if key.base.base.base.base.base.has_value()
            && *<SnapshotTable<bool>>::get(&self.non_aliasing_objects, *key.deref_mut_2())
        {
            <SnapshotTable<bool>>::set(&self.non_aliasing_objects, *key.deref_mut_2(), false);
        }
        let frame_state =
            self.graph.get_mut(op_idx).try_cast_mut::<FrameStateOp, { OperationT::<FrameStateOp>::OPCODE as u8 }>();
        if !frame_state.is_null() {
            // We also mark the arguments of FrameState passed on to calls as
            // potentially-aliasing, because they could be accessed by the caller with a
            // function_name.arguments[index].
            // TODO(dmercadier): this is more conservative that we'd like, since only a
            // few functions use .arguments. Using a native-context-specific protector
            // for .arguments might allow to avoid invalidating frame states' content.
            // Actually, FrameStates should know if they are inlined or not, and they
            // should know what their inputs are (ie, locals, parameters, etc.). So, we
            // should be able to inspect FrameStates and invalidate only Parameters.
            let range = frame_state.inputs_frame_state_op();
            for input in rt::values(range.begin(), range.end()) {
                self.invalidate_if_alias(input);
            }
        }
    }

    pub unsafe fn process_allocate(&self, op_idx: OpIndex, p2: Ptr<AllocateOp>) {
        self.non_aliasing_objects.set(op_idx, true);
    }

    pub unsafe fn process_assume_map(&self, op_idx: OpIndex, assume_map: Ptr<AssumeMapOp>) {
        let object = assume_map.heap_object().base;
        self.object_maps
            .set(object, combine_min_max(self.object_maps.get(object), compute_min_max_hash(assume_map.maps)));
    }
}

pub unsafe fn is_int32_truncated_load_pattern(
    graph: Ptr<Graph>,
    change_idx: OpIndex,
    change: Ptr<ChangeOp>,
    bitcast_idx: Ptr<OpIndex>,
    load_idx: Ptr<OpIndex>,
) -> bool {
    rt::dcheck!(change_idx.eq(graph.index(change.base.base.base.p())));
    if !change.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT::<ChangeOp, 0xffffffff000000ff, 281526516318285>::VALUE }>() {
        return false;
    }
    let bitcast = graph.get(change.input::<Untagged>().base).try_cast_op_mask_t::<TaggedBitcastOp, { OP_MASK_T_MASK_72057589742960895 }, { OpMaskT::<TaggedBitcastOp, 0xffffff000000ff, 285881613156432>::VALUE }>();
    if bitcast.is_null() {
        return false;
    }
    // We require that the bitcast has no other uses. This could be slightly
    // generalized by allowing multiple int32-truncating uses, but that is more
    // expensive to detect and it is very unlikely that we ever see such a case
    // (e.g. because of GVN).
    if !bitcast.saturated_use_count.is(1) {
        return false;
    }
    let load = graph.get(bitcast.input()).try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>();
    if load.is_null() {
        return false;
    }
    if load.loaded_rep.size_in_bytes_log2() != MemoryRepresentation::int32().size_in_bytes_log2() {
        return false;
    }
    if !bitcast_idx.is_null() {
        *bitcast_idx.m() = change.input::<Untagged>().base;
    }
    if !load_idx.is_null() {
        *load_idx.m() = bitcast.input();
    }
    true
}

impl LateLoadEliminationAnalyzer {
    pub unsafe fn process_change(&self, op_idx: OpIndex, change: Ptr<ChangeOp>) {
        // We look for this special case:
        // truncate_word64_to_word32(bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(load(x))) =>
        // load(x)
        // where the new Load uses Int32 rather than the tagged representation.
        let mut bitcast_idx = OpIndex::new();
        let mut load_idx = OpIndex::new();
        if is_int32_truncated_load_pattern(self.graph, op_idx, change, bitcast_idx.p(), load_idx.p()) {
            let to = self.int32_truncated_loads.index_copy(load_idx.p()).index(op_idx.p());
            *to.m() = bitcast_idx;
        }
        self.invalidate_if_alias(change.input::<Untagged>().base);
    }

    pub unsafe fn finish_block(&self, block: Ptr<Block>) {
        let mut t = LateLoadEliminationAnalyzerSnapshot {
            alias_snapshot: self.non_aliasing_objects.seal(),
            maps_snapshot: self.object_maps.seal(),
            memory_snapshot: self.memory.seal(),
        };
        self.block_to_snapshot_mapping
            .index_mut(block.index())
            .assign_value_4::<LateLoadEliminationAnalyzerSnapshot>(t.p());
    }

    /// Seals the current snapshot, but discards it. This is used when considering
    /// whether a loop should be revisited or not: we recompute the loop header's
    /// snapshots, and then revisit the loop if the snapshots contain
    /// modifications. If the snapshots are unchanged, we discard them and don't
    /// revisit the loop.
    pub unsafe fn seal_and_discard(&self) {
        self.non_aliasing_objects.seal();
        self.object_maps.seal();
        self.memory.seal();
    }

    pub unsafe fn store_loop_snapshot_in_forward_predecessor(&self, loop_header: Ptr<Block>) {
        let non_aliasing_snapshot = self.non_aliasing_objects.seal();
        let object_maps_snapshot = self.object_maps.seal();
        let memory_snapshot = self.memory.seal();
        self.block_to_snapshot_mapping
            .index_mut(loop_header.last_predecessor().neighboring_predecessor().index())
            .assign_value_4::<LateLoadEliminationAnalyzerSnapshot>(Ptr::to(&mut LateLoadEliminationAnalyzerSnapshot {
            alias_snapshot: non_aliasing_snapshot,
            maps_snapshot: object_maps_snapshot,
            memory_snapshot,
        }));
        self.non_aliasing_objects.start_new_snapshot_snapshot_table_snapshot(
            non_aliasing_snapshot,
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        self.object_maps.start_new_snapshot_snapshot_table_snapshot(
            object_maps_snapshot,
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        self.memory.start_new_snapshot_snapshot_table_snapshot(memory_snapshot);
    }

    /// Returns true if the loop's backedge already has snapshot data (meaning that
    /// it was already visited).
    // DCHECK(loop_header.is_loop());
    pub unsafe fn backedge_has_snapshot(&self, loop_header: Ptr<Block>) -> bool {
        self.block_to_snapshot_mapping
            .index(loop_header.last_predecessor().index())
            .cast::<__optional_storage_base<
                LateLoadEliminationAnalyzerSnapshot,
                OptionalDestructBaseTrue<LateLoadEliminationAnalyzerSnapshot>,
            >>()
            .has_value_2()
    }

    /// begin_block initializes the various SnapshotTables for {block}, and returns
    /// true if {block} is a loop that should be revisited.
    pub unsafe fn begin_block_no_for_loop_revisit(&self, block: Ptr<Block>) -> bool {
        // DCHECK_IMPLIES(for_loop_revisit, block->is_loop() &&
        //     block_to_snapshot_mapping[block->last_predecessor()->index()] .has_value());
        // Collect the snapshots of all predecessors.
        self.predecessor_alias_snapshots.clear();
        self.predecessor_maps_snapshots.clear();
        self.predecessor_memory_snapshots.clear();
        let range = block.predecessors_iterable();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let p = begin.deref();
                let pred_snapshots = *self.block_to_snapshot_mapping.index_mut(p.index());
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                // DCHECK_IMPLIES(!pred_snapshots.has_value(), block->is_loop() && block->last_predecessor() == p);
                if !pred_snapshots.base.has_value_2() {
                    // DCHECK(!for_loop_revisit);
                    break 'next;
                }
                // Note that the backedge snapshot of an inner loop in kFirstVisit will
                // also be taken into account if we are in the kSecondVisit of an outer
                // loop. The data in the backedge snapshot could be out-dated, but if it
                // is, then it's fine: if the backedge of the outer-loop was more
                // restrictive than its forward incoming edge, then the forward incoming
                // edge of the inner loop should reflect this restriction.
                self.predecessor_alias_snapshots.push_back_copy(pred_snapshots.arrow_mut_2().alias_snapshot.p());
                self.predecessor_memory_snapshots.push_back_copy(pred_snapshots.arrow_mut_2().memory_snapshot.p());
                self.predecessor_maps_snapshots.push_back_copy(pred_snapshots.arrow_mut_2().maps_snapshot.p());
            }
            begin.inc();
        }
        // Note that predecessors are in reverse order, which means that the backedge
        // is at offset 0.
        let loop_needs_revisit = false;
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_aliases =
            move |key: SnapshotTableKey<bool, NoKeyData>, predecessors: Vector<bool>| all_of(predecessors);
        self.non_aliasing_objects.start_new_snapshot_closure_no_change_callback(
            vector_of(self.predecessor_alias_snapshots.p()).to_vector(),
            merge_aliases,
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        let merge_maps =
            move |key: SnapshotTableKey<MapMaskAndOr, NoKeyData>, predecessors: Vector<MapMaskAndOr>| -> MapMaskAndOr {
                let mut minmax = MapMaskAndOr::new();
                for pred in rt::values(predecessors.begin(), predecessors.end()) {
                    if is_empty(pred) {
                        // One of the predecessors doesn't have maps for this object, so we have
                        // to assume that this object could have any map.
                        minmax = MapMaskAndOr { or: 0, and: u64::MAX as usize };
                        break;
                    }
                    minmax = combine_min_max(minmax, pred);
                }
                minmax
            };
        self.object_maps.start_new_snapshot_closure_no_change_callback(
            vector_of(self.predecessor_maps_snapshots.p()).to_vector(),
            merge_maps,
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        // Merging for {memory} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory = move |key: SnapshotTableKeyOpIndex, predecessors: Vector<OpIndex>| {
            if all_equal(predecessors) { *predecessors.index(0) } else { OpIndex::invalid() }
        };
        self.memory.start_new_snapshot_with_merge_fun(
            vector_of(self.predecessor_memory_snapshots.p()).to_vector(),
            merge_memory,
        );
        if block.is_loop() {
            return loop_needs_revisit;
        }
        false
    }

    pub unsafe fn begin_block_for_loop_revisit(&self, block: Ptr<Block>) -> bool {
        // DCHECK_IMPLIES(for_loop_revisit, block->is_loop() &&
        //     block_to_snapshot_mapping[block->last_predecessor()->index()] .has_value());
        // Collect the snapshots of all predecessors.
        self.predecessor_alias_snapshots.clear();
        self.predecessor_maps_snapshots.clear();
        self.predecessor_memory_snapshots.clear();
        let range = block.predecessors_iterable();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let p = begin.deref();
                let pred_snapshots = *self.block_to_snapshot_mapping.index_mut(p.index());
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                // DCHECK_IMPLIES(!pred_snapshots.has_value(), block->is_loop() && block->last_predecessor() == p);
                if !pred_snapshots.base.has_value_2() {
                    // DCHECK(!for_loop_revisit);
                    break 'next;
                }
                // Note that the backedge snapshot of an inner loop in kFirstVisit will
                // also be taken into account if we are in the kSecondVisit of an outer
                // loop. The data in the backedge snapshot could be out-dated, but if it
                // is, then it's fine: if the backedge of the outer-loop was more
                // restrictive than its forward incoming edge, then the forward incoming
                // edge of the inner loop should reflect this restriction.
                self.predecessor_alias_snapshots.push_back_copy(pred_snapshots.arrow_mut_2().alias_snapshot.p());
                self.predecessor_memory_snapshots.push_back_copy(pred_snapshots.arrow_mut_2().memory_snapshot.p());
                self.predecessor_maps_snapshots.push_back_copy(pred_snapshots.arrow_mut_2().maps_snapshot.p());
            }
            begin.inc();
        }
        // Note that predecessors are in reverse order, which means that the backedge
        // is at offset 0.
        let backedge_offset: i32 = 0;
        let forward_edge_offset: i32 = 1;
        let mut loop_needs_revisit = false;
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_aliases = {
            let loop_needs_revisit = loop_needs_revisit.p();
            move |key: SnapshotTableKey<bool, NoKeyData>, predecessors: Vector<bool>| -> bool {
                if *predecessors.index(forward_edge_offset as usize) && !*predecessors.index(backedge_offset as usize) {
                    // The backedge doesn't think that {key} is no-alias, but the loop
                    // header previously thought it was --> need to revisit.
                    *loop_needs_revisit.m() = true;
                }
                all_of(predecessors)
            }
        };
        self.non_aliasing_objects.start_new_snapshot_closure_no_change_callback(
            vector_of(self.predecessor_alias_snapshots.p()).to_vector(),
            merge_aliases,
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        let merge_maps = {
            let loop_needs_revisit = loop_needs_revisit.p();
            move |key: SnapshotTableKey<MapMaskAndOr, NoKeyData>, predecessors: Vector<MapMaskAndOr>| -> MapMaskAndOr {
                let mut minmax = MapMaskAndOr::new();
                for pred in rt::values(predecessors.begin(), predecessors.end()) {
                    if is_empty(pred) {
                        // One of the predecessors doesn't have maps for this object, so we have
                        // to assume that this object could have any map.
                        minmax = MapMaskAndOr { or: 0, and: u64::MAX as usize };
                        break;
                    }
                    minmax = combine_min_max(minmax, pred);
                }
                if minmax.ne(*predecessors.index(forward_edge_offset as usize)) {
                    *loop_needs_revisit.m() = true;
                }
                minmax
            }
        };
        self.object_maps.start_new_snapshot_closure_no_change_callback(
            vector_of(self.predecessor_maps_snapshots.p()).to_vector(),
            merge_maps,
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        // Merging for {memory} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory = {
            let loop_needs_revisit = loop_needs_revisit.p();
            move |key: SnapshotTableKeyOpIndex, predecessors: Vector<OpIndex>| -> OpIndex {
                if predecessors.index(forward_edge_offset as usize).valid()
                    && (*predecessors.index(backedge_offset as usize))
                        .ne(*predecessors.index(forward_edge_offset as usize))
                {
                    // {key} had a value in the loop header, but the backedge and the forward
                    // edge don't agree on its value, which means that the loop invalidated
                    // some memory data, and thus needs to be revisited.
                    *loop_needs_revisit.m() = true;
                }
                if all_equal(predecessors) { *predecessors.index(0) } else { OpIndex::invalid() }
            }
        };
        self.memory.start_new_snapshot_with_merge_fun(
            vector_of(self.predecessor_memory_snapshots.p()).to_vector(),
            merge_memory,
        );
        if block.is_loop() {
            return loop_needs_revisit;
        }
        false
    }
}
