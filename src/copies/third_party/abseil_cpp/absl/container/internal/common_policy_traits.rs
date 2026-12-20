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

use crate::lib::memory::{AllocatorHeapObjectTagged, AllocatorU32, allocator};
use crate::lib::optional::OptionalVariable;
use crate::lib::string::string;
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{pair, piecewise_construct_t};
use crate::src::base::small_vector::SmallVector;
use crate::src::compiler::turboshaft::index::BlockIndex;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::maglev::maglev_ir::{Phi, ValueNode};
use crate::src::maglev::maglev_regalloc::RegallocLoopInfo;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsHeapObject, CommonPolicyTraitsRank2, CommonPolicyTraitsRank2U8, CommonPolicyTraitsU8,
    common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{map_slot_policy, map_slot_type};

impl CommonPolicyTraitsHeapObject {
    /// PRECONDITION: `slot` is UNINITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_heap_object(
        alloc_: *mut AllocatorHeapObjectTagged,
        slot: *mut map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1<*const TaggedHeapObject>,
        args_3: *mut tuple_0,
    ) {
        FlatHashMapPolicy::<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>::construct_heap_object(
            alloc_, slot, args, args_2, args_3,
        );
    }
}

impl common_policy_traits<FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>> {
    #[inline]
    pub unsafe fn construct_phi(
        alloc_: *mut ZoneAllocator<pair<*mut ValueNode, *mut ValueNode>>,
        slot: *mut map_slot_type<*mut ValueNode, *mut ValueNode>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut *mut Phi>,
        args_3: *mut tuple_0,
    ) {
        FlatHashMapPolicy::<*mut ValueNode, *mut ValueNode>::construct_value_node(alloc_, slot, args, args_2, args_3);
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

impl CommonPolicyTraitsU8 {
    #[inline]
    pub unsafe fn construct_u32_map_slot_policy(
        alloc_: *mut AllocatorU32,
        slot: *mut map_slot_type<u32, SmallVector<u8, 8>>,
        args: *mut map_slot_type<u32, SmallVector<u8, 8>>,
    ) {
        map_slot_policy::<u32, SmallVector<u8, 8>>::construct(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_u32_tuple(
        alloc_: *mut AllocatorU32,
        slot: *mut map_slot_type<u32, SmallVector<u8, 8>>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1<*const u32>,
        args_3: *mut tuple_0,
    ) {
        map_slot_policy::<u32, SmallVector<u8, 8>>::construct_ptr::<{ INLINE_SIZE_8 }>(
            alloc_, slot, args, args_2, args_3,
        );
    }

    #[inline]
    pub unsafe fn construct_u32_move(
        alloc_: *mut AllocatorU32,
        slot: *mut map_slot_type<u32, SmallVector<u8, 8>>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut u32>,
        args_3: *mut tuple_0,
    ) {
        map_slot_policy::<u32, SmallVector<u8, 8>>::construct_ptr_u32(alloc_, slot, args, args_2, args_3);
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
        alloc_: *mut AllocatorU32,
        new_slot: *mut map_slot_type<u32, SmallVector<u8, 8>>,
        old_slot: *mut map_slot_type<u32, SmallVector<u8, 8>>,
    ) {
        Self::transfer_impl_u32_map_slot_policy(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2U8 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn element_u32(
        slot: *const map_slot_type<u32, SmallVector<u8, 8>>,
    ) -> *const pair<u32, SmallVector<u8, 8>> {
        map_slot_policy::<u32, SmallVector<u8, 8>>::element(slot)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_u32_map_slot_policy(
        alloc_: *mut AllocatorU32,
        new_slot: *mut map_slot_type<u32, SmallVector<u8, 8>>,
        old_slot: *mut map_slot_type<u32, SmallVector<u8, 8>>,
        p4: CommonPolicyTraitsRank2U8,
    ) -> false_type {
        map_slot_policy::<u32, SmallVector<u8, 8>>::transfer::<0>(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashMapPolicy<string, *mut HeapEntry>> {
    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is UNINITIALIZED
    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_string(
        alloc_: *mut allocator<pair<string, *mut HeapEntry>>,
        slot: *mut map_slot_type<string, *mut HeapEntry>,
    ) -> false_type {
        FlatHashMapPolicy::<string, *mut HeapEntry>::destroy_heap_entry(alloc_, slot)
    }
}

impl common_policy_traits<FlatHashMapPolicy<u32, RegallocLoopInfo>> {
    #[inline]
    pub unsafe fn transfer_u32_flat_hash_map_policy(
        alloc_: *mut allocator<pair<u32, RegallocLoopInfo>>,
        new_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
        old_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
    ) {
        Self::transfer_impl_u32_flat_hash_map_policy(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<u32, RegallocLoopInfo>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_u32_flat_hash_map_policy(
        alloc_: *mut allocator<pair<u32, RegallocLoopInfo>>,
        new_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
        old_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<u32, RegallocLoopInfo>>,
    ) -> false_type {
        FlatHashMapPolicy::<u32, RegallocLoopInfo>::transfer_u32(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashMapPolicy<BlockIndex, OptionalVariable>> {
    #[inline]
    pub unsafe fn transfer_block_index(
        alloc_: *mut ZoneAllocator<pair<BlockIndex, OptionalVariable>>,
        new_slot: *mut map_slot_type<BlockIndex, OptionalVariable>,
        old_slot: *mut map_slot_type<BlockIndex, OptionalVariable>,
    ) {
        Self::transfer_impl_block_index(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<BlockIndex, OptionalVariable>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_block_index(
        alloc_: *mut ZoneAllocator<pair<BlockIndex, OptionalVariable>>,
        new_slot: *mut map_slot_type<BlockIndex, OptionalVariable>,
        old_slot: *mut map_slot_type<BlockIndex, OptionalVariable>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<BlockIndex, OptionalVariable>>,
    ) -> false_type {
        FlatHashMapPolicy::<BlockIndex, OptionalVariable>::transfer_block_index(alloc_, new_slot, old_slot)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../../../../embed/src/copies/third_party/abseil_cpp/absl/container/internal/common_policy_traits.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
