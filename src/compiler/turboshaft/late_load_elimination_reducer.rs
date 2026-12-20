// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/late-load-elimination-reducer.cc, src/compiler/turboshaft/late-load-elimination-reducer.h

use crate::builtin_definitions::builtin;
use crate::imports::cout;
use crate::include::v8_maybe::New;
use crate::lib::map;
use crate::lib::functional::equal_to;
use crate::lib::map::{MapIteratorOpIndexMap, MapOpIndex, MapOpIndexMap, ne};
use crate::lib::optional::{OptionalDestructBaseTrue, __optional_storage_base, optional};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::tree::{TreeNodeOpIndex, __tree_const_iterator, __tree_node};
use crate::lib::utility::{PairOpIndexConst, pair};
use crate::opaque::{ValueTypeOpIndex, __value_type};
use crate::src::base::container_utils::{all_equal, all_of};
use crate::src::base::doubly_threaded_list::{
    DoublyThreadedList, DoublyThreadedListIterator, NextWithTnb, NonEmpty, PrevWithTnb,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::check;
use crate::src::base::small_map::{SmallMapConstIteratorOpIndex, SmallMapMap, select_equal_key_equal_key};
use crate::src::base::template_meta_programming::list::{List1, List1GraphVisitor, List1_2};
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::compiler::heap_refs::{MapRef, ObjectRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::representations;
use crate::src::compiler::turboshaft::analyzer_iterator::AnalyzerIterator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer, Data, EmitProjectionReducer,
    GraphEmitter, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{
    BranchEliminationReducer, Construct, Destroy, PhaseZone,
};
use crate::src::compiler::turboshaft::copying_phase::{Analyze, GraphVisitor, ModifiableInputGraph, ReduceAssumeMap};
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{
    BlockIndex, None_, OpIndex, OptionalOpIndex, Untagged, V, eq, print_optional_op_index,
};
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducerValueNumberingReducer;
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
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedOpIndexSidetable, FixedSidetable};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, NoChangeCallback, NoKeyData, OnNewKey, OnValueChange, SnapshotTable, SnapshotTableKey,
    SnapshotTableKeyOpIndex, SnapshotTableOpIndexKeyData, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::snapshot_table_opindex::SparseOpIndexSnapshotTable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMapBaseData, ZoneAbslFlatHashMapOpIndexDoublyThreadedList,
    ZoneAbslFlatHashMapOpIndexSnapshotTableKey, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBaseData, RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo, RawHashSetIteratorMemoryAddress,
    RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData, RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr,
    RawHashSetOpIndexDoublyThreadedList, RawHashSetOpIndexSnapshotTableKey, ne_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{AbslHashValue, Hash, HashStateBase, MixingHashState};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor;
use rt::offset_of;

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
    let mut hash = ObjectRef::hash_value(&raw const map.base.base);
    hash ^= hash >> 12;
    hash ^= hash << 25;
    hash ^= hash >> 27;
    hash.wrapping_mul(0x2545f4914f6cdd1d)
}

