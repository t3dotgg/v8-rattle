// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-load-elimination-reducer.cc, src/compiler/turboshaft/wasm-load-elimination-reducer.h

use crate::lib::optional::{OptionalDestructBaseTrue, __optional_storage_base, optional_3};
use crate::lib::unordered_map::{
    UnorderedMapBaseData, UnorderedMapOpIndexDoublyThreadedList, UnorderedMapOpIndexSnapshotTableKey, eq,
};
use crate::lib::utility::pair;
use crate::src::base::container_utils::{all_equal, all_of};
use crate::src::base::doubly_threaded_list::{DoublyThreadedList, Next, NonEmpty, Prev};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::hashing::HashValueWithValue;
use crate::src::base::logging::check;
use crate::src::base::template_meta_programming::list::List1ReducerBase;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::common::globals::TAGGED_SIZE;
use crate::src::compiler::turboshaft::representations;
use crate::src::compiler::turboshaft::analyzer_iterator::AnalyzerIterator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::loop_finder::{ConfigFlags, LoopFinder};
use crate::src::compiler::turboshaft::operations::{
    AnyConvertExternOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp, ArraySetOp, AssertNotNullOp, CallOp, GlobalSetOp,
    GotoOp, LoadOp, Opcode, Operation, OperationT, PhiOp, StoreOp, StringAsWtf16Op, StringPrepareForGetCodeUnitOp,
    StructAtomicRMWOp, StructGetOp, StructSetOp, WasmAllocateArrayOp, WasmAllocateStructOp, WasmTypeAnnotationOp,
    WasmTypeCastOp, WordBinopOp, should_skip_operation,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::required_optimization_reducer::{Construct_9, Destroy_5};
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedOpIndexSidetable};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey,
    SnapshotTableKeyOpIndex_2, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::snapshot_table_opindex::SparseOpIndexSnapshotTable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer;
use crate::src::copies::compiler::turboshaft::fast_hash::fast_hash_combine_op_index_i32;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::value_type::{ModuleTypeIndex, TypeIndex};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::WasmStruct;
use crate::src::wasm::wasm_subtyping::heap_types_unrelated;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneUnorderedMapBaseData, ZoneUnorderedMapOpIndexDoublyThreadedList, ZoneUnorderedMapOpIndexSnapshotTableKey,
    ZoneVector,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer;

// WLE is short for Wasm Load Elimination.
// We need the namespace because we reuse class names below that also exist
// in the LateLoadEliminationReducer, and in the same namespace that'd be
// an ODR violation, i.e. Undefined Behavior.
// TODO(jkummerow): Refactor the two Load Elimination implementations to
// reuse commonalities.

/// We model array length and string canonicalization as fields at negative
/// indices.
pub const ARRAY_LENGTH_FIELD_INDEX: i32 = -1;

pub const STRING_PREPARE_FOR_GET_CODEUNIT_INDEX: i32 = -2;

pub const STRING_AS_WTF16_INDEX: i32 = -3;

pub const ANY_CONVERT_EXTERN_INDEX: i32 = -4;

pub const ASSERT_NOT_NULL_INDEX: i32 = -5;

pub const GET_DESC_INDEX: i32 = -6;

/// All "load-like" special cases use the same fake size and type. The specific
/// values we use don't matter; for accurate alias analysis, the type should
/// be "unrelated" to any struct type.
pub const LOAD_LIKE_TYPE: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 1000001 } };

/// Chosen by fair dice roll.
pub const LOAD_LIKE_SIZE: i32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryAddress {
    pub base: OpIndex,
    pub offset: i32,
    pub type_index: ModuleTypeIndex,
    pub size: u8,
    pub mutability: bool,
}

impl WasmMemoryAddress {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.base.eq(other.base)
            && self.offset == other.offset
            && self.type_index.eq(other.type_index)
            && self.size == other.size
            && self.mutability == other.mutability
    }
}

#[inline]
pub unsafe fn hash_value(mem: Ptr<WasmMemoryAddress>) -> usize {
    fast_hash_combine_op_index_i32(mem.base.p(), mem.offset, mem.type_index, mem.size, mem.mutability)
}

