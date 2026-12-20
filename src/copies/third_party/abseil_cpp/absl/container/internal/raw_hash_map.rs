// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/container/internal/raw_hash_map.h

use crate::imports::throw_std_out_of_range;
use crate::lib::string::basic_string;
use crate::lib::tuple::{forward_as_tuple_10, forward_as_tuple_2};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairHeapObjectTaggedConstHeapObject, PairRawHashSetIterator_6,
    PairU32ConstSnapshotTableSnapshot, pair,
};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTableKey, SnapshotTableSnapshot};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{Phi, ValueNode};
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVectorPhi;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyBase, FlatHashMapPolicyHeapEntry, FlatHashMapPolicySnapshotTableSnapshotU32,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    MapSlotTypeHeapEntry, MapSlotTypeHeapObject, MapSlotTypeOpIndexZoneVector, MapSlotTypeSnapshotTableSnapshotU32,
    MapSlotTypeValueNode, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    RawHashMapBasePage, RawHashMapBasicBlockPhi, RawHashMapFlatHashMapPolicy, RawHashMapHeapEntryHeapObjectHeader,
    RawHashMapOpIndexPairZoneAllocatorBlockIndex, RawHashMapOpIndexPairZoneAllocatorOpIndex, RawHashMapPhiValueNode,
    RawHashMapString, RawHashMapU32, RawHashMapValueNodeValueNode,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBasePage, RawHashSetBasicBlockPtrPairZoneAllocatorPhi, RawHashSetHeapEntryHeapObjectHeader,
    RawHashSetHeapObject, RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyPhi, RawHashSetIteratorHeapObject,
    RawHashSetIteratorHeapObjectHeaderPtrFlatHashMapPolicyHeapEntry, RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex,
    RawHashSetOpIndexPairZoneAllocatorBlockIndex, RawHashSetOpIndexPairZoneAllocatorOpIndex,
    RawHashSetPhiPtrPairZoneAllocatorValueNode, RawHashSetString, RawHashSetU32,
    RawHashSetValueNodePtrPairZoneAllocatorValueNode, raw_hash_set,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

impl RawHashMapBasePage {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { base: RawHashSetBasePage::new_move(p1 as *mut RawHashSetBasePage), _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map {
    pub base: RawHashSetHeapObject,
}

impl raw_hash_map {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RawHashSetHeapObject::destroy(this as *mut RawHashSetHeapObject); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: RawHashSetHeapObject::new::<false>() } }