#[inline]
pub unsafe fn compute_min_max_hash(maps: ZoneCompactSet<MapRef>) -> MapMaskAndOr {
    let mut minmax = MapMaskAndOr::new();
    let mut begin = ZoneCompactSet::<MapRef>::begin(&raw const maps);
    let end = ZoneCompactSet::<MapRef>::end(&raw const maps);
    while begin.ne(end) {
        let map = begin.deref();
        let hash = compute_map_hash(map);
        minmax.or |= hash;
        minmax.and &= hash;
        ZoneCompactSetConstIterator::inc(&raw mut begin);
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
pub unsafe fn absl_hash_value(h: MixingHashState, mem: *const MemoryAddress) -> MixingHashState {
    HashStateBase::combine_with_value_op_index_optional_op_index(
        h,
        (*mem).base,
        (*mem).index,
        &raw const (*mem).offset,
        &raw const (*mem).element_size_log2,
        &(*mem).representation.value(),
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

rt::forward!(MixingHashState as AbslHashValue<*const MemoryAddress>: absl_hash_value(h: Self, mem: *const MemoryAddress) -> Self = absl_hash_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyData {
    pub mem: MemoryAddress,
    /// Pointers to the previous and the next Keys at the same base.
    pub prev_same_base: *mut SnapshotTableKeyOpIndex,
    pub next_same_base: SnapshotTableKeyOpIndex,
    /// Pointers to either the next/previous Keys at the same offset.
    pub prev_same_offset: *mut SnapshotTableKeyOpIndex,
    pub next_same_offset: SnapshotTableKeyOpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetListTraits {
    pub _empty: u8,
}

impl OffsetListTraits {
    #[inline]
    pub unsafe fn prev(mut t: SnapshotTableKeyOpIndex) -> *mut *mut SnapshotTableKeyOpIndex {
        &raw mut (*SnapshotTableKeyOpIndex::data(&raw mut t)).prev_same_offset
    }

    #[inline]
    pub unsafe fn next(mut t: SnapshotTableKeyOpIndex) -> *mut SnapshotTableKeyOpIndex {
        &raw mut (*SnapshotTableKeyOpIndex::data(&raw mut t)).next_same_offset
    }

    #[inline]
    pub unsafe fn non_empty(t: SnapshotTableKeyOpIndex) -> bool { t.valid() }
}

rt::forward!(OffsetListTraits as PrevWithTnb<SnapshotTableKeyOpIndex>: prev(t: SnapshotTableKeyOpIndex) -> *mut *mut SnapshotTableKeyOpIndex = Self::prev);
rt::forward!(OffsetListTraits as NextWithTnb<SnapshotTableKeyOpIndex>: next(t: SnapshotTableKeyOpIndex) -> *mut SnapshotTableKeyOpIndex = Self::next);
rt::forward!(OffsetListTraits as NonEmpty<SnapshotTableKeyOpIndex>: non_empty(t: SnapshotTableKeyOpIndex) -> bool = Self::non_empty);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseListTraits {
    pub _empty: u8,
}

impl BaseListTraits {
    #[inline]
    pub unsafe fn prev(mut t: SnapshotTableKeyOpIndex) -> *mut *mut SnapshotTableKeyOpIndex {
        &raw mut (*SnapshotTableKeyOpIndex::data(&raw mut t)).prev_same_base
    }

    #[inline]
    pub unsafe fn next(mut t: SnapshotTableKeyOpIndex) -> *mut SnapshotTableKeyOpIndex {
        &raw mut (*SnapshotTableKeyOpIndex::data(&raw mut t)).next_same_base
    }

    #[inline]
    pub unsafe fn non_empty(t: SnapshotTableKeyOpIndex) -> bool { t.valid() }
}

rt::forward!(BaseListTraits as PrevWithTnb<SnapshotTableKeyOpIndex>: prev(t: SnapshotTableKeyOpIndex) -> *mut *mut SnapshotTableKeyOpIndex = Self::prev);
rt::forward!(BaseListTraits as NextWithTnb<SnapshotTableKeyOpIndex>: next(t: SnapshotTableKeyOpIndex) -> *mut SnapshotTableKeyOpIndex = Self::next);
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
    pub unsafe fn new() -> Self {
        Self {
            with_offsets: DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::new(),
            with_indices: DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::new(),
        }
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::construct_move(
            &raw mut (*this).with_offsets,
            &raw mut (*other).with_offsets,
        );
        DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::construct_move(
            &raw mut (*this).with_indices,
            &raw mut (*other).with_indices,
        );
    }
}

rt::forward!(BaseData as ConstructMove<*mut BaseData, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);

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
    ///     bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(Load(x, Tagged)))
    /// =>
    /// Load(x, Int32)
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
    pub non_aliasing_objects: *mut SparseOpIndexSnapshotTable<bool>,
    pub object_maps: *mut SparseOpIndexSnapshotTable<MapMaskAndOr>,
    pub replacements: *mut FixedOpIndexSidetable<LoadEliminationReplacement>,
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

impl MemoryContentTable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashMapOpIndexDoublyThreadedList::destroy(&raw mut (*this).offset_keys);
        ZoneAbslFlatHashMapBaseData::destroy(&raw mut (*this).base_keys);
        ZoneAbslFlatHashMapOpIndexSnapshotTableKey::destroy(&raw mut (*this).all_keys);
        ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::destroy::<8, 8>(
            this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        non_aliasing_objects: *mut SparseOpIndexSnapshotTable<bool>,
        object_maps: *mut SparseOpIndexSnapshotTable<MapMaskAndOr>,
        replacements: *mut FixedOpIndexSidetable<LoadEliminationReplacement>,
    ) {
        ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::construct(
            this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
            zone,
        );
        (*this).non_aliasing_objects = non_aliasing_objects;
        (*this).object_maps = object_maps;
        (*this).replacements = replacements;
        ZoneAbslFlatHashMapOpIndexSnapshotTableKey::construct(&raw mut (*this).all_keys, zone, 0);
        ZoneAbslFlatHashMapBaseData::construct(&raw mut (*this).base_keys, zone, 0);
        ZoneAbslFlatHashMapOpIndexDoublyThreadedList::construct(&raw mut (*this).offset_keys, zone, 0);
        (*this).index_keys = DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::new();
    }

    #[inline]
    pub unsafe fn on_new_key(this: *mut Self, key: SnapshotTableKeyOpIndex, value: OpIndex) {
        if value.valid() {
            Self::add_key_in_base_offset_maps(this, key);
        }
    }

    #[inline]
    pub unsafe fn on_value_change(
        this: *mut Self,
        key: SnapshotTableKeyOpIndex,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        if old_value.valid() && !new_value.valid() {
            Self::remove_key_from_base_offset_maps(this, key);
        } else if new_value.valid() && !old_value.valid() {
            Self::add_key_in_base_offset_maps(this, key);
        }
    }

    /// Invalidate all previous known memory that could alias with {store}.
    #[inline]
    pub unsafe fn invalidate(this: *mut Self, store: *const StoreOp) {
        Self::invalidate_op_index(this, StoreOp::base(store), StoreOp::index(store), (*store).offset);
    }

    #[inline]
    pub unsafe fn invalidate_op_index(this: *mut Self, mut base: OpIndex, index: OptionalOpIndex, offset: i32) {
        base = Self::resolve_base(this, base);
        if SparseOpIndexSnapshotTable::<bool>::get((*this).non_aliasing_objects, base) {
            // Since {base} is non-aliasing, it's enough to just iterate the values at
            // this base.
            let base_keys = RawHashSetBaseData::find_mut::<
                OpIndex,
                map_slot_type<OpIndex, BaseData>,
                FlatHashMapPolicyBase,
            >(&raw mut (*this).base_keys.base.base.base, &raw const base);
            if raw_hash_set::eq::<
                FlatHashMapPolicy<OpIndex, BaseData>,
                Hash<OpIndex>,
                equal_to<OpIndex>,
                pair<OpIndex, BaseData>,
                map_slot_type<OpIndex, BaseData>,
            >(
                &raw const base_keys,
                &RawHashSetBaseData::end_mut::<map_slot_type<OpIndex, BaseData>>(
                    &raw mut (*this).base_keys.base.base.base,
                ),
            ) {
                return;
            }
            let mut it = DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::begin(
                &raw const (*RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData::arrow(&raw const base_keys))
                    .second
                    .with_offsets,
            );
            while !DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, BaseListTraits>::eq(
                &raw mut it,
                DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::end(
                    &raw const (*RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData::arrow(&raw const base_keys))
                        .second
                        .with_offsets,
                ),
            ) {
                let mut key = DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, BaseListTraits>::deref(&raw mut it);
                if index.base.valid() || offset == (*SnapshotTableKeyOpIndex::data(&raw mut key)).mem.offset {
                    // Overwrites {key}.
                    it = DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::remove_at::<BaseListTraits, ()>(
                        &raw mut (*RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData::arrow(&raw const base_keys))
                            .second
                            .with_offsets,
                        &raw mut it,
                    );
                    ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::set(
                        this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
                        key,
                        OpIndex::invalid(),
                    );
                } else {
                    DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, BaseListTraits>::inc::<BaseListTraits>(
                        &raw mut it,
                    );
                }
            }
            // Invalidating all of the value with valid Index at base {base}.
            let mut it = DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::begin(
                &raw const (*RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData::arrow(&raw const base_keys))
                    .second
                    .with_indices,
            );
            while !DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, BaseListTraits>::eq(
                &raw mut it,
                DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::end(
                    &raw const (*RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData::arrow(&raw const base_keys))
                        .second
                        .with_indices,
                ),
            ) {
                let mut key = DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, BaseListTraits>::deref(&raw mut it);
                it = DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::remove_at::<BaseListTraits, ()>(
                    &raw mut (*RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData::arrow(&raw const base_keys))
                        .second
                        .with_indices,
                    &raw mut it,
                );
                ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::set(
                    this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
                    key,
                    OpIndex::invalid(),
                );
            }
        } else {
            // {base} could alias with other things, so we iterate the whole state.
            if index.base.valid() {
                Self::invalidate_maybe_aliasing(this, OptionalOpIndex::from_op_index(base));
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
            let mut it =
                DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::begin(&raw const (*this).index_keys);
            while !DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, OffsetListTraits>::eq(
                &raw mut it,
                DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::end(&raw const (*this).index_keys),
            ) {
                let mut key =
                    DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, OffsetListTraits>::deref(&raw mut it);
                it = DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::remove_at::<OffsetListTraits, ()>(
                    &raw mut (*this).index_keys,
                    &raw mut it,
                );
                ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::set(
                    this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
                    key,
                    OpIndex::invalid(),
                );
            }
            Self::invalidate_at_offset(this, offset, base);
        }
    }

    /// Invalidates all Keys that are not known as non-aliasing.
    #[inline]
    pub unsafe fn invalidate_maybe_aliasing(this: *mut Self, base: OptionalOpIndex) {
        let base_maps: MapMaskAndOr = if base.has_value() {
            SparseOpIndexSnapshotTable::<MapMaskAndOr>::get((*this).object_maps, base.value())
        } else {
            MapMaskAndOr { or: 0, and: u64::MAX as usize }
        };
        // We find current active keys through {base_keys} so that we can bail out
        // for whole buckets non-aliasing bases (if we had gone through
        // {offset_keys} instead, then for each key we would've had to check
        // whether it was non-aliasing or not).
        let mut begin = RawHashSetBaseData::begin_mut::<map_slot_type<OpIndex, BaseData>>(
            &raw mut (*this).base_keys.base.base.base,
        );
        let end =
            RawHashSetBaseData::end_mut::<map_slot_type<OpIndex, BaseData>>(&raw mut (*this).base_keys.base.base.base);
        while ne_2::<
            FlatHashMapPolicy<OpIndex, BaseData>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, BaseData>,
            map_slot_type<OpIndex, BaseData>,
        >(&raw const begin, &raw const end)
        {
            'next: {
                let base_keys = RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData::deref(&raw const begin);
                let other_base = (*base_keys).first;
                if SparseOpIndexSnapshotTable::<bool>::get((*this).non_aliasing_objects, other_base) {
                    break 'next;
                }
                if base.has_value() && !Self::bases_could_alias_op_index(this, base.value(), base_maps, other_base) {
                    break 'next;
                }
                let mut it = DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::begin(
                    &raw const (*base_keys).second.with_offsets,
                );
                while !DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, BaseListTraits>::eq(
                    &raw mut it,
                    DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::end(
                        &raw const (*base_keys).second.with_offsets,
                    ),
                ) {
                    let key = DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, BaseListTraits>::deref(&raw mut it);
                    // It's important to remove with remove_at before Setting the key to
                    // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                    // which will invalidate {it}.
                    it = DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::remove_at::<BaseListTraits, ()>(
                        &raw mut (*base_keys).second.with_offsets,
                        &raw mut it,
                    );
                    ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::set(
                        this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
                        key,
                        OpIndex::invalid(),
                    );
                }
                let mut it = DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::begin(
                    &raw const (*base_keys).second.with_indices,
                );
                while !DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, BaseListTraits>::eq(
                    &raw mut it,
                    DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::end(
                        &raw const (*base_keys).second.with_indices,
                    ),
                ) {
                    let key = DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, BaseListTraits>::deref(&raw mut it);
                    it = DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::remove_at::<BaseListTraits, ()>(
                        &raw mut (*base_keys).second.with_indices,
                        &raw mut it,
                    );
                    ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::set(
                        this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
                        key,
                        OpIndex::invalid(),
                    );
                }
            }
            RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn invalidate_everything(this: *mut Self) {
        let mut begin = RawHashSetBaseData::begin_mut::<map_slot_type<OpIndex, BaseData>>(
            &raw mut (*this).base_keys.base.base.base,
        );
        let end =
            RawHashSetBaseData::end_mut::<map_slot_type<OpIndex, BaseData>>(&raw mut (*this).base_keys.base.base.base);
        while ne_2::<
            FlatHashMapPolicy<OpIndex, BaseData>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, BaseData>,
            map_slot_type<OpIndex, BaseData>,
        >(&raw const begin, &raw const end)
        {
            let base_keys = RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData::deref(&raw const begin);
            let mut it = DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::begin(
                &raw const (*base_keys).second.with_offsets,
            );
            while !DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, BaseListTraits>::eq(
                &raw mut it,
                DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::end(
                    &raw const (*base_keys).second.with_offsets,
                ),
            ) {
                let key = DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, BaseListTraits>::deref(&raw mut it);
                // It's important to remove with remove_at before Setting the key to
                // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                // which will invalidate {it}.
                it = DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::remove_at::<BaseListTraits, ()>(
                    &raw mut (*base_keys).second.with_offsets,
                    &raw mut it,
                );
                ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::set(
                    this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
                    key,
                    OpIndex::invalid(),
                );
            }
            let mut it = DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::begin(
                &raw const (*base_keys).second.with_indices,
            );
            while !DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, BaseListTraits>::eq(
                &raw mut it,
                DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::end(
                    &raw const (*base_keys).second.with_indices,
                ),
            ) {
                let key = DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, BaseListTraits>::deref(&raw mut it);
                it = DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::remove_at::<BaseListTraits, ()>(
                    &raw mut (*base_keys).second.with_indices,
                    &raw mut it,
                );
                ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::set(
                    this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
                    key,
                    OpIndex::invalid(),
                );
            }
            RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, load: *const LoadOp) -> OpIndex {
        let base = Self::resolve_base(this, LoadOp::base(load));
        let index = LoadOp::index(load);
        let offset = (*load).offset;
        let element_size_log2 = if index.base.valid() { (*load).element_size_log2 as i32 } else { 0i32 } as u8;
        let mem = MemoryAddress::new(base, index, offset, element_size_log2, (*load).loaded_rep);
        let key = RawHashSetOpIndexSnapshotTableKey::find_mut_memory_address(
            &raw mut (*this).all_keys.base.base.base,
            &raw const mem,
        );
        if raw_hash_set::eq::<
            FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>,
            Hash<MemoryAddress>,
            equal_to<MemoryAddress>,
            pair<MemoryAddress, SnapshotTableKeyOpIndex>,
            map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
        >(
            &raw const key,
            &RawHashSetOpIndexSnapshotTableKey::end_mut::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(
                &raw mut (*this).all_keys.base.base.base,
            ),
        ) {
            return OpIndex::invalid();
        }
        *SnapshotTableOpIndexKeyData::get(
            this as *const SnapshotTableOpIndexKeyData,
            (*RawHashSetIteratorMemoryAddress::arrow(&raw const key)).second,
        )
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, store: *const StoreOp) {
        if eq_memory_representation((*store).stored_rep, MemoryRepresentation::trusted_pointer()) {
            // We do not track stores of trusted pointers in MemoryContentTable
            // because LoadTrustedPointerOp expects any entry with
            // MemoryRepresentation::trusted_pointer() to be a LoadTrustedPointerOp.
            return;
        }
        let base = Self::resolve_base(this, StoreOp::base(store));
        let index = StoreOp::index(store);
        let offset = (*store).offset;
        let element_size_log2 = if index.base.valid() { (*store).element_size_log2 as i32 } else { 0i32 } as u8;
        let value = StoreOp::value(store);
        if (*store).kind.is_immutable() {
            Self::insert_immutable(this, base, index, offset, element_size_log2, (*store).stored_rep, value);
        } else {
            Self::insert_op_index(this, base, index, offset, element_size_log2, (*store).stored_rep, value);
        }
    }

    #[inline]
    pub unsafe fn insert_load_op(this: *mut Self, load: *const LoadOp, load_idx: OpIndex) {
        let base = Self::resolve_base(this, LoadOp::base(load));
        let index = LoadOp::index(load);
        let offset = (*load).offset;
        let element_size_log2 = if index.base.valid() { (*load).element_size_log2 as i32 } else { 0i32 } as u8;
        if (*load).kind.is_immutable() {
            Self::insert_immutable(this, base, index, offset, element_size_log2, (*load).loaded_rep, load_idx);
        } else {
            Self::insert_op_index(this, base, index, offset, element_size_log2, (*load).loaded_rep, load_idx);
        }
    }

    #[inline]
    pub unsafe fn find_load_trusted_pointer_op(this: *mut Self, load: *const LoadTrustedPointerOp) -> OpIndex {
        let base = Self::resolve_base(this, LoadTrustedPointerOp::base(load).base);
        let offset = (*load).offset;
        let element_size_log2: u8 = 0; // Unused;
        let mem = MemoryAddress::new(
            base,
            OptionalOpIndex::from_op_index(OpIndex::invalid()),
            offset,
            element_size_log2,
            MemoryRepresentation::trusted_pointer(),
        );
        let key = RawHashSetOpIndexSnapshotTableKey::find_mut_memory_address(
            &raw mut (*this).all_keys.base.base.base,
            &raw const mem,
        );
        if raw_hash_set::eq::<
            FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>,
            Hash<MemoryAddress>,
            equal_to<MemoryAddress>,
            pair<MemoryAddress, SnapshotTableKeyOpIndex>,
            map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
        >(
            &raw const key,
            &RawHashSetOpIndexSnapshotTableKey::end_mut::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(
                &raw mut (*this).all_keys.base.base.base,
            ),
        ) {
            return OpIndex::invalid();
        }
        *SnapshotTableOpIndexKeyData::get(
            this as *const SnapshotTableOpIndexKeyData,
            (*RawHashSetIteratorMemoryAddress::arrow(&raw const key)).second,
        )
    }

    #[inline]
    pub unsafe fn insert_load_trusted_pointer_op(
        this: *mut Self,
        load: *const LoadTrustedPointerOp,
        load_idx: OpIndex,
    ) {
        let base = Self::resolve_base(this, LoadTrustedPointerOp::base(load).base);
        let offset = (*load).offset;
        let element_size_log2: u8 = 0; // Unused;
        if (*load).kind.is_immutable() {
            Self::insert_immutable(
                this,
                base,
                OptionalOpIndex::from_op_index(OpIndex::invalid()),
                offset,
                element_size_log2,
                MemoryRepresentation::trusted_pointer(),
                load_idx,
            );
        } else {
            Self::insert_op_index(
                this,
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
    pub unsafe fn invalidate_potential_loaded_string_maps(this: *mut Self) {
        let map_offset = offset_of!(HeapObject, map) as i32;
        let offset_keys = RawHashSetOpIndexDoublyThreadedList::find_mut::<
            i32,
            map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).offset_keys.base.base.base, &raw const map_offset);
        if raw_hash_set::eq::<
            FlatHashMapPolicy<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            Hash<i32>,
            equal_to<i32>,
            pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
        >(
            &raw const offset_keys,
            &RawHashSetOpIndexDoublyThreadedList::end_mut::<
                map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            >(&raw mut (*this).offset_keys.base.base.base),
        ) {
            return;
        }
        let mut it = DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::begin(
            &raw const (*RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo::arrow(&raw const offset_keys)).second,
        );
        while !DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, OffsetListTraits>::eq(
            &raw mut it,
            DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::end(
                &raw const (*RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo::arrow(&raw const offset_keys)).second,
            ),
        ) {
            let key = DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, OffsetListTraits>::deref(&raw mut it);
            // TODO(dmercadier): check known maps for key.data().mem.base and don't
            // invalidate if maps cannot be string maps.
            it = DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::remove_at::<OffsetListTraits, ()>(
                &raw mut (*RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo::arrow(&raw const offset_keys)).second,
                &raw mut it,
            );
            ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::set(
                this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
                key,
                OpIndex::invalid(),
            );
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
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        offset: i32,
        element_size_log2: u8,
        representation: MemoryRepresentation,
        value: OpIndex,
    ) {
        let mem = MemoryAddress::new(base, index, offset, element_size_log2, representation);
        let existing_key = RawHashSetOpIndexSnapshotTableKey::find_mut_memory_address(
            &raw mut (*this).all_keys.base.base.base,
            &raw const mem,
        );
        if ne_2::<
            FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>,
            Hash<MemoryAddress>,
            equal_to<MemoryAddress>,
            pair<MemoryAddress, SnapshotTableKeyOpIndex>,
            map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
        >(
            &raw const existing_key,
            &RawHashSetOpIndexSnapshotTableKey::end_mut::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(
                &raw mut (*this).all_keys.base.base.base,
            ),
        ) {
            ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::set(
                this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
                (*RawHashSetIteratorMemoryAddress::arrow(&raw const existing_key)).second,
                value,
            );
            return;
        }
        if RawHashSetOpIndexSnapshotTableKey::size(&raw const (*this).all_keys.base.base.base) > Self::MAX_KEYS {
            if V8_FLAGS.trace_turbo_bailouts.to_bool() {
                print_str(cout.p(), c"Bailing out in Late Load Elimination because of kMaxKeys [1]\n".as_ptr());
            }
            return;
        }
        // Creating a new key.
        let key = ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::new_key_key_data(
            this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
            KeyData {
                mem,
                prev_same_base: std::ptr::null_mut::<SnapshotTableKeyOpIndex>(),
                next_same_base: SnapshotTableKeyOpIndex::new(),
                prev_same_offset: std::ptr::null_mut::<SnapshotTableKeyOpIndex>(),
                next_same_offset: SnapshotTableKeyOpIndex::new(),
            },
            OpIndex::new(),
        );
        RawHashSetOpIndexSnapshotTableKey::insert_move::<(), ()>(
            &raw mut (*this).all_keys.base.base.base,
            &mut pair::<MemoryAddress, SnapshotTableKeyOpIndex>::with_u1(mem, key),
        );
        ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::set(
            this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
            key,
            value,
        );
    }

    #[inline]
    pub unsafe fn insert_immutable(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        offset: i32,
        element_size_log2: u8,
        representation: MemoryRepresentation,
        value: OpIndex,
    ) {
        let mem = MemoryAddress::new(base, index, offset, element_size_log2, representation);
        let existing_key = RawHashSetOpIndexSnapshotTableKey::find_mut_memory_address(
            &raw mut (*this).all_keys.base.base.base,
            &raw const mem,
        );
        if ne_2::<
            FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>,
            Hash<MemoryAddress>,
            equal_to<MemoryAddress>,
            pair<MemoryAddress, SnapshotTableKeyOpIndex>,
            map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
        >(
            &raw const existing_key,
            &RawHashSetOpIndexSnapshotTableKey::end_mut::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(
                &raw mut (*this).all_keys.base.base.base,
            ),
        ) {
            ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::set_no_notify(
                this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
                (*RawHashSetIteratorMemoryAddress::arrow(&raw const existing_key)).second,
                value,
            );
            return;
        }
        if RawHashSetOpIndexSnapshotTableKey::size(&raw const (*this).all_keys.base.base.base) > Self::MAX_KEYS {
            if V8_FLAGS.trace_turbo_bailouts.to_bool() {
                print_str(cout.p(), c"Bailing out in Late Load Elimination because of kMaxKeys [2]\n".as_ptr());
            }
            return;
        }
        // Creating a new key.
        let key = ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::new_key_key_data(
            this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
            KeyData {
                mem,
                prev_same_base: std::ptr::null_mut::<SnapshotTableKeyOpIndex>(),
                next_same_base: SnapshotTableKeyOpIndex::new(),
                prev_same_offset: std::ptr::null_mut::<SnapshotTableKeyOpIndex>(),
                next_same_offset: SnapshotTableKeyOpIndex::new(),
            },
            OpIndex::new(),
        );
        RawHashSetOpIndexSnapshotTableKey::insert_move::<(), ()>(
            &raw mut (*this).all_keys.base.base.base,
            &mut pair::<MemoryAddress, SnapshotTableKeyOpIndex>::with_u1(mem, key),
        );
        // Call `set_no_notify` to avoid calls to `OnNewKey` and `OnValueChanged`.
        ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::set_no_notify(
            this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
            key,
            value,
        );
    }

    #[inline]
    pub unsafe fn invalidate_at_offset(this: *mut Self, offset: i32, base: OpIndex) {
        let base_maps = SparseOpIndexSnapshotTable::<MapMaskAndOr>::get((*this).object_maps, base);
        let offset_keys = RawHashSetOpIndexDoublyThreadedList::find_mut::<
            i32,
            map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).offset_keys.base.base.base, &raw const offset);
        if raw_hash_set::eq::<
            FlatHashMapPolicy<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            Hash<i32>,
            equal_to<i32>,
            pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
        >(
            &raw const offset_keys,
            &RawHashSetOpIndexDoublyThreadedList::end_mut::<
                map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            >(&raw mut (*this).offset_keys.base.base.base),
        ) {
            return;
        }
        let mut it = DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::begin(
            &raw const (*RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo::arrow(&raw const offset_keys)).second,
        );
        while !DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, OffsetListTraits>::eq(
            &raw mut it,
            DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::end(
                &raw const (*RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo::arrow(&raw const offset_keys)).second,
            ),
        ) {
            let mut key = DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, OffsetListTraits>::deref(&raw mut it);
            // It can overwrite previous stores to any base (except non-aliasing
            // ones).
            if SparseOpIndexSnapshotTable::<bool>::get(
                (*this).non_aliasing_objects,
                (*SnapshotTableKeyOpIndex::data(&raw mut key)).mem.base,
            ) {
                DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, OffsetListTraits>::inc::<OffsetListTraits>(
                    &raw mut it,
                );
                continue;
            }
            if !Self::bases_could_alias(this, base, base_maps, key) {
                DoublyThreadedListIterator::<SnapshotTableKeyOpIndex, OffsetListTraits>::inc::<OffsetListTraits>(
                    &raw mut it,
                );
                continue;
            }
            it = DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::remove_at::<OffsetListTraits, ()>(
                &raw mut (*RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo::arrow(&raw const offset_keys)).second,
                &raw mut it,
            );
            ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::set(
                this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, KeyData>,
                key,
                OpIndex::invalid(),
            );
        }
    }

    #[inline]
    pub unsafe fn bases_could_alias(
        this: *mut Self,
        base: OpIndex,
        base_maps: MapMaskAndOr,
        mut other: SnapshotTableKeyOpIndex,
    ) -> bool {
        Self::bases_could_alias_op_index(
            this,
            base,
            base_maps,
            (*SnapshotTableKeyOpIndex::data(&raw mut other)).mem.base,
        )
    }

    #[inline]
    pub unsafe fn bases_could_alias_op_index(
        this: *mut Self,
        base: OpIndex,
        base_maps: MapMaskAndOr,
        other: OpIndex,
    ) -> bool {
        if is_empty(base_maps) {
            return true;
        }
        let other_maps: MapMaskAndOr = if other.eq(base) {
            base_maps
        } else {
            SparseOpIndexSnapshotTable::<MapMaskAndOr>::get((*this).object_maps, other)
        };
        if is_empty(other_maps) {
            return true;
        }
        could_have_same_map(base_maps, other_maps)
    }

    #[inline]
    pub unsafe fn resolve_base(this: *mut Self, mut base: OpIndex) -> OpIndex {
        while (*FixedOpIndexSidetable::<LoadEliminationReplacement>::index_mut((*this).replacements, base))
            .is_load_elimination()
        {
            base = (*FixedOpIndexSidetable::<LoadEliminationReplacement>::index_mut((*this).replacements, base))
                .replacement();
        }
        base
    }

    #[inline]
    pub unsafe fn add_key_in_base_offset_maps(this: *mut Self, mut key: SnapshotTableKeyOpIndex) {
        // Inserting in {base_keys}.
        let base = (*SnapshotTableKeyOpIndex::data(&raw mut key)).mem.base;
        let base_keys = RawHashSetBaseData::find_mut::<OpIndex, map_slot_type<OpIndex, BaseData>, FlatHashMapPolicyBase>(
            &raw mut (*this).base_keys.base.base.base,
            &raw const base,
        );
        if ne_2::<
            FlatHashMapPolicy<OpIndex, BaseData>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, BaseData>,
            map_slot_type<OpIndex, BaseData>,
        >(
            &raw const base_keys,
            &RawHashSetBaseData::end_mut::<map_slot_type<OpIndex, BaseData>>(&raw mut (*this).base_keys.base.base.base),
        ) {
            if (*SnapshotTableKeyOpIndex::data(&raw mut key)).mem.index.base.valid() {
                DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::push_front::<BaseListTraits>(
                    &raw mut (*RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData::arrow(&raw const base_keys))
                        .second
                        .with_indices,
                    key,
                );
            } else {
                DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::push_front::<BaseListTraits>(
                    &raw mut (*RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData::arrow(&raw const base_keys))
                        .second
                        .with_offsets,
                    key,
                );
            }
        } else {
            let mut data = BaseData::new();
            if (*SnapshotTableKeyOpIndex::data(&raw mut key)).mem.index.base.valid() {
                DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::push_front::<BaseListTraits>(
                    &raw mut data.with_indices,
                    key,
                );
            } else {
                DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::push_front::<BaseListTraits>(
                    &raw mut data.with_offsets,
                    key,
                );
            }
            {
                rt::local!(pair<OpIndex, BaseData>, t = pair::<OpIndex, BaseData>::construct_with_u1::<*mut BaseData, 0>(base, &raw mut data));
                RawHashSetBaseData::insert_move::<(), ()>(&raw mut (*this).base_keys.base.base.base, t);
            }
        }
        if (*SnapshotTableKeyOpIndex::data(&raw mut key)).mem.index.base.valid() {
            // Inserting in {index_keys}.
            DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::push_front::<OffsetListTraits>(
                &raw mut (*this).index_keys,
                key,
            );
        } else {
            // Inserting in {offset_keys}.
            let offset = (*SnapshotTableKeyOpIndex::data(&raw mut key)).mem.offset;
            let offset_keys = RawHashSetOpIndexDoublyThreadedList::find_mut::<
                i32,
                map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
                FlatHashMapPolicyBase,
            >(&raw mut (*this).offset_keys.base.base.base, &raw const offset);
            if ne_2::<
                FlatHashMapPolicy<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
                Hash<i32>,
                equal_to<i32>,
                pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
                map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            >(
                &raw const offset_keys,
                &RawHashSetOpIndexDoublyThreadedList::end_mut::<
                    map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
                >(&raw mut (*this).offset_keys.base.base.base),
            ) {
                DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::push_front::<OffsetListTraits>(
                    &raw mut (*RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo::arrow(&raw const offset_keys)).second,
                    key,
                );
            } else {
                let mut list = DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::new();
                DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::push_front::<OffsetListTraits>(
                    &raw mut list,
                    key,
                );
                {
                    rt::local!(pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>, t = pair::<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>::construct_with_u1::<*mut DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>, 0>(offset, &raw mut list));
                    RawHashSetOpIndexDoublyThreadedList::insert_move::<(), ()>(
                        &raw mut (*this).offset_keys.base.base.base,
                        t,
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn remove_key_from_base_offset_maps(this: *mut Self, key: SnapshotTableKeyOpIndex) {
        // Removing from {base_keys}.
        DoublyThreadedList::<SnapshotTableKeyOpIndex, BaseListTraits>::remove(key);
        DoublyThreadedList::<SnapshotTableKeyOpIndex, OffsetListTraits>::remove(key);
    }
}

rt::forward!(MemoryContentTable as OnNewKey<KeyData>: on_new_key(this: *mut Self, key: SnapshotTableKeyOpIndex, value: OpIndex) = Self::on_new_key);
rt::forward!(MemoryContentTable as OnValueChange<OpIndex, KeyData>: on_value_change(this: *mut Self, key: SnapshotTableKeyOpIndex, old_value: OpIndex, new_value: OpIndex) = Self::on_value_change);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationAnalyzer {
    pub data: *mut PipelineData,
    pub graph: *mut Graph,
    pub phase_zone: *mut Zone,
    pub broker: *mut JSHeapBroker,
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
    pub block_to_snapshot_mapping: FixedBlockSidetable<optional<LateLoadEliminationAnalyzerSnapshot>>,
    /// {predecessor_alias_napshots}, {predecessor_maps_snapshots} and
    /// {predecessor_memory_snapshots} are used as temporary vectors when starting
    /// to process a block. We store them as members to avoid reallocation.
    pub predecessor_alias_snapshots: ZoneVector<SnapshotTableSnapshot<bool>>,
    pub predecessor_maps_snapshots: ZoneVector<SnapshotTableSnapshot<MapMaskAndOr>>,
    pub predecessor_memory_snapshots: ZoneVector<SnapshotTableSnapshot<OpIndex, KeyData>>,
}

impl LateLoadEliminationAnalyzer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MemoryContentTable::destroy(&raw mut (*this).memory);
        SparseOpIndexSnapshotTable::<MapMaskAndOr>::destroy::<21, 21>(&raw mut (*this).object_maps);
        SparseOpIndexSnapshotTable::<bool>::destroy::<42, 42>(&raw mut (*this).non_aliasing_objects);
        MapOpIndexMap::destroy::<__tree_node<ValueTypeOpIndex, PairOpIndexConst>, ()>(
            &raw mut (*this).int32_truncated_loads,
        );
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
        this: *mut Self,
        data: *mut PipelineData,
        graph: *mut Graph,
        phase_zone: *mut Zone,
        broker: *mut JSHeapBroker,
        raw_base_assumption: RawBaseAssumption,
    ) {
        (*this).data = data;
        (*this).graph = graph;
        (*this).phase_zone = phase_zone;
        (*this).broker = broker;
        (*this).raw_base_assumption = raw_base_assumption;
        (*this).replacements = FixedOpIndexSidetable::<LoadEliminationReplacement>::new(
            Graph::op_id_count(graph) as usize,
            phase_zone,
            graph,
        );
        MapOpIndexMap::construct(&raw mut (*this).int32_truncated_loads);
        SparseOpIndexSnapshotTable::<bool>::construct(&raw mut (*this).non_aliasing_objects, phase_zone);
        SparseOpIndexSnapshotTable::<MapMaskAndOr>::construct(&raw mut (*this).object_maps, phase_zone);
        MemoryContentTable::construct(
            &raw mut (*this).memory,
            phase_zone,
            &raw mut (*this).non_aliasing_objects,
            &raw mut (*this).object_maps,
            &raw mut (*this).replacements,
        );
        (*this).block_to_snapshot_mapping = FixedBlockSidetable::<optional<LateLoadEliminationAnalyzerSnapshot>>::new(
            Graph::block_count(graph) as usize,
            phase_zone,
        );
        (*this).predecessor_alias_snapshots = ZoneVector::<SnapshotTableSnapshot<bool>>::new(phase_zone);
        (*this).predecessor_maps_snapshots = ZoneVector::<SnapshotTableSnapshot<MapMaskAndOr>>::new(phase_zone);
        (*this).predecessor_memory_snapshots = ZoneVector::<SnapshotTableSnapshot<OpIndex, KeyData>>::new(phase_zone);
    }

    #[inline]
    pub unsafe fn get_replacement(this: *mut Self, index: OpIndex) -> LoadEliminationReplacement {
        *FixedOpIndexSidetable::<LoadEliminationReplacement>::index_mut(&raw mut (*this).replacements, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducer<Next> {
    pub base: Next,
    pub raw_base_assumption: RawBaseAssumption,
    pub analyzer: LateLoadEliminationAnalyzer,
}

impl<Next: Copy> LateLoadEliminationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self)
    where
        Next: Construct<(), (), (), (), (), (), (), (), (), ()>,
        T: Data + ModifiableInputGraph + PhaseZone,
    {
        <Next as Construct<(), (), (), (), (), (), (), (), (), ()>>::construct(this as *mut Next);
        (*this).raw_base_assumption = if matches!(
            PipelineData::pipeline_kind(<T as Data>::data(Self::asm::<T>(this))),
            TurboshaftPipelineKind::CSA
        ) {
            RawBaseAssumption::MaybeInnerPointer
        } else {
            RawBaseAssumption::NoInnerPointer
        };
        LateLoadEliminationAnalyzer::construct(
            &raw mut (*this).analyzer,
            <T as Data>::data(Self::asm::<T>(this)),
            <T as ModifiableInputGraph>::modifiable_input_graph(Self::asm::<T>(this)),
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
            PipelineData::broker(<T as Data>::data(Self::asm::<T>(this))),
            (*this).raw_base_assumption,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        LateLoadEliminationAnalyzer::destroy(&raw mut (*this).analyzer);
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    #[inline]
    pub unsafe fn analyze(this: *mut Self) {
        if V8_FLAGS.turboshaft_load_elimination.to_bool() {
            LateLoadEliminationAnalyzer::run(&raw mut (*this).analyzer);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerMachineOptimizationReducer<T> {
    pub base: T,
    pub broker: *mut JSHeapBroker,
    pub matcher: *const OperationMatcher,
    /// Only wasm needs NaNs to be deterministic.
    pub ensure_deterministic_nan: bool,
    pub raw_base_assumption: RawBaseAssumption,
    pub analyzer: LateLoadEliminationAnalyzer,
}

impl<T: Copy> LateLoadEliminationReducerMachineOptimizationReducer<T> {
    #[inline]
    pub unsafe fn construct<U: Copy, V: Copy, W: Copy>(this: *mut Self)
    where
        T: Construct<U, (), (), W, (), (), (), (), (), ()>,
        U: Data + ModifiableInputGraph + PhaseZone,
    {
        MachineOptimizationReducer::<T>::construct::<U, V, W, U, (), W, ()>(this as *mut MachineOptimizationReducer<T>);
        (*this).raw_base_assumption = if matches!(
            PipelineData::pipeline_kind(<U as Data>::data(Self::asm::<U>(this))),
            TurboshaftPipelineKind::CSA
        ) {
            RawBaseAssumption::MaybeInnerPointer
        } else {
            RawBaseAssumption::NoInnerPointer
        };
        LateLoadEliminationAnalyzer::construct(
            &raw mut (*this).analyzer,
            <U as Data>::data(Self::asm::<U>(this)),
            <U as ModifiableInputGraph>::modifiable_input_graph(Self::asm::<U>(this)),
            <U as PhaseZone>::phase_zone(Self::asm::<U>(this)),
            PipelineData::broker(<U as Data>::data(Self::asm::<U>(this))),
            (*this).raw_base_assumption,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        LateLoadEliminationAnalyzer::destroy(&raw mut (*this).analyzer);
        MachineOptimizationReducer::<T>::destroy(this as *mut MachineOptimizationReducer<T>);
    }

    #[inline]
    pub unsafe fn asm<U: Copy>(this: *mut Self) -> *mut U {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut U
    }

    #[inline]
    pub unsafe fn analyze(this: *mut Self) {
        if V8_FLAGS.turboshaft_load_elimination.to_bool() {
            LateLoadEliminationAnalyzer::run(&raw mut (*this).analyzer);
        }
    }
}

impl<Next: Copy, T: Copy> Construct<T, (), (), (), (), (), (), (), (), ()> for LateLoadEliminationReducer<Next>
where
    Next: Construct<(), (), (), (), (), (), (), (), (), ()>,
    T: Data + ModifiableInputGraph + PhaseZone,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { LateLoadEliminationReducer::<Next>::construct::<T>(this) }
}

impl<Next: Copy> Destroy for LateLoadEliminationReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LateLoadEliminationReducer::<Next>::destroy(this) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> Construct<U, V, W, (), (), (), (), (), (), ()>
    for LateLoadEliminationReducerMachineOptimizationReducer<T>
where
    T: Construct<U, (), (), W, (), (), (), (), (), ()>,
    U: Data + ModifiableInputGraph + PhaseZone,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerMachineOptimizationReducer::<T>::construct::<U, V, W>(this)
    }
}

impl<T: Copy> Destroy for LateLoadEliminationReducerMachineOptimizationReducer<T>
where
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LateLoadEliminationReducerMachineOptimizationReducer::<T>::destroy(this) }
}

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
    pub unsafe fn reduce_input_graph_load(this: *mut Self, ig_index: OpIndex, load: *const LoadOp) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx =
                    GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::map_to_new_graph_op_index_op_index::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        replacement_ig_index,
                        -1,
                    );
                // The replacement might itself be a load that int32-truncated.
                LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, replacement_ig_index)
                    .is_tagged_load_to_int32_load();
                return replacement_idx;
            } else if replacement.is_tagged_load_to_int32_load() {
                let loaded_rep = MemoryRepresentation::int32();
                let result_rep = RegisterRepresentation::word32();
                return AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::load_optional_op_index_register_representation_i32::<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>, AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::map_to_new_graph_op_index_op_index::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), LoadOp::base(load), -1), GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::map_to_new_graph_optional_op_index::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), LoadOp::index(load), -1), (*load).kind, loaded_rep, result_rep, (*load).offset, (*load).element_size_log2);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph_load(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            ig_index,
            load,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change(this: *mut Self, ig_index: OpIndex, change: *const ChangeOp) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_int32_truncation_elimination() {
                return GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::map_to_new_graph_op_index_op_index::<
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(this)),
                    replacement.replacement(),
                    -1,
                );
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph_change(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            ig_index,
            change,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast(
        this: *mut Self,
        ig_index: OpIndex,
        bitcast: *const TaggedBitcastOp,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_tagged_bitcast_elimination() {
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph_tagged_bitcast(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            ig_index,
            bitcast,
        )
    }

    #[inline]
    pub unsafe fn reduce_assume_map(this: *mut Self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_trusted_pointer(
        this: *mut Self,
        ig_index: V<Object>,
        load: *const LoadTrustedPointerOp,
    ) -> V<Object> {
        if V8_FLAGS.turboshaft_trusted_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index.base);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx =
                    GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::map_to_new_graph_op_index_op_index::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        replacement_ig_index,
                        -1,
                    );
                return V::from_op_index(replacement_idx);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph_load_trusted_pointer(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            ig_index.base,
            load,
        ))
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
    pub unsafe fn reduce_input_graph_load(this: *mut Self, ig_index: OpIndex, load: *const LoadOp) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor::<
                    LateLoadEliminationReducerMachineOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >,
                >::map_to_new_graph_op_index_op_index::<
                    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    replacement_ig_index,
                    -1,
                );
                // The replacement might itself be a load that int32-truncated.
                LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, replacement_ig_index)
                    .is_tagged_load_to_int32_load();
                return replacement_idx;
            } else if replacement.is_tagged_load_to_int32_load() {
                let loaded_rep = MemoryRepresentation::int32();
                let result_rep = RegisterRepresentation::word32();
                return AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::load_optional_op_index_register_representation_i32::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), GraphVisitor::<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>>::map_to_new_graph_op_index_op_index::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), LoadOp::base(load), -1), GraphVisitor::<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>>::map_to_new_graph_optional_op_index::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), LoadOp::index(load), -1), (*load).kind, loaded_rep, result_rep, (*load).offset, (*load).element_size_log2);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph_load(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            ig_index,
            load,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change(this: *mut Self, ig_index: OpIndex, change: *const ChangeOp) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_int32_truncation_elimination() {
                return GraphVisitor::<
                    LateLoadEliminationReducerMachineOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >,
                >::map_to_new_graph_op_index_op_index::<
                    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    replacement.replacement(),
                    -1,
                );
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph_change(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            ig_index,
            change,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast(
        this: *mut Self,
        ig_index: OpIndex,
        bitcast: *const TaggedBitcastOp,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_tagged_bitcast_elimination() {
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph_tagged_bitcast(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            ig_index,
            bitcast,
        )
    }

    #[inline]
    pub unsafe fn reduce_assume_map(this: *mut Self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_trusted_pointer(
        this: *mut Self,
        ig_index: V<Object>,
        load: *const LoadTrustedPointerOp,
    ) -> V<Object> {
        if V8_FLAGS.turboshaft_trusted_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index.base);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor::<
                    LateLoadEliminationReducerMachineOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >,
                >::map_to_new_graph_op_index_op_index::<
                    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    replacement_ig_index,
                    -1,
                );
                return V::from_op_index(replacement_idx);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph_load_trusted_pointer(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            ig_index.base,
            load,
        ))
    }
}