rt::forward!(Ptr<WasmMemoryAddress> as HashValueWithValue: hash_value(mem: Self) -> usize = hash_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyData {
    pub mem: WasmMemoryAddress,
    /// Pointers to the previous and the next Keys at the same base.
    pub prev_same_base: Ptr<SnapshotTableKeyOpIndex_2>,
    pub next_same_base: SnapshotTableKeyOpIndex_2,
    /// Pointers to either the next/previous Keys at the same offset.
    pub prev_same_offset: Ptr<SnapshotTableKeyOpIndex_2>,
    pub next_same_offset: SnapshotTableKeyOpIndex_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetListTraits {
    pub _empty: u8,
}

impl OffsetListTraits {
    #[inline]
    pub unsafe fn prev(t: SnapshotTableKeyOpIndex_2) -> Ptr<Ptr<SnapshotTableKeyOpIndex_2>> {
        t.data().prev_same_offset.p()
    }

    #[inline]
    pub unsafe fn next(t: SnapshotTableKeyOpIndex_2) -> Ptr<SnapshotTableKeyOpIndex_2> { t.data().next_same_offset.p() }

    #[inline]
    pub unsafe fn non_empty(t: SnapshotTableKeyOpIndex_2) -> bool { t.valid() }
}

rt::forward!(OffsetListTraits as Prev<SnapshotTableKeyOpIndex_2>: prev(t: SnapshotTableKeyOpIndex_2) -> Ptr<Ptr<SnapshotTableKeyOpIndex_2>> = Self::prev);
rt::forward!(OffsetListTraits as Next<SnapshotTableKeyOpIndex_2>: next(t: SnapshotTableKeyOpIndex_2) -> Ptr<SnapshotTableKeyOpIndex_2> = Self::next);
rt::forward!(OffsetListTraits as NonEmpty<SnapshotTableKeyOpIndex_2>: non_empty(t: SnapshotTableKeyOpIndex_2) -> bool = Self::non_empty);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseListTraits {
    pub _empty: u8,
}

impl BaseListTraits {
    #[inline]
    pub unsafe fn prev(t: SnapshotTableKeyOpIndex_2) -> Ptr<Ptr<SnapshotTableKeyOpIndex_2>> {
        t.data().prev_same_base.p()
    }

    #[inline]
    pub unsafe fn next(t: SnapshotTableKeyOpIndex_2) -> Ptr<SnapshotTableKeyOpIndex_2> { t.data().next_same_base.p() }

    #[inline]
    pub unsafe fn non_empty(t: SnapshotTableKeyOpIndex_2) -> bool { t.valid() }
}

rt::forward!(BaseListTraits as Prev<SnapshotTableKeyOpIndex_2>: prev(t: SnapshotTableKeyOpIndex_2) -> Ptr<Ptr<SnapshotTableKeyOpIndex_2>> = Self::prev);
rt::forward!(BaseListTraits as Next<SnapshotTableKeyOpIndex_2>: next(t: SnapshotTableKeyOpIndex_2) -> Ptr<SnapshotTableKeyOpIndex_2> = Self::next);
rt::forward!(BaseListTraits as NonEmpty<SnapshotTableKeyOpIndex_2>: non_empty(t: SnapshotTableKeyOpIndex_2) -> bool = Self::non_empty);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseData {
    /// List of every value at this base that has an offset rather than an index.
    pub with_offsets: DoublyThreadedList<SnapshotTableKeyOpIndex_2, BaseListTraits>,
}

impl BaseData {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.with_offsets.construct_move(other.with_offsets.p()); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { with_offsets: DoublyThreadedList::<SnapshotTableKeyOpIndex_2, BaseListTraits>::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryContentTable {
    pub base: ChangeTrackingSnapshotTable<WasmMemoryContentTable, OpIndex, KeyData>,
    pub non_aliasing_objects: Ptr<SparseOpIndexSnapshotTable<bool>>,
    pub replacements: Ptr<FixedOpIndexSidetable<OpIndex>>,
    pub data: Ptr<PipelineData>,
    pub graph: Ptr<Graph>,
    pub module: Ptr<WasmModule>,
    // TODO(dmercadier): consider using a faster datastructure than
    // ZoneUnorderedMap for {all_keys}, {base_keys} and {offset_keys}.
    /// A map containing all of the keys, for fast lookup of a specific
    /// MemoryAddress.
    pub all_keys: ZoneUnorderedMapOpIndexSnapshotTableKey,
    /// Map from base OpIndex to keys associated with this base.
    pub base_keys: ZoneUnorderedMapBaseData,
    /// Map from offsets to keys associated with this offset.
    pub offset_keys: ZoneUnorderedMapOpIndexDoublyThreadedList,
}

rt::derives!(WasmMemoryContentTable, base: ChangeTrackingSnapshotTable<WasmMemoryContentTable, OpIndex, KeyData>);

impl WasmMemoryContentTable {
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
        data: Ptr<PipelineData>,
        zone: Ptr<Zone>,
        non_aliasing_objects: Ptr<SparseOpIndexSnapshotTable<bool>>,
        replacements: Ptr<FixedOpIndexSidetable<OpIndex>>,
        graph: Ptr<Graph>,
    ) {
        ChangeTrackingSnapshotTable::<Self, OpIndex, KeyData>::construct(self, zone);
        self.m().non_aliasing_objects = non_aliasing_objects;
        self.m().replacements = replacements;
        self.m().data = data;
        self.m().graph = graph;
        self.m().module = self.data.wasm_module();
        self.all_keys.construct(zone, 0);
        self.base_keys.construct(zone, 0);
        self.offset_keys.construct(zone, 0);
    }

    #[inline]
    pub unsafe fn on_new_key(&self, key: SnapshotTableKeyOpIndex_2, value: OpIndex) {
        if value.valid() {
            self.add_key_in_base_offset_maps(key);
        }
    }

    #[inline]
    pub unsafe fn on_value_change(&self, key: SnapshotTableKeyOpIndex_2, old_value: OpIndex, new_value: OpIndex) {
        rt::dcheck!(old_value.ne(new_value));
        if old_value.valid() && !new_value.valid() {
            self.remove_key_from_base_offset_maps(key);
        } else if new_value.valid() && !old_value.valid() {
            self.add_key_in_base_offset_maps(key);
            // DCHECK_EQ(new_value.valid(), old_value.valid());
        }
    }

    #[inline]
    pub unsafe fn types_unrelated(&self, type1: ModuleTypeIndex, type2: ModuleTypeIndex) -> bool {
        heap_types_unrelated(self.module.heap_type(type1), self.module.heap_type(type2), self.module)
    }

    #[inline]
    pub unsafe fn invalidate_op_index(&self, mut base: OpIndex, offset: i32, type_index: ModuleTypeIndex) {
        // This is like LateLoadElimination's {Invalidate} and {invalidate_at_offset},
        // but based on Wasm types instead of tracked JS maps.
        base = self.resolve_base(base);
        if self.non_aliasing_objects.get(base) {
            // Since {base} is non-aliasing, it's enough to just iterate the values at
            // this base.
            let base_keys = UnorderedMapBaseData::find_mut(&self.base_keys, base.p());
            if eq(base_keys, UnorderedMapBaseData::end_mut(&self.base_keys)) {
                return;
            }
            let mut it = base_keys.second.with_offsets.begin();
            while !it.eq(base_keys.second.with_offsets.end()) {
                let key = it.deref();
                // DCHECK_EQ(key.data().mem.base, base);
                if offset == key.data().mem.offset {
                    it = base_keys.second.with_offsets.remove_at::<BaseListTraits, ()>(it.p());
                    self.set(key, OpIndex::invalid());
                } else {
                    it.inc::<BaseListTraits>();
                }
            }
            return;
        }
        let offset_keys = UnorderedMapOpIndexDoublyThreadedList::find_mut(&self.offset_keys, offset.p());
        if eq(offset_keys, UnorderedMapOpIndexDoublyThreadedList::end_mut(&self.offset_keys)) {
            return;
        }
        let mut it = offset_keys.second.begin();
        while !it.eq(offset_keys.second.end()) {
            let key = it.deref();
            // DCHECK_EQ(offset, key.data().mem.offset);
            let other_base = key.data().mem.base;
            // If {other_base} is guaranteed non-aliasing, it cannot alias with
            // {base}.
            if self.non_aliasing_objects.get(other_base) {
                it.inc::<OffsetListTraits>();
                continue;
            }
            if self.types_unrelated(type_index, key.data().mem.type_index) {
                it.inc::<OffsetListTraits>();
                continue;
            }
            it = offset_keys.second.remove_at::<OffsetListTraits, ()>(it.p());
            self.set(key, OpIndex::invalid());
        }
    }

    #[inline]
    pub unsafe fn invalidate(&self, set: Ptr<StructSetOp>) {
        self.invalidate_op_index(
            set.object().base,
            WasmStruct::field_offset(set.type_, set.field_index),
            set.type_index,
        );
    }

    #[inline]
    pub unsafe fn invalidate_struct_atomic_rmw_op(&self, rmw_op: Ptr<StructAtomicRMWOp>) {
        self.invalidate_op_index(
            rmw_op.object().base,
            WasmStruct::field_offset(rmw_op.type_, rmw_op.field_index),
            rmw_op.type_index,
        );
    }

    #[inline]
    pub unsafe fn invalidate_maybe_aliasing(&self) {
        // We find current active keys through {base_keys} so that we can bail out
        // for whole buckets non-aliasing buckets (if we had gone through
        // {offset_keys} instead, then for each key we would've had to check
        // whether it was non-aliasing or not).
        let begin = UnorderedMapBaseData::begin_mut(&self.base_keys);
        let end = UnorderedMapBaseData::end_mut(&self.base_keys);
        while !eq(begin, end) {
            'next: {
                let base_keys = begin.deref();
                let base = base_keys.first;
                if self.non_aliasing_objects.get(base) {
                    break 'next;
                }
                let mut it = base_keys.second.with_offsets.begin();
                while !it.eq(base_keys.second.with_offsets.end()) {
                    let key = it.deref();
                    if key.data().mem.mutability == false {
                        it.inc::<BaseListTraits>();
                        continue;
                    }
                    // It's important to remove with remove_at before Setting the key to
                    // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                    // which will invalidate {it}.
                    it = base_keys.second.with_offsets.remove_at::<BaseListTraits, ()>(it.p());
                    self.set(key, OpIndex::invalid());
                }
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn invalidate_mutable_shared_base(&self) {
        let begin = UnorderedMapBaseData::begin_mut(&self.base_keys);
        let end = UnorderedMapBaseData::end_mut(&self.base_keys);
        while !eq(begin, end) {
            let base_keys = begin.deref();
            let mut it = base_keys.second.with_offsets.begin();
            while !it.eq(base_keys.second.with_offsets.end()) {
                let key = it.deref();
                // As long as we do not have indirect strings in shared space,
                // shared string shape cannot change and it is safe to keep
                // STRING_PREPARE_FOR_GET_CODEUNIT_INDEX (which is the only mutable
                // loadlike type).
                if !key.data().mem.mutability
                    || key.data().mem.type_index.eq(LOAD_LIKE_TYPE)
                    || !*self.module.type_(key.data().mem.type_index).is_shared.to_ref()
                {
                    it.inc::<BaseListTraits>();
                    continue;
                }
                // It's important to remove with remove_at before Setting the key to
                // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                // which will invalidate {it}.
                it = base_keys.second.with_offsets.remove_at::<BaseListTraits, ()>(it.p());
                self.set(key, OpIndex::invalid());
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn find(&self, get: Ptr<StructGetOp>) -> OpIndex {
        if get.is_get_desc() {
            return self.find_impl(
                self.resolve_base(get.object().base),
                GET_DESC_INDEX,
                get.type_index,
                TAGGED_SIZE as u8,
                false,
            );
        }
        let offset = WasmStruct::field_offset(get.type_, get.field_index);
        let size = get.type_.field(get.field_index as u32).value_kind_size();
        let mutability = get.type_.mutability(get.field_index as u32);
        self.find_impl(self.resolve_base(get.object().base), offset, get.type_index, size, mutability)
    }

    #[inline]
    pub unsafe fn has_value_with_incorrect_mutability(&self, set: Ptr<StructSetOp>) -> bool {
        let offset = WasmStruct::field_offset(set.type_, set.field_index);
        let size = set.type_.field(set.field_index as u32).value_kind_size();
        let mutability = set.type_.mutability(set.field_index as u32);
        let mem = WasmMemoryAddress {
            base: self.resolve_base(set.object().base),
            offset,
            type_index: set.type_index,
            size,
            mutability: !mutability,
        };
        !eq(
            UnorderedMapOpIndexSnapshotTableKey::find_mut_wasm_memory_address(&self.all_keys, mem.p()),
            UnorderedMapOpIndexSnapshotTableKey::end_mut(&self.all_keys),
        )
    }

    #[inline]
    pub unsafe fn load_like_mutability(&self, offset_sentinel: i32) -> bool {
        // While strings themselves are immutable, their heap object representation
        // could get rewritten into a ThinString or ExternalString, so we need
        // to consider them mutable (and invalidate such values at calls).
        if offset_sentinel == STRING_PREPARE_FOR_GET_CODEUNIT_INDEX {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn find_load_like(&self, op_idx: OpIndex, offset_sentinel: i32) -> OpIndex {
        self.find_impl(
            self.resolve_base(op_idx),
            offset_sentinel,
            LOAD_LIKE_TYPE,
            LOAD_LIKE_SIZE as u8,
            self.load_like_mutability(offset_sentinel),
        )
    }

    #[inline]
    pub unsafe fn find_impl(
        &self,
        object: OpIndex,
        offset: i32,
        type_index: ModuleTypeIndex,
        size: u8,
        mutability: bool,
    ) -> OpIndex {
        let mem = WasmMemoryAddress { base: object, offset, type_index, size, mutability };
        let key = UnorderedMapOpIndexSnapshotTableKey::find_mut_wasm_memory_address(&self.all_keys, mem.p());
        if eq(key, UnorderedMapOpIndexSnapshotTableKey::end_mut(&self.all_keys)) {
            return OpIndex::invalid();
        }
        *self.get(key.second)
    }

    #[inline]
    pub unsafe fn insert(&self, set: Ptr<StructSetOp>) {
        let base = self.resolve_base(set.object().base);
        let offset = WasmStruct::field_offset(set.type_, set.field_index);
        let size = set.type_.field(set.field_index as u32).value_kind_size();
        let mutability = set.type_.mutability(set.field_index as u32);
        self.insert_op_index(base, offset, set.type_index, size, mutability, set.value().base);
    }

    #[inline]
    pub unsafe fn insert_struct_get_op(&self, get: Ptr<StructGetOp>, get_idx: OpIndex) {
        if get.is_get_desc() {
            self.insert_op_index(
                self.resolve_base(get.object().base),
                GET_DESC_INDEX,
                get.type_index,
                TAGGED_SIZE as u8,
                false,
                get_idx,
            );
            return;
        }
        let base = self.resolve_base(get.object().base);
        let offset = WasmStruct::field_offset(get.type_, get.field_index);
        let size = get.type_.field(get.field_index as u32).value_kind_size();
        let mutability = get.type_.mutability(get.field_index as u32);
        self.insert_op_index(base, offset, get.type_index, size, mutability, get_idx);
    }

    #[inline]
    pub unsafe fn insert_load_like(&self, base_idx: OpIndex, offset_sentinel: i32, value_idx: OpIndex) {
        let base = self.resolve_base(base_idx);
        self.insert_op_index(
            base,
            offset_sentinel,
            LOAD_LIKE_TYPE,
            LOAD_LIKE_SIZE as u8,
            self.load_like_mutability(offset_sentinel),
            value_idx,
        );
    }

    #[inline]
    pub unsafe fn insert_op_index(
        &self,
        base: OpIndex,
        offset: i32,
        type_index: ModuleTypeIndex,
        size: u8,
        mutability: bool,
        value: OpIndex,
    ) {
        rt::dcheck!(base.eq(self.resolve_base(base)));
        let mem = WasmMemoryAddress { base, offset, type_index, size, mutability };
        let existing_key = UnorderedMapOpIndexSnapshotTableKey::find_mut_wasm_memory_address(&self.all_keys, mem.p());
        if !eq(existing_key, UnorderedMapOpIndexSnapshotTableKey::end_mut(&self.all_keys)) {
            if mutability {
                self.set(existing_key.second, value);
            } else {
                self.set_no_notify(existing_key.second, value);
            }
            return;
        }
        // Creating a new key.
        let key = self.new_key_wasm_memory_content_table(
            KeyData {
                mem,
                prev_same_base: Ptr::null(),
                next_same_base: SnapshotTableKeyOpIndex_2::new(),
                prev_same_offset: Ptr::null(),
                next_same_offset: SnapshotTableKeyOpIndex_2::new(),
            },
            OpIndex::new(),
        );
        UnorderedMapOpIndexSnapshotTableKey::insert_3(&self.all_keys, Ptr::to(&mut pair::with_u1(mem, key)));
        if mutability {
            self.set(key, value);
        } else {
            // Call `set_no_notify` to avoid calls to `on_new_key` and `OnValueChanged`.
            self.set_no_notify(key, value);
        }
    }

    #[inline]
    pub unsafe fn resolve_base(&self, mut base: OpIndex) -> OpIndex {
        loop {
            if (*self.replacements.index_mut(base)).ne(OpIndex::invalid()) {
                base = *self.replacements.index_mut(base);
                continue;
            }
            let op = self.graph.get_mut(base);
            let check = op.try_cast_mut::<AssertNotNullOp, { OperationT::<AssertNotNullOp>::OPCODE as u8 }>();
            if !check.is_null() {
                base = check.object().base;
                continue;
            }
            let cast = op.try_cast_mut::<WasmTypeCastOp, { OperationT::<WasmTypeCastOp>::OPCODE as u8 }>();
            if !cast.is_null() {
                base = cast.object().base;
                continue;
            }
            let annot = op.try_cast_mut::<WasmTypeAnnotationOp, { OperationT::<WasmTypeAnnotationOp>::OPCODE as u8 }>();
            if !annot.is_null() {
                base = annot.value().base;
                continue;
            }
            // Terminate if nothing happened.
            break;
        }
        base
    }

    #[inline]
    pub unsafe fn add_key_in_base_offset_maps(&self, key: SnapshotTableKeyOpIndex_2) {
        // Inserting in {base_keys}.
        let base = key.data().mem.base;
        let base_keys = UnorderedMapBaseData::find_mut(&self.base_keys, base.p());
        if !eq(base_keys, UnorderedMapBaseData::end_mut(&self.base_keys)) {
            base_keys.second.with_offsets.push_front::<BaseListTraits>(key);
        } else {
            let mut data = BaseData::new();
            data.with_offsets.push_front::<BaseListTraits>(key);
            rt::local!(t, pair<OpIndex, BaseData>);
            UnorderedMapBaseData::insert(&self.base_keys, {
                t.construct_with_u1(base, data.p());
                t
            });
        }
        // Inserting in {offset_keys}.
        let offset = key.data().mem.offset;
        let offset_keys = UnorderedMapOpIndexDoublyThreadedList::find_mut(&self.offset_keys, offset.p());
        if !eq(offset_keys, UnorderedMapOpIndexDoublyThreadedList::end_mut(&self.offset_keys)) {
            offset_keys.second.push_front::<OffsetListTraits>(key);
        } else {
            let mut list = DoublyThreadedList::<SnapshotTableKeyOpIndex_2, OffsetListTraits>::new();
            list.push_front::<OffsetListTraits>(key);
            rt::local!(t, pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>);
            UnorderedMapOpIndexDoublyThreadedList::insert(&self.offset_keys, {
                t.construct_with_u1(offset, list.p());
                t
            });
        }
    }

    #[inline]
    pub unsafe fn remove_key_from_base_offset_maps(&self, key: SnapshotTableKeyOpIndex_2) {
        // Removing from {base_keys}.
        DoublyThreadedList::<SnapshotTableKeyOpIndex_2, BaseListTraits>::remove(key);
        DoublyThreadedList::<SnapshotTableKeyOpIndex_2, OffsetListTraits>::remove(key);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationAnalyzer {
    pub graph: Ptr<Graph>,
    pub phase_zone: Ptr<Zone>,
    pub replacements: FixedOpIndexSidetable<OpIndex>,
    pub non_aliasing_objects: SparseOpIndexSnapshotTable<bool>,
    pub memory: WasmMemoryContentTable,
    pub block_to_snapshot_mapping: FixedBlockSidetable<optional_3<WasmLoadEliminationAnalyzerSnapshot>>,
    /// {predecessor_alias_napshots}, {predecessor_maps_snapshots} and
    /// {predecessor_memory_snapshots} are used as temporary vectors when starting
    /// to process a block. We store them as members to avoid reallocation.
    pub predecessor_alias_snapshots: ZoneVector<SnapshotTableSnapshot<bool>>,
    pub predecessor_memory_snapshots: ZoneVector<SnapshotTableSnapshot<OpIndex, KeyData>>,
    /// When figuring out whether a Phi change should cause a loop revisit, we
    /// need to temporarily store all loop Phis' previous replacements. This
    /// ZoneVector thus stores pairs of {phi index, previous phi replacement}.
    pub phi_replacements_backups: ZoneVector<pair<OpIndex, OpIndex>>,
}

impl WasmLoadEliminationAnalyzer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.memory.destroy();
        self.non_aliasing_objects.destroy::<42, 42>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationAnalyzerSnapshot {
    pub alias_snapshot: SnapshotTableSnapshot<bool>,
    pub memory_snapshot: SnapshotTableSnapshot<OpIndex, KeyData>,
}

impl WasmLoadEliminationAnalyzer {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<PipelineData>, graph: Ptr<Graph>, phase_zone: Ptr<Zone>) {
        self.m().graph = graph;
        self.m().phase_zone = phase_zone;
        self.m().replacements = FixedOpIndexSidetable::<OpIndex>::new(graph.op_id_count() as usize, phase_zone, graph);
        self.non_aliasing_objects.construct(phase_zone);
        self.memory.construct(data, phase_zone, self.non_aliasing_objects.p(), self.replacements.p(), self.graph);
        self.m().block_to_snapshot_mapping =
            FixedBlockSidetable::<optional_3<WasmLoadEliminationAnalyzerSnapshot>>::new(
                graph.block_count() as usize,
                phase_zone,
            );
        self.m().predecessor_alias_snapshots = ZoneVector::<SnapshotTableSnapshot<bool>>::new(phase_zone);
        self.m().predecessor_memory_snapshots = ZoneVector::<SnapshotTableSnapshot<OpIndex, KeyData>>::new(phase_zone);
        self.m().phi_replacements_backups = ZoneVector::<pair<OpIndex, OpIndex>>::new(phase_zone);
    }

    #[inline]
    pub unsafe fn replacement(&self, index: OpIndex) -> OpIndex { *self.replacements.index_mut(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducer<Next> {
    pub base: Next,
    pub analyzer: WasmLoadEliminationAnalyzer,
}

rt::derives!([Next: Copy] WasmLoadEliminationReducer<Next>, base: Next);

impl WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer> {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmGCTypedOptimizationReducer::construct(self);
        self.analyzer.construct(self.asm().data(), self.asm().modifiable_input_graph(), self.asm().phase_zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.analyzer.destroy();
        WasmGCTypedOptimizationReducer::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn analyze(&self) {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            // DCHECK(AllowHandleDereference::is_allowed());
            self.analyzer.run();
        }
        WasmGCTypedOptimizationReducer::analyze(self);
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_length(&self, ig_index: OpIndex, op: Ptr<ArrayLengthOp>) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = self.analyzer.replacement(ig_index);
            if ig_replacement_index.valid() {
                let replacement = rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(ig_replacement_index, -1);
                return replacement;
            }
        }
        WasmGCTypedOptimizationReducer::reduce_input_graph_array_length(self, V::from_op_index(ig_index), op).base
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_as_wtf16(&self, ig_index: OpIndex, op: Ptr<StringAsWtf16Op>) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = self.analyzer.replacement(ig_index);
            if ig_replacement_index.valid() {
                let replacement = rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>::reduce_input_graph_string_as_wtf16::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, List1ReducerBase, WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>(self, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_prepare_for_get_code_unit(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringPrepareForGetCodeUnitOp>,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = self.analyzer.replacement(ig_index);
            if ig_replacement_index.valid() {
                let replacement = rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>::reduce_input_graph_string_prepare_for_get_code_unit::<()>(self, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_any_convert_extern(
        &self,
        ig_index: OpIndex,
        op: Ptr<AnyConvertExternOp>,
    ) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = self.analyzer.replacement(ig_index);
            if ig_replacement_index.valid() {
                let replacement = rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(ig_replacement_index, -1);
                return replacement;
            }
        }
        WasmGCTypedOptimizationReducer::reduce_input_graph_any_convert_extern(self, V::from_op_index(ig_index), op).base
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_get(&self, ig_index: OpIndex, op: Ptr<StructGetOp>) -> OpIndex {
        // Atomic loads are never eliminated (not even on unshared objects).
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() && !op.is_atomic() {
            let ig_replacement_index = self.analyzer.replacement(ig_index);
            if ig_replacement_index.valid() {
                let replacement = rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(ig_replacement_index, -1);
                return replacement;
            }
        }
        WasmGCTypedOptimizationReducer::reduce_input_graph_struct_get(self, V::from_op_index(ig_index), op).base
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_set(&self, ig_index: OpIndex, op: Ptr<StructSetOp>) -> OpIndex {
        if V8_FLAGS.turboshaft_wasm_load_elimination.to_value() {
            let ig_replacement_index = self.analyzer.replacement(ig_index);
            if ig_replacement_index.valid() {
                // For struct.set, "replace with itself" is a sentinel for
                // "unreachable", and those are the only replacements we schedule for
                // this operation.
                // DCHECK_EQ(ig_replacement_index, ig_index);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .unreachable();
                return OpIndex::invalid();
            }
        }
        WasmGCTypedOptimizationReducer::reduce_input_graph_struct_set(self, V::from_op_index(ig_index), op).base
    }
}

#[cfg(feature = "unittests")]
rt::forward!(WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>> as Construct_9: construct(&self) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>> as Destroy_5: destroy(&self) = Self::destroy);
rt::forward!(WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer> as Construct_9: construct(&self) = Self::construct);
rt::forward!(WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer> as Destroy_5: destroy(&self) = Self::destroy);

impl WasmLoadEliminationAnalyzer {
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
                    Opcode::StructGet => {
                        self.process_struct_get(op_idx, (*op).cast_mut::<StructGetOp>());
                    }
                    Opcode::StructSet => {
                        self.process_struct_set(op_idx, (*op).cast_mut::<StructSetOp>());
                    }
                    Opcode::StructAtomicRMW => {
                        self.process_struct_atomic_rmw(op_idx, (*op).cast_mut::<StructAtomicRMWOp>());
                    }
                    Opcode::ArrayAtomicRMW => {
                        self.process_array_atomic_rmw(op_idx, (*op).cast_mut::<ArrayAtomicRMWOp>());
                    }
                    Opcode::ArrayLength => {
                        self.process_array_length(op_idx, (*op).cast_mut::<ArrayLengthOp>());
                    }
                    Opcode::WasmAllocateArray => {
                        self.process_wasm_allocate_array(op_idx, (*op).cast_mut::<WasmAllocateArrayOp>());
                    }
                    Opcode::WasmAllocateStruct => {
                        self.process_wasm_allocate_struct(op_idx, (*op).cast_mut::<WasmAllocateStructOp>());
                    }
                    Opcode::StringAsWtf16 => {
                        self.process_string_as_wtf16(op_idx, (*op).cast_mut::<StringAsWtf16Op>());
                    }
                    Opcode::StringPrepareForGetCodeUnit => {
                        self.process_string_prepare_for_get_code_unit(
                            op_idx,
                            (*op).cast_mut::<StringPrepareForGetCodeUnitOp>(),
                        );
                    }
                    Opcode::AnyConvertExtern => {
                        self.process_any_convert_extern(op_idx, (*op).cast_mut::<AnyConvertExternOp>());
                    }
                    Opcode::AssertNotNull => {
                        // TODO(14108): We'll probably want to handle wasm_type_cast as
                        // a "load-like" instruction too, to eliminate repeated casts.
                        self.process_assert_not_null(op_idx, (*op).cast_mut::<AssertNotNullOp>());
                    }
                    Opcode::Call => {
                        // Invalidate state (+ maybe invalidate aliases).
                        self.process_call(op_idx, (*op).cast_mut::<CallOp>());
                    }
                    Opcode::Phi => {
                        // Invalidate aliases.
                        self.process_phi(op_idx, (*op).cast_mut::<PhiOp>());
                    }
                    Opcode::Load => {
                        self.process_load(op_idx, (*op).cast_mut::<LoadOp>());
                    }
                    Opcode::Store => {
                        self.process_store(op_idx, (*op).cast_mut::<StoreOp>());
                    }
                    Opcode::AtomicRMW | Opcode::AtomicWord32Pair => {
                        // Despite this being unrelated to struct operations, we have to
                        // invalidate the state because linear-memory atomic operations could be
                        // used to sync among threads.
                        if V8_FLAGS.wasm_shared.to_value() {
                            self.memory.invalidate_mutable_shared_base();
                        }
                    }
                    Opcode::CatchBlockBegin => {
                        // Throwing an exception can have arbitrary side effects (e.g., via
                        // debugger pause-on-exception), even when the throwing operation itself
                        // does not have `can_write` effects on its non-throwing path.
                        self.memory.invalidate_maybe_aliasing();
                    }
                    Opcode::GlobalSet => {
                        self.invalidate_if_alias((*op).cast_mut::<GlobalSetOp>().value().base);
                    }
                    // These should never operate on GC objects.
                    Opcode::MemoryCopy
                    | Opcode::MemoryFill
                    | Opcode::AssumeMap
                    | Opcode::Retain
                    | Opcode::DidntThrow
                    | Opcode::CheckException
                    | Opcode::MemoryBarrier
                    | Opcode::JSStackCheck
                    | Opcode::WasmStackCheck
                    | Opcode::Simd128LaneMemory
                    | Opcode::WasmIncCoverageCounter
                    | Opcode::Parameter
                    | Opcode::SetStackPointer
                    | Opcode::WasmFXArgBuffer => {
                        // We explicitly break for those operations that have can_write effects
                        // but don't actually write, or cannot interfere with load elimination.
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
                    | Opcode::WasmTrap
                    | Opcode::IsNull
                    | Opcode::IsRootConstant
                    | Opcode::WasmTypeCheck
                    | Opcode::WasmTypeAnnotation
                    | Opcode::WasmTypeCast => {
                        // We explicitly break for these opcodes so that we don't call
                        // invalidate_all_non_aliasing_inputs on their inputs, since they don't
                        // really create aliases. (and also, they don't write so it's
                        // fine to break)
                        rt::dcheck!(!op.effects().can_write());
                    }
                    Opcode::Deoptimize | Opcode::Return | Opcode::TailCall | Opcode::Unreachable => {
                        // We explicitly break for these opcodes so that we don't call
                        // invalidate_all_non_aliasing_inputs on their inputs, since they are block
                        // terminators without successors, meaning that it's not useful for the
                        // rest of the analysis to invalidate anything here.
                        // DCHECK(op.is_block_terminator() && successor_blocks(op).empty());
                    }
                    Opcode::ArrayGet => {
                        self.process_array_get(op_idx, (*op).cast_mut::<ArrayGetOp>());
                    }
                    Opcode::ArraySet => {
                        self.process_array_set(op_idx, (*op).cast_mut::<ArraySetOp>());
                    }
                    _ => {
                        // Operations that `can_write` should invalidate the state. In the Wasm
                        // pipeline, all such Wasm-only operations should be already handled
                        // explicitly above, so the CHECK ensures that we didn't forget any. In
                        // the JS pipeline, we run this reducer as part of Wasm-in-JS inlining
                        // and before `MachineLoweringReducer`. Thus, there are several more JS
                        // and Simplified operations that we didn't handle above and that shall
                        // invalidate the state.
                        if matches!(self.memory.data.pipeline_kind(), TurboshaftPipelineKind::Wasm) {
                            check!(!op.effects().can_write(), c"!op.Effects().can_write()");
                        } else if op.effects().can_write() {
                            self.memory.invalidate_maybe_aliasing();
                        }
                        // Even if the operation doesn't write, it could create an alias to its
                        // input by returning it. This happens for instance in Phis and in
                        // Change (although ChangeOp is already handled earlier by calling
                        // process_change). We are conservative here by calling
                        // invalidate_all_non_aliasing_inputs for all operations even though only
                        // few can actually create aliases to fresh allocations, the reason
                        // being that missing such a case would be a security issue, and it
                        // should be rare for fresh allocations to be used outside of
                        // Call/Store/Load/Change anyways.
                        self.invalidate_all_non_aliasing_inputs(op);
                    }
                }
            }
            begin.inc();
        }
        self.finish_block(block);
    }
}

/// Returns true if replacing a load with a RegisterRepresentation
/// {expected_reg_rep} and size {in_memory_size} with an
/// operation with RegisterRepresentation {actual} is valid. For instance,
/// replacing an operation that returns a Float64 by one that returns a Word64 is
/// not valid. Similarly, replacing a Tagged with an untagged value is probably
/// not valid because of the GC.
pub unsafe fn rep_is_compatible(
    actual: RegisterRepresentation,
    expected_reg_repr: RegisterRepresentation,
    in_memory_size: u8,
) -> bool {
    if in_memory_size != MemoryRepresentation::from_register_representation(actual, true).size_in_bytes() {
        // The replacement was truncated when being stored or should be truncated
        // (or sign-extended) during the load. Since we don't have enough
        // truncations operators in Turboshaft (eg, we don't have Int32 to Int8
        // truncation), we just prevent load elimination in this case.

        // TODO(jkummerow): support eliminating repeated loads of the same i8/i16
        // field.
        return false;
    }
    representations::eq(expected_reg_repr.base, actual.base)
}

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn process_struct_get(&self, op_idx: OpIndex, get: Ptr<StructGetOp>) {
        // struct.atomic.get and struct.get operations can provide values that could
        // be used to load-eliminate operations for the same field. It is invalid to
        // substitute an atomic operation with a non-atomic one.
        // Also, we are not allowed to conceptually move a seqcst operation
        // backwards past an atomic seqcst store. We also cannot move any memory
        // access backwards past an atomic load.
        // For these reasons, we are strict here and completely erase the mutable,
        // shared-base state when we encounter an atomic load.
        // TODO(manoskouk): Improve this.
        if get.is_atomic() {
            self.memory.invalidate_mutable_shared_base();
            return;
        }
        let existing = self.memory.find(get);
        if existing.valid() {
            let replacement = self.graph.get_mut(existing);
            // DCHECK_EQ(replacement.outputs_rep().size(), 1);
            // DCHECK_EQ(get.outputs_rep().size(), 1);
            if get.is_get_desc()
                || rep_is_compatible(
                    *replacement.outputs_rep().index(0),
                    *get.outputs_rep().index(0),
                    get.type_.field(get.field_index as u32).value_kind_size(),
                )
            {
                *self.replacements.index_mut(op_idx).m() = existing;
                return;
            }
        }
        *self.replacements.index_mut(op_idx).m() = OpIndex::invalid();
        self.memory.insert_struct_get_op(get, op_idx);
    }

    pub unsafe fn process_struct_set(&self, op_idx: OpIndex, set: Ptr<StructSetOp>) {
        if self.memory.has_value_with_incorrect_mutability(set) {
            // This struct.set is unreachable. We don't have a good way to annotate
            // it as such, so we use "replace with itself" as a sentinel.
            // TODO(jkummerow): Check how often this case is triggered in practice.
            *self.replacements.index_mut(op_idx).m() = op_idx;
            return;
        }
        // It is invalid to move a seqcst operation backwards past a seqcst store.
        // Therefore we would have to erase at least all seqcst loads in the state
        // here. We currently do not have an efficient way to do that. As a strict
        // solution we erase all mutable shared-base state (including for release
        // stores).
        if set.memory_order.has_value() {
            self.memory.invalidate_mutable_shared_base();
        }
        self.memory.invalidate(set);
        // For now we do not load-eliminate loads with atomic-store values.
        // TODO(manoskouk): Can we improve this?
        if !set.memory_order.has_value() {
            self.memory.insert(set);
        }
        // Updating aliases if the value stored was known as non-aliasing.
        self.invalidate_if_alias(set.value().base);
    }

    pub unsafe fn process_struct_atomic_rmw(&self, op_idx: OpIndex, op: Ptr<StructAtomicRMWOp>) {
        // We always have to invalidate this StructAtomicRMWOp in case it is applied
        // on a non-shared struct.
        self.memory.invalidate_struct_atomic_rmw_op(op);
        // See ProcessStructGet/Set.
        self.memory.invalidate_mutable_shared_base();
        // Updating aliases if the value stored was known as non-aliasing.
        self.invalidate_if_alias(op.value().base);
    }

    pub unsafe fn process_array_atomic_rmw(&self, op_idx: OpIndex, op: Ptr<ArrayAtomicRMWOp>) {
        // Despite this being unrelated to struct operations, we have to invalidate
        // the state because array atomic operations could be used to sync among
        // threads.
        self.memory.invalidate_mutable_shared_base();
        // Updating aliases if the value stored was known as non-aliasing.
        self.invalidate_if_alias(op.value().base);
    }

    pub unsafe fn process_load(&self, op_idx: OpIndex, op: Ptr<LoadOp>) {
        if op.kind.is_atomic() && V8_FLAGS.wasm_shared.to_value() {
            // Despite this being unrelated to struct operations, we have to invalidate
            // the state because linear-memory atomic operations could be used to sync
            // among threads.
            self.memory.invalidate_mutable_shared_base();
        }
    }

    pub unsafe fn process_store(&self, op_idx: OpIndex, op: Ptr<StoreOp>) {
        if op.kind.is_atomic() && V8_FLAGS.wasm_shared.to_value() {
            // Despite this being unrelated to struct operations, we have to invalidate
            // the state because linear-memory atomic operations could be used to sync
            // among threads.
            self.memory.invalidate_mutable_shared_base();
        }
        // Updating aliases if the value stored was known as non-aliasing (e.g.,
        // storing a struct reference into an exception values array).
        self.invalidate_if_alias(op.value());
    }

    pub unsafe fn process_array_get(&self, op_idx: OpIndex, op: Ptr<ArrayGetOp>) {
        if op.memory_order.has_value() {
            // Despite this being unrelated to struct operations, we have to invalidate
            // the state because array atomic operations could be used to sync
            // among threads.
            self.memory.invalidate_mutable_shared_base();
        }
    }

    pub unsafe fn process_array_set(&self, op_idx: OpIndex, op: Ptr<ArraySetOp>) {
        if op.memory_order.has_value() {
            // Despite this being unrelated to struct operations, we have to invalidate
            // the state because array atomic operations could be used to sync
            // among threads.
            self.memory.invalidate_mutable_shared_base();
        }
        // Updating aliases if the value stored was known as non-aliasing.
        self.invalidate_if_alias(op.value().base);
    }

    pub unsafe fn process_array_length(&self, op_idx: OpIndex, length: Ptr<ArrayLengthOp>) {
        let existing = self.memory.find_load_like(length.array().base, PROCESS_ARRAY_LENGTH_OFFSET);
        if existing.valid() {
            *self.replacements.index_mut(op_idx).m() = existing;
            return;
        }
        *self.replacements.index_mut(op_idx).m() = OpIndex::invalid();
        self.memory.insert_load_like(length.array().base, PROCESS_ARRAY_LENGTH_OFFSET, op_idx);
    }
}

pub const PROCESS_ARRAY_LENGTH_OFFSET: i32 = ARRAY_LENGTH_FIELD_INDEX;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn process_wasm_allocate_array(&self, op_idx: OpIndex, alloc_: Ptr<WasmAllocateArrayOp>) {
        self.non_aliasing_objects.set(op_idx, true);
        self.memory.insert_load_like(op_idx, PROCESS_WASM_ALLOCATE_ARRAY_OFFSET, alloc_.length().base);
    }
}

pub const PROCESS_WASM_ALLOCATE_ARRAY_OFFSET: i32 = ARRAY_LENGTH_FIELD_INDEX;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn process_wasm_allocate_struct(&self, op_idx: OpIndex, alloc_: Ptr<WasmAllocateStructOp>) {
        self.non_aliasing_objects.set(op_idx, true);
    }

    pub unsafe fn process_string_as_wtf16(&self, op_idx: OpIndex, op: Ptr<StringAsWtf16Op>) {
        let existing = self.memory.find_load_like(op.string().base, PROCESS_STRING_AS_WTF16_OFFSET);
        if existing.valid() {
            rt::dcheck!(matches!(self.graph.get_mut(existing).opcode, Opcode::StringAsWtf16));
            *self.replacements.index_mut(op_idx).m() = existing;
            return;
        }
        *self.replacements.index_mut(op_idx).m() = OpIndex::invalid();
        self.memory.insert_load_like(op.string().base, PROCESS_STRING_AS_WTF16_OFFSET, op_idx);
    }
}

pub const PROCESS_STRING_AS_WTF16_OFFSET: i32 = STRING_AS_WTF16_INDEX;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn process_string_prepare_for_get_code_unit(
        &self,
        op_idx: OpIndex,
        prep: Ptr<StringPrepareForGetCodeUnitOp>,
    ) {
        let existing = self.memory.find_load_like(prep.string(), PROCESS_STRING_PREPARE_FOR_GET_CODE_UNIT_OFFSET);
        if existing.valid() {
            rt::dcheck!(matches!(self.graph.get_mut(existing).opcode, Opcode::StringPrepareForGetCodeUnit));
            *self.replacements.index_mut(op_idx).m() = existing;
            return;
        }
        *self.replacements.index_mut(op_idx).m() = OpIndex::invalid();
        self.memory.insert_load_like(prep.string(), PROCESS_STRING_PREPARE_FOR_GET_CODE_UNIT_OFFSET, op_idx);
    }
}

pub const PROCESS_STRING_PREPARE_FOR_GET_CODE_UNIT_OFFSET: i32 = STRING_PREPARE_FOR_GET_CODEUNIT_INDEX;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn process_any_convert_extern(&self, op_idx: OpIndex, convert: Ptr<AnyConvertExternOp>) {
        let existing = self.memory.find_load_like(convert.object().base, PROCESS_ANY_CONVERT_EXTERN_OFFSET);
        if existing.valid() {
            rt::dcheck!(matches!(self.graph.get_mut(existing).opcode, Opcode::AnyConvertExtern));
            *self.replacements.index_mut(op_idx).m() = existing;
            return;
        }
        *self.replacements.index_mut(op_idx).m() = OpIndex::invalid();
        self.memory.insert_load_like(convert.object().base, PROCESS_ANY_CONVERT_EXTERN_OFFSET, op_idx);
    }
}

pub const PROCESS_ANY_CONVERT_EXTERN_OFFSET: i32 = ANY_CONVERT_EXTERN_INDEX;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn process_assert_not_null(&self, op_idx: OpIndex, assert_: Ptr<AssertNotNullOp>) {
        let existing = self.memory.find_load_like(assert_.object().base, PROCESS_ASSERT_NOT_NULL_OFFSET);
        if existing.valid() {
            rt::dcheck!(matches!(self.graph.get_mut(existing).opcode, Opcode::AssertNotNull));
            *self.replacements.index_mut(op_idx).m() = existing;
            return;
        }
        *self.replacements.index_mut(op_idx).m() = OpIndex::invalid();
        self.memory.insert_load_like(assert_.object().base, PROCESS_ASSERT_NOT_NULL_OFFSET, op_idx);
    }
}

pub const PROCESS_ASSERT_NOT_NULL_OFFSET: i32 = ASSERT_NOT_NULL_INDEX;

impl WasmLoadEliminationAnalyzer {
    /// Since we only loosely keep track of what can or can't alias, we assume that
    /// anything that was guaranteed to not alias with anything (because it's in
    /// {non_aliasing_objects}) can alias with anything when coming back from the
    /// call if it was an argument of the call.
    pub unsafe fn process_call(&self, op_idx: OpIndex, op: Ptr<CallOp>) {
        // Not a builtin call, or not a builtin that we know doesn't invalidate
        // memory.
        self.invalidate_all_non_aliasing_inputs(op.base.base.p());
        if !op.effects().can_write() {
            return;
        }
        // The call could modify arbitrary memory, so we invalidate every
        // potentially-aliasing object.
        self.memory.invalidate_maybe_aliasing();
    }

    pub unsafe fn invalidate_all_non_aliasing_inputs(&self, op: Ptr<Operation>) {
        let range = op.inputs();
        for input in rt::values(range.begin(), range.end()) {
            self.invalidate_if_alias(input);
        }
    }

    pub unsafe fn invalidate_if_alias(&self, mut op_idx: OpIndex) {
        op_idx = self.memory.resolve_base(op_idx);
        let key = self.non_aliasing_objects.try_get_key_for(op_idx);
        if key.base.base.base.base.base.has_value()
            && *<SnapshotTable<bool>>::get(&self.non_aliasing_objects, *key.deref_mut_2())
        {
            // A known non-aliasing object was passed as input to an operation that
            // could create aliases (such as a Call or Store), so we have to consider
            // going forward that this object could actually have aliases.
            <SnapshotTable<bool>>::set(&self.non_aliasing_objects, *key.deref_mut_2(), false);
        }
    }

    /// The only time an Allocate should flow into a word_binop is for Smi checks
    /// (which, by the way, should be removed by MachineOptimizationReducer (since
    /// Allocate never returns a Smi), but there is no guarantee that this happens
    /// before load elimination). So, there is no need to invalidate non-aliases, and
    /// we just DCHECK in this function that indeed, nothing else than a Smi check
    /// happens on non-aliasing objects.
    pub unsafe fn dcheck_word_binop(&self, op_idx: OpIndex, binop: Ptr<WordBinopOp>) {}

    pub unsafe fn maybe_replace_phi(&self, phi: Ptr<PhiOp>) -> OpIndex {
        let inputs = phi.inputs_phi_op();
        // This copies some of the functionality of {RequiredOptimizationReducer}:
        // Phis whose inputs are all the same value can be replaced by that value.
        // We need to have this logic here because interleaving it with other cases
        // of load elimination can unlock further optimizations: simplifying Phis
        // can allow elimination of more loads, which can then allow simplification
        // of even more Phis.
        // DCHECK_GT(inputs.size(), 0);
        let mut same_inputs = true;
        let first = self.memory.resolve_base(*inputs.front());
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if self.memory.resolve_base(*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        OpIndex::invalid()
    }

    pub unsafe fn process_phi(&self, op_idx: OpIndex, phi: Ptr<PhiOp>) {
        self.invalidate_all_non_aliasing_inputs(phi.base.base.p());
        *self.replacements.index_mut(op_idx).m() = self.maybe_replace_phi(phi);
    }

    pub unsafe fn finish_block(&self, block: Ptr<Block>) {
        let a = WasmLoadEliminationAnalyzerSnapshot {
            alias_snapshot: self.non_aliasing_objects.seal(),
            memory_snapshot: self.memory.seal(),
        };
        self.block_to_snapshot_mapping
            .index_mut(block.index())
            .assign_value_2::<WasmLoadEliminationAnalyzerSnapshot>(a);
    }

    /// Seals the current snapshot, but discards it. This is used when considering
    /// whether a loop should be revisited or not: we recompute the loop header's
    /// snapshots, and then revisit the loop if the snapshots contain
    /// modifications. If the snapshots are unchanged, we discard them and don't
    /// revisit the loop.
    pub unsafe fn seal_and_discard(&self) {
        self.non_aliasing_objects.seal();
        self.memory.seal();
    }

    pub unsafe fn store_loop_snapshot_in_forward_predecessor(&self, loop_header: Ptr<Block>) {
        let non_aliasing_snapshot = self.non_aliasing_objects.seal();
        let memory_snapshot = self.memory.seal();
        self.block_to_snapshot_mapping
            .index_mut(loop_header.last_predecessor().neighboring_predecessor().index())
            .assign_value_2::<WasmLoadEliminationAnalyzerSnapshot>(WasmLoadEliminationAnalyzerSnapshot {
            alias_snapshot: non_aliasing_snapshot,
            memory_snapshot,
        });
        self.non_aliasing_objects.start_new_snapshot_snapshot_table_snapshot(
            non_aliasing_snapshot,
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
                WasmLoadEliminationAnalyzerSnapshot,
                OptionalDestructBaseTrue<WasmLoadEliminationAnalyzerSnapshot>,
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
        // Merging for {memory} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory = move |key: SnapshotTableKeyOpIndex_2, predecessors: Vector<OpIndex>| {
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
        // Merging for {memory} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory = {
            let loop_needs_revisit = loop_needs_revisit.p();
            move |key: SnapshotTableKeyOpIndex_2, predecessors: Vector<OpIndex>| -> OpIndex {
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
        self.phi_replacements_backups.clear();
        // Back up and clear all existing loop Phi replacements. Clearing is
        // necessary because loop Phis can depend on each other, and are
        // conceptually processed in parallel.
        let range_2 = self.graph.operation_indices(block);
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let op_idx = begin_2.deref();
            if self.graph.get_mut(op_idx).is::<{ OperationT::<PhiOp>::OPCODE as u8 }>()
                && self.replacements.index_mut(op_idx).valid()
            {
                self.phi_replacements_backups
                    .push_back(Ptr::to(&mut pair::with_u1(op_idx, *self.replacements.index_mut(op_idx))));
                *self.replacements.index_mut(op_idx).m() = OpIndex::invalid();
            }
            begin_2.inc();
        }
        // Check if any loop Phi replacement would change.
        //
        // Note that we need to update {replacements} while doing so in order to
        // emulate what the actual loop revisitation will do, so that dependent Phis
        // are properly updated. For instance, if we have
        //
        //     phi1: phi(0, 0)
        //     phi2: phi(0, phi1)
        //
        // The the main loop (re)visitation will update replacements[phi1], which
        // will allow phi2 to be replaced in turn. If, here, we don't update
        // replacements, then we will think that phi2 cannot be replaced, but given
        // that its old replacements was valid, we'll think that it got
        // invalidated, which will trigger revisiting the loop infinitely.
        //
        // However, it's important to also wipe the {replacements} once we've
        // determined that we need to revisit the loop. The reason is that looking
        // at Phis multiple times can find more replacements. For instance:
        //
        //     phi1: phi(0, phi2)
        //     phi2: phi(0, 0)
        //
        // Starting with empty {replacements}, we'll compute Invalid for {phi1}
        // because we don't have a replacement for {phi2}, and then we'll compute
        // `0` for {phi2}. If we then compute replacements again starting with those
        // non-empty replacements, we will compute `0` for {phi1} as well. So if
        // here (to decide whether we need to revisit the loop or not), we start
        // from empty {replacements} and we do actually decide to revisit the loop
        // and don't wipe {replacements}, then process_phi could compute additional
        // replacements, which we won't be able to recompute here at the next
        // revisit check, leading to an infinite loop.
        //
        // We could be more ambitious: whenever a loop Phi is replaced, we could
        // revisit any other loop Phis for which it is an input, until we find no
        // more replacements. That would cost more time, but would yield more
        // optimizations. For example, consider a chain of Phis, which before the
        // loop are all set to o.x, and inside the loop we have:
        //   phi1 = phi2; phi2 = phi3; ...; phiN-1 = phiN; phiN = o.x.
        // Checking them all only once, in order, we'll replace only phiN. Visiting
        // either the entire block N times, or visiting each Phi consumer of a
        // replaced Phi, we could replace all of them.
        for at_3 in rt::each(self.phi_replacements_backups.begin_mut(), self.phi_replacements_backups.end_mut()) {
            let pair { first: phi_idx, second: backup } = *at_3;
            let phi = (*self.graph.get_mut(phi_idx)).cast_mut::<PhiOp>();
            let new_replacement = self.maybe_replace_phi(phi);
            *self.replacements.index_mut(phi_idx).m() = new_replacement;
            if new_replacement.ne(backup) {
                loop_needs_revisit = true;
                break;
            }
        }
        if !loop_needs_revisit {
            // If we're not going to revisit, restore the replacements we had.
            for at_4 in rt::each(self.phi_replacements_backups.begin_mut(), self.phi_replacements_backups.end_mut()) {
                let pair { first: phi_idx, second: backup } = *at_4;
                *self.replacements.index_mut(phi_idx).m() = backup;
            }
        } else {
            // Otherwise, clear the {replacements} (cf explanation above).
            for at_5 in rt::each(self.phi_replacements_backups.begin_mut(), self.phi_replacements_backups.end_mut()) {
                let phi_idx = at_5.first;
                *self.replacements.index_mut(phi_idx).m() = OpIndex::invalid();
            }
        }
        if block.is_loop() {
            return loop_needs_revisit;
        }
        false
    }
}
