// Copyright 2022 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/container/internal/common_policy_traits.h

use crate::lib::memory::{AllocatorU32PairRegallocLoopInfo, allocator};
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    PairBlockIndex, PairHeapObjectTaggedConstHeapObject, PairStringBasicStringConstHeapEntry, PairU32ConstU8,
    piecewise_construct_t,
};
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::maglev::maglev_ir::{Phi, ValueNode};
use crate::src::maglev::maglev_regalloc::RegallocLoopInfo;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicyHeapEntry, FlatHashMapPolicyHeapObject, FlatHashMapPolicyVariable,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsRank2, CommonPolicyTraitsRank2RegallocLoopInfo, CommonPolicyTraitsRegallocLoopInfo,
    common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    MapSlotPolicyU8, MapSlotTypeHeapEntry, MapSlotTypeHeapObject, MapSlotTypeU8, MapSlotTypeVariable, map_slot_type,
};

impl common_policy_traits<FlatHashMapPolicyHeapObject> {
    /// PRECONDITION: `slot` is UNINITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_heap_object(
        alloc_: *mut allocator<PairHeapObjectTaggedConstHeapObject>,
        slot: *mut MapSlotTypeHeapObject,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*const TaggedHeapObject>,
        args_5: *mut tuple_5,
    ) {
        FlatHashMapPolicyHeapObject::construct_tuple_heap_object(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits<FlatHashSetPolicy<*mut ValueNode>> {
    #[inline]
    pub unsafe fn construct_value_node(
        alloc_: *mut ZoneAllocator<*mut ValueNode>,
        slot: *mut *mut ValueNode,
        args: *mut Phi,
    ) {
        FlatHashSetPolicy::<*mut ValueNode>::construct_value_node(alloc_, slot, args);
    }
}

impl common_policy_traits<MapSlotPolicyU8> {
    #[inline]
    pub unsafe fn construct_u32_pair_allocator_u32(
        alloc_: *mut allocator<PairU32ConstU8>,
        slot: *mut MapSlotTypeU8,
        args: *mut MapSlotTypeU8,
    ) {
        MapSlotPolicyU8::construct(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_u32_pair_allocator_piecewise_construct_t(
        alloc_: *mut allocator<PairU32ConstU8>,
        slot: *mut MapSlotTypeU8,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*const u32>,
        args_5: *mut tuple_5,
    ) {
        MapSlotPolicyU8::construct_ptr(alloc_, slot, args, args_4, args_5);
    }

    /// Transfers the `old_slot` to `new_slot`. Any memory allocated by the
    /// allocator inside `old_slot` to `new_slot` can be transferred.
    ///
    /// OPTIONAL: defaults to:
    ///
    ///     clone(new_slot, std::move(*old_slot));
    ///     destroy(old_slot);
    ///
    /// PRECONDITION: `new_slot` is UNINITIALIZED and `old_slot` is INITIALIZED
    /// POSTCONDITION: `new_slot` is INITIALIZED and `old_slot` is
    ///                UNINITIALIZED
    #[inline]
    pub unsafe fn transfer_u32_map_slot_policy(
        alloc_: *mut allocator<PairU32ConstU8>,
        new_slot: *mut MapSlotTypeU8,
        old_slot: *mut MapSlotTypeU8,
    ) {
        Self::transfer_impl_u32_map_slot_policy(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<MapSlotPolicyU8> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn element_u32(slot: *const MapSlotTypeU8) -> *const PairU32ConstU8 { MapSlotPolicyU8::element_2(slot) }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_u32_map_slot_policy(
        alloc_: *mut allocator<PairU32ConstU8>,
        new_slot: *mut MapSlotTypeU8,
        old_slot: *mut MapSlotTypeU8,
        p4: CommonPolicyTraitsRank2<MapSlotPolicyU8>,
    ) -> integral_constant<bool> {
        MapSlotPolicyU8::transfer::<0, { INLINE_SIZE_8 }>(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashMapPolicyHeapEntry> {
    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is UNINITIALIZED
    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_string(
        alloc_: *mut allocator<PairStringBasicStringConstHeapEntry>,
        slot: *mut MapSlotTypeHeapEntry,
    ) -> integral_constant<bool> {
        FlatHashMapPolicyHeapEntry::destroy_heap_entry(alloc_, slot)
    }
}

impl CommonPolicyTraitsRegallocLoopInfo {
    #[inline]
    pub unsafe fn transfer_u32_flat_hash_map_policy(
        alloc_: *mut AllocatorU32PairRegallocLoopInfo,
        new_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
        old_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
    ) {
        Self::transfer_impl_u32_flat_hash_map_policy(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2RegallocLoopInfo { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_u32_flat_hash_map_policy(
        alloc_: *mut AllocatorU32PairRegallocLoopInfo,
        new_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
        old_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
        p4: CommonPolicyTraitsRank2RegallocLoopInfo,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<u32, RegallocLoopInfo>::transfer_u32(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashMapPolicyVariable> {
    #[inline]
    pub unsafe fn transfer_block_index(
        alloc_: *mut ZoneAllocator<PairBlockIndex>,
        new_slot: *mut MapSlotTypeVariable,
        old_slot: *mut MapSlotTypeVariable,
    ) {
        Self::transfer_impl_block_index(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicyVariable> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_block_index(
        alloc_: *mut ZoneAllocator<PairBlockIndex>,
        new_slot: *mut MapSlotTypeVariable,
        old_slot: *mut MapSlotTypeVariable,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicyVariable>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicyVariable::transfer_block_index(alloc_, new_slot, old_slot)
    }
}