    #[inline]
    pub unsafe fn try_emplace(this: *mut Self, k: *const TaggedHeapObject) -> pair<RawHashSetIteratorHeapObject, bool> {
        Self::try_emplace_impl(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_impl(
        this: *mut Self,
        k: *const TaggedHeapObject,
    ) -> pair<RawHashSetIteratorHeapObject, bool> {
        let res = RawHashSetHeapObject::find_or_prepare_insert::<
            TaggedHeapObject,
            MapSlotTypeHeapObject,
            PairHeapObjectTaggedConstHeapObject,
            FlatHashMapPolicyBase,
        >(this as *mut RawHashSetHeapObject, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            RawHashSetHeapObject::emplace_at_piecewise_construct_t(
                this as *mut RawHashSetHeapObject,
                res.first,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_10::<*const TaggedHeapObject>(k),
                &mut forward_as_tuple_2(),
            );
        }
        pair::with_u1(
            RawHashSetHeapObject::non_iterable_iterator_at_slot::<MapSlotTypeHeapObject>(
                this as *mut RawHashSetHeapObject,
                res.first,
            ),
            res.second,
        )
    }
}

impl RawHashMapOpIndexPairZoneAllocatorBlockIndex {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        RawHashSetOpIndexPairZoneAllocatorBlockIndex::assign_move(
            this as *mut RawHashSetOpIndexPairZoneAllocatorBlockIndex,
            p1 as *mut RawHashSetOpIndexPairZoneAllocatorBlockIndex,
        );
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base: RawHashSetOpIndexPairZoneAllocatorBlockIndex::new_move::<map_slot_type<OpIndex, BlockIndex>>(
                p1 as *mut RawHashSetOpIndexPairZoneAllocatorBlockIndex,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl RawHashMapString {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { RawHashSetString::destroy_string(this as *mut RawHashSetString); }
}

impl RawHashMapBasicBlockPhi {
    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace_basic_block(
        this: *mut Self,
        k: *mut *mut BasicBlock,
        args: *mut *mut rt::c_void,
    ) -> pair<RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyPhi, bool> {
        Self::try_emplace_impl_basic_block(this, k, args)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_basic_block(
        this: *mut Self,
        k: *mut *mut BasicBlock,
        args: *mut *mut rt::c_void,
    ) -> pair<RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyPhi, bool> {
        let res = RawHashSetBasicBlockPtrPairZoneAllocatorPhi::find_or_prepare_insert::<
            *mut BasicBlock,
            map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>,
            (),
            FlatHashMapPolicyBase,
        >(this as *mut RawHashSetBasicBlockPtrPairZoneAllocatorPhi, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            RawHashSetBasicBlockPtrPairZoneAllocatorPhi::emplace_at_move::<*mut rt::c_void, *mut *mut BasicBlock>(
                this as *mut RawHashSetBasicBlockPtrPairZoneAllocatorPhi,
                res.first,
                k,
                args,
            );
        }
        pair::with_u1(
            RawHashSetBasicBlockPtrPairZoneAllocatorPhi::non_iterable_iterator_at_slot::<
                map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>,
            >(this as *mut RawHashSetBasicBlockPtrPairZoneAllocatorPhi, res.first),
            res.second,
        )
    }
}

impl RawHashMapFlatHashMapPolicy<FlatHashMapPolicyHeapEntry> {
    #[inline]
    pub unsafe fn try_emplace_k_str(this: *mut Self, k: *const *const i8) -> PairRawHashSetIterator_6 {
        Self::try_emplace_impl_str(this, k)
    }

    #[inline]
    pub unsafe fn index_key_str(this: *mut Self, key: *const *const i8) -> *mut *mut HeapEntry {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<basic_string<i8>, *mut HeapEntry>(
            raw_hash_set::<FlatHashMapPolicyHeapEntry>::unchecked_deref(Self::try_emplace_k_str(this, key).first),
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_str(this: *mut Self, k: *const *const i8) -> PairRawHashSetIterator_6 {
        let res = raw_hash_set::<FlatHashMapPolicyHeapEntry>::find_or_prepare_insert_string_flat_hash_map_policy(
            this as *mut raw_hash_set<FlatHashMapPolicyHeapEntry>,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set::<FlatHashMapPolicyHeapEntry>::emplace_at_map_slot_type_ptr::<*const i8>(
                this as *mut raw_hash_set<FlatHashMapPolicyHeapEntry>,
                res.first,
                k,
                &mut std::ptr::null_mut::<HeapEntry>(),
            );
        }
        PairRawHashSetIterator_6::with_u1(
            raw_hash_set::<FlatHashMapPolicyHeapEntry>::non_iterable_iterator_at_slot::<MapSlotTypeHeapEntry>(
                this as *mut raw_hash_set<FlatHashMapPolicyHeapEntry>,
                res.first,
            ),
            res.second,
        )
    }
}

impl RawHashMapOpIndexPairZoneAllocatorOpIndex {
    #[inline]
    pub unsafe fn try_emplace_op_index(
        this: *mut Self,
        k: *const OpIndex,
        args: *mut *mut Zone,
    ) -> pair<RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex, bool> {
        Self::try_emplace_impl_op_index(this, k, args)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_op_index(
        this: *mut Self,
        k: *const OpIndex,
        args: *mut *mut Zone,
    ) -> pair<RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex, bool> {
        let res = RawHashSetOpIndexPairZoneAllocatorOpIndex::find_or_prepare_insert::<
            OpIndex,
            MapSlotTypeOpIndexZoneVector,
            (),
            FlatHashMapPolicyBase,
        >(this as *mut RawHashSetOpIndexPairZoneAllocatorOpIndex, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            RawHashSetOpIndexPairZoneAllocatorOpIndex::emplace_at::<
                *const OpIndex,
                *mut Zone,
                *const OpIndex,
                *mut *mut Zone,
            >(this as *mut RawHashSetOpIndexPairZoneAllocatorOpIndex, res.first, k, args);
        }
        pair::with_u1(
            RawHashSetOpIndexPairZoneAllocatorOpIndex::non_iterable_iterator_at_slot::<MapSlotTypeOpIndexZoneVector>(
                this as *mut RawHashSetOpIndexPairZoneAllocatorOpIndex,
                res.first,
            ),
            res.second,
        )
    }
}

impl RawHashMapFlatHashMapPolicy<FlatHashMapPolicySnapshotTableSnapshotU32> {
    #[inline]
    pub unsafe fn at(this: *mut Self, key: *const u32) -> *mut SnapshotTableSnapshot<*mut ValueNode> {
        let it = raw_hash_set::<FlatHashMapPolicySnapshotTableSnapshotU32>::find::<
            u32,
            MapSlotTypeSnapshotTableSnapshotU32,
            PairU32ConstSnapshotTableSnapshot,
            FlatHashMapPolicyBase,
            Hash<u32>,
        >(this as *mut raw_hash_set<FlatHashMapPolicySnapshotTableSnapshotU32>, key);
        if raw_hash_set::<FlatHashMapPolicySnapshotTableSnapshotU32>::unchecked_equals(
            it,
            raw_hash_set::<FlatHashMapPolicySnapshotTableSnapshotU32>::end::<MapSlotTypeSnapshotTableSnapshotU32>(
                this as *mut raw_hash_set<FlatHashMapPolicySnapshotTableSnapshotU32>,
            ),
        ) {
            throw_std_out_of_range(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<u32, SnapshotTableSnapshot<*mut ValueNode>>(raw_hash_set::<
            FlatHashMapPolicySnapshotTableSnapshotU32,
        >::unchecked_deref(it))
    }
}

impl RawHashMapU32 {
    #[inline]
    pub unsafe fn at_wasm_code_pointer(this: *const Self, key: *const WasmCodePointer) -> *const u32 {
        let it = RawHashSetU32::find_const::<
            WasmCodePointer,
            map_slot_type<WasmCodePointer, u32>,
            (),
            (),
            Hash<WasmCodePointer>,
        >(this as *const RawHashSetU32, key);
        if RawHashSetU32::unchecked_equals_const_iterator(
            it,
            RawHashSetU32::end_const::<map_slot_type<WasmCodePointer, u32>>(this as *const RawHashSetU32),
        ) {
            throw_std_out_of_range(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value_2::<WasmCodePointer, u32>(RawHashSetU32::unchecked_deref_const_iterator(it))
    }
}

impl RawHashMapPhiValueNode {
    #[inline]
    pub unsafe fn at_phi(
        this: *const Self,
        key: *const *mut Phi,
    ) -> *const SnapshotTableKey<*mut ValueNode, NoKeyData> {
        let it = RawHashSetPhiPtrPairZoneAllocatorValueNode::find_const::<
            *mut Phi,
            MapSlotTypeValueNode,
            FlatHashMapPolicyBase,
        >(this as *const RawHashSetPhiPtrPairZoneAllocatorValueNode, key);
        if RawHashSetPhiPtrPairZoneAllocatorValueNode::unchecked_equals_const_iterator(
            it,
            RawHashSetPhiPtrPairZoneAllocatorValueNode::end_const::<MapSlotTypeValueNode>(
                this as *const RawHashSetPhiPtrPairZoneAllocatorValueNode,
            ),
        ) {
            throw_std_out_of_range(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value_2::<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>(
            RawHashSetPhiPtrPairZoneAllocatorValueNode::unchecked_deref_const_iterator(it),
        )
    }
}

impl RawHashMapValueNodeValueNode {
    #[inline]
    pub unsafe fn index_phi(this: *mut Self, key: *mut *mut Phi) -> *mut *mut ValueNode {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut ValueNode, *mut ValueNode>(
            RawHashSetValueNodePtrPairZoneAllocatorValueNode::unchecked_deref(
                Self::try_emplace::<*mut Phi, *mut *mut Phi>(this, key).first,
            ),
        )
    }
}

impl RawHashMapHeapEntryHeapObjectHeader {
    #[inline]
    pub unsafe fn try_emplace_impl_heap_object_header(
        this: *mut Self,
        k: *mut *const HeapObjectHeader,
    ) -> pair<RawHashSetIteratorHeapObjectHeaderPtrFlatHashMapPolicyHeapEntry, bool> {
        let res = RawHashSetHeapEntryHeapObjectHeader::find_or_prepare_insert_heap_object_header(
            this as *mut RawHashSetHeapEntryHeapObjectHeader,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            RawHashSetHeapEntryHeapObjectHeader::emplace_at::<
                *mut *const HeapObjectHeader,
                *mut HeapEntry,
                *const HeapObjectHeader,
                *mut HeapEntry,
            >(
                this as *mut RawHashSetHeapEntryHeapObjectHeader, res.first, k, &mut std::ptr::null_mut::<HeapEntry>()
            );
        }
        pair::with_u1(
            RawHashSetHeapEntryHeapObjectHeader::non_iterable_iterator_at_slot::<
                map_slot_type<*const HeapObjectHeader, *mut HeapEntry>,
            >(this as *mut RawHashSetHeapEntryHeapObjectHeader, res.first),
            res.second,
        )
    }
}