impl LateLoadEliminationReducer<WasmCodeCoverageReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_load(this: *mut Self, ig_index: OpIndex, load: *const LoadOp) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx =
                    GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_op_index_op_index::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        replacement_ig_index,
                        -1,
                    );
                // The replacement might itself be a load that int32-truncated.
                LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, replacement_ig_index)
                    .is_tagged_load_to_int32_load();
                return replacement_idx;
            } else if replacement.is_tagged_load_to_int32_load() {
                let loaded_rep = MemoryRepresentation::int32();
                let result_rep = RegisterRepresentation::word32();
                return AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_optional_op_index_register_representation_i32::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_op_index_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), LoadOp::base(load), -1), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_optional_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), LoadOp::index(load), -1), (*load).kind, loaded_rep, result_rep, (*load).offset, (*load).element_size_log2);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_load(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            ig_index,
            load,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change(this: *mut Self, ig_index: OpIndex, change: *const ChangeOp) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_int32_truncation_elimination() {
                return GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_op_index_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), replacement.replacement(), -1);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_change(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            ig_index,
            change,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast(
        this: *mut Self,
        ig_index: OpIndex,
        bitcast: *const TaggedBitcastOp,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index);
            if replacement.is_tagged_bitcast_elimination() {
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_tagged_bitcast(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            ig_index,
            bitcast,
        )
    }

    #[inline]
    pub unsafe fn reduce_assume_map(this: *mut Self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_trusted_pointer(
        this: *mut Self,
        ig_index: V<Object>,
        load: *const LoadTrustedPointerOp,
    ) -> V<Object> {
        if V8_FLAGS.turboshaft_trusted_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::get_replacement(&raw mut (*this).analyzer, ig_index.base);
            if replacement.is_load_elimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx =
                    GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_op_index_op_index::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        replacement_ig_index,
                        -1,
                    );
                return V::from_op_index(replacement_idx);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_load_trusted_pointer(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            ig_index.base,
            load,
        ))
    }
}

