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

use std::marker::PhantomData;
use crate::lib::memory::AllocatorU32;
use crate::lib::optional::OptionalVariable;
use crate::lib::type_traits::false_type;
use crate::lib::utility::{PairBasicBlock, pair};
use crate::src::base::small_vector::SmallVector;
use crate::src::compiler::turboshaft::index::BlockIndex;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyPhi};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsRank2, CommonPolicyTraitsRank2U8, CommonPolicyTraitsU8, common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    MapSlotTypePhi, map_slot_policy, map_slot_type,
};
use rt::{Place as _, Ptr, Text as _};

impl common_policy_traits<FlatHashMapPolicyPhi> {
    /// PRECONDITION: `slot` is UNINITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_basic_block(
        alloc_: Ptr<ZoneAllocator<PairBasicBlock>>,
        slot: Ptr<MapSlotTypePhi>,
        args: Ptr<Ptr<BasicBlock>>,
        args_2: Ptr<Ptr<rt::c_void>>,
    ) {
        FlatHashMapPolicyPhi::construct_basic_block(alloc_, slot, args, args_2);
    }
}

impl CommonPolicyTraitsU8 {
    #[inline]
    pub unsafe fn construct_void(
        alloc_: Ptr<AllocatorU32>,
        slot: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>,
        args: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>,
    ) {
        map_slot_policy::<u32, SmallVector<u8, 8>>::construct(alloc_, slot, args);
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
    pub unsafe fn transfer_u32(
        alloc_: Ptr<AllocatorU32>,
        new_slot: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>,
        old_slot: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>,
    ) {
        Self::transfer_impl_u32(alloc_, new_slot, old_slot, CommonPolicyTraitsRank2U8 { _empty: 0, _of: PhantomData });
    }

    #[inline]
    pub unsafe fn element_u32(slot: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>) -> Ptr<pair<u32, SmallVector<u8, 8>>> {
        map_slot_policy::<u32, SmallVector<u8, 8>>::element(slot)
    }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_u32(
        alloc_: Ptr<AllocatorU32>,
        new_slot: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>,
        old_slot: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>,
        p4: CommonPolicyTraitsRank2U8,
    ) -> false_type {
        map_slot_policy::<u32, SmallVector<u8, 8>>::transfer::<pair<u32, SmallVector<u8, 8>>, { INLINE_SIZE_8 }, 8>(
            alloc_, new_slot, old_slot,
        )
    }
}

impl common_policy_traits<FlatHashMapPolicy<BlockIndex, OptionalVariable>> {
    #[inline]
    pub unsafe fn transfer_block_index(
        alloc_: Ptr<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>,
        new_slot: Ptr<map_slot_type<BlockIndex, OptionalVariable>>,
        old_slot: Ptr<map_slot_type<BlockIndex, OptionalVariable>>,
    ) {
        Self::transfer_impl_block_index(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<BlockIndex, OptionalVariable>> { _empty: 0, _of: PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_block_index(
        alloc_: Ptr<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>,
        new_slot: Ptr<map_slot_type<BlockIndex, OptionalVariable>>,
        old_slot: Ptr<map_slot_type<BlockIndex, OptionalVariable>>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<BlockIndex, OptionalVariable>>,
    ) -> false_type {
        FlatHashMapPolicy::<BlockIndex, OptionalVariable>::transfer_block_index(alloc_, new_slot, old_slot)
    }
}
