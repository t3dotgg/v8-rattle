// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-load-elimination-reducer.cc, src/compiler/turboshaft/wasm-load-elimination-reducer.h

use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::hash_table::{HashNodeBaseData, __hash_iterator};
use crate::lib::optional::{OptionalBoolSnapshotTableKey, OptionalStorageBaseWasmLoadEliminationAnalyzerSnapshot, optional};
use crate::lib::unordered_map::{
    UnorderedMapBaseData, UnorderedMapOpIndexSnapshotTableKey, UnorderedMapOpIndexSnapshotTableKeyDoublyThreadedList,
    __hash_map_iterator, eq,
};
use crate::lib::utility::{PairI32ConstOpIndex_2, pair};
use crate::opaque::SharedFlagTag;
use crate::src::base::doubly_threaded_list::{DoublyThreadedList, DoublyThreadedListIterator, Next, NonEmpty, Prev};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::check;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::common::globals::TAGGED_SIZE;
use crate::src::compiler::common_operator::HashValue;
use crate::src::compiler::turboshaft::representations;
use crate::src::compiler::turboshaft::analyzer_iterator::AnalyzerIterator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, Construct,
    Data, Destroy, GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, ModifiableInputGraph,
    PhaseZone, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::fast_hash::fast_hash_combine_with_v_op_index_i32;
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{Any, None_, OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{Call, Call_2, OnNewKey, OnValueChange};
use crate::src::compiler::turboshaft::loop_finder::{ConfigFlags, LoopFinder};
use crate::src::compiler::turboshaft::operations::{
    AnyConvertExternOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp, ArraySetOp, AssertNotNullOp, CallOp, GlobalSetOp,
    GotoOp, LoadOp, Opcode, Operation, OperationT, PhiOp, StoreOp, StringAsWtf16Op, StringPrepareForGetCodeUnitOp,
    StructAtomicRMWOp, StructGetOp, StructSetOp, WasmAllocateArrayOp, WasmAllocateStructOp, WasmTypeAnnotationOp,
    WasmTypeCastOp, WordBinopOp, should_skip_operation,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::sidetable::{
    FixedBlockSidetable, FixedOpIndexSidetable, FixedSidetableWasmLoadEliminationAnalyzerSnapshot,
};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTableWasmMemoryContentTable, NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey,
    SnapshotTableKeyDataOpIndex_2, SnapshotTableKeyKeyDataOpIndex_2, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::snapshot_table_opindex::SparseOpIndexSnapshotTable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer;
use crate::src::copies::base::container_utils::{all_equal, all_of};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::objects::Object;
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{ModuleTypeIndex, TypeIndex};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::WasmStruct;
use crate::src::wasm::wasm_subtyping::heap_types_unrelated;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneUnorderedMapBaseData, ZoneUnorderedMapOpIndexSnapshotTableKey,
    ZoneUnorderedMapOpIndexSnapshotTableKeyDoublyThreadedList, ZoneVector, ZoneVectorOpIndexPairOpIndex,
    ZoneVectorSnapshotTableSnapshot_3,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerWasmLoadEliminationReducer;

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
pub unsafe fn hash_value(mem: *const WasmMemoryAddress) -> usize {
    fast_hash_combine_with_v_op_index_i32(
        &raw const (*mem).base,
        (*mem).offset,
        (*mem).type_index,
        (*mem).size,
        (*mem).mutability,
    )
}

impl HashValue for *const WasmMemoryAddress {
    #[inline(always)]
    unsafe fn hash_value(mem: Self) -> usize { hash_value(mem) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyData {
    pub mem: WasmMemoryAddress,
    /// Pointers to the previous and the next Keys at the same base.
    pub prev_same_base: *mut SnapshotTableKeyKeyDataOpIndex_2,
    pub next_same_base: SnapshotTableKeyKeyDataOpIndex_2,
    /// Pointers to either the next/previous Keys at the same offset.
    pub prev_same_offset: *mut SnapshotTableKeyKeyDataOpIndex_2,
    pub next_same_offset: SnapshotTableKeyKeyDataOpIndex_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetListTraits {
    pub _empty: u8,
}

impl OffsetListTraits {
    #[inline]
    pub unsafe fn prev(mut t: SnapshotTableKeyKeyDataOpIndex_2) -> *mut *mut SnapshotTableKeyKeyDataOpIndex_2 {
        &raw mut (*SnapshotTableKeyKeyDataOpIndex_2::data(&raw mut t)).prev_same_offset
    }

    #[inline]
    pub unsafe fn next(mut t: SnapshotTableKeyKeyDataOpIndex_2) -> *mut SnapshotTableKeyKeyDataOpIndex_2 {
        &raw mut (*SnapshotTableKeyKeyDataOpIndex_2::data(&raw mut t)).next_same_offset
    }

    #[inline]
    pub unsafe fn non_empty(t: SnapshotTableKeyKeyDataOpIndex_2) -> bool { t.valid() }
}

impl Prev<SnapshotTableKeyKeyDataOpIndex_2> for OffsetListTraits {
    #[inline(always)]
    unsafe fn prev(t: SnapshotTableKeyKeyDataOpIndex_2) -> *mut *mut SnapshotTableKeyKeyDataOpIndex_2 {
        OffsetListTraits::prev(t)
    }
}

impl Next<SnapshotTableKeyKeyDataOpIndex_2> for OffsetListTraits {
    #[inline(always)]
    unsafe fn next(t: SnapshotTableKeyKeyDataOpIndex_2) -> *mut SnapshotTableKeyKeyDataOpIndex_2 {
        OffsetListTraits::next(t)
    }
}

impl NonEmpty<SnapshotTableKeyKeyDataOpIndex_2> for OffsetListTraits {
    #[inline(always)]
    unsafe fn non_empty(t: SnapshotTableKeyKeyDataOpIndex_2) -> bool { OffsetListTraits::non_empty(t) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseListTraits {
    pub _empty: u8,
}

impl BaseListTraits {
    #[inline]
    pub unsafe fn prev(mut t: SnapshotTableKeyKeyDataOpIndex_2) -> *mut *mut SnapshotTableKeyKeyDataOpIndex_2 {
        &raw mut (*SnapshotTableKeyKeyDataOpIndex_2::data(&raw mut t)).prev_same_base
    }

    #[inline]
    pub unsafe fn next(mut t: SnapshotTableKeyKeyDataOpIndex_2) -> *mut SnapshotTableKeyKeyDataOpIndex_2 {
        &raw mut (*SnapshotTableKeyKeyDataOpIndex_2::data(&raw mut t)).next_same_base
    }

    #[inline]
    pub unsafe fn non_empty(t: SnapshotTableKeyKeyDataOpIndex_2) -> bool { t.valid() }
}

impl Prev<SnapshotTableKeyKeyDataOpIndex_2> for BaseListTraits {
    #[inline(always)]
    unsafe fn prev(t: SnapshotTableKeyKeyDataOpIndex_2) -> *mut *mut SnapshotTableKeyKeyDataOpIndex_2 {
        BaseListTraits::prev(t)
    }
}

impl Next<SnapshotTableKeyKeyDataOpIndex_2> for BaseListTraits {
    #[inline(always)]
    unsafe fn next(t: SnapshotTableKeyKeyDataOpIndex_2) -> *mut SnapshotTableKeyKeyDataOpIndex_2 {
        BaseListTraits::next(t)
    }
}

impl NonEmpty<SnapshotTableKeyKeyDataOpIndex_2> for BaseListTraits {
    #[inline(always)]
    unsafe fn non_empty(t: SnapshotTableKeyKeyDataOpIndex_2) -> bool { BaseListTraits::non_empty(t) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseData {
    /// List of every value at this base that has an offset rather than an index.
    pub with_offsets: DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>,
}

impl BaseData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { with_offsets: DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::new() }
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::construct_move(
            &raw mut (*this).with_offsets,
            &raw mut (*p1).with_offsets,
        );
    }
}

impl ConstructCopy<*mut BaseData, 0, (), (), (), (), (), (), (), (), (), (), 0> for BaseData {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { BaseData::construct_move(this, p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryContentTable {
    pub base: ChangeTrackingSnapshotTableWasmMemoryContentTable,
    pub non_aliasing_objects: *mut SparseOpIndexSnapshotTable<bool>,
    pub replacements: *mut FixedOpIndexSidetable<OpIndex>,
    pub data: *mut PipelineData,
    pub graph: *mut Graph,
    pub module: *const WasmModule,
    // TODO(dmercadier): consider using a faster datastructure than
    // ZoneUnorderedMap for {all_keys}, {base_keys} and {offset_keys}.
    /// A map containing all of the keys, for fast lookup of a specific
    /// MemoryAddress.
    pub all_keys: ZoneUnorderedMapOpIndexSnapshotTableKey,
    /// Map from base OpIndex to keys associated with this base.
    pub base_keys: ZoneUnorderedMapBaseData,
    /// Map from offsets to keys associated with this offset.
    pub offset_keys: ZoneUnorderedMapOpIndexSnapshotTableKeyDoublyThreadedList,
}

impl WasmMemoryContentTable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneUnorderedMapOpIndexSnapshotTableKeyDoublyThreadedList::destroy(&raw mut (*this).offset_keys);
        ZoneUnorderedMapBaseData::destroy(&raw mut (*this).base_keys);
        ZoneUnorderedMapOpIndexSnapshotTableKey::destroy(&raw mut (*this).all_keys);
        ChangeTrackingSnapshotTableWasmMemoryContentTable::destroy::<8, 8>(
            this as *mut ChangeTrackingSnapshotTableWasmMemoryContentTable,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        zone: *mut Zone,
        non_aliasing_objects: *mut SparseOpIndexSnapshotTable<bool>,
        replacements: *mut FixedOpIndexSidetable<OpIndex>,
        graph: *mut Graph,
    ) {
        ChangeTrackingSnapshotTableWasmMemoryContentTable::construct(
            this as *mut ChangeTrackingSnapshotTableWasmMemoryContentTable,
            zone,
        );
        (*this).non_aliasing_objects = non_aliasing_objects;
        (*this).replacements = replacements;
        (*this).data = data;
        (*this).graph = graph;
        (*this).module = PipelineData::wasm_module((*this).data);
        ZoneUnorderedMapOpIndexSnapshotTableKey::construct(&raw mut (*this).all_keys, zone, 0);
        ZoneUnorderedMapBaseData::construct(&raw mut (*this).base_keys, zone, 0);
        ZoneUnorderedMapOpIndexSnapshotTableKeyDoublyThreadedList::construct(&raw mut (*this).offset_keys, zone, 0);
    }

    #[inline]
    pub unsafe fn on_new_key(this: *mut Self, key: SnapshotTableKeyKeyDataOpIndex_2, value: OpIndex) {
        if value.valid() {
            Self::add_key_in_base_offset_maps(this, key);
        }
    }

    #[inline]
    pub unsafe fn on_value_change(
        this: *mut Self,
        key: SnapshotTableKeyKeyDataOpIndex_2,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        if old_value.valid() && !new_value.valid() {
            Self::remove_key_from_base_offset_maps(this, key);
        } else if new_value.valid() && !old_value.valid() {
            Self::add_key_in_base_offset_maps(this, key);
        }
    }

    #[inline]
    pub unsafe fn types_unrelated(this: *mut Self, type1: ModuleTypeIndex, type2: ModuleTypeIndex) -> bool {
        heap_types_unrelated(
            WasmModule::heap_type((*this).module, type1),
            WasmModule::heap_type((*this).module, type2),
            (*this).module,
        )
    }

    #[inline]
    pub unsafe fn invalidate_op_index(this: *mut Self, mut base: OpIndex, offset: i32, type_index: ModuleTypeIndex) {
        // This is like LateLoadElimination's {Invalidate} and {invalidate_at_offset},
        // but based on Wasm types instead of tracked JS maps.
        base = Self::resolve_base(this, base);
        if SparseOpIndexSnapshotTable::<bool>::get((*this).non_aliasing_objects, base) {
            // Since {base} is non-aliasing, it's enough to just iterate the values at
            // this base.
            let base_keys = UnorderedMapBaseData::find(&raw mut (*this).base_keys.base, &raw const base);
            if eq::<OpIndex, BaseData>(base_keys, UnorderedMapBaseData::end(&raw mut (*this).base_keys.base)) {
                return;
            }
            let mut it = DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::begin(
                &raw const (*base_keys.arrow()).second.with_offsets,
            );
            while !DoublyThreadedListIterator::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::eq(
                &raw mut it,
                DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::end(
                    &raw const (*base_keys.arrow()).second.with_offsets,
                ),
            ) {
                let mut key =
                    DoublyThreadedListIterator::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::deref(&raw mut it);
                if offset == (*SnapshotTableKeyKeyDataOpIndex_2::data(&raw mut key)).mem.offset {
                    it = DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::remove_at::<
                        BaseListTraits,
                        (),
                    >(&raw mut (*base_keys.arrow()).second.with_offsets, &raw mut it);
                    ChangeTrackingSnapshotTableWasmMemoryContentTable::set(
                        this as *mut ChangeTrackingSnapshotTableWasmMemoryContentTable,
                        key,
                        OpIndex::invalid(),
                    );
                } else {
                    DoublyThreadedListIterator::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::inc::<BaseListTraits>(
                        &raw mut it,
                    );
                }
            }
            return;
        }
        let offset_keys = UnorderedMapOpIndexSnapshotTableKeyDoublyThreadedList::find_i32(
            &raw mut (*this).offset_keys.base,
            &raw const offset,
        );
        if eq::<i32, DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>>(
            offset_keys,
            UnorderedMapOpIndexSnapshotTableKeyDoublyThreadedList::end(&raw mut (*this).offset_keys.base),
        ) {
            return;
        }
        let mut it = DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>::begin(
            &raw const (*offset_keys.arrow()).second,
        );
        while !DoublyThreadedListIterator::<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>::eq(
            &raw mut it,
            DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>::end(
                &raw const (*offset_keys.arrow()).second,
            ),
        ) {
            let mut key =
                DoublyThreadedListIterator::<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>::deref(&raw mut it);
            let other_base = (*SnapshotTableKeyKeyDataOpIndex_2::data(&raw mut key)).mem.base;
            // If {other_base} is guaranteed non-aliasing, it cannot alias with
            // {base}.
            if SparseOpIndexSnapshotTable::<bool>::get((*this).non_aliasing_objects, other_base) {
                DoublyThreadedListIterator::<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>::inc::<OffsetListTraits>(
                    &raw mut it,
                );
                continue;
            }
            if Self::types_unrelated(
                this,
                type_index,
                (*SnapshotTableKeyKeyDataOpIndex_2::data(&raw mut key)).mem.type_index,
            ) {
                DoublyThreadedListIterator::<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>::inc::<OffsetListTraits>(
                    &raw mut it,
                );
                continue;
            }
            it = DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>::remove_at::<
                OffsetListTraits,
                (),
            >(&raw mut (*offset_keys.arrow()).second, &raw mut it);
            ChangeTrackingSnapshotTableWasmMemoryContentTable::set(
                this as *mut ChangeTrackingSnapshotTableWasmMemoryContentTable,
                key,
                OpIndex::invalid(),
            );
        }
    }

    #[inline]
    pub unsafe fn invalidate(this: *mut Self, set: *const StructSetOp) {
        Self::invalidate_op_index(
            this,
            StructSetOp::object(set).base,
            WasmStruct::field_offset((*set).type_, (*set).field_index),
            (*set).type_index,
        );
    }

    #[inline]
    pub unsafe fn invalidate_struct_atomic_rmw_op(this: *mut Self, rmw_op: *const StructAtomicRMWOp) {
        Self::invalidate_op_index(
            this,
            StructAtomicRMWOp::object(rmw_op).base,
            WasmStruct::field_offset((*rmw_op).type_, (*rmw_op).field_index),
            (*rmw_op).type_index,
        );
    }

    #[inline]
    pub unsafe fn invalidate_maybe_aliasing(this: *mut Self) {
        // We find current active keys through {base_keys} so that we can bail out
        // for whole buckets non-aliasing buckets (if we had gone through
        // {offset_keys} instead, then for each key we would've had to check
        // whether it was non-aliasing or not).
        let mut begin = UnorderedMapBaseData::begin(&raw mut (*this).base_keys.base);
        let end = UnorderedMapBaseData::end(&raw mut (*this).base_keys.base);
        while !eq::<OpIndex, BaseData>(begin, end) {
            'next: {
                let base_keys = begin.deref();
                let base = (*base_keys).first;
                if SparseOpIndexSnapshotTable::<bool>::get((*this).non_aliasing_objects, base) {
                    break 'next;
                }
                let mut it = DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::begin(
                    &raw const (*base_keys).second.with_offsets,
                );
                while !DoublyThreadedListIterator::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::eq(
                    &raw mut it,
                    DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::end(
                        &raw const (*base_keys).second.with_offsets,
                    ),
                ) {
                    let mut key = DoublyThreadedListIterator::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::deref(
                        &raw mut it,
                    );
                    if (*SnapshotTableKeyKeyDataOpIndex_2::data(&raw mut key)).mem.mutability == false {
                        DoublyThreadedListIterator::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::inc::<
                            BaseListTraits,
                        >(&raw mut it);
                        continue;
                    }
                    // It's important to remove with remove_at before Setting the key to
                    // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                    // which will invalidate {it}.
                    it = DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::remove_at::<
                        BaseListTraits,
                        (),
                    >(&raw mut (*base_keys).second.with_offsets, &raw mut it);
                    ChangeTrackingSnapshotTableWasmMemoryContentTable::set(
                        this as *mut ChangeTrackingSnapshotTableWasmMemoryContentTable,
                        key,
                        OpIndex::invalid(),
                    );
                }
            }
            __hash_map_iterator::<__hash_iterator<*mut HashNodeBaseData>>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn invalidate_mutable_shared_base(this: *mut Self) {
        let mut begin = UnorderedMapBaseData::begin(&raw mut (*this).base_keys.base);
        let end = UnorderedMapBaseData::end(&raw mut (*this).base_keys.base);
        while !eq::<OpIndex, BaseData>(begin, end) {
            let base_keys = begin.deref();
            let mut it = DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::begin(
                &raw const (*base_keys).second.with_offsets,
            );
            while !DoublyThreadedListIterator::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::eq(
                &raw mut it,
                DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::end(
                    &raw const (*base_keys).second.with_offsets,
                ),
            ) {
                let mut key =
                    DoublyThreadedListIterator::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::deref(&raw mut it);
                // As long as we do not have indirect strings in shared space,
                // shared string shape cannot change and it is safe to keep
                // STRING_PREPARE_FOR_GET_CODEUNIT_INDEX (which is the only mutable
                // loadlike type).
                if !(*SnapshotTableKeyKeyDataOpIndex_2::data(&raw mut key)).mem.mutability
                    || (*SnapshotTableKeyKeyDataOpIndex_2::data(&raw mut key)).mem.type_index.eq(LOAD_LIKE_TYPE)
                    || !*StrongAlias::<SharedFlagTag, bool>::to_bool(
                        &raw const (*WasmModule::type_(
                            (*this).module,
                            (*SnapshotTableKeyKeyDataOpIndex_2::data(&raw mut key)).mem.type_index,
                        ))
                        .is_shared,
                    )
                {
                    DoublyThreadedListIterator::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::inc::<BaseListTraits>(
                        &raw mut it,
                    );
                    continue;
                }
                // It's important to remove with remove_at before Setting the key to
                // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                // which will invalidate {it}.
                it = DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::remove_at::<
                    BaseListTraits,
                    (),
                >(&raw mut (*base_keys).second.with_offsets, &raw mut it);
                ChangeTrackingSnapshotTableWasmMemoryContentTable::set(
                    this as *mut ChangeTrackingSnapshotTableWasmMemoryContentTable,
                    key,
                    OpIndex::invalid(),
                );
            }
            __hash_map_iterator::<__hash_iterator<*mut HashNodeBaseData>>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, get: *const StructGetOp) -> OpIndex {
        if StructGetOp::is_get_desc(get) {
            return Self::find_impl(
                this,
                Self::resolve_base(this, StructGetOp::object(get).base),
                GET_DESC_INDEX,
                (*get).type_index,
                TAGGED_SIZE as u8,
                false,
            );
        }
        let offset = WasmStruct::field_offset((*get).type_, (*get).field_index);
        let size = StructType::field((*get).type_, (*get).field_index as u32).base.value_kind_size();
        let mutability = StructTypeBase::mutability((*get).type_ as *const StructTypeBase, (*get).field_index as u32);
        Self::find_impl(
            this,
            Self::resolve_base(this, StructGetOp::object(get).base),
            offset,
            (*get).type_index,
            size,
            mutability,
        )
    }

    #[inline]
    pub unsafe fn has_value_with_incorrect_mutability(this: *mut Self, set: *const StructSetOp) -> bool {
        let offset = WasmStruct::field_offset((*set).type_, (*set).field_index);
        let size = StructType::field((*set).type_, (*set).field_index as u32).base.value_kind_size();
        let mutability = StructTypeBase::mutability((*set).type_ as *const StructTypeBase, (*set).field_index as u32);
        let mem = WasmMemoryAddress {
            base: Self::resolve_base(this, StructSetOp::object(set).base),
            offset,
            type_index: (*set).type_index,
            size,
            mutability: !mutability,
        };
        !eq::<WasmMemoryAddress, SnapshotTableKeyKeyDataOpIndex_2>(
            UnorderedMapOpIndexSnapshotTableKey::find(&raw mut (*this).all_keys.base, &raw const mem),
            UnorderedMapOpIndexSnapshotTableKey::end(&raw mut (*this).all_keys.base),
        )
    }

    #[inline]
    pub unsafe fn load_like_mutability(this: *mut Self, offset_sentinel: i32) -> bool {
        // While strings themselves are immutable, their heap object representation
        // could get rewritten into a ThinString or ExternalString, so we need
        // to consider them mutable (and invalidate such values at calls).
        if offset_sentinel == STRING_PREPARE_FOR_GET_CODEUNIT_INDEX {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn find_load_like(this: *mut Self, op_idx: OpIndex, offset_sentinel: i32) -> OpIndex {
        Self::find_impl(
            this,
            Self::resolve_base(this, op_idx),
            offset_sentinel,
            LOAD_LIKE_TYPE,
            LOAD_LIKE_SIZE as u8,
            Self::load_like_mutability(this, offset_sentinel),
        )
    }

    #[inline]
    pub unsafe fn find_impl(
        this: *mut Self,
        object: OpIndex,
        offset: i32,
        type_index: ModuleTypeIndex,
        size: u8,
        mutability: bool,
    ) -> OpIndex {
        let mem = WasmMemoryAddress { base: object, offset, type_index, size, mutability };
        let key = UnorderedMapOpIndexSnapshotTableKey::find(&raw mut (*this).all_keys.base, &raw const mem);
        if eq::<WasmMemoryAddress, SnapshotTableKeyKeyDataOpIndex_2>(
            key,
            UnorderedMapOpIndexSnapshotTableKey::end(&raw mut (*this).all_keys.base),
        ) {
            return OpIndex::invalid();
        }
        *SnapshotTableKeyDataOpIndex_2::get_2(this as *const SnapshotTableKeyDataOpIndex_2, (*key.arrow()).second)
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, set: *const StructSetOp) {
        let base = Self::resolve_base(this, StructSetOp::object(set).base);
        let offset = WasmStruct::field_offset((*set).type_, (*set).field_index);
        let size = StructType::field((*set).type_, (*set).field_index as u32).base.value_kind_size();
        let mutability = StructTypeBase::mutability((*set).type_ as *const StructTypeBase, (*set).field_index as u32);
        Self::insert_op_index(this, base, offset, (*set).type_index, size, mutability, StructSetOp::value(set).base);
    }

    #[inline]
    pub unsafe fn insert_struct_get_op(this: *mut Self, get: *const StructGetOp, get_idx: OpIndex) {
        if StructGetOp::is_get_desc(get) {
            Self::insert_op_index(
                this,
                Self::resolve_base(this, StructGetOp::object(get).base),
                GET_DESC_INDEX,
                (*get).type_index,
                TAGGED_SIZE as u8,
                false,
                get_idx,
            );
            return;
        }
        let base = Self::resolve_base(this, StructGetOp::object(get).base);
        let offset = WasmStruct::field_offset((*get).type_, (*get).field_index);
        let size = StructType::field((*get).type_, (*get).field_index as u32).base.value_kind_size();
        let mutability = StructTypeBase::mutability((*get).type_ as *const StructTypeBase, (*get).field_index as u32);
        Self::insert_op_index(this, base, offset, (*get).type_index, size, mutability, get_idx);
    }

    #[inline]
    pub unsafe fn insert_load_like(this: *mut Self, base_idx: OpIndex, offset_sentinel: i32, value_idx: OpIndex) {
        let base = Self::resolve_base(this, base_idx);
        Self::insert_op_index(
            this,
            base,
            offset_sentinel,
            LOAD_LIKE_TYPE,
            LOAD_LIKE_SIZE as u8,
            Self::load_like_mutability(this, offset_sentinel),
            value_idx,
        );
    }

    #[inline]
    pub unsafe fn insert_op_index(
        this: *mut Self,
        base: OpIndex,
        offset: i32,
        type_index: ModuleTypeIndex,
        size: u8,
        mutability: bool,
        value: OpIndex,
    ) {
        let mem = WasmMemoryAddress { base, offset, type_index, size, mutability };
        let existing_key = UnorderedMapOpIndexSnapshotTableKey::find(&raw mut (*this).all_keys.base, &raw const mem);
        if !eq::<WasmMemoryAddress, SnapshotTableKeyKeyDataOpIndex_2>(
            existing_key,
            UnorderedMapOpIndexSnapshotTableKey::end(&raw mut (*this).all_keys.base),
        ) {
            if mutability {
                ChangeTrackingSnapshotTableWasmMemoryContentTable::set(
                    this as *mut ChangeTrackingSnapshotTableWasmMemoryContentTable,
                    (*existing_key.arrow()).second,
                    value,
                );
            } else {
                ChangeTrackingSnapshotTableWasmMemoryContentTable::set_no_notify(
                    this as *mut ChangeTrackingSnapshotTableWasmMemoryContentTable,
                    (*existing_key.arrow()).second,
                    value,
                );
            }
            return;
        }
        // Creating a new key.
        let key = ChangeTrackingSnapshotTableWasmMemoryContentTable::new_key_key_data(
            this as *mut ChangeTrackingSnapshotTableWasmMemoryContentTable,
            KeyData {
                mem,
                prev_same_base: std::ptr::null_mut::<SnapshotTableKeyKeyDataOpIndex_2>(),
                next_same_base: SnapshotTableKeyKeyDataOpIndex_2::new(),
                prev_same_offset: std::ptr::null_mut::<SnapshotTableKeyKeyDataOpIndex_2>(),
                next_same_offset: SnapshotTableKeyKeyDataOpIndex_2::new(),
            },
            OpIndex::new(),
        );
        UnorderedMapOpIndexSnapshotTableKey::insert(
            &raw mut (*this).all_keys.base,
            &mut pair::<WasmMemoryAddress, SnapshotTableKeyKeyDataOpIndex_2>::with_u1(mem, key),
        );
        if mutability {
            ChangeTrackingSnapshotTableWasmMemoryContentTable::set(
                this as *mut ChangeTrackingSnapshotTableWasmMemoryContentTable,
                key,
                value,
            );
        } else {
            // Call `set_no_notify` to avoid calls to `OnNewKey` and `OnValueChanged`.
            ChangeTrackingSnapshotTableWasmMemoryContentTable::set_no_notify(
                this as *mut ChangeTrackingSnapshotTableWasmMemoryContentTable,
                key,
                value,
            );
        }
    }

    #[inline]
    pub unsafe fn resolve_base(this: *mut Self, mut base: OpIndex) -> OpIndex {
        loop {
            if (*FixedOpIndexSidetable::<OpIndex>::index((*this).replacements, base)).ne(OpIndex::invalid()) {
                base = *FixedOpIndexSidetable::<OpIndex>::index((*this).replacements, base);
                continue;
            }
            let op = Graph::get_mut((*this).graph, base);
            let check = Operation::try_cast_mut::<AssertNotNullOp, { OperationT::<AssertNotNullOp>::OPCODE as u8 }>(op);
            if !check.is_null() {
                base = AssertNotNullOp::object(check).base;
                continue;
            }
            let cast = Operation::try_cast_mut::<WasmTypeCastOp, { OperationT::<WasmTypeCastOp>::OPCODE as u8 }>(op);
            if !cast.is_null() {
                base = WasmTypeCastOp::object(cast).base;
                continue;
            }
            let annot = Operation::try_cast_mut::<
                WasmTypeAnnotationOp,
                { OperationT::<WasmTypeAnnotationOp>::OPCODE as u8 },
            >(op);
            if !annot.is_null() {
                base = WasmTypeAnnotationOp::value(annot).base;
                continue;
            }
            // Terminate if nothing happened.
            break;
        }
        base
    }

    #[inline]
    pub unsafe fn add_key_in_base_offset_maps(this: *mut Self, mut key: SnapshotTableKeyKeyDataOpIndex_2) {
        // Inserting in {base_keys}.
        let base = (*SnapshotTableKeyKeyDataOpIndex_2::data(&raw mut key)).mem.base;
        let base_keys = UnorderedMapBaseData::find(&raw mut (*this).base_keys.base, &raw const base);
        if !eq::<OpIndex, BaseData>(base_keys, UnorderedMapBaseData::end(&raw mut (*this).base_keys.base)) {
            DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::push_front::<BaseListTraits>(
                &raw mut (*base_keys.arrow()).second.with_offsets,
                key,
            );
        } else {
            let mut data = BaseData::new();
            DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::push_front::<BaseListTraits>(
                &raw mut data.with_offsets,
                key,
            );
            {
                rt::local!(pair<OpIndex, BaseData>, t = pair::<OpIndex, BaseData>::construct_with_u1_2::<*mut BaseData, 0>(base, &raw mut data));
                UnorderedMapBaseData::insert(&raw mut (*this).base_keys.base, t);
            }
        }
        // Inserting in {offset_keys}.
        let offset = (*SnapshotTableKeyKeyDataOpIndex_2::data(&raw mut key)).mem.offset;
        let offset_keys = UnorderedMapOpIndexSnapshotTableKeyDoublyThreadedList::find_i32(
            &raw mut (*this).offset_keys.base,
            &raw const offset,
        );
        if !eq::<i32, DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>>(
            offset_keys,
            UnorderedMapOpIndexSnapshotTableKeyDoublyThreadedList::end(&raw mut (*this).offset_keys.base),
        ) {
            DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>::push_front::<OffsetListTraits>(
                &raw mut (*offset_keys.arrow()).second,
                key,
            );
        } else {
            let mut list = DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>::new();
            DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>::push_front::<OffsetListTraits>(
                &raw mut list,
                key,
            );
            {
                rt::local!(
                    PairI32ConstOpIndex_2,
                    t = PairI32ConstOpIndex_2::construct_with_u1_2::<
                        *mut DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>,
                        0,
                    >(offset, &raw mut list)
                );
                UnorderedMapOpIndexSnapshotTableKeyDoublyThreadedList::insert(&raw mut (*this).offset_keys.base, t);
            }
        }
    }

    #[inline]
    pub unsafe fn remove_key_from_base_offset_maps(this: *mut Self, key: SnapshotTableKeyKeyDataOpIndex_2) {
        // Removing from {base_keys}.
        DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, BaseListTraits>::remove_op_index(key);
        DoublyThreadedList::<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>::remove_op_index(key);
    }
}

impl OnNewKey<KeyData> for WasmMemoryContentTable {
    #[inline(always)]
    unsafe fn on_new_key(this: *mut Self, key: SnapshotTableKeyKeyDataOpIndex_2, value: OpIndex) {
        WasmMemoryContentTable::on_new_key(this, key, value)
    }
}

impl OnValueChange<OpIndex, KeyData> for WasmMemoryContentTable {
    #[inline(always)]
    unsafe fn on_value_change(
        this: *mut Self,
        key: SnapshotTableKeyKeyDataOpIndex_2,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        WasmMemoryContentTable::on_value_change(this, key, old_value, new_value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationAnalyzer {
    pub graph: *mut Graph,
    pub phase_zone: *mut Zone,
    pub replacements: FixedOpIndexSidetable<OpIndex>,
    pub non_aliasing_objects: SparseOpIndexSnapshotTable<bool>,
    pub memory: WasmMemoryContentTable,
    pub block_to_snapshot_mapping: FixedBlockSidetable<optional<WasmLoadEliminationAnalyzerSnapshot>>,
    /// {predecessor_alias_napshots}, {predecessor_maps_snapshots} and
    /// {predecessor_memory_snapshots} are used as temporary vectors when starting
    /// to process a block. We store them as members to avoid reallocation.
    pub predecessor_alias_snapshots: ZoneVector<SnapshotTableSnapshot<bool>>,
    pub predecessor_memory_snapshots: ZoneVectorSnapshotTableSnapshot_3,
    /// When figuring out whether a Phi change should cause a loop revisit, we
    /// need to temporarily store all loop Phis' previous replacements. This
    /// ZoneVector thus stores pairs of {phi index, previous phi replacement}.
    pub phi_replacements_backups: ZoneVectorOpIndexPairOpIndex,
}

impl WasmLoadEliminationAnalyzer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmMemoryContentTable::destroy(&raw mut (*this).memory);
        SparseOpIndexSnapshotTable::<bool>::destroy::<42, 42>(&raw mut (*this).non_aliasing_objects);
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
    pub unsafe fn construct(this: *mut Self, data: *mut PipelineData, graph: *mut Graph, phase_zone: *mut Zone) {
        (*this).graph = graph;
        (*this).phase_zone = phase_zone;
        (*this).replacements =
            FixedOpIndexSidetable::<OpIndex>::new(Graph::op_id_count(graph) as usize, phase_zone, graph);
        SparseOpIndexSnapshotTable::<bool>::construct(&raw mut (*this).non_aliasing_objects, phase_zone);
        WasmMemoryContentTable::construct(
            &raw mut (*this).memory,
            data,
            phase_zone,
            &raw mut (*this).non_aliasing_objects,
            &raw mut (*this).replacements,
            (*this).graph,
        );
        (*this).block_to_snapshot_mapping = FixedBlockSidetable::<optional<WasmLoadEliminationAnalyzerSnapshot>>::new(
            Graph::block_count(graph) as usize,
            phase_zone,
        );
        (*this).predecessor_alias_snapshots = ZoneVector::<SnapshotTableSnapshot<bool>>::new(phase_zone);
        (*this).predecessor_memory_snapshots = ZoneVectorSnapshotTableSnapshot_3::new(phase_zone);
        (*this).phi_replacements_backups = ZoneVectorOpIndexPairOpIndex::new(phase_zone);
    }

    #[inline]
    pub unsafe fn replacement(this: *mut Self, index: OpIndex) -> OpIndex {
        *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducer<Next> {
    pub base: Next,
    pub analyzer: WasmLoadEliminationAnalyzer,
}

impl<Next: Copy> WasmLoadEliminationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self)
    where
        Next: Construct<(), (), (), (), (), ()>,
        T: Data + ModifiableInputGraph + PhaseZone,
        Self: Asm<T>,
    {
        <Next as Construct<(), (), (), (), (), ()>>::construct(this as *mut Next);
        WasmLoadEliminationAnalyzer::construct(
            &raw mut (*this).analyzer,
            <T as Data>::data(<Self as Asm<T>>::asm(this)),
            <T as ModifiableInputGraph>::modifiable_input_graph(<Self as Asm<T>>::asm(this)),
            <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        WasmLoadEliminationAnalyzer::destroy(&raw mut (*this).analyzer);
        <Next as Destroy>::destroy(this as *mut Next);
    }
}

impl<Next: Copy, T: Copy> Construct<T, (), (), (), (), ()> for WasmLoadEliminationReducer<Next>
where
    Next: Construct<(), (), (), (), (), ()>,
    T: Data + ModifiableInputGraph + PhaseZone,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { WasmLoadEliminationReducer::<Next>::construct::<T>(this) }
}

impl<Next: Copy> Destroy for WasmLoadEliminationReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmLoadEliminationReducer::<Next>::destroy(this) }
}

impl WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
    }

    #[inline]
    pub unsafe fn analyze(this: *mut Self) {
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() {
            WasmLoadEliminationAnalyzer::run(&raw mut (*this).analyzer);
        }
        WasmGCTypedOptimizationReducer::analyze(this as *mut WasmGCTypedOptimizationReducer);
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_length(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayLengthOp,
    ) -> OpIndex {
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>::map_to_new_graph_op_index_op_index_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, ig_replacement_index, -1);
                return replacement;
            }
        }
        WasmGCTypedOptimizationReducer::reduce_input_graph_array_length(
            this as *mut WasmGCTypedOptimizationReducer,
            V::<WordWithBits<32>>::from_op_index(ig_index),
            op,
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_as_wtf16(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAsWtf16Op,
    ) -> OpIndex {
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>::map_to_new_graph_op_index_op_index_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_input_graph_string_as_wtf16(this as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_prepare_for_get_code_unit(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>::map_to_new_graph_op_index_op_index_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_input_graph_string_prepare_for_get_code_unit(this as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_any_convert_extern(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AnyConvertExternOp,
    ) -> OpIndex {
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>::map_to_new_graph_op_index_op_index_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, ig_replacement_index, -1);
                return replacement;
            }
        }
        WasmGCTypedOptimizationReducer::reduce_input_graph_any_convert_extern(
            this as *mut WasmGCTypedOptimizationReducer,
            V::<Object>::from_op_index(ig_index),
            op,
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_get(this: *mut Self, ig_index: OpIndex, op: *const StructGetOp) -> OpIndex {
        // Atomic loads are never eliminated (not even on unshared objects).
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() && !StructGetOp::is_atomic(op) {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>::map_to_new_graph_op_index_op_index_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, ig_replacement_index, -1);
                return replacement;
            }
        }
        WasmGCTypedOptimizationReducer::reduce_input_graph_struct_get(
            this as *mut WasmGCTypedOptimizationReducer,
            V::<Any>::from_op_index(ig_index),
            op,
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_set(this: *mut Self, ig_index: OpIndex, op: *const StructSetOp) -> OpIndex {
        if (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::replacement(&raw mut (*this).analyzer, ig_index);
            if ig_replacement_index.valid() {
                // For struct.set, "replace with itself" is a sentinel for
                // "unreachable", and those are the only replacements we schedule for
                // this operation.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::unreachable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>);
                return OpIndex::invalid();
            }
        }
        WasmGCTypedOptimizationReducer::reduce_input_graph_struct_set(
            this as *mut WasmGCTypedOptimizationReducer,
            V::<None_>::from_op_index(ig_index),
            op,
        )
        .base
    }
}

pub trait Asm<T>: Sized {
    unsafe fn asm(this: *mut Self) -> *mut T;
}

#[cfg(feature = "unittests")]
impl Asm<AssemblerWasmLoadEliminationReducer>
    for WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>
{
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoadEliminationReducer {
        WasmLoadEliminationReducer::<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>::asm(this)
    }
}

impl Asm<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>
    for WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>
{
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer {
        WasmLoadEliminationReducer::<WasmGCTypedOptimizationReducer>::asm(this)
    }
}

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            loop_finder = LoopFinder::construct((*this).phase_zone, (*this).graph, EnumSet::<ConfigFlags, i8>::new_2())
        );
        rt::object!(iterator = AnalyzerIterator::construct((*this).phase_zone, (*this).graph, loop_finder));
        let mut compute_start_snapshot = true;
        while AnalyzerIterator::has_next(iterator) {
            let block = AnalyzerIterator::next(iterator);
            Self::process_block(this, block, compute_start_snapshot);
            compute_start_snapshot = true;
            // Consider re-processing for loops.
            let last = Operation::try_cast_mut::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(
                Block::last_operation_ref(block, (*this).graph),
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
                        let mut pred_snapshots = *FixedSidetableWasmLoadEliminationAnalyzerSnapshot::index(
                            &raw mut (*this).block_to_snapshot_mapping.base,
                            Block::index(loop_1st_pred),
                        );
                        <SnapshotTable<bool>>::start_new_snapshot_snapshot_table_snapshot(
                            &raw mut (*this).non_aliasing_objects.base,
                            (*optional::<WasmLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                                .alias_snapshot,
                            &NoChangeCallback { _empty: 0 },
                        );
                        ChangeTrackingSnapshotTableWasmMemoryContentTable::start_new_snapshot_snapshot_table_snapshot(
                            &raw mut (*this).memory.base,
                            (*optional::<WasmLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                                .memory_snapshot,
                        );
                        AnalyzerIterator::mark_loop_for_revisit(iterator);
                        compute_start_snapshot = false;
                    } else {
                        Self::seal_and_discard(this);
                    }
                }
            }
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
                    Opcode::StructGet => {
                        Self::process_struct_get(this, op_idx, Operation::cast::<StructGetOp>(op));
                    }
                    Opcode::StructSet => {
                        Self::process_struct_set(this, op_idx, Operation::cast::<StructSetOp>(op));
                    }
                    Opcode::StructAtomicRMW => {
                        Self::process_struct_atomic_rmw(this, op_idx, Operation::cast::<StructAtomicRMWOp>(op));
                    }
                    Opcode::ArrayAtomicRMW => {
                        Self::process_array_atomic_rmw(this, op_idx, Operation::cast::<ArrayAtomicRMWOp>(op));
                    }
                    Opcode::ArrayLength => {
                        Self::process_array_length(this, op_idx, Operation::cast::<ArrayLengthOp>(op));
                    }
                    Opcode::WasmAllocateArray => {
                        Self::process_wasm_allocate_array(this, op_idx, Operation::cast::<WasmAllocateArrayOp>(op));
                    }
                    Opcode::WasmAllocateStruct => {
                        Self::process_wasm_allocate_struct(this, op_idx, Operation::cast::<WasmAllocateStructOp>(op));
                    }
                    Opcode::StringAsWtf16 => {
                        Self::process_string_as_wtf16(this, op_idx, Operation::cast::<StringAsWtf16Op>(op));
                    }
                    Opcode::StringPrepareForGetCodeUnit => {
                        Self::process_string_prepare_for_get_code_unit(
                            this,
                            op_idx,
                            Operation::cast::<StringPrepareForGetCodeUnitOp>(op),
                        );
                    }
                    Opcode::AnyConvertExtern => {
                        Self::process_any_convert_extern(this, op_idx, Operation::cast::<AnyConvertExternOp>(op));
                    }
                    Opcode::AssertNotNull => {
                        // TODO(14108): We'll probably want to handle wasm_type_cast as
                        // a "load-like" instruction too, to eliminate repeated casts.
                        Self::process_assert_not_null(this, op_idx, Operation::cast::<AssertNotNullOp>(op));
                    }
                    Opcode::Call => {
                        // Invalidate state (+ maybe invalidate aliases).
                        Self::process_call(this, op_idx, Operation::cast::<CallOp>(op));
                    }
                    Opcode::Phi => {
                        // Invalidate aliases.
                        Self::process_phi(this, op_idx, Operation::cast::<PhiOp>(op));
                    }
                    Opcode::Load => {
                        Self::process_load(this, op_idx, Operation::cast::<LoadOp>(op));
                    }
                    Opcode::Store => {
                        Self::process_store(this, op_idx, Operation::cast::<StoreOp>(op));
                    }
                    Opcode::AtomicRMW | Opcode::AtomicWord32Pair => {
                        // Despite this being unrelated to struct operations, we have to
                        // invalidate the state because linear-memory atomic operations could be
                        // used to sync among threads.
                        if (*V8_FLAGS.p()).wasm_shared.to_bool() {
                            WasmMemoryContentTable::invalidate_mutable_shared_base(&raw mut (*this).memory);
                        }
                    }
                    Opcode::CatchBlockBegin => {
                        // Throwing an exception can have arbitrary side effects (e.g., via
                        // debugger pause-on-exception), even when the throwing operation itself
                        // does not have `can_write` effects on its non-throwing path.
                        WasmMemoryContentTable::invalidate_maybe_aliasing(&raw mut (*this).memory);
                    }
                    Opcode::GlobalSet => {
                        Self::invalidate_if_alias(this, GlobalSetOp::value(Operation::cast::<GlobalSetOp>(op)).base);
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
                        Self::dcheck_word_binop(this, op_idx, Operation::cast::<WordBinopOp>(op));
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
                    }
                    Opcode::Deoptimize | Opcode::Return | Opcode::TailCall | Opcode::Unreachable => {
                        // We explicitly break for these opcodes so that we don't call
                        // invalidate_all_non_aliasing_inputs on their inputs, since they are block
                        // terminators without successors, meaning that it's not useful for the
                        // rest of the analysis to invalidate anything here.
                    }
                    Opcode::ArrayGet => {
                        Self::process_array_get(this, op_idx, Operation::cast::<ArrayGetOp>(op));
                    }
                    Opcode::ArraySet => {
                        Self::process_array_set(this, op_idx, Operation::cast::<ArraySetOp>(op));
                    }
                    _ => {
                        // Operations that `can_write` should invalidate the state. In the Wasm
                        // pipeline, all such Wasm-only operations should be already handled
                        // explicitly above, so the CHECK ensures that we didn't forget any. In
                        // the JS pipeline, we run this reducer as part of Wasm-in-JS inlining
                        // and before `MachineLoweringReducer`. Thus, there are several more JS
                        // and Simplified operations that we didn't handle above and that shall
                        // invalidate the state.
                        if matches!(PipelineData::pipeline_kind((*this).memory.data), TurboshaftPipelineKind::Wasm) {
                            check!(!Operation::effects(op).can_write(), c"!op.Effects().can_write()");
                        } else if Operation::effects(op).can_write() {
                            WasmMemoryContentTable::invalidate_maybe_aliasing(&raw mut (*this).memory);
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
                        Self::invalidate_all_non_aliasing_inputs(this, op);
                    }
                }
            }
            OpIndexIterator::inc(&raw mut begin);
        }
        Self::finish_block(this, block);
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
    pub unsafe fn process_struct_get(this: *mut Self, op_idx: OpIndex, get: *const StructGetOp) {
        // struct.atomic.get and struct.get operations can provide values that could
        // be used to load-eliminate operations for the same field. It is invalid to
        // substitute an atomic operation with a non-atomic one.
        // Also, we are not allowed to conceptually move a seqcst operation
        // backwards past an atomic seqcst store. We also cannot move any memory
        // access backwards past an atomic load.
        // For these reasons, we are strict here and completely erase the mutable,
        // shared-base state when we encounter an atomic load.
        // TODO(manoskouk): Improve this.
        if StructGetOp::is_atomic(get) {
            WasmMemoryContentTable::invalidate_mutable_shared_base(&raw mut (*this).memory);
            return;
        }
        let existing = WasmMemoryContentTable::find(&raw mut (*this).memory, get);
        if existing.valid() {
            let replacement = Graph::get_mut((*this).graph, existing) as *const Operation;
            if StructGetOp::is_get_desc(get)
                || rep_is_compatible(
                    *Operation::outputs_rep(replacement).index(0),
                    *StructGetOp::outputs_rep(get).index(0),
                    StructType::field((*get).type_, (*get).field_index as u32).base.value_kind_size(),
                )
            {
                *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = existing;
                return;
            }
        }
        *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = OpIndex::invalid();
        WasmMemoryContentTable::insert_struct_get_op(&raw mut (*this).memory, get, op_idx);
    }

    pub unsafe fn process_struct_set(this: *mut Self, op_idx: OpIndex, set: *const StructSetOp) {
        if WasmMemoryContentTable::has_value_with_incorrect_mutability(&raw mut (*this).memory, set) {
            // This struct.set is unreachable. We don't have a good way to annotate
            // it as such, so we use "replace with itself" as a sentinel.
            // TODO(jkummerow): Check how often this case is triggered in practice.
            *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = op_idx;
            return;
        }
        // It is invalid to move a seqcst operation backwards past a seqcst store.
        // Therefore we would have to erase at least all seqcst loads in the state
        // here. We currently do not have an efficient way to do that. As a strict
        // solution we erase all mutable shared-base state (including for release
        // stores).
        if (*set).memory_order.base.base.base.base.base.has_value() {
            WasmMemoryContentTable::invalidate_mutable_shared_base(&raw mut (*this).memory);
        }
        WasmMemoryContentTable::invalidate(&raw mut (*this).memory, set);
        // For now we do not load-eliminate loads with atomic-store values.
        // TODO(manoskouk): Can we improve this?
        if !(*set).memory_order.base.base.base.base.base.has_value() {
            WasmMemoryContentTable::insert(&raw mut (*this).memory, set);
        }
        // Updating aliases if the value stored was known as non-aliasing.
        Self::invalidate_if_alias(this, StructSetOp::value(set).base);
    }

    pub unsafe fn process_struct_atomic_rmw(this: *mut Self, op_idx: OpIndex, op: *const StructAtomicRMWOp) {
        // We always have to invalidate this StructAtomicRMWOp in case it is applied
        // on a non-shared struct.
        WasmMemoryContentTable::invalidate_struct_atomic_rmw_op(&raw mut (*this).memory, op);
        // See ProcessStructGet/Set.
        WasmMemoryContentTable::invalidate_mutable_shared_base(&raw mut (*this).memory);
        // Updating aliases if the value stored was known as non-aliasing.
        Self::invalidate_if_alias(this, StructAtomicRMWOp::value(op).base);
    }

    pub unsafe fn process_array_atomic_rmw(this: *mut Self, op_idx: OpIndex, op: *const ArrayAtomicRMWOp) {
        // Despite this being unrelated to struct operations, we have to invalidate
        // the state because array atomic operations could be used to sync among
        // threads.
        WasmMemoryContentTable::invalidate_mutable_shared_base(&raw mut (*this).memory);
        // Updating aliases if the value stored was known as non-aliasing.
        Self::invalidate_if_alias(this, ArrayAtomicRMWOp::value(op).base);
    }

    pub unsafe fn process_load(this: *mut Self, op_idx: OpIndex, op: *const LoadOp) {
        if (*op).kind.is_atomic() && (*V8_FLAGS.p()).wasm_shared.to_bool() {
            // Despite this being unrelated to struct operations, we have to invalidate
            // the state because linear-memory atomic operations could be used to sync
            // among threads.
            WasmMemoryContentTable::invalidate_mutable_shared_base(&raw mut (*this).memory);
        }
    }

    pub unsafe fn process_store(this: *mut Self, op_idx: OpIndex, op: *const StoreOp) {
        if (*op).kind.is_atomic() && (*V8_FLAGS.p()).wasm_shared.to_bool() {
            // Despite this being unrelated to struct operations, we have to invalidate
            // the state because linear-memory atomic operations could be used to sync
            // among threads.
            WasmMemoryContentTable::invalidate_mutable_shared_base(&raw mut (*this).memory);
        }
        // Updating aliases if the value stored was known as non-aliasing (e.g.,
        // storing a struct reference into an exception values array).
        Self::invalidate_if_alias(this, StoreOp::value(op));
    }

    pub unsafe fn process_array_get(this: *mut Self, op_idx: OpIndex, op: *const ArrayGetOp) {
        if (*op).memory_order.base.base.base.base.base.has_value() {
            // Despite this being unrelated to struct operations, we have to invalidate
            // the state because array atomic operations could be used to sync
            // among threads.
            WasmMemoryContentTable::invalidate_mutable_shared_base(&raw mut (*this).memory);
        }
    }

    pub unsafe fn process_array_set(this: *mut Self, op_idx: OpIndex, op: *const ArraySetOp) {
        if (*op).memory_order.base.base.base.base.base.has_value() {
            // Despite this being unrelated to struct operations, we have to invalidate
            // the state because array atomic operations could be used to sync
            // among threads.
            WasmMemoryContentTable::invalidate_mutable_shared_base(&raw mut (*this).memory);
        }
        // Updating aliases if the value stored was known as non-aliasing.
        Self::invalidate_if_alias(this, ArraySetOp::value(op).base);
    }

    pub unsafe fn process_array_length(this: *mut Self, op_idx: OpIndex, length: *const ArrayLengthOp) {
        let existing = WasmMemoryContentTable::find_load_like(
            &raw mut (*this).memory,
            ArrayLengthOp::array(length).base,
            PROCESS_ARRAY_LENGTH_OFFSET,
        );
        if existing.valid() {
            *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = OpIndex::invalid();
        WasmMemoryContentTable::insert_load_like(
            &raw mut (*this).memory,
            ArrayLengthOp::array(length).base,
            PROCESS_ARRAY_LENGTH_OFFSET,
            op_idx,
        );
    }
}

pub const PROCESS_ARRAY_LENGTH_OFFSET: i32 = ARRAY_LENGTH_FIELD_INDEX;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn process_wasm_allocate_array(this: *mut Self, op_idx: OpIndex, alloc_: *const WasmAllocateArrayOp) {
        SparseOpIndexSnapshotTable::<bool>::set(&raw mut (*this).non_aliasing_objects, op_idx, true);
        WasmMemoryContentTable::insert_load_like(
            &raw mut (*this).memory,
            op_idx,
            PROCESS_WASM_ALLOCATE_ARRAY_OFFSET,
            WasmAllocateArrayOp::length(alloc_).base,
        );
    }
}

pub const PROCESS_WASM_ALLOCATE_ARRAY_OFFSET: i32 = ARRAY_LENGTH_FIELD_INDEX;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn process_wasm_allocate_struct(this: *mut Self, op_idx: OpIndex, alloc_: *const WasmAllocateStructOp) {
        SparseOpIndexSnapshotTable::<bool>::set(&raw mut (*this).non_aliasing_objects, op_idx, true);
    }

    pub unsafe fn process_string_as_wtf16(this: *mut Self, op_idx: OpIndex, op: *const StringAsWtf16Op) {
        let existing = WasmMemoryContentTable::find_load_like(
            &raw mut (*this).memory,
            StringAsWtf16Op::string(op).base,
            PROCESS_STRING_AS_WTF16_OFFSET,
        );
        if existing.valid() {
            *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = OpIndex::invalid();
        WasmMemoryContentTable::insert_load_like(
            &raw mut (*this).memory,
            StringAsWtf16Op::string(op).base,
            PROCESS_STRING_AS_WTF16_OFFSET,
            op_idx,
        );
    }
}

pub const PROCESS_STRING_AS_WTF16_OFFSET: i32 = STRING_AS_WTF16_INDEX;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn process_string_prepare_for_get_code_unit(
        this: *mut Self,
        op_idx: OpIndex,
        prep: *const StringPrepareForGetCodeUnitOp,
    ) {
        let existing = WasmMemoryContentTable::find_load_like(
            &raw mut (*this).memory,
            StringPrepareForGetCodeUnitOp::string(prep),
            PROCESS_STRING_PREPARE_FOR_GET_CODE_UNIT_OFFSET,
        );
        if existing.valid() {
            *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = OpIndex::invalid();
        WasmMemoryContentTable::insert_load_like(
            &raw mut (*this).memory,
            StringPrepareForGetCodeUnitOp::string(prep),
            PROCESS_STRING_PREPARE_FOR_GET_CODE_UNIT_OFFSET,
            op_idx,
        );
    }
}

pub const PROCESS_STRING_PREPARE_FOR_GET_CODE_UNIT_OFFSET: i32 = STRING_PREPARE_FOR_GET_CODEUNIT_INDEX;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn process_any_convert_extern(this: *mut Self, op_idx: OpIndex, convert: *const AnyConvertExternOp) {
        let existing = WasmMemoryContentTable::find_load_like(
            &raw mut (*this).memory,
            AnyConvertExternOp::object(convert).base,
            PROCESS_ANY_CONVERT_EXTERN_OFFSET,
        );
        if existing.valid() {
            *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = OpIndex::invalid();
        WasmMemoryContentTable::insert_load_like(
            &raw mut (*this).memory,
            AnyConvertExternOp::object(convert).base,
            PROCESS_ANY_CONVERT_EXTERN_OFFSET,
            op_idx,
        );
    }
}

pub const PROCESS_ANY_CONVERT_EXTERN_OFFSET: i32 = ANY_CONVERT_EXTERN_INDEX;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn process_assert_not_null(this: *mut Self, op_idx: OpIndex, assert_: *const AssertNotNullOp) {
        let existing = WasmMemoryContentTable::find_load_like(
            &raw mut (*this).memory,
            AssertNotNullOp::object(assert_).base,
            PROCESS_ASSERT_NOT_NULL_OFFSET,
        );
        if existing.valid() {
            *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = OpIndex::invalid();
        WasmMemoryContentTable::insert_load_like(
            &raw mut (*this).memory,
            AssertNotNullOp::object(assert_).base,
            PROCESS_ASSERT_NOT_NULL_OFFSET,
            op_idx,
        );
    }
}

pub const PROCESS_ASSERT_NOT_NULL_OFFSET: i32 = ASSERT_NOT_NULL_INDEX;

impl WasmLoadEliminationAnalyzer {
    /// Since we only loosely keep track of what can or can't alias, we assume that
    /// anything that was guaranteed to not alias with anything (because it's in
    /// {non_aliasing_objects}) can alias with anything when coming back from the
    /// call if it was an argument of the call.
    pub unsafe fn process_call(this: *mut Self, op_idx: OpIndex, op: *const CallOp) {
        // Not a builtin call, or not a builtin that we know doesn't invalidate
        // memory.
        Self::invalidate_all_non_aliasing_inputs(this, &raw const (*op).base.base);
        if !CallOp::effects(op).can_write() {
            return;
        }
        // The call could modify arbitrary memory, so we invalidate every
        // potentially-aliasing object.
        WasmMemoryContentTable::invalidate_maybe_aliasing(&raw mut (*this).memory);
    }

    pub unsafe fn invalidate_all_non_aliasing_inputs(this: *mut Self, op: *const Operation) {
        let range = Operation::inputs(op);
        for input in rt::values(range.begin(), range.end()) {
            Self::invalidate_if_alias(this, input);
        }
    }

    pub unsafe fn invalidate_if_alias(this: *mut Self, mut op_idx: OpIndex) {
        op_idx = WasmMemoryContentTable::resolve_base(&raw mut (*this).memory, op_idx);
        let mut key =
            SparseOpIndexSnapshotTable::<bool>::try_get_key_for(&raw const (*this).non_aliasing_objects, op_idx);
        if key.base.base.base.base.base.has_value()
            && *<SnapshotTable<bool>>::get(
                &raw const (*this).non_aliasing_objects.base,
                *OptionalBoolSnapshotTableKey::deref_mut(&raw mut key),
            )
        {
            // A known non-aliasing object was passed as input to an operation that
            // could create aliases (such as a Call or Store), so we have to consider
            // going forward that this object could actually have aliases.
            <SnapshotTable<bool>>::set_bool(
                &raw mut (*this).non_aliasing_objects.base,
                *OptionalBoolSnapshotTableKey::deref_mut(&raw mut key),
                false,
            );
        }
    }

    /// The only time an Allocate should flow into a word_binop is for Smi checks
    /// (which, by the way, should be removed by MachineOptimizationReducer (since
    /// Allocate never returns a Smi), but there is no guarantee that this happens
    /// before load elimination). So, there is no need to invalidate non-aliases, and
    /// we just DCHECK in this function that indeed, nothing else than a Smi check
    /// happens on non-aliasing objects.
    pub unsafe fn dcheck_word_binop(this: *mut Self, op_idx: OpIndex, binop: *const WordBinopOp) {}

    pub unsafe fn maybe_replace_phi(this: *mut Self, phi: *const PhiOp) -> OpIndex {
        let inputs = OperationT::<PhiOp>::inputs_const(phi as *const OperationT<PhiOp>);
        // This copies some of the functionality of {RequiredOptimizationReducer}:
        // Phis whose inputs are all the same value can be replaced by that value.
        // We need to have this logic here because interleaving it with other cases
        // of load elimination can unlock further optimizations: simplifying Phis
        // can allow elimination of more loads, which can then allow simplification
        // of even more Phis.
        let mut same_inputs = true;
        let first = WasmMemoryContentTable::resolve_base(&raw mut (*this).memory, *inputs.front());
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if WasmMemoryContentTable::resolve_base(&raw mut (*this).memory, *input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        OpIndex::invalid()
    }

    pub unsafe fn process_phi(this: *mut Self, op_idx: OpIndex, phi: *const PhiOp) {
        Self::invalidate_all_non_aliasing_inputs(this, &raw const (*phi).base.base);
        *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) =
            Self::maybe_replace_phi(this, phi);
    }

    pub unsafe fn finish_block(this: *mut Self, block: *const Block) {
        let a = WasmLoadEliminationAnalyzerSnapshot {
            alias_snapshot: <SnapshotTable<bool>>::seal(&raw mut (*this).non_aliasing_objects.base),
            memory_snapshot: SnapshotTableKeyDataOpIndex_2::seal_2(&raw mut (*this).memory.base.base),
        };
        optional::<WasmLoadEliminationAnalyzerSnapshot>::assign_v_3(
            FixedSidetableWasmLoadEliminationAnalyzerSnapshot::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(block),
            ),
            a,
        );
    }

    /// Seals the current snapshot, but discards it. This is used when considering
    /// whether a loop should be revisited or not: we recompute the loop header's
    /// snapshots, and then revisit the loop if the snapshots contain
    /// modifications. If the snapshots are unchanged, we discard them and don't
    /// revisit the loop.
    pub unsafe fn seal_and_discard(this: *mut Self) {
        <SnapshotTable<bool>>::seal(&raw mut (*this).non_aliasing_objects.base);
        SnapshotTableKeyDataOpIndex_2::seal_2(&raw mut (*this).memory.base.base);
    }

    pub unsafe fn store_loop_snapshot_in_forward_predecessor(this: *mut Self, loop_header: *const Block) {
        let non_aliasing_snapshot = <SnapshotTable<bool>>::seal(&raw mut (*this).non_aliasing_objects.base);
        let memory_snapshot = SnapshotTableKeyDataOpIndex_2::seal_2(&raw mut (*this).memory.base.base);
        optional::<WasmLoadEliminationAnalyzerSnapshot>::assign_v_3(
            FixedSidetableWasmLoadEliminationAnalyzerSnapshot::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(Block::neighboring_predecessor(Block::last_predecessor(loop_header))),
            ),
            WasmLoadEliminationAnalyzerSnapshot { alias_snapshot: non_aliasing_snapshot, memory_snapshot },
        );
        <SnapshotTable<bool>>::start_new_snapshot_snapshot_table_snapshot(
            &raw mut (*this).non_aliasing_objects.base,
            non_aliasing_snapshot,
            &NoChangeCallback { _empty: 0 },
        );
        ChangeTrackingSnapshotTableWasmMemoryContentTable::start_new_snapshot_snapshot_table_snapshot(
            &raw mut (*this).memory.base,
            memory_snapshot,
        );
    }

    /// Returns true if the loop's backedge already has snapshot data (meaning that
    /// it was already visited).
    pub unsafe fn backedge_has_snapshot(this: *const Self, loop_header: *const Block) -> bool {
        OptionalStorageBaseWasmLoadEliminationAnalyzerSnapshot::has_value_3(
            FixedSidetableWasmLoadEliminationAnalyzerSnapshot::index_const(
                &raw const (*this).block_to_snapshot_mapping.base,
                Block::index(Block::last_predecessor(loop_header)),
            ) as *const OptionalStorageBaseWasmLoadEliminationAnalyzerSnapshot,
        )
    }

    /// begin_block initializes the various SnapshotTables for {block}, and returns
    /// true if {block} is a loop that should be revisited.
    pub unsafe fn begin_block_no_for_loop_revisit(this: *mut Self, block: *const Block) -> bool {
        // Collect the snapshots of all predecessors.
        ZoneVector::<SnapshotTableSnapshot<bool>>::clear(&raw mut (*this).predecessor_alias_snapshots);
        ZoneVectorSnapshotTableSnapshot_3::clear(&raw mut (*this).predecessor_memory_snapshots);
        let range = Block::predecessors_iterable(block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let p = begin.deref();
                let mut pred_snapshots = *FixedSidetableWasmLoadEliminationAnalyzerSnapshot::index(
                    &raw mut (*this).block_to_snapshot_mapping.base,
                    Block::index(p),
                );
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                if !OptionalStorageBaseWasmLoadEliminationAnalyzerSnapshot::has_value_3(
                    &raw const pred_snapshots.base.base.base.base.base,
                ) {
                    break 'next;
                }
                // Note that the backedge snapshot of an inner loop in kFirstVisit will
                // also be taken into account if we are in the kSecondVisit of an outer
                // loop. The data in the backedge snapshot could be out-dated, but if it
                // is, then it's fine: if the backedge of the outer-loop was more
                // restrictive than its forward incoming edge, then the forward incoming
                // edge of the inner loop should reflect this restriction.
                ZoneVector::<SnapshotTableSnapshot<bool>>::push_back(
                    &raw mut (*this).predecessor_alias_snapshots,
                    &raw const (*optional::<WasmLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                        .alias_snapshot,
                );
                ZoneVectorSnapshotTableSnapshot_3::push_back(
                    &raw mut (*this).predecessor_memory_snapshots,
                    &raw const (*optional::<WasmLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                        .memory_snapshot,
                );
            }
            PredecessorIterator::inc(&raw mut begin);
        }
        // Note that predecessors are in reverse order, which means that the backedge
        // is at offset 0.
        let mut loop_needs_revisit = false;
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_aliases =
            WasmLoadEliminationAnalyzerBeginBlockClosure_2::<false> { loop_needs_revisit: &raw mut loop_needs_revisit };
        <SnapshotTable<bool>>::start_new_snapshot_with_change_callback::<
            WasmLoadEliminationAnalyzerBeginBlockClosure_2<false>,
            NoChangeCallback,
            (),
        >(
            &raw mut (*this).non_aliasing_objects.base,
            vector_of::<ZoneVector<SnapshotTableSnapshot<bool>>, SnapshotTableSnapshot<bool>>(
                &raw mut (*this).predecessor_alias_snapshots,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_aliases,
            &NoChangeCallback { _empty: 0 },
        );
        // Merging for {memory} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory =
            WasmLoadEliminationAnalyzerBeginBlockClosure::<false> { loop_needs_revisit: &raw mut loop_needs_revisit };
        ChangeTrackingSnapshotTableWasmMemoryContentTable::start_new_snapshot_with_merge_fun::<
            WasmLoadEliminationAnalyzerBeginBlockClosure<false>,
        >(
            &raw mut (*this).memory.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_3, SnapshotTableSnapshot<OpIndex, KeyData>>(
                &raw mut (*this).predecessor_memory_snapshots,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_memory,
        );
        if Block::is_loop(block) {
            return loop_needs_revisit;
        }
        false
    }

    pub unsafe fn begin_block_for_loop_revisit(this: *mut Self, block: *const Block) -> bool {
        // Collect the snapshots of all predecessors.
        ZoneVector::<SnapshotTableSnapshot<bool>>::clear(&raw mut (*this).predecessor_alias_snapshots);
        ZoneVectorSnapshotTableSnapshot_3::clear(&raw mut (*this).predecessor_memory_snapshots);
        let range = Block::predecessors_iterable(block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let p = begin.deref();
                let mut pred_snapshots = *FixedSidetableWasmLoadEliminationAnalyzerSnapshot::index(
                    &raw mut (*this).block_to_snapshot_mapping.base,
                    Block::index(p),
                );
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                if !OptionalStorageBaseWasmLoadEliminationAnalyzerSnapshot::has_value_3(
                    &raw const pred_snapshots.base.base.base.base.base,
                ) {
                    break 'next;
                }
                // Note that the backedge snapshot of an inner loop in kFirstVisit will
                // also be taken into account if we are in the kSecondVisit of an outer
                // loop. The data in the backedge snapshot could be out-dated, but if it
                // is, then it's fine: if the backedge of the outer-loop was more
                // restrictive than its forward incoming edge, then the forward incoming
                // edge of the inner loop should reflect this restriction.
                ZoneVector::<SnapshotTableSnapshot<bool>>::push_back(
                    &raw mut (*this).predecessor_alias_snapshots,
                    &raw const (*optional::<WasmLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                        .alias_snapshot,
                );
                ZoneVectorSnapshotTableSnapshot_3::push_back(
                    &raw mut (*this).predecessor_memory_snapshots,
                    &raw const (*optional::<WasmLoadEliminationAnalyzerSnapshot>::arrow_mut(&raw mut pred_snapshots))
                        .memory_snapshot,
                );
            }
            PredecessorIterator::inc(&raw mut begin);
        }
        // Note that predecessors are in reverse order, which means that the backedge
        // is at offset 0.
        let mut loop_needs_revisit = false;
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_aliases =
            WasmLoadEliminationAnalyzerBeginBlockClosure_2::<true> { loop_needs_revisit: &raw mut loop_needs_revisit };
        <SnapshotTable<bool>>::start_new_snapshot_with_change_callback::<
            WasmLoadEliminationAnalyzerBeginBlockClosure_2<true>,
            NoChangeCallback,
            (),
        >(
            &raw mut (*this).non_aliasing_objects.base,
            vector_of::<ZoneVector<SnapshotTableSnapshot<bool>>, SnapshotTableSnapshot<bool>>(
                &raw mut (*this).predecessor_alias_snapshots,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_aliases,
            &NoChangeCallback { _empty: 0 },
        );
        // Merging for {memory} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory =
            WasmLoadEliminationAnalyzerBeginBlockClosure::<true> { loop_needs_revisit: &raw mut loop_needs_revisit };
        ChangeTrackingSnapshotTableWasmMemoryContentTable::start_new_snapshot_with_merge_fun::<
            WasmLoadEliminationAnalyzerBeginBlockClosure<true>,
        >(
            &raw mut (*this).memory.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_3, SnapshotTableSnapshot<OpIndex, KeyData>>(
                &raw mut (*this).predecessor_memory_snapshots,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_memory,
        );
        ZoneVectorOpIndexPairOpIndex::clear(&raw mut (*this).phi_replacements_backups);
        // Back up and clear all existing loop Phi replacements. Clearing is
        // necessary because loop Phis can depend on each other, and are
        // conceptually processed in parallel.
        let range_2 = Graph::operation_indices((*this).graph, block);
        let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range_2);
        let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range_2);
        while begin_2.ne(end_2) {
            let op_idx = begin_2.deref();
            if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(Graph::get_mut((*this).graph, op_idx))
                && (*FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx)).valid()
            {
                ZoneVectorOpIndexPairOpIndex::push_back_move_3(
                    &raw mut (*this).phi_replacements_backups,
                    &mut pair::<OpIndex, OpIndex>::with_u1(
                        op_idx,
                        *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx),
                    ),
                );
                *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, op_idx) = OpIndex::invalid();
            }
            OpIndexIterator::inc(&raw mut begin_2);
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
        for at_3 in rt::each(
            ZoneVectorOpIndexPairOpIndex::begin(&raw mut (*this).phi_replacements_backups),
            ZoneVectorOpIndexPairOpIndex::end(&raw mut (*this).phi_replacements_backups),
        ) {
            let pair { first: phi_idx, second: backup } = *at_3;
            let phi = Operation::cast::<PhiOp>(Graph::get_mut((*this).graph, phi_idx)) as *const PhiOp;
            let new_replacement = Self::maybe_replace_phi(this, phi);
            *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, phi_idx) = new_replacement;
            if new_replacement.ne(backup) {
                loop_needs_revisit = true;
                break;
            }
        }
        if !loop_needs_revisit {
            // If we're not going to revisit, restore the replacements we had.
            for at_4 in rt::each(
                ZoneVectorOpIndexPairOpIndex::begin(&raw mut (*this).phi_replacements_backups),
                ZoneVectorOpIndexPairOpIndex::end(&raw mut (*this).phi_replacements_backups),
            ) {
                let pair { first: phi_idx, second: backup } = *at_4;
                *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, phi_idx) = backup;
            }
        } else {
            // Otherwise, clear the {replacements} (cf explanation above).
            for at_5 in rt::each(
                ZoneVectorOpIndexPairOpIndex::begin(&raw mut (*this).phi_replacements_backups),
                ZoneVectorOpIndexPairOpIndex::end(&raw mut (*this).phi_replacements_backups),
            ) {
                let phi_idx = (*at_5).first;
                *FixedOpIndexSidetable::<OpIndex>::index(&raw mut (*this).replacements, phi_idx) = OpIndex::invalid();
            }
        }
        if Block::is_loop(block) {
            return loop_needs_revisit;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationAnalyzerBeginBlockClosure_2<const FOR_LOOP_REVISIT: bool> {
    /// The backedge doesn't think that {key} is no-alias, but the loop
    /// header previously thought it was --> need to revisit.
    pub loop_needs_revisit: *mut bool,
}

impl WasmLoadEliminationAnalyzerBeginBlockClosure_2<false> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey<bool, NoKeyData>,
        predecessors: ConstVector<bool>,
    ) -> bool {
        all_of(predecessors)
    }
}

impl WasmLoadEliminationAnalyzerBeginBlockClosure_2<true> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey<bool, NoKeyData>,
        predecessors: ConstVector<bool>,
    ) -> bool {
        if *predecessors.index(1) && !*predecessors.index(0) {
            // The backedge doesn't think that {key} is no-alias, but the loop
            // header previously thought it was --> need to revisit.
            *(*this).loop_needs_revisit = true;
        }
        all_of(predecessors)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationAnalyzerBeginBlockClosure<const FOR_LOOP_REVISIT: bool> {
    /// {key} had a value in the loop header, but the backedge and the forward
    /// edge don't agree on its value, which means that the loop invalidated
    /// some memory data, and thus needs to be revisited.
    pub loop_needs_revisit: *mut bool,
}

impl WasmLoadEliminationAnalyzerBeginBlockClosure<true> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKeyKeyDataOpIndex_2,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        if (*predecessors.index(1)).valid() && (*predecessors.index(0)).ne(*predecessors.index(1)) {
            // {key} had a value in the loop header, but the backedge and the forward
            // edge don't agree on its value, which means that the loop invalidated
            // some memory data, and thus needs to be revisited.
            *(*this).loop_needs_revisit = true;
        }
        if all_equal(predecessors) { *predecessors.index(0) } else { OpIndex::invalid() }
    }
}

impl WasmLoadEliminationAnalyzerBeginBlockClosure<false> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKeyKeyDataOpIndex_2,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        if all_equal(predecessors) { *predecessors.index(0) } else { OpIndex::invalid() }
    }
}

impl Call_2<bool, ()> for WasmLoadEliminationAnalyzerBeginBlockClosure_2<false> {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: SnapshotTableKey<bool, NoKeyData>, predecessors: ConstVector<bool>) -> bool {
        WasmLoadEliminationAnalyzerBeginBlockClosure_2::<false>::call(this, key, predecessors)
    }
}

impl Call_2<bool, ()> for WasmLoadEliminationAnalyzerBeginBlockClosure_2<true> {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: SnapshotTableKey<bool, NoKeyData>, predecessors: ConstVector<bool>) -> bool {
        WasmLoadEliminationAnalyzerBeginBlockClosure_2::<true>::call(this, key, predecessors)
    }
}

impl Call<OpIndex, KeyData> for WasmLoadEliminationAnalyzerBeginBlockClosure<true> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: SnapshotTableKeyKeyDataOpIndex_2,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        WasmLoadEliminationAnalyzerBeginBlockClosure::<true>::call(this, key, predecessors)
    }
}

impl Call<OpIndex, KeyData> for WasmLoadEliminationAnalyzerBeginBlockClosure<false> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: SnapshotTableKeyKeyDataOpIndex_2,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        WasmLoadEliminationAnalyzerBeginBlockClosure::<false>::call(this, key, predecessors)
    }
}