impl<Next: Copy> Analyze<()> for LateLoadEliminationReducer<Next> {
    #[inline(always)]
    unsafe fn analyze(this: *mut Self) { LateLoadEliminationReducer::<Next>::analyze(this) }
}

impl<T: Copy> Analyze<()> for LateLoadEliminationReducerMachineOptimizationReducer<T> {
    #[inline(always)]
    unsafe fn analyze(this: *mut Self) { LateLoadEliminationReducerMachineOptimizationReducer::<T>::analyze(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>> as ReduceAssumeMap: reduce_assume_map(this: *mut Self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> = LateLoadEliminationReducer::<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>::reduce_assume_map);
rt::forward!(LateLoadEliminationReducerMachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>> as ReduceAssumeMap: reduce_assume_map(this: *mut Self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> = LateLoadEliminationReducerMachineOptimizationReducer::<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>>::reduce_assume_map);
rt::forward!(LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>> as ReduceAssumeMap: reduce_assume_map(this: *mut Self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> = LateLoadEliminationReducerMachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>::reduce_assume_map);
rt::forward!(LateLoadEliminationReducer<WasmCodeCoverageReducer> as ReduceAssumeMap: reduce_assume_map(this: *mut Self, p1: V<HeapObject>, p2: ZoneCompactSet<MapRef>) -> V<None_> = LateLoadEliminationReducer::<WasmCodeCoverageReducer>::reduce_assume_map);

pub unsafe fn print_memory_address(os: *mut ostream, mem: *const MemoryAddress) -> *mut ostream {
    print_str(
        print_memory_representation(
            print_str(
                ostream::shl_u32(
                    print_str(
                        ostream::shl_i32(
                            print_str(
                                print_optional_op_index(
                                    print_str(
                                        print_op_index(print_str(os, c"MemoryAddress{base=".as_ptr()), (*mem).base),
                                        c", index=".as_ptr(),
                                    ),
                                    (*mem).index,
                                ),
                                c", offset=".as_ptr(),
                            ),
                            (*mem).offset,
                        ),
                        c", elem_size_log2=".as_ptr(),
                    ),
                    (*mem).element_size_log2 as u32,
                ),
                c", repr=".as_ptr(),
            ),
            (*mem).representation,
        ),
        c"}".as_ptr(),
    )
}

impl LateLoadEliminationAnalyzer {
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            loop_finder = LoopFinder::construct((*this).phase_zone, (*this).graph, EnumSet::<ConfigFlags, i8>::new())
        );
        rt::object!(iterator = AnalyzerIterator::construct((*this).phase_zone, (*this).graph, loop_finder));
        let mut compute_start_snapshot = true;
        while AnalyzerIterator::has_next(iterator) {
            let block = AnalyzerIterator::next(iterator);
            Self::process_block(this, block, compute_start_snapshot);
            compute_start_snapshot = true;
            // Consider re-processing for loops.
            let last = Operation::try_cast_mut::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(
                Block::last_operation_mut(block, (*this).graph),
            ) as *const GotoOp;
            if !last.is_null() {
                if Block::is_loop((*last).destination)
                    && Block::last_predecessor((*last).destination) as *const Block == block
                {
                    let loop_header = (*last).destination as *const Block;
                    // {block} is the backedge of a loop. We recompute the loop header's
                    // initial snapshots, and if they differ from its original snapshot,
                    // then we revisit the loop.
                    if Self::begin_block_for_loop_revisit(this, loop_header) {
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
                        let loop_1st_pred =
                            Block::neighboring_predecessor(Block::last_predecessor(loop_header)) as *const Block;
                        Self::finish_block(this, loop_1st_pred);
                        // And we start a new fresh snapshot from this predecessor.
                        let mut pred_snapshots =
                            *FixedSidetable::<optional<LateLoadEliminationAnalyzerSnapshot>, BlockIndex>::index_mut(
                                &raw mut (*this).block_to_snapshot_mapping.base,
                                Block::index(loop_1st_pred),
                            );
                        <SnapshotTable<bool>>::start_new_snapshot_snapshot_table_snapshot(
                            &raw mut (*this).non_aliasing_objects.base,
                            (*optional::<LateLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                                .alias_snapshot,
                            &NoChangeCallback { _empty: 0 },
                        );
                        <SnapshotTable<MapMaskAndOr>>::start_new_snapshot_snapshot_table_snapshot(
                            &raw mut (*this).object_maps.base,
                            (*optional::<LateLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                                .maps_snapshot,
                            &NoChangeCallback { _empty: 0 },
                        );
                        ChangeTrackingSnapshotTable::<MemoryContentTable, OpIndex, KeyData>::start_new_snapshot_snapshot_table_snapshot(&raw mut (*this).memory.base, (*optional::<LateLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots)).memory_snapshot);
                        AnalyzerIterator::mark_loop_for_revisit(iterator);
                        compute_start_snapshot = false;
                    } else {
                        Self::seal_and_discard(this);
                    }
                }
            }
        }
        let mut total_use_counts = FixedOpIndexSidetable::<SaturatedUint8>::new_saturated_uint8(
            Graph::op_id_count((*this).graph) as usize,
            (*this).phase_zone,
            (*this).graph,
        );
        // Incorpoare load elimination decisions into int32-truncation data.
        let mut it = MapOpIndexMap::begin_mut(&raw mut (*this).int32_truncated_loads);
        while ne::<
            OpIndex,
            SmallMapMap<select_equal_key_equal_key<MapOpIndex>, OpIndex>,
            __tree_node<ValueTypeOpIndex, PairOpIndexConst>,
        >(it, MapOpIndexMap::end_mut(&raw mut (*this).int32_truncated_loads))
        {
            let load_idx = (*MapIteratorOpIndexMap::arrow(&raw const it)).first;
            let truncations = &raw mut (*MapIteratorOpIndexMap::arrow(&raw const it)).second;
            let replacement = Self::get_replacement(this, load_idx);
            // We distinguish a few different cases.
            if !replacement.is_load_elimination() {
                // Case 1: This load is not going to be eliminated.
                SaturatedUint8::add_assign(
                    FixedOpIndexSidetable::<SaturatedUint8>::index_mut(&raw mut total_use_counts, load_idx),
                    (*Graph::get_mut((*this).graph, load_idx)).saturated_use_count,
                );
                // Check if all uses we know so far, are all truncating uses.
                if (*FixedOpIndexSidetable::<SaturatedUint8>::index_mut(&raw mut total_use_counts, load_idx))
                    .is_saturated()
                    || (*FixedOpIndexSidetable::<SaturatedUint8>::index_mut(&raw mut total_use_counts, load_idx))
                        .get_unsaturated() as usize
                        > SmallMapMap::<select_equal_key_equal_key<MapOpIndex>, OpIndex>::size(truncations)
                {
                    // We do know that we cannot int32-truncate this load, so eliminate
                    // it from the candidates.
                    MapOpIndexMap::erase_tree_iterator_value_type___tree_iterator___map_iterator(
                        &raw mut (*this).int32_truncated_loads,
                        MapIteratorOpIndexMap::post_inc(&raw mut it, 0),
                    );
                    continue;
                }
                // Otherwise, keep this candidate.
                MapIteratorOpIndexMap::inc(&raw mut it);
            } else {
                let replaced_by_idx = replacement.replacement();
                let replaced_by = Graph::get_mut((*this).graph, replaced_by_idx) as *const Operation;
                if !Operation::is::<{ OperationT::<LoadOp>::OPCODE as u8 }>(replaced_by) {
                    // Case 2: This load is replaced by a non-load (e.g. by the value
                    // stored that the load would read). This load cannot be truncated
                    // (because we are not going to have a load anymore), so eliminate it
                    // from the candidates.
                    MapOpIndexMap::erase_tree_iterator_value_type___tree_iterator___map_iterator(
                        &raw mut (*this).int32_truncated_loads,
                        MapIteratorOpIndexMap::post_inc(&raw mut it, 0),
                    );
                } else {
                    // Case 3: This load is replaced by another load, so the truncating
                    // and the total uses have to be merged into the replacing use.
                    let it2 =
                        MapOpIndexMap::find_mut_2(&raw mut (*this).int32_truncated_loads, &raw const replaced_by_idx);
                    if map::eq::<
                        OpIndex,
                        SmallMapMap<select_equal_key_equal_key<MapOpIndex>, OpIndex>,
                        __tree_node<ValueTypeOpIndex, PairOpIndexConst>,
                    >(it2, MapOpIndexMap::end_mut(&raw mut (*this).int32_truncated_loads))
                    {
                        // Case 3a: The replacing load is not tracked, so we assume it has
                        // non-truncating uses, so we can also ignore this load.
                        MapOpIndexMap::erase_tree_iterator_value_type___tree_iterator___map_iterator(
                            &raw mut (*this).int32_truncated_loads,
                            MapIteratorOpIndexMap::post_inc(&raw mut it, 0),
                        );
                    } else {
                        // Case 3b: The replacing load might have be a candidate for int32
                        // truncation, we merge the information into that load.
                        SaturatedUint8::add_assign(
                            FixedOpIndexSidetable::<SaturatedUint8>::index_mut(
                                &raw mut total_use_counts,
                                replaced_by_idx,
                            ),
                            (*Graph::get_mut((*this).graph, load_idx)).saturated_use_count,
                        );
                        SmallMapMap::<select_equal_key_equal_key<MapOpIndex>, OpIndex>::insert_small_map_iterator(
                            &raw mut (*MapIteratorOpIndexMap::arrow(&raw const it2)).second,
                            SmallMapMap::<select_equal_key_equal_key<MapOpIndex>, OpIndex>::begin_mut(truncations),
                            SmallMapMap::<select_equal_key_equal_key<MapOpIndex>, OpIndex>::end_mut(truncations),
                        );
                        MapOpIndexMap::erase_tree_iterator_value_type___tree_iterator___map_iterator(
                            &raw mut (*this).int32_truncated_loads,
                            MapIteratorOpIndexMap::post_inc(&raw mut it, 0),
                        );
                    }
                }
            }
        }
        // We have prepared everything and now extract the necessary replacement
        // information.
        let mut begin = MapOpIndexMap::begin_mut(&raw mut (*this).int32_truncated_loads);
        let end = MapOpIndexMap::end_mut(&raw mut (*this).int32_truncated_loads);
        while ne::<
            OpIndex,
            SmallMapMap<select_equal_key_equal_key<MapOpIndex>, OpIndex>,
            __tree_node<ValueTypeOpIndex, PairOpIndexConst>,
        >(begin, end)
        {
            'next: {
                let parts = MapIteratorOpIndexMap::deref(&raw const begin) as *const PairOpIndexConst;
                let load_idx = &raw const (*parts).first;
                let int32_truncations = &raw const (*parts).second;
                if SmallMapMap::<select_equal_key_equal_key<MapOpIndex>, OpIndex>::empty(int32_truncations) {
                    break 'next;
                }
                if (*FixedOpIndexSidetable::<SaturatedUint8>::index_mut(&raw mut total_use_counts, *load_idx))
                    .is(SmallMapMap::<select_equal_key_equal_key<MapOpIndex>, OpIndex>::size(int32_truncations) as i32)
                {
                    // All uses of this load are int32-truncating loads, so we replace them.
                    let mut begin_2 =
                        SmallMapMap::<select_equal_key_equal_key<MapOpIndex>, OpIndex>::begin(int32_truncations);
                    let end_2 = SmallMapMap::<select_equal_key_equal_key<MapOpIndex>, OpIndex>::end(int32_truncations);
                    while !SmallMapConstIteratorOpIndex::eq::<
                        __tree_const_iterator<__value_type<OpIndex, OpIndex>, *mut TreeNodeOpIndex>,
                    >(&raw const begin_2, &raw const end_2)
                    {
                        let pair { first: change_idx, second: bitcast_idx } =
                            *SmallMapConstIteratorOpIndex::deref(&raw const begin_2);
                        *FixedOpIndexSidetable::<LoadEliminationReplacement>::index_mut(
                            &raw mut (*this).replacements,
                            change_idx,
                        ) = LoadEliminationReplacement::int32_truncation_elimination(*load_idx);
                        *FixedOpIndexSidetable::<LoadEliminationReplacement>::index_mut(
                            &raw mut (*this).replacements,
                            bitcast_idx,
                        ) = LoadEliminationReplacement::tagged_bitcast_elimination();
                        *FixedOpIndexSidetable::<LoadEliminationReplacement>::index_mut(
                            &raw mut (*this).replacements,
                            *load_idx,
                        ) = LoadEliminationReplacement::tagged_load_to_int32_load();
                        SmallMapConstIteratorOpIndex::inc(&raw mut begin_2);
                    }
                }
            }
            MapIteratorOpIndexMap::inc(&raw mut begin);
        }
    }

    pub unsafe fn process_block(this: *mut Self, block: *const Block, compute_start_snapshot: bool) {
        if compute_start_snapshot {
            Self::begin_block_no_for_loop_revisit(this, block);
        }
        if Block::is_loop(block) && Self::backedge_has_snapshot(this, block) {
            // Update the associated snapshot for the forward edge with the merged
            // snapshot information from the forward- and backward edge.
            // This will make sure that when evaluating whether a loop needs to be
            // revisited, the inner loop compares the merged state with the backedge
            // preventing us from exponential revisits for loops where the backedge
            // invalidates loads which are eliminatable on the forward edge.
            Self::store_loop_snapshot_in_forward_predecessor(this, block);
        }
        let range = Graph::operation_indices((*this).graph, block);
        let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
        let end = iterator_range::<OpIndexIterator>::end_2(&raw const range);
        while begin.ne(end) {
            'next: {
                let op_idx = begin.deref();
                let op = Graph::get_mut((*this).graph, op_idx);
                if should_skip_optimization_step() {
                    break 'next;
                }
                if should_skip_operation(op) {
                    break 'next;
                }
                match (*op).opcode {
                    Opcode::LoadTrustedPointer => {
                        if V8_FLAGS.turboshaft_trusted_load_elimination.to_bool() {
                            Self::process_trusted_load(this, op_idx, Operation::cast_mut::<LoadTrustedPointerOp>(op));
                        }
                    }
                    Opcode::Load => {
                        // Eliminate load or update state
                        Self::process_load(this, op_idx, Operation::cast_mut::<LoadOp>(op));
                    }
                    Opcode::Store => {
                        // Update state (+ maybe invalidate aliases)
                        Self::process_store(this, op_idx, Operation::cast_mut::<StoreOp>(op));
                    }
                    Opcode::Allocate => {
                        // Create new non-alias
                        Self::process_allocate(this, op_idx, Operation::cast_mut::<AllocateOp>(op));
                    }
                    Opcode::Call => {
                        // Invalidate state (+ maybe invalidate aliases)
                        Self::process_call(this, op_idx, Operation::cast_mut::<CallOp>(op));
                    }
                    Opcode::AssumeMap => {
                        // Update known maps
                        Self::process_assume_map(this, op_idx, Operation::cast_mut::<AssumeMapOp>(op));
                    }
                    Opcode::Change => {
                        // Check for tagged -> word32 load replacement
                        Self::process_change(this, op_idx, Operation::cast_mut::<ChangeOp>(op));
                    }
                    Opcode::WordBinop => {
                        // A word_binop should never invalidate aliases (since the only time when
                        // it should take a non-aliasing object as input is for Smi checks).
                        Self::dcheck_word_binop(this, op_idx, Operation::cast_mut::<WordBinopOp>(op));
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
                    }
                    Opcode::Deoptimize | Opcode::Return => {
                        // We explicitly break for these opcodes so that we don't call
                        // invalidate_all_non_aliasing_inputs on their inputs, since they are block
                        // terminators without successors, meaning that it's not useful for the
                        // rest of the analysis to invalidate anything here.
                    }
                    Opcode::AtomicRMW => {
                        Self::process_atomic_rmw(this, op_idx, Operation::cast_mut::<AtomicRMWOp>(op));
                    }
                    Opcode::CatchBlockBegin => {
                        // Throwing an exception can have arbitrary side effects (e.g., via
                        // debugger pause-on-exception), even when the throwing operation itself
                        // does not have `can_write` effects on its non-throwing path.
                        MemoryContentTable::invalidate_maybe_aliasing(
                            &raw mut (*this).memory,
                            OptionalOpIndex::nullopt(),
                        );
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
                        check!(!Operation::effects(op).can_write(), c"!op.Effects().can_write()");
                        Self::invalidate_all_non_aliasing_inputs(this, op);
                    }
                }
                let t = Operation::effects(op);
                if t.can_allocate_bit() {
                    // String maps can be invalidated by the GC. Unfortunately, there is no
                    // way to know if a particular load at offset 0 loads a string map or not.
                    // So, to be safe, we invalidate every load at offset 0 whenever we see an
                    // allocation.
                    MemoryContentTable::invalidate_potential_loaded_string_maps(&raw mut (*this).memory);
                    Self::wipe_all_maps(this);
                }
            }
            OpIndexIterator::inc(&raw mut begin);
        }
        Self::finish_block(this, block);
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
    pub unsafe fn process_load(this: *mut Self, op_idx: OpIndex, load: *const LoadOp) {
        if (*load).kind.is_atomic() && V8_FLAGS.wasm_shared.to_bool() {
            MemoryContentTable::invalidate_everything(&raw mut (*this).memory);
            return;
        }
        if !(*load).kind.load_eliminable() {
            return;
        }
        if (*load).kind.is_atomic() {
            MemoryContentTable::invalidate_op_index(
                &raw mut (*this).memory,
                LoadOp::base(load),
                LoadOp::index(load),
                (*load).offset,
            );
            return;
        }
        // We need to insert the load into the truncation mapping as a key, because
        // all loads need to be revisited during processing.
        MapOpIndexMap::index_copy_op_index(&raw mut (*this).int32_truncated_loads, &raw const op_idx);
        let existing = MemoryContentTable::find(&raw mut (*this).memory, load);
        if existing.valid() {
            let replacement = Graph::get_mut((*this).graph, existing) as *const Operation;
            if rep_is_compatible(
                *Operation::outputs_rep(replacement).index(0),
                *LoadOp::outputs_rep(load).index(0),
                (*load).loaded_rep,
            ) {
                *FixedOpIndexSidetable::<LoadEliminationReplacement>::index_mut(
                    &raw mut (*this).replacements,
                    op_idx,
                ) = LoadEliminationReplacement::load_elimination(existing);
                return;
            }
        }
        // Reset the replacement of {op_idx} to Invalid, in case a previous visit of a
        // loop has set it to something else.
        *FixedOpIndexSidetable::<LoadEliminationReplacement>::index_mut(&raw mut (*this).replacements, op_idx) =
            LoadEliminationReplacement::none();
        // TODO(dmercadier): if we precisely track maps, then we could know from the
        // map what we are loading in some cases. For instance, if the elements_kind
        // of the map is *_DOUBLE_ELEMENTS, then a load at offset
        // JSObject::ELEMENTS_OFFSET always load a FixedDoubleArray, with map
        // fixed_double_array_map.

        let base = Operation::try_cast_mut::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(Graph::get_mut(
            (*this).graph,
            LoadOp::base(load),
        )) as *const ConstantOp;
        if !base.is_null() && matches!((*base).kind, ConstantOpKind::External) {
            return;
        }
        MemoryContentTable::insert_load_op(&raw mut (*this).memory, load, op_idx);
    }

    pub unsafe fn process_trusted_load(this: *mut Self, op_idx: OpIndex, load: *const LoadTrustedPointerOp) {
        // We need to insert the load into the truncation mapping as a key, because
        // all loads need to be revisited during processing.
        MapOpIndexMap::index_copy_op_index(&raw mut (*this).int32_truncated_loads, &raw const op_idx);
        let existing = MemoryContentTable::find_load_trusted_pointer_op(&raw mut (*this).memory, load);
        if existing.valid() {
            // All trusted loads have the same representation and they can't alias with
            // any other loads.
            *FixedOpIndexSidetable::<LoadEliminationReplacement>::index_mut(&raw mut (*this).replacements, op_idx) =
                LoadEliminationReplacement::load_elimination(existing);
            return;
        }
        // Reset the replacement of {op_idx} to Invalid, in case a previous visit of a
        // loop has set it to something else.
        *FixedOpIndexSidetable::<LoadEliminationReplacement>::index_mut(&raw mut (*this).replacements, op_idx) =
            LoadEliminationReplacement::none();
        MemoryContentTable::insert_load_trusted_pointer_op(&raw mut (*this).memory, load, op_idx);
    }

    pub unsafe fn process_store(this: *mut Self, op_idx: OpIndex, store: *const StoreOp) {
        if StoreOp::memory_order(store).base.base.base.base.base.has_value() && V8_FLAGS.wasm_shared.to_bool() {
            // The conservative approach (easier to implement, but eliminates less): we
            // need to invalidate all addresses that could be loaded afterwards with a
            // SeqCst Load.
            MemoryContentTable::invalidate_everything(&raw mut (*this).memory);
            // TODO(manoskouk): The optimized approach (harder to implement, but
            // eliminates more): We need to add a field allow_seq_cst_replacement to
            // keys. We set this field to true in the beginning.  Only if this field is
            // true should a seq_cst load be eliminated. The DisallowSeqCstReplacement
            // should iterate all valid keys, and set their allow_seq_cst_replacement
            // bit to false.

            // Updating aliases if the value stored was known as non-aliasing.
            Self::invalidate_if_alias(this, StoreOp::value(store));
            return;
        }
        // If we have a raw base and we allow those to be inner pointers, we can
        // overwrite arbitrary values and need to invalidate anything that is
        // potentially aliasing.
        let invalidate_maybe_aliasing = !(*store).kind.tagged_base_bit()
            && matches!((*this).raw_base_assumption, RawBaseAssumption::MaybeInnerPointer);
        if invalidate_maybe_aliasing {
            MemoryContentTable::invalidate_maybe_aliasing(
                &raw mut (*this).memory,
                OptionalOpIndex::from_op_index(StoreOp::base(store)),
            );
        }
        if !(*store).kind.load_eliminable() {
            return;
        }
        // Updating the known stored values.
        if !invalidate_maybe_aliasing {
            MemoryContentTable::invalidate(&raw mut (*this).memory, store);
        }
        MemoryContentTable::insert(&raw mut (*this).memory, store);
        // Updating aliases if the value stored was known as non-aliasing.
        let value = StoreOp::value(store);
        if SparseOpIndexSnapshotTable::<bool>::has_key_for(&raw const (*this).non_aliasing_objects, value) {
            SparseOpIndexSnapshotTable::<bool>::set(&raw mut (*this).non_aliasing_objects, value, false);
        }
        // If we just stored a map, invalidate all object_maps.
        if (*store).offset as usize == offset_of!(HeapObject, map) && !StoreOp::index(store).base.valid() {
            Self::wipe_all_maps(this);
        }
    }

    pub unsafe fn wipe_all_maps(this: *mut Self) {
        let mut begin = SparseOpIndexSnapshotTable::<MapMaskAndOr>::begin(&raw mut (*this).object_maps);
        let end = SparseOpIndexSnapshotTable::<MapMaskAndOr>::end(&raw mut (*this).object_maps);
        while ne_2::<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
            map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
        >(&raw const begin, &raw const end)
        {
            let it = *RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr::deref(&raw const begin);
            <SnapshotTable<MapMaskAndOr>>::set(
                &raw mut (*this).object_maps.base,
                it.second,
                MapMaskAndOr { or: 0, and: u64::MAX as usize },
            );
            RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr::inc(&raw mut begin);
        }
    }

    pub unsafe fn process_atomic_rmw(this: *mut Self, op_idx: OpIndex, store: *const AtomicRMWOp) {
        if !V8_FLAGS.wasm_shared.to_bool() {
            if representations::eq((*store).base_rep.base, RegisterRepresentation::word_ptr().base) {
                return;
            }
            MemoryContentTable::invalidate_maybe_aliasing(
                &raw mut (*this).memory,
                OptionalOpIndex::from_op_index(AtomicRMWOp::base(store).base),
            );
            return;
        }
        MemoryContentTable::invalidate_everything(&raw mut (*this).memory);
        // Updating aliases if the value stored was known as non-aliasing.
        Self::invalidate_if_alias(this, AtomicRMWOp::value(store));
    }

    /// Since we only loosely keep track of what can or can't alias, we assume that
    /// anything that was guaranteed to not alias with anything (because it's in
    /// {non_aliasing_objects}) can alias with anything when coming back from the
    /// call if it was an argument of the call.
    pub unsafe fn process_call(this: *mut Self, op_idx: OpIndex, op: *const CallOp) {
        let callee = Graph::get_mut((*this).graph, CallOp::callee(op).base) as *const Operation;
        // Some builtins do not create aliases and do not invalidate existing
        // memory, and some even return fresh objects. For such cases, we don't
        // invalidate the state, and record the non-alias if any.
        let mut builtin_id =
            try_get_builtin_id(Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(callee), (*this).broker);
        if builtin_id.to_bool() {
            match *optional::<i32>::deref_mut(&raw mut builtin_id) {
                builtin::CreateShallowObjectLiteral => {
                    // This builtin creates a fresh non-aliasing object.
                    SparseOpIndexSnapshotTable::<bool>::set(&raw mut (*this).non_aliasing_objects, op_idx, true);
                    return;
                }
                _ => {}
            }
        }
        // Not a builtin call, or not a builtin that we know doesn't invalidate
        // memory.
        Self::invalidate_all_non_aliasing_inputs(this, &raw const (*op).base.base);
        // Keep in mind that "can_write" really means "can write to already allocated
        // memory" and excludes writes to memory that the call itself allocates.
        // Hence, invalidate_all_non_aliasing_inputs must be called before this can_write
        // bailout, to account for the fact that some builtins may create fresh
        // objects that copy their inputs, thus creating aliases.
        if !CallOp::effects(op).can_write() {
            return;
        }
        // The call could modify arbitrary memory, so we invalidate every
        // potentially-aliasing object.
        MemoryContentTable::invalidate_maybe_aliasing(&raw mut (*this).memory, OptionalOpIndex::nullopt());
        // This call could transition objects, thus invalidating their maps.
        // TODO(dmercadier): we should only wipe unstable maps here, except that we
        // don't know which maps are stable or not because we compact maps in
        // MapMaskAndOr. I'm really not sure how much benefits this MapMaskAndOr
        // structure brings, so we could instead consider to record exact maps, in
        // which case we'd be able to only invalidate unstable ones.
        Self::wipe_all_maps(this);
    }

    /// The only time an Allocate should flow into a word_binop is for Smi checks
    /// (which, by the way, should be removed by MachineOptimizationReducer (since
    /// Allocate never returns a Smi), but there is no guarantee that this happens
    /// before load elimination). So, there is no need to invalidate non-aliases, and
    /// we just DCHECK in this function that indeed, nothing else than a Smi check
    /// happens on non-aliasing objects.
    pub unsafe fn dcheck_word_binop(this: *mut Self, op_idx: OpIndex, binop: *const WordBinopOp) {}

    pub unsafe fn invalidate_all_non_aliasing_inputs(this: *mut Self, op: *const Operation) {
        let range = Operation::inputs(op);
        for input in rt::values(range.begin(), range.end()) {
            Self::invalidate_if_alias(this, input);
        }
    }

    pub unsafe fn invalidate_if_alias(this: *mut Self, op_idx: OpIndex) {
        let mut key =
            SparseOpIndexSnapshotTable::<bool>::try_get_key_for(&raw const (*this).non_aliasing_objects, op_idx);
        if key.base.base.base.base.base.has_value()
            && *<SnapshotTable<bool>>::get(
                &raw const (*this).non_aliasing_objects.base,
                *optional::<SnapshotTableKey<bool, NoKeyData>>::deref_mut(&raw mut key),
            )
        {
            <SnapshotTable<bool>>::set(
                &raw mut (*this).non_aliasing_objects.base,
                *optional::<SnapshotTableKey<bool, NoKeyData>>::deref_mut(&raw mut key),
                false,
            );
        }
        let frame_state = Operation::try_cast_mut::<FrameStateOp, { OperationT::<FrameStateOp>::OPCODE as u8 }>(
            Graph::get_mut((*this).graph, op_idx),
        ) as *const FrameStateOp;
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
            let range = OperationT::<FrameStateOp>::inputs_2(frame_state as *const OperationT<FrameStateOp>);
            for input in rt::values(range.begin(), range.end()) {
                Self::invalidate_if_alias(this, input);
            }
        }
    }

    pub unsafe fn process_allocate(this: *mut Self, op_idx: OpIndex, p2: *const AllocateOp) {
        SparseOpIndexSnapshotTable::<bool>::set(&raw mut (*this).non_aliasing_objects, op_idx, true);
    }

    pub unsafe fn process_assume_map(this: *mut Self, op_idx: OpIndex, assume_map: *const AssumeMapOp) {
        let object = AssumeMapOp::heap_object(assume_map).base;
        SparseOpIndexSnapshotTable::<MapMaskAndOr>::set(
            &raw mut (*this).object_maps,
            object,
            combine_min_max(
                SparseOpIndexSnapshotTable::<MapMaskAndOr>::get(&raw const (*this).object_maps, object),
                compute_min_max_hash((*assume_map).maps),
            ),
        );
    }
}

pub unsafe fn is_int32_truncated_load_pattern(
    graph: *const Graph,
    change_idx: OpIndex,
    change: *const ChangeOp,
    bitcast_idx: *mut OpIndex,
    load_idx: *mut OpIndex,
) -> bool {
    if !Operation::is_op_mask_t::<
        { OP_MASK_T_MASK_18446744069414584575 },
        { OpMaskT::<ChangeOp, 0xffffffff000000ff, 281526516318284>::VALUE },
    >(&raw const (*change).base.base.base)
    {
        return false;
    }
    let bitcast = Operation::try_cast_op_mask_t::<
        TaggedBitcastOp,
        { OP_MASK_T_MASK_72057589742960895 },
        { OpMaskT::<TaggedBitcastOp, 0xffffff000000ff, 285881613156431>::VALUE },
    >(Graph::get(graph, ChangeOp::input::<Untagged>(change).base));
    if bitcast.is_null() {
        return false;
    }
    // We require that the bitcast has no other uses. This could be slightly
    // generalized by allowing multiple int32-truncating uses, but that is more
    // expensive to detect and it is very unlikely that we ever see such a case
    // (e.g. because of GVN).
    if !(*bitcast).base.base.base.saturated_use_count.is(1) {
        return false;
    }
    let load = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Graph::get(
        graph,
        TaggedBitcastOp::input(bitcast),
    ));
    if load.is_null() {
        return false;
    }
    if (*load).loaded_rep.size_in_bytes_log2() != MemoryRepresentation::int32().size_in_bytes_log2() {
        return false;
    }
    if !bitcast_idx.is_null() {
        *bitcast_idx = ChangeOp::input::<Untagged>(change).base;
    }
    if !load_idx.is_null() {
        *load_idx = TaggedBitcastOp::input(bitcast);
    }
    true
}

impl LateLoadEliminationAnalyzer {
    pub unsafe fn process_change(this: *mut Self, op_idx: OpIndex, change: *const ChangeOp) {
        // We look for this special case:
        // truncate_word64_to_word32(bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(Load(x))) =>
        // Load(x)
        // where the new Load uses Int32 rather than the tagged representation.
        let mut bitcast_idx = OpIndex::new();
        let mut load_idx = OpIndex::new();
        if is_int32_truncated_load_pattern((*this).graph, op_idx, change, &raw mut bitcast_idx, &raw mut load_idx) {
            let to = SmallMapMap::<select_equal_key_equal_key<MapOpIndex>, OpIndex>::index(
                MapOpIndexMap::index_copy_op_index(&raw mut (*this).int32_truncated_loads, &raw const load_idx),
                &raw const op_idx,
            );
            *to = bitcast_idx;
        }
        Self::invalidate_if_alias(this, ChangeOp::input::<Untagged>(change).base);
    }

    pub unsafe fn finish_block(this: *mut Self, block: *const Block) {
        let mut t = LateLoadEliminationAnalyzerSnapshot {
            alias_snapshot: <SnapshotTable<bool>>::seal(&raw mut (*this).non_aliasing_objects.base),
            maps_snapshot: <SnapshotTable<MapMaskAndOr>>::seal(&raw mut (*this).object_maps.base),
            memory_snapshot: SnapshotTableOpIndexKeyData::seal(&raw mut (*this).memory.base.base),
        };
        optional::<LateLoadEliminationAnalyzerSnapshot>::assign_v_3(
            FixedSidetable::<optional<LateLoadEliminationAnalyzerSnapshot>, BlockIndex>::index_mut(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(block),
            ),
            &raw mut t,
        );
    }

    /// Seals the current snapshot, but discards it. This is used when considering
    /// whether a loop should be revisited or not: we recompute the loop header's
    /// snapshots, and then revisit the loop if the snapshots contain
    /// modifications. If the snapshots are unchanged, we discard them and don't
    /// revisit the loop.
    pub unsafe fn seal_and_discard(this: *mut Self) {
        <SnapshotTable<bool>>::seal(&raw mut (*this).non_aliasing_objects.base);
        <SnapshotTable<MapMaskAndOr>>::seal(&raw mut (*this).object_maps.base);
        SnapshotTableOpIndexKeyData::seal(&raw mut (*this).memory.base.base);
    }

    pub unsafe fn store_loop_snapshot_in_forward_predecessor(this: *mut Self, loop_header: *const Block) {
        let non_aliasing_snapshot = <SnapshotTable<bool>>::seal(&raw mut (*this).non_aliasing_objects.base);
        let object_maps_snapshot = <SnapshotTable<MapMaskAndOr>>::seal(&raw mut (*this).object_maps.base);
        let memory_snapshot = SnapshotTableOpIndexKeyData::seal(&raw mut (*this).memory.base.base);
        optional::<LateLoadEliminationAnalyzerSnapshot>::assign_v_3(
            FixedSidetable::<optional<LateLoadEliminationAnalyzerSnapshot>, BlockIndex>::index_mut(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(Block::neighboring_predecessor(Block::last_predecessor(loop_header))),
            ),
            &mut LateLoadEliminationAnalyzerSnapshot {
                alias_snapshot: non_aliasing_snapshot,
                maps_snapshot: object_maps_snapshot,
                memory_snapshot,
            },
        );
        <SnapshotTable<bool>>::start_new_snapshot_snapshot_table_snapshot(
            &raw mut (*this).non_aliasing_objects.base,
            non_aliasing_snapshot,
            &NoChangeCallback { _empty: 0 },
        );
        <SnapshotTable<MapMaskAndOr>>::start_new_snapshot_snapshot_table_snapshot(
            &raw mut (*this).object_maps.base,
            object_maps_snapshot,
            &NoChangeCallback { _empty: 0 },
        );
        ChangeTrackingSnapshotTable::<MemoryContentTable, OpIndex, KeyData>::start_new_snapshot_snapshot_table_snapshot(
            &raw mut (*this).memory.base,
            memory_snapshot,
        );
    }

    /// Returns true if the loop's backedge already has snapshot data (meaning that
    /// it was already visited).
    pub unsafe fn backedge_has_snapshot(this: *const Self, loop_header: *const Block) -> bool {
        __optional_storage_base::<
            LateLoadEliminationAnalyzerSnapshot,
            OptionalDestructBaseTrue<LateLoadEliminationAnalyzerSnapshot>,
        >::has_value_2(FixedSidetable::<optional<LateLoadEliminationAnalyzerSnapshot>, BlockIndex>::index(
            &raw const (*this).block_to_snapshot_mapping.base,
            Block::index(Block::last_predecessor(loop_header)),
        )
            as *const __optional_storage_base<
                LateLoadEliminationAnalyzerSnapshot,
                OptionalDestructBaseTrue<LateLoadEliminationAnalyzerSnapshot>,
            >)
    }

    /// begin_block initializes the various SnapshotTables for {block}, and returns
    /// true if {block} is a loop that should be revisited.
    pub unsafe fn begin_block_no_for_loop_revisit(this: *mut Self, block: *const Block) -> bool {
        // Collect the snapshots of all predecessors.
        ZoneVector::<SnapshotTableSnapshot<bool>>::clear(&raw mut (*this).predecessor_alias_snapshots);
        ZoneVector::<SnapshotTableSnapshot<MapMaskAndOr>>::clear(&raw mut (*this).predecessor_maps_snapshots);
        ZoneVector::<SnapshotTableSnapshot<OpIndex, KeyData>>::clear(&raw mut (*this).predecessor_memory_snapshots);
        let range = Block::predecessors_iterable(block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let p = begin.deref();
                let mut pred_snapshots =
                    *FixedSidetable::<optional<LateLoadEliminationAnalyzerSnapshot>, BlockIndex>::index_mut(
                        &raw mut (*this).block_to_snapshot_mapping.base,
                        Block::index(p),
                    );
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                if !__optional_storage_base::<
                    LateLoadEliminationAnalyzerSnapshot,
                    OptionalDestructBaseTrue<LateLoadEliminationAnalyzerSnapshot>,
                >::has_value_2(&raw const pred_snapshots.base.base.base.base.base)
                {
                    break 'next;
                }
                // Note that the backedge snapshot of an inner loop in kFirstVisit will
                // also be taken into account if we are in the kSecondVisit of an outer
                // loop. The data in the backedge snapshot could be out-dated, but if it
                // is, then it's fine: if the backedge of the outer-loop was more
                // restrictive than its forward incoming edge, then the forward incoming
                // edge of the inner loop should reflect this restriction.
                ZoneVector::<SnapshotTableSnapshot<bool>>::push_back_copy(
                    &raw mut (*this).predecessor_alias_snapshots,
                    &raw const (*optional::<LateLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                        .alias_snapshot,
                );
                ZoneVector::<SnapshotTableSnapshot<OpIndex, KeyData>>::push_back_copy(
                    &raw mut (*this).predecessor_memory_snapshots,
                    &raw const (*optional::<LateLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                        .memory_snapshot,
                );
                ZoneVector::<SnapshotTableSnapshot<MapMaskAndOr>>::push_back_copy(
                    &raw mut (*this).predecessor_maps_snapshots,
                    &raw const (*optional::<LateLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                        .maps_snapshot,
                );
            }
            PredecessorIterator::inc(&raw mut begin);
        }
        // Note that predecessors are in reverse order, which means that the backedge
        // is at offset 0.
        let loop_needs_revisit = false;
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_aliases =
            move |key: SnapshotTableKey<bool, NoKeyData>, predecessors: ConstVector<bool>| all_of(predecessors);
        <SnapshotTable<bool>>::start_new_snapshot_closure(
            &raw mut (*this).non_aliasing_objects.base,
            vector_of::<ZoneVector<SnapshotTableSnapshot<bool>>, SnapshotTableSnapshot<bool>>(
                &raw mut (*this).predecessor_alias_snapshots,
            )
            .to_snapshot_table_snapshot_vector(),
            merge_aliases,
            &NoChangeCallback { _empty: 0 },
        );
        let merge_maps = move |key: SnapshotTableKey<MapMaskAndOr, NoKeyData>,
                               predecessors: ConstVector<MapMaskAndOr>|
              -> MapMaskAndOr {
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
        <SnapshotTable<MapMaskAndOr>>::start_new_snapshot_closure(
            &raw mut (*this).object_maps.base,
            vector_of::<ZoneVector<SnapshotTableSnapshot<MapMaskAndOr>>, SnapshotTableSnapshot<MapMaskAndOr>>(
                &raw mut (*this).predecessor_maps_snapshots,
            )
            .to_snapshot_table_snapshot_vector(),
            merge_maps,
            &NoChangeCallback { _empty: 0 },
        );
        // Merging for {memory} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory = move |key: SnapshotTableKeyOpIndex, predecessors: ConstVector<OpIndex>| {
            if all_equal(predecessors) { *predecessors.index(0) } else { OpIndex::invalid() }
        };
        ChangeTrackingSnapshotTable::<MemoryContentTable, OpIndex, KeyData>::start_new_snapshot_with_merge_fun(
            &raw mut (*this).memory.base,
            vector_of::<ZoneVector<SnapshotTableSnapshot<OpIndex, KeyData>>, SnapshotTableSnapshot<OpIndex, KeyData>>(
                &raw mut (*this).predecessor_memory_snapshots,
            )
            .to_snapshot_table_snapshot_vector(),
            merge_memory,
        );
        if Block::is_loop(block) {
            return loop_needs_revisit;
        }
        false
    }

    pub unsafe fn begin_block_for_loop_revisit(this: *mut Self, block: *const Block) -> bool {
        // Collect the snapshots of all predecessors.
        ZoneVector::<SnapshotTableSnapshot<bool>>::clear(&raw mut (*this).predecessor_alias_snapshots);
        ZoneVector::<SnapshotTableSnapshot<MapMaskAndOr>>::clear(&raw mut (*this).predecessor_maps_snapshots);
        ZoneVector::<SnapshotTableSnapshot<OpIndex, KeyData>>::clear(&raw mut (*this).predecessor_memory_snapshots);
        let range = Block::predecessors_iterable(block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let p = begin.deref();
                let mut pred_snapshots =
                    *FixedSidetable::<optional<LateLoadEliminationAnalyzerSnapshot>, BlockIndex>::index_mut(
                        &raw mut (*this).block_to_snapshot_mapping.base,
                        Block::index(p),
                    );
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                if !__optional_storage_base::<
                    LateLoadEliminationAnalyzerSnapshot,
                    OptionalDestructBaseTrue<LateLoadEliminationAnalyzerSnapshot>,
                >::has_value_2(&raw const pred_snapshots.base.base.base.base.base)
                {
                    break 'next;
                }
                // Note that the backedge snapshot of an inner loop in kFirstVisit will
                // also be taken into account if we are in the kSecondVisit of an outer
                // loop. The data in the backedge snapshot could be out-dated, but if it
                // is, then it's fine: if the backedge of the outer-loop was more
                // restrictive than its forward incoming edge, then the forward incoming
                // edge of the inner loop should reflect this restriction.
                ZoneVector::<SnapshotTableSnapshot<bool>>::push_back_copy(
                    &raw mut (*this).predecessor_alias_snapshots,
                    &raw const (*optional::<LateLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                        .alias_snapshot,
                );
                ZoneVector::<SnapshotTableSnapshot<OpIndex, KeyData>>::push_back_copy(
                    &raw mut (*this).predecessor_memory_snapshots,
                    &raw const (*optional::<LateLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                        .memory_snapshot,
                );
                ZoneVector::<SnapshotTableSnapshot<MapMaskAndOr>>::push_back_copy(
                    &raw mut (*this).predecessor_maps_snapshots,
                    &raw const (*optional::<LateLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                        .maps_snapshot,
                );
            }
            PredecessorIterator::inc(&raw mut begin);
        }
        // Note that predecessors are in reverse order, which means that the backedge
        // is at offset 0.
        let backedge_offset: i32 = 0;
        let forward_edge_offset: i32 = 1;
        let mut loop_needs_revisit = false;
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_aliases = {
            let loop_needs_revisit = &raw mut loop_needs_revisit;
            move |key: SnapshotTableKey<bool, NoKeyData>, predecessors: ConstVector<bool>| -> bool {
                if *predecessors.index(forward_edge_offset as usize) && !*predecessors.index(backedge_offset as usize) {
                    // The backedge doesn't think that {key} is no-alias, but the loop
                    // header previously thought it was --> need to revisit.
                    *loop_needs_revisit = true;
                }
                all_of(predecessors)
            }
        };
        <SnapshotTable<bool>>::start_new_snapshot_closure(
            &raw mut (*this).non_aliasing_objects.base,
            vector_of::<ZoneVector<SnapshotTableSnapshot<bool>>, SnapshotTableSnapshot<bool>>(
                &raw mut (*this).predecessor_alias_snapshots,
            )
            .to_snapshot_table_snapshot_vector(),
            merge_aliases,
            &NoChangeCallback { _empty: 0 },
        );
        let merge_maps = {
            let loop_needs_revisit = &raw mut loop_needs_revisit;
            move |key: SnapshotTableKey<MapMaskAndOr, NoKeyData>,
                  predecessors: ConstVector<MapMaskAndOr>|
                  -> MapMaskAndOr {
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
                    *loop_needs_revisit = true;
                }
                minmax
            }
        };
        <SnapshotTable<MapMaskAndOr>>::start_new_snapshot_closure(
            &raw mut (*this).object_maps.base,
            vector_of::<ZoneVector<SnapshotTableSnapshot<MapMaskAndOr>>, SnapshotTableSnapshot<MapMaskAndOr>>(
                &raw mut (*this).predecessor_maps_snapshots,
            )
            .to_snapshot_table_snapshot_vector(),
            merge_maps,
            &NoChangeCallback { _empty: 0 },
        );
        // Merging for {memory} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory = {
            let loop_needs_revisit = &raw mut loop_needs_revisit;
            move |key: SnapshotTableKeyOpIndex, predecessors: ConstVector<OpIndex>| -> OpIndex {
                if (*predecessors.index(forward_edge_offset as usize)).valid()
                    && (*predecessors.index(backedge_offset as usize))
                        .ne(*predecessors.index(forward_edge_offset as usize))
                {
                    // {key} had a value in the loop header, but the backedge and the forward
                    // edge don't agree on its value, which means that the loop invalidated
                    // some memory data, and thus needs to be revisited.
                    *loop_needs_revisit = true;
                }
                if all_equal(predecessors) { *predecessors.index(0) } else { OpIndex::invalid() }
            }
        };
        ChangeTrackingSnapshotTable::<MemoryContentTable, OpIndex, KeyData>::start_new_snapshot_with_merge_fun(
            &raw mut (*this).memory.base,
            vector_of::<ZoneVector<SnapshotTableSnapshot<OpIndex, KeyData>>, SnapshotTableSnapshot<OpIndex, KeyData>>(
                &raw mut (*this).predecessor_memory_snapshots,
            )
            .to_snapshot_table_snapshot_vector(),
            merge_memory,
        );
        if Block::is_loop(block) {
            return loop_needs_revisit;
        }
        false
    }
}
