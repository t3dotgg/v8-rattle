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

use crate::lib::utility;
use crate::lib::memory::{AllocatorU32, ConstructAtChunkSourceChunk, ConstructWithU1, Destroy, DestroyAt, allocator};
use crate::lib::new::launder;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{pair, piecewise_construct_t};
use crate::lib::vector::vector;
use crate::src::base::iterator::New;
use crate::src::base::small_vector::SmallVector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{DestroyWithAlloc, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{map_slot_policy, map_slot_type};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
#[cfg(feature = "torque_base")]
use crate::lib::memory::AllocatorUsizePairItem;
#[cfg(feature = "torque_base")]
use crate::lib::set::SetItem;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, Symbol};
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::internal::node_slot_policy::{
    DeleteElement, NodeSlotPolicyUsize, node_slot_policy,
};
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy;
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy;
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::memory::AllocatorFastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::utility::PairStringBasicStringMoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyMoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeMoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "v8")]
use crate::include::cppgc::trace_trait::TraceDescriptor;
#[cfg(feature = "v8")]
use crate::lib::memory::{AllocatorHeapObjectTagged, AllocatorPhi};
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalVariable;
#[cfg(feature = "v8")]
use crate::lib::utility::{PairMutablePage, PairStringV};
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::Instruction;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector::InstructionSelectorSum;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    BaseData, MapMaskAndOr, MemoryAddress, OffsetListTraits,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, MaybeSnapshot, NoKeyData, SnapshotTableKey, SnapshotTableKeyOpIndex, SnapshotTableKeyStoreObservability,
    SnapshotTableSnapshot,
};
#[cfg(feature = "v8")]
use crate::src::copies::base::small_vector::INLINE_SIZE_1;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle_2;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_snapshot::WrapperInfo;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register::Register;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::{GapMoveTargets, GapMoveTargetsRegister};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerNodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, NodeBase, Phi, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::RegallocLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::union::UnionCppGCManagedBase;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocatorBasicBlock, ZoneAllocatorDeoptFrame, ZoneAllocatorI32OpIndex, ZoneAllocatorNodeBase,
    ZoneAllocatorOpIndexPair,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyElidedStringPart, FlatHashMapPolicyTypedSlots,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    MapSlotTypeElidedStringPart, MapSlotTypeTypedSlots,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{AllocatorStringPairFn, Destroy_2};

/// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits<Policy> {
    pub _empty: u8,
    pub _of: PhantomData<Policy>,
}

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsFn = common_policy_traits<
    FlatHashMapPolicy<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsOpIndex =
    common_policy_traits<FlatHashMapPolicy<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsStoreObservability =
    common_policy_traits<FlatHashMapPolicy<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsPhi = common_policy_traits<FlatHashMapPolicy<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>>;

#[cfg(not(feature = "libv8.so"))]
pub type CommonPolicyTraitsFnPair =
    common_policy_traits<FlatHashMapPolicy<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsHeapObject =
    common_policy_traits<FlatHashMapPolicy<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsBool = common_policy_traits<FlatHashMapPolicy<OpIndex, SnapshotTableKey<bool, NoKeyData>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsMapMaskAndOr =
    common_policy_traits<FlatHashMapPolicy<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsValueType =
    common_policy_traits<FlatHashMapPolicy<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsMaybeSnapshot =
    common_policy_traits<FlatHashMapPolicy<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRegister = common_policy_traits<FlatHashMapPolicy<Ptr<DeoptFrame>, pair<Register, i32>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsSnapshotTableSnapshot =
    common_policy_traits<FlatHashMapPolicy<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsValueNode =
    common_policy_traits<FlatHashMapPolicy<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>>;

pub type CommonPolicyTraitsU8 = common_policy_traits<map_slot_policy<u32, SmallVector<u8, 8>>>;

/// Use go/ranked-overloads for dispatching.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonPolicyTraitsRank0<Policy> {
    pub _empty: u8,
    pub _of: PhantomData<Policy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonPolicyTraitsRank1<Policy> {
    pub _empty: u8,
    pub _of: PhantomData<Policy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonPolicyTraitsRank2<Policy> {
    pub _empty: u8,
    pub _of: PhantomData<Policy>,
}

impl<T: Copy, U: Copy> common_policy_traits<FlatHashMapPolicy<T, U>> {
    /// PRECONDITION: `slot` is UNINITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_3<Alloc: Copy, Args0: Copy, Args1: Copy, V: Copy, W: Copy>(
        alloc_: Ptr<Alloc>,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<V>,
        args_2: Ptr<W>,
    ) where
        map_slot_policy<T, U>: flat_hash_map::Construct<Alloc, T, U, V, W, Args0, Args1>,
    {
        FlatHashMapPolicy::<T, U>::construct::<Alloc, Args0, Args1, V, W>(alloc_, slot, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_allocator<Args0: Copy, Args1: Copy, V: Copy, W: Copy>(
        alloc_: Ptr<allocator<pair<T, U>>>,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<V>,
        args_2: Ptr<W>,
    ) where
        pair<T, U>: New<V, Ptr<W>, Args0, Args1> + New<V, Ptr<W>, Args0, Args1>,
    {
        FlatHashMapPolicy::<T, U>::construct_allocator::<Args0, Args1, V, W>(alloc_, slot, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_tuple(
        alloc_: Ptr<allocator<pair<T, U>>>,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<T>>>,
        args_3: Ptr<tuple_0>,
    ) where
        pair<T, U>: utility::Construct<T, Ptr<T>> + utility::Construct<T, Ptr<T>>,
    {
        FlatHashMapPolicy::<T, U>::construct_tuple(alloc_, slot, args, args_2, args_3);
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
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_allocator<const N: bool>(
        alloc_: Ptr<allocator<pair<T, U>>>,
        new_slot: Ptr<map_slot_type<T, U>>,
        old_slot: Ptr<map_slot_type<T, U>>,
    ) where
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, false>,
    {
        Self::transfer_impl_allocator::<N>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: PhantomData },
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_ptr<V: Copy, const N: usize, const M: usize>(
        alloc_: Ptr<allocator<V>>,
        new_slot: Ptr<map_slot_type<T, U>>,
        old_slot: Ptr<map_slot_type<T, U>>,
    ) where
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, N, M, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, N, M, false>,
        pair<T, U>: Destroy + Destroy,
    {
        Self::transfer_impl_ptr::<V, N, M>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: PhantomData },
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_zone_allocator<const N: bool>(
        alloc_: Ptr<ZoneAllocator<pair<T, U>>>,
        new_slot: Ptr<map_slot_type<T, U>>,
        old_slot: Ptr<map_slot_type<T, U>>,
    ) where
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, false>,
    {
        Self::transfer_impl_zone_allocator::<N>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: PhantomData },
        );
    }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_allocator<const N: bool>(
        alloc_: Ptr<allocator<pair<T, U>>>,
        new_slot: Ptr<map_slot_type<T, U>>,
        old_slot: Ptr<map_slot_type<T, U>>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<T, U>>,
    ) -> false_type
    where
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, false>,
    {
        FlatHashMapPolicy::<T, U>::transfer_allocator::<N>(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_ptr<V: Copy, const N: usize, const M: usize>(
        alloc_: Ptr<allocator<V>>,
        new_slot: Ptr<map_slot_type<T, U>>,
        old_slot: Ptr<map_slot_type<T, U>>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<T, U>>,
    ) -> false_type
    where
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, N, M, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, N, M, false>,
        pair<T, U>: Destroy + Destroy,
    {
        FlatHashMapPolicy::<T, U>::transfer_ptr::<V, N, M>(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_zone_allocator<const N: bool>(
        alloc_: Ptr<ZoneAllocator<pair<T, U>>>,
        new_slot: Ptr<map_slot_type<T, U>>,
        old_slot: Ptr<map_slot_type<T, U>>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<T, U>>,
    ) -> false_type
    where
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, false>,
    {
        FlatHashMapPolicy::<T, U>::transfer_zone_allocator::<N>(alloc_, new_slot, old_slot)
    }
}

impl<Policy: Copy> common_policy_traits<Policy> {
    #[inline]
    pub unsafe fn construct_2<Alloc: Copy, Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        alloc_: Ptr<Alloc>,
        slot: Ptr<T>,
        args: U,
        args_2: V,
        args_3: W,
    ) where
        X: ConstructAllocateOp<Alloc, T, U, V, W, tuple_1<Ptr<Y>>, Args2>,
    {
        <X as ConstructAllocateOp<Alloc, T, U, V, W, tuple_1<Ptr<Y>>, Args2>>::construct(
            alloc_, slot, args, args_2, args_3,
        );
    }

    #[inline]
    pub unsafe fn construct<Alloc: Copy, Args0: Copy, T: Copy, U: Copy, V: Copy>(
        alloc_: Ptr<Alloc>,
        slot: Ptr<T>,
        args: U,
    ) where
        V: Construct<Alloc, T, U, Args0>,
    {
        <V as Construct<Alloc, T, U, Args0>>::construct(alloc_, slot, args);
    }

    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is UNINITIALIZED
    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy<Alloc: Copy, T: Copy>(alloc_: Ptr<Alloc>, slot: Ptr<T>) -> false_type
    where
        Policy: DestroyWithAlloc<Alloc, T>,
    {
        <Policy as DestroyWithAlloc<Alloc, T>>::destroy(alloc_, slot)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn destroy_allocator<T: Copy>(alloc_: Ptr<allocator<T>>, slot: Ptr<Ptr<T>>)
    where
        Policy: DeleteElement<T, allocator<T>>,
    {
        node_slot_policy::<Ptr<T>, Policy>::destroy(alloc_, slot);
    }

    #[inline]
    pub unsafe fn transfer<Alloc: Copy, T: Copy, U: Copy, const N: bool>(
        alloc_: Ptr<Alloc>,
        new_slot: Ptr<T>,
        old_slot: Ptr<T>,
    ) where
        U: Transfer<Alloc, T, N>,
    {
        Self::transfer_impl::<_, _, U, N>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<Policy> { _empty: 0, _of: PhantomData },
        );
    }

    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    /// Note: we use remove_const_t so that the two overloads have different args
    /// in the case of sets with explicitly const value_types.
    #[inline]
    pub unsafe fn element<T: Copy, U: Copy, V: Copy>(slot: Ptr<T>) -> Ptr<U>
    where
        V: Element<T, U>,
    {
        <V as Element<T, U>>::element(slot)
    }

    #[inline]
    pub unsafe fn transfer_uses_memcpy<const N: bool>() -> bool { N }

    /// Returns true if destroy is trivial and can be omitted.
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator() -> bool { true }

    #[inline]
    pub unsafe fn destroy_is_trivial() -> bool { false }

    #[inline]
    pub unsafe fn transfer_impl<Alloc: Copy, T: Copy, U: Copy, const N: bool>(
        alloc_: Ptr<Alloc>,
        new_slot: Ptr<T>,
        old_slot: Ptr<T>,
        p4: CommonPolicyTraitsRank2<Policy>,
    ) -> false_type
    where
        U: Transfer<Alloc, T, N>,
    {
        <U as Transfer<Alloc, T, N>>::transfer(alloc_, new_slot, old_slot)
    }
}

impl<T: Copy, Args1: Copy> common_policy_traits<FlatHashMapPolicy<T, Args1>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_zone_allocator<Args0: Copy>(
        alloc_: Ptr<ZoneAllocator<pair<T, Args1>>>,
        slot: Ptr<map_slot_type<T, Args1>>,
        args: Ptr<T>,
        args_2: Ptr<Args1>,
    ) where
        pair<T, Args1>: ConstructWithU1<T, Args1, Args0, Args1> + ConstructWithU1<T, Args1, Args0, Args1>,
    {
        FlatHashMapPolicy::<T, Args1>::construct_zone_allocator::<Args0>(alloc_, slot, args, args_2);
    }
}

impl CommonPolicyTraitsU8 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_tuple(
        alloc_: Ptr<AllocatorU32>,
        slot: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<u32>>>,
        args_3: Ptr<tuple_0>,
    ) {
        map_slot_policy::construct_ptr(alloc_, slot, args, args_2, args_3);
    }
}

impl<T: Copy> common_policy_traits<FlatHashMapPolicy<string, T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_string_pair(
        alloc_: Ptr<allocator<pair<string, T>>>,
        new_slot: Ptr<map_slot_type<string, T>>,
        old_slot: Ptr<map_slot_type<string, T>>,
    ) where
        Ptr<pair<string, T>>: ConstructAtChunkSourceChunk<Ptr<pair<string, T>>, pair<string, T>, 0, 0, false>,
        pair<string, T>: Destroy + Destroy,
    {
        Self::transfer_impl_string_pair(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<string, T>> { _empty: 0, _of: PhantomData },
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_string_pair(
        alloc_: Ptr<allocator<pair<string, T>>>,
        new_slot: Ptr<map_slot_type<string, T>>,
        old_slot: Ptr<map_slot_type<string, T>>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<string, T>>,
    ) -> false_type
    where
        Ptr<pair<string, T>>: ConstructAtChunkSourceChunk<Ptr<pair<string, T>>, pair<string, T>, 0, 0, false>,
        pair<string, T>: Destroy + Destroy,
    {
        FlatHashMapPolicy::<string, T>::transfer_string_pair(alloc_, new_slot, old_slot)
    }
}

impl<T: Copy> common_policy_traits<FlatHashSetPolicy<T>> {
    #[inline]
    pub unsafe fn transfer_2<Alloc: Copy>(alloc_: Ptr<Alloc>, new_slot: Ptr<T>, old_slot: Ptr<T>) {
        Self::transfer_impl_common_policy_traits_rank1(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank1::<FlatHashSetPolicy<T>> { _empty: 0, _of: PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_ptr(alloc_: Ptr<allocator<T>>, new_slot: Ptr<T>, old_slot: Ptr<T>)
    where
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, T, 0, 0, false> + DestroyAt<()>,
    {
        Self::transfer_impl_allocator(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank0::<FlatHashSetPolicy<T>> { _empty: 0, _of: PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_3<Alloc: Copy>(alloc_: Ptr<Alloc>, new_slot: Ptr<T>, old_slot: Ptr<T>) {
        Self::transfer_impl_common_policy_traits_rank1_2(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank1::<FlatHashSetPolicy<T>> { _empty: 0, _of: PhantomData },
        );
    }

    /// This overload returns true_type for the trait below.
    /// The conditional_t is to make the enabler type dependent.
    #[inline]
    pub unsafe fn transfer_impl_common_policy_traits_rank1<Alloc: Copy>(
        p1: Ptr<Alloc>,
        new_slot: Ptr<T>,
        old_slot: Ptr<T>,
        p4: CommonPolicyTraitsRank1<FlatHashSetPolicy<T>>,
    ) -> false_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder(Self::element::<_, T, FlatHashSetPolicy<T>>(new_slot)).write_unaligned(*Self::element::<
            _,
            T,
            FlatHashSetPolicy<T>,
        >(old_slot));
        false_type { _empty: 0, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn transfer_impl_common_policy_traits_rank1_2<Alloc: Copy>(
        p1: Ptr<Alloc>,
        new_slot: Ptr<T>,
        old_slot: Ptr<T>,
        p4: CommonPolicyTraitsRank1<FlatHashSetPolicy<T>>,
    ) -> false_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        rt::memcpy_inline(
            launder(Self::element::<_, T, FlatHashSetPolicy<T>>(new_slot)).cast::<rt::c_void>(),
            Self::element::<_, T, FlatHashSetPolicy<T>>(old_slot).cast::<rt::c_void>(),
            size_of::<T>(),
        );
        false_type { _empty: 0, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn transfer_impl_allocator(
        alloc_: Ptr<allocator<T>>,
        new_slot: Ptr<T>,
        old_slot: Ptr<T>,
        p4: CommonPolicyTraitsRank0<FlatHashSetPolicy<T>>,
    ) where
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, T, 0, 0, false> + DestroyAt<()>,
    {
        Self::construct::<_, T, _, _, FlatHashSetPolicy<T>>(
            alloc_,
            new_slot,
            Self::element::<_, T, FlatHashSetPolicy<T>>(old_slot),
        );
        Self::destroy(alloc_, old_slot);
    }
}

pub trait ConstructAllocateOp<Allocator, T, U, V, W, Args1, Args2>: Sized {
    unsafe fn construct(alloc_: Ptr<Allocator>, slot: Ptr<T>, args: U, args_2: V, args_3: W);
}

pub trait Construct<T, T_2, U, Args0>: Sized {
    unsafe fn construct(alloc_: Ptr<T>, slot: Ptr<T_2>, args: U);
}

#[cfg(feature = "unittests")]
rt::forward!(CommonPolicyTraitsFn as raw_hash_set::Transfer<AllocatorFastTypeIdType, map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>, false>: transfer(alloc_: Ptr<AllocatorFastTypeIdType>, new_slot: Ptr<map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>>, old_slot: Ptr<map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>>) = Self::transfer::<AllocatorFastTypeIdType, map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>, FlatHashMapPolicy<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>, false>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>> as raw_hash_set::Transfer<allocator<pair<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>>, map_slot_type<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>, false>: transfer(alloc_: Ptr<allocator<pair<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>>>, new_slot: Ptr<map_slot_type<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>>, old_slot: Ptr<map_slot_type<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>>) = Self::transfer::<allocator<pair<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>>, map_slot_type<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>, FlatHashMapPolicy<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>, false>);

impl<T: Copy, U: Copy, const N: bool> raw_hash_set::Transfer<T, map_slot_type<U, i32>, N>
    for common_policy_traits<FlatHashMapPolicy<U, i32>>
where
    map_slot_policy<U, i32>: flat_hash_map::Transfer<T, U, i32, N>,
{
    #[inline(always)]
    unsafe fn transfer(alloc_: Ptr<T>, new_slot: Ptr<map_slot_type<U, i32>>, old_slot: Ptr<map_slot_type<U, i32>>) {
        common_policy_traits::<FlatHashMapPolicy<U, i32>>::transfer::<
            T,
            map_slot_type<U, i32>,
            FlatHashMapPolicy<U, i32>,
            N,
        >(alloc_, new_slot, old_slot)
    }
}

#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<Ptr<Instruction>, SourcePosition>> as raw_hash_set::Transfer<ZoneAllocator<pair<Ptr<Instruction>, SourcePosition>>, map_slot_type<Ptr<Instruction>, SourcePosition>, false>: transfer(alloc_: Ptr<ZoneAllocator<pair<Ptr<Instruction>, SourcePosition>>>, new_slot: Ptr<map_slot_type<Ptr<Instruction>, SourcePosition>>, old_slot: Ptr<map_slot_type<Ptr<Instruction>, SourcePosition>>) = Self::transfer::<ZoneAllocator<pair<Ptr<Instruction>, SourcePosition>>, map_slot_type<Ptr<Instruction>, SourcePosition>, FlatHashMapPolicy<Ptr<Instruction>, SourcePosition>, true>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> raw_hash_set::Transfer<ZoneAllocator<pair<T, Ptr<U>>>, map_slot_type<T, Ptr<U>>, false>
    for common_policy_traits<FlatHashMapPolicy<T, Ptr<U>>>
{
    #[inline(always)]
    unsafe fn transfer(
        alloc_: Ptr<ZoneAllocator<pair<T, Ptr<U>>>>,
        new_slot: Ptr<map_slot_type<T, Ptr<U>>>,
        old_slot: Ptr<map_slot_type<T, Ptr<U>>>,
    ) {
        common_policy_traits::<FlatHashMapPolicy<T, Ptr<U>>>::transfer::<
            ZoneAllocator<pair<T, Ptr<U>>>,
            map_slot_type<T, Ptr<U>>,
            FlatHashMapPolicy<T, Ptr<U>>,
            true,
        >(alloc_, new_slot, old_slot)
    }
}

impl<T: Copy, U: Copy, const N: bool> raw_hash_set::Transfer<T, map_slot_type<U, u32>, N>
    for common_policy_traits<FlatHashMapPolicy<U, u32>>
where
    map_slot_policy<U, u32>: flat_hash_map::Transfer<T, U, u32, N>,
{
    #[inline(always)]
    unsafe fn transfer(alloc_: Ptr<T>, new_slot: Ptr<map_slot_type<U, u32>>, old_slot: Ptr<map_slot_type<U, u32>>) {
        common_policy_traits::<FlatHashMapPolicy<U, u32>>::transfer::<
            T,
            map_slot_type<U, u32>,
            FlatHashMapPolicy<U, u32>,
            N,
        >(alloc_, new_slot, old_slot)
    }
}

impl<T: Copy, U: Copy, const N: bool> raw_hash_set::Transfer<T, map_slot_type<Ptr<U>, isize>, N>
    for common_policy_traits<FlatHashMapPolicy<Ptr<U>, isize>>
where
    map_slot_policy<Ptr<U>, isize>: flat_hash_map::Transfer<T, Ptr<U>, isize, N>,
{
    #[inline(always)]
    unsafe fn transfer(
        alloc_: Ptr<T>,
        new_slot: Ptr<map_slot_type<Ptr<U>, isize>>,
        old_slot: Ptr<map_slot_type<Ptr<U>, isize>>,
    ) {
        common_policy_traits::<FlatHashMapPolicy<Ptr<U>, isize>>::transfer::<
            T,
            map_slot_type<Ptr<U>, isize>,
            FlatHashMapPolicy<Ptr<U>, isize>,
            N,
        >(alloc_, new_slot, old_slot)
    }
}

#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<i32, Ptr<HeapEntry>>> as raw_hash_set::Transfer<allocator<pair<i32, Ptr<HeapEntry>>>, map_slot_type<i32, Ptr<HeapEntry>>, false>: transfer(alloc_: Ptr<allocator<pair<i32, Ptr<HeapEntry>>>>, new_slot: Ptr<map_slot_type<i32, Ptr<HeapEntry>>>, old_slot: Ptr<map_slot_type<i32, Ptr<HeapEntry>>>) = Self::transfer::<allocator<pair<i32, Ptr<HeapEntry>>>, map_slot_type<i32, Ptr<HeapEntry>>, FlatHashMapPolicy<i32, Ptr<HeapEntry>>, false>);
#[cfg(feature = "v8")]
rt::forward!(CommonPolicyTraitsStoreObservability as raw_hash_set::Transfer<ZoneAllocatorOpIndexPair, map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>, false>: transfer(alloc_: Ptr<ZoneAllocatorOpIndexPair>, new_slot: Ptr<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>, old_slot: Ptr<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>) = Self::transfer::<ZoneAllocatorOpIndexPair, map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>, FlatHashMapPolicy<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>, false>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<u32, Ptr<HeapEntry>>> as raw_hash_set::Transfer<allocator<pair<u32, Ptr<HeapEntry>>>, map_slot_type<u32, Ptr<HeapEntry>>, false>: transfer(alloc_: Ptr<allocator<pair<u32, Ptr<HeapEntry>>>>, new_slot: Ptr<map_slot_type<u32, Ptr<HeapEntry>>>, old_slot: Ptr<map_slot_type<u32, Ptr<HeapEntry>>>) = Self::transfer::<allocator<pair<u32, Ptr<HeapEntry>>>, map_slot_type<u32, Ptr<HeapEntry>>, FlatHashMapPolicy<u32, Ptr<HeapEntry>>, false>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<usize, Handle_2<HeapNumber>>> as raw_hash_set::Transfer<allocator<pair<usize, Handle_2<HeapNumber>>>, map_slot_type<usize, Handle_2<HeapNumber>>, false>: transfer(alloc_: Ptr<allocator<pair<usize, Handle_2<HeapNumber>>>>, new_slot: Ptr<map_slot_type<usize, Handle_2<HeapNumber>>>, old_slot: Ptr<map_slot_type<usize, Handle_2<HeapNumber>>>) = Self::transfer::<allocator<pair<usize, Handle_2<HeapNumber>>>, map_slot_type<usize, Handle_2<HeapNumber>>, FlatHashMapPolicy<usize, Handle_2<HeapNumber>>, false>);
#[cfg(feature = "unittests")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>> as raw_hash_set::Transfer<allocator<pair<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>, map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>, false>: transfer(alloc_: Ptr<allocator<pair<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>>, new_slot: Ptr<map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>, old_slot: Ptr<map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>) = Self::transfer::<allocator<pair<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>, map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>, FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>, false>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<OpIndex, InstructionSelectorSum>> as raw_hash_set::Transfer<ZoneAllocator<pair<OpIndex, InstructionSelectorSum>>, map_slot_type<OpIndex, InstructionSelectorSum>, false>: transfer(alloc_: Ptr<ZoneAllocator<pair<OpIndex, InstructionSelectorSum>>>, new_slot: Ptr<map_slot_type<OpIndex, InstructionSelectorSum>>, old_slot: Ptr<map_slot_type<OpIndex, InstructionSelectorSum>>) = Self::transfer::<ZoneAllocator<pair<OpIndex, InstructionSelectorSum>>, map_slot_type<OpIndex, InstructionSelectorSum>, FlatHashMapPolicy<OpIndex, InstructionSelectorSum>, true>);

#[cfg(feature = "v8")]
impl<T: Copy> raw_hash_set::Transfer<ZoneAllocator<T>, map_slot_type<OpIndex, BlockIndex>, false>
    for common_policy_traits<FlatHashMapPolicy<OpIndex, BlockIndex>>
{
    #[inline(always)]
    unsafe fn transfer(
        alloc_: Ptr<ZoneAllocator<T>>,
        new_slot: Ptr<map_slot_type<OpIndex, BlockIndex>>,
        old_slot: Ptr<map_slot_type<OpIndex, BlockIndex>>,
    ) {
        common_policy_traits::<FlatHashMapPolicy<OpIndex, BlockIndex>>::transfer::<
            ZoneAllocator<T>,
            map_slot_type<OpIndex, BlockIndex>,
            FlatHashMapPolicy<OpIndex, BlockIndex>,
            true,
        >(alloc_, new_slot, old_slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    raw_hash_set::Transfer<
        ZoneAllocator<pair<T, SnapshotTableKey<U, NoKeyData>>>,
        map_slot_type<T, SnapshotTableKey<U, NoKeyData>>,
        false,
    > for common_policy_traits<FlatHashMapPolicy<T, SnapshotTableKey<U, NoKeyData>>>
{
    #[inline(always)]
    unsafe fn transfer(
        alloc_: Ptr<ZoneAllocator<pair<T, SnapshotTableKey<U, NoKeyData>>>>,
        new_slot: Ptr<map_slot_type<T, SnapshotTableKey<U, NoKeyData>>>,
        old_slot: Ptr<map_slot_type<T, SnapshotTableKey<U, NoKeyData>>>,
    ) {
        common_policy_traits::<FlatHashMapPolicy<T, SnapshotTableKey<U, NoKeyData>>>::transfer::<
            ZoneAllocator<pair<T, SnapshotTableKey<U, NoKeyData>>>,
            map_slot_type<T, SnapshotTableKey<U, NoKeyData>>,
            FlatHashMapPolicy<T, SnapshotTableKey<U, NoKeyData>>,
            true,
        >(alloc_, new_slot, old_slot)
    }
}

#[cfg(feature = "v8")]
rt::forward!(CommonPolicyTraitsMaybeSnapshot as raw_hash_set::Transfer<ZoneAllocatorBasicBlock, map_slot_type<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>, false>: transfer(alloc_: Ptr<ZoneAllocatorBasicBlock>, new_slot: Ptr<map_slot_type<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>>, old_slot: Ptr<map_slot_type<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>>) = Self::transfer::<ZoneAllocatorBasicBlock, map_slot_type<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>, FlatHashMapPolicy<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>, true>);
#[cfg(feature = "v8")]
rt::forward!(CommonPolicyTraitsRegister as raw_hash_set::Transfer<ZoneAllocatorDeoptFrame, map_slot_type<Ptr<DeoptFrame>, pair<Register, i32>>, false>: transfer(alloc_: Ptr<ZoneAllocatorDeoptFrame>, new_slot: Ptr<map_slot_type<Ptr<DeoptFrame>, pair<Register, i32>>>, old_slot: Ptr<map_slot_type<Ptr<DeoptFrame>, pair<Register, i32>>>) = Self::transfer::<ZoneAllocatorDeoptFrame, map_slot_type<Ptr<DeoptFrame>, pair<Register, i32>>, FlatHashMapPolicy<Ptr<DeoptFrame>, pair<Register, i32>>, false>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<Ptr<InlinedAllocation>, CandidateStatus>> as raw_hash_set::Transfer<ZoneAllocator<pair<Ptr<InlinedAllocation>, CandidateStatus>>, map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>, false>: transfer(alloc_: Ptr<ZoneAllocator<pair<Ptr<InlinedAllocation>, CandidateStatus>>>, new_slot: Ptr<map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>>, old_slot: Ptr<map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>>) = Self::transfer::<ZoneAllocator<pair<Ptr<InlinedAllocation>, CandidateStatus>>, map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>, FlatHashMapPolicy<Ptr<InlinedAllocation>, CandidateStatus>, true>);
#[cfg(feature = "v8")]
rt::forward!(CommonPolicyTraitsSnapshotTableSnapshot as raw_hash_set::Transfer<ZoneAllocatorNodeBase, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>, false>: transfer(alloc_: Ptr<ZoneAllocatorNodeBase>, new_slot: Ptr<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>, old_slot: Ptr<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>) = Self::transfer::<ZoneAllocatorNodeBase, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>, FlatHashMapPolicy<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>, true>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<Ptr<Phi>, Ptr<ValueNode>>> as raw_hash_set::Transfer<allocator<pair<Ptr<Phi>, Ptr<ValueNode>>>, map_slot_type<Ptr<Phi>, Ptr<ValueNode>>, false>: transfer(alloc_: Ptr<allocator<pair<Ptr<Phi>, Ptr<ValueNode>>>>, new_slot: Ptr<map_slot_type<Ptr<Phi>, Ptr<ValueNode>>>, old_slot: Ptr<map_slot_type<Ptr<Phi>, Ptr<ValueNode>>>) = Self::transfer::<allocator<pair<Ptr<Phi>, Ptr<ValueNode>>>, map_slot_type<Ptr<Phi>, Ptr<ValueNode>>, FlatHashMapPolicy<Ptr<Phi>, Ptr<ValueNode>>, false>);
#[cfg(feature = "torque_base")]
rt::forward!(common_policy_traits<NodeHashMapPolicy> as raw_hash_set::Transfer<AllocatorUsizePairItem, Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>, false>: transfer(alloc_: Ptr<AllocatorUsizePairItem>, new_slot: Ptr<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>, old_slot: Ptr<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>) = Self::transfer::<AllocatorUsizePairItem, Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>, NodeSlotPolicyUsize, false>);
#[cfg(feature = "torque_base")]
rt::forward!(common_policy_traits<NodeHashSetPolicy> as raw_hash_set::Transfer<allocator<Item>, Ptr<Item>, false>: transfer(alloc_: Ptr<allocator<Item>>, new_slot: Ptr<Ptr<Item>>, old_slot: Ptr<Ptr<Item>>) = Self::transfer::<allocator<Item>, Ptr<Item>, node_slot_policy<Ptr<Item>, NodeHashSetPolicy>, false>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<Ptr<HeapObjectHeader>, TraceDescriptor>> as raw_hash_set::Transfer<allocator<pair<Ptr<HeapObjectHeader>, TraceDescriptor>>, map_slot_type<Ptr<HeapObjectHeader>, TraceDescriptor>, false>: transfer(alloc_: Ptr<allocator<pair<Ptr<HeapObjectHeader>, TraceDescriptor>>>, new_slot: Ptr<map_slot_type<Ptr<HeapObjectHeader>, TraceDescriptor>>, old_slot: Ptr<map_slot_type<Ptr<HeapObjectHeader>, TraceDescriptor>>) = Self::transfer_allocator::<true>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<Ptr<HeapObjectHeader>, WrapperInfo>> as raw_hash_set::Transfer<allocator<pair<Ptr<HeapObjectHeader>, WrapperInfo>>, map_slot_type<Ptr<HeapObjectHeader>, WrapperInfo>, false>: transfer(alloc_: Ptr<allocator<pair<Ptr<HeapObjectHeader>, WrapperInfo>>>, new_slot: Ptr<map_slot_type<Ptr<HeapObjectHeader>, WrapperInfo>>, old_slot: Ptr<map_slot_type<Ptr<HeapObjectHeader>, WrapperInfo>>) = Self::transfer_allocator::<true>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>> as raw_hash_set::Transfer<allocator<pair<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>, map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>, false>: transfer(alloc_: Ptr<allocator<pair<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>>, new_slot: Ptr<map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>, old_slot: Ptr<map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>) = Self::transfer_allocator::<true>);
#[cfg(feature = "v8")]
rt::forward!(CommonPolicyTraitsPhi as raw_hash_set::Transfer<AllocatorPhi, map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>, false>: transfer(alloc_: Ptr<AllocatorPhi>, new_slot: Ptr<map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>>, old_slot: Ptr<map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>>) = Self::transfer_allocator::<false>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<u32, RegallocLoopInfo>> as raw_hash_set::Transfer<allocator<pair<u32, RegallocLoopInfo>>, map_slot_type<u32, RegallocLoopInfo>, false>: transfer(alloc_: Ptr<allocator<pair<u32, RegallocLoopInfo>>>, new_slot: Ptr<map_slot_type<u32, RegallocLoopInfo>>, old_slot: Ptr<map_slot_type<u32, RegallocLoopInfo>>) = Self::transfer_allocator::<false>);
#[cfg(feature = "redline")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>> as raw_hash_set::Transfer<allocator<pair<Ptr<Node>, Ptr<Node>>>, map_slot_type<Ptr<Node>, Ptr<Node>>, false>: transfer(alloc_: Ptr<allocator<pair<Ptr<Node>, Ptr<Node>>>>, new_slot: Ptr<map_slot_type<Ptr<Node>, Ptr<Node>>>, old_slot: Ptr<map_slot_type<Ptr<Node>, Ptr<Node>>>) = Self::transfer_node);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> raw_hash_set::Transfer<allocator<T>, map_slot_type<U, vector<V, allocator<V>>>, false>
    for common_policy_traits<FlatHashMapPolicy<U, vector<V, allocator<V>>>>
where
    pair<U, vector<V, allocator<V>>>: Destroy + Destroy,
{
    #[inline(always)]
    unsafe fn transfer(
        alloc_: Ptr<allocator<T>>,
        new_slot: Ptr<map_slot_type<U, vector<V, allocator<V>>>>,
        old_slot: Ptr<map_slot_type<U, vector<V, allocator<V>>>>,
    ) {
        common_policy_traits::<FlatHashMapPolicy<U, vector<V, allocator<V>>>>::transfer_ptr::<T, 0, 0>(
            alloc_, new_slot, old_slot,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    raw_hash_set::Transfer<allocator<pair<i32, GapMoveTargets<T>>>, map_slot_type<i32, GapMoveTargets<T>>, false>
    for common_policy_traits<FlatHashMapPolicy<i32, GapMoveTargets<T>>>
{
    #[inline(always)]
    unsafe fn transfer(
        alloc_: Ptr<allocator<pair<i32, GapMoveTargets<T>>>>,
        new_slot: Ptr<map_slot_type<i32, GapMoveTargets<T>>>,
        old_slot: Ptr<map_slot_type<i32, GapMoveTargets<T>>>,
    ) {
        common_policy_traits::<FlatHashMapPolicy<i32, GapMoveTargets<T>>>::transfer_ptr::<
            pair<i32, GapMoveTargets<T>>,
            0,
            0,
        >(alloc_, new_slot, old_slot)
    }
}

#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<i32, GapMoveTargetsRegister>> as raw_hash_set::Transfer<allocator<pair<i32, GapMoveTargetsRegister>>, map_slot_type<i32, GapMoveTargetsRegister>, false>: transfer(alloc_: Ptr<allocator<pair<i32, GapMoveTargetsRegister>>>, new_slot: Ptr<map_slot_type<i32, GapMoveTargetsRegister>>, old_slot: Ptr<map_slot_type<i32, GapMoveTargetsRegister>>) = Self::transfer_ptr::<pair<i32, GapMoveTargetsRegister>, 0, 0>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicyTypedSlots> as raw_hash_set::Transfer<allocator<PairMutablePage>, MapSlotTypeTypedSlots, false>: transfer(alloc_: Ptr<allocator<PairMutablePage>>, new_slot: Ptr<MapSlotTypeTypedSlots>, old_slot: Ptr<MapSlotTypeTypedSlots>) = Self::transfer_ptr::<PairMutablePage, 0, 0>);
#[cfg(feature = "v8")]
rt::forward!(CommonPolicyTraitsHeapObject as raw_hash_set::Transfer<AllocatorHeapObjectTagged, map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>, false>: transfer(alloc_: Ptr<AllocatorHeapObjectTagged>, new_slot: Ptr<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>, old_slot: Ptr<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>) = Self::transfer_ptr::<pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>, { INLINE_SIZE_1 }, 8>);
#[cfg(feature = "v8")]
rt::forward!(CommonPolicyTraitsOpIndex as raw_hash_set::Transfer<ZoneAllocatorI32OpIndex, map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>, false>: transfer(alloc_: Ptr<ZoneAllocatorI32OpIndex>, new_slot: Ptr<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>, old_slot: Ptr<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>) = Self::transfer_zone_allocator::<false>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    raw_hash_set::Transfer<ZoneAllocator<pair<T, ZoneVector<U>>>, map_slot_type<T, ZoneVector<U>>, false>
    for common_policy_traits<FlatHashMapPolicy<T, ZoneVector<U>>>
{
    #[inline(always)]
    unsafe fn transfer(
        alloc_: Ptr<ZoneAllocator<pair<T, ZoneVector<U>>>>,
        new_slot: Ptr<map_slot_type<T, ZoneVector<U>>>,
        old_slot: Ptr<map_slot_type<T, ZoneVector<U>>>,
    ) {
        common_policy_traits::<FlatHashMapPolicy<T, ZoneVector<U>>>::transfer_zone_allocator::<false>(
            alloc_, new_slot, old_slot,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<Ptr<Block>, BlockPhis>> as raw_hash_set::Transfer<ZoneAllocator<pair<Ptr<Block>, BlockPhis>>, map_slot_type<Ptr<Block>, BlockPhis>, false>: transfer(alloc_: Ptr<ZoneAllocator<pair<Ptr<Block>, BlockPhis>>>, new_slot: Ptr<map_slot_type<Ptr<Block>, BlockPhis>>, old_slot: Ptr<map_slot_type<Ptr<Block>, BlockPhis>>) = Self::transfer_zone_allocator::<false>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>> as raw_hash_set::Transfer<ZoneAllocator<pair<MemoryAddress, SnapshotTableKeyOpIndex>>, map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>, false>: transfer(alloc_: Ptr<ZoneAllocator<pair<MemoryAddress, SnapshotTableKeyOpIndex>>>, new_slot: Ptr<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>, old_slot: Ptr<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>) = Self::transfer_zone_allocator::<true>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<OpIndex, BaseData>> as raw_hash_set::Transfer<ZoneAllocator<pair<OpIndex, BaseData>>, map_slot_type<OpIndex, BaseData>, false>: transfer(alloc_: Ptr<ZoneAllocator<pair<OpIndex, BaseData>>>, new_slot: Ptr<map_slot_type<OpIndex, BaseData>>, old_slot: Ptr<map_slot_type<OpIndex, BaseData>>) = Self::transfer_zone_allocator::<false>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicyElidedStringPart> as raw_hash_set::Transfer<ZoneAllocator<PairStringV>, MapSlotTypeElidedStringPart, false>: transfer(alloc_: Ptr<ZoneAllocator<PairStringV>>, new_slot: Ptr<MapSlotTypeElidedStringPart>, old_slot: Ptr<MapSlotTypeElidedStringPart>) = Self::transfer_zone_allocator::<false>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<ObjectField, Key>> as raw_hash_set::Transfer<ZoneAllocator<pair<ObjectField, Key>>, map_slot_type<ObjectField, Key>, false>: transfer(alloc_: Ptr<ZoneAllocator<pair<ObjectField, Key>>>, new_slot: Ptr<map_slot_type<ObjectField, Key>>, old_slot: Ptr<map_slot_type<ObjectField, Key>>) = Self::transfer_zone_allocator::<true>);
#[cfg(feature = "redline")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>> as raw_hash_set::Transfer<allocator<pair<Ptr<Scope>, FlatHashSetStringView>>, map_slot_type<Ptr<Scope>, FlatHashSetStringView>, false>: transfer(alloc_: Ptr<allocator<pair<Ptr<Scope>, FlatHashSetStringView>>>, new_slot: Ptr<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>, old_slot: Ptr<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>) = Self::transfer_scope);
#[cfg(feature = "unittests")]
rt::forward!(CommonPolicyTraitsFnPair as raw_hash_set::Transfer<AllocatorStringPairFn, map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>, false>: transfer(alloc_: Ptr<AllocatorStringPairFn>, new_slot: Ptr<map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>, old_slot: Ptr<map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>) = Self::transfer_string_pair);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<string, Ptr<HeapEntry>>> as raw_hash_set::Transfer<allocator<pair<string, Ptr<HeapEntry>>>, map_slot_type<string, Ptr<HeapEntry>>, false>: transfer(alloc_: Ptr<allocator<pair<string, Ptr<HeapEntry>>>>, new_slot: Ptr<map_slot_type<string, Ptr<HeapEntry>>>, old_slot: Ptr<map_slot_type<string, Ptr<HeapEntry>>>) = Self::transfer_string_pair);
#[cfg(feature = "unittests")]
rt::forward!(common_policy_traits<FlatHashMapPolicyMoveOnlyAny> as raw_hash_set::Transfer<allocator<PairStringBasicStringMoveOnlyAny>, MapSlotTypeMoveOnlyAny, false>: transfer(alloc_: Ptr<allocator<PairStringBasicStringMoveOnlyAny>>, new_slot: Ptr<MapSlotTypeMoveOnlyAny>, old_slot: Ptr<MapSlotTypeMoveOnlyAny>) = Self::transfer_string_flat_hash_map_policy);
#[cfg(feature = "redline")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<string_view, Ptr<Binding>>> as raw_hash_set::Transfer<allocator<pair<string_view, Ptr<Binding>>>, map_slot_type<string_view, Ptr<Binding>>, false>: transfer(alloc_: Ptr<allocator<pair<string_view, Ptr<Binding>>>>, new_slot: Ptr<map_slot_type<string_view, Ptr<Binding>>>, old_slot: Ptr<map_slot_type<string_view, Ptr<Binding>>>) = Self::transfer_string_view);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashMapPolicy<BlockIndex, OptionalVariable>> as raw_hash_set::Transfer<ZoneAllocator<pair<BlockIndex, OptionalVariable>>, map_slot_type<BlockIndex, OptionalVariable>, false>: transfer(alloc_: Ptr<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>, new_slot: Ptr<map_slot_type<BlockIndex, OptionalVariable>>, old_slot: Ptr<map_slot_type<BlockIndex, OptionalVariable>>) = Self::transfer_block_index);

impl<T: Copy, U: Copy> raw_hash_set::Transfer<T, Ptr<U>, false> for common_policy_traits<FlatHashSetPolicy<Ptr<U>>> {
    #[inline(always)]
    unsafe fn transfer(alloc_: Ptr<T>, new_slot: Ptr<Ptr<U>>, old_slot: Ptr<Ptr<U>>) {
        common_policy_traits::<FlatHashSetPolicy<Ptr<U>>>::transfer_2::<T>(alloc_, new_slot, old_slot)
    }
}

rt::forward!(common_policy_traits<FlatHashSetPolicy<i32>> as raw_hash_set::Transfer<allocator<i32>, i32, false>: transfer(alloc_: Ptr<allocator<i32>>, new_slot: Ptr<i32>, old_slot: Ptr<i32>) = Self::transfer_2::<allocator<i32>>);
rt::forward!(common_policy_traits<FlatHashSetPolicy<u8>> as raw_hash_set::Transfer<allocator<u8>, u8, false>: transfer(alloc_: Ptr<allocator<u8>>, new_slot: Ptr<u8>, old_slot: Ptr<u8>) = Self::transfer_2::<allocator<u8>>);

impl<T: Copy> raw_hash_set::Transfer<T, u32, false> for common_policy_traits<FlatHashSetPolicy<u32>> {
    #[inline(always)]
    unsafe fn transfer(alloc_: Ptr<T>, new_slot: Ptr<u32>, old_slot: Ptr<u32>) {
        common_policy_traits::<FlatHashSetPolicy<u32>>::transfer_2::<T>(alloc_, new_slot, old_slot)
    }
}

rt::forward!(common_policy_traits<FlatHashSetPolicy<u16>> as raw_hash_set::Transfer<allocator<u16>, u16, false>: transfer(alloc_: Ptr<allocator<u16>>, new_slot: Ptr<u16>, old_slot: Ptr<u16>) = Self::transfer_2::<allocator<u16>>);

#[cfg(feature = "unittests")]
impl<T: Copy> raw_hash_set::Transfer<allocator<DictionaryEntry<T>>, DictionaryEntry<T>, false>
    for common_policy_traits<FlatHashSetPolicy<DictionaryEntry<T>>>
where
    DictionaryEntry<T>: Destroy_2,
    T: NewWithZone<Ptr<T>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn transfer(
        alloc_: Ptr<allocator<DictionaryEntry<T>>>,
        new_slot: Ptr<DictionaryEntry<T>>,
        old_slot: Ptr<DictionaryEntry<T>>,
    ) {
        common_policy_traits::<FlatHashSetPolicy<DictionaryEntry<T>>>::transfer_ptr(alloc_, new_slot, old_slot)
    }
}

rt::forward!(common_policy_traits<FlatHashSetPolicy<string>> as raw_hash_set::Transfer<allocator<string>, string, false>: transfer(alloc_: Ptr<allocator<string>>, new_slot: Ptr<string>, old_slot: Ptr<string>) = Self::transfer_ptr);
rt::forward!(common_policy_traits<FlatHashSetPolicy<string_view>> as raw_hash_set::Transfer<allocator<string_view>, string_view, false>: transfer(alloc_: Ptr<allocator<string_view>>, new_slot: Ptr<string_view>, old_slot: Ptr<string_view>) = Self::transfer_3::<allocator<string_view>>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashSetPolicy<Tagged<String>>> as raw_hash_set::Transfer<allocator<Tagged<String>>, Tagged<String>, false>: transfer(alloc_: Ptr<allocator<Tagged<String>>>, new_slot: Ptr<Tagged<String>>, old_slot: Ptr<Tagged<String>>) = Self::transfer_3::<allocator<Tagged<String>>>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>> as raw_hash_set::Transfer<allocator<TaggedUnion<UnionCppGCManagedBase>>, TaggedUnion<UnionCppGCManagedBase>, false>: transfer(alloc_: Ptr<allocator<TaggedUnion<UnionCppGCManagedBase>>>, new_slot: Ptr<TaggedUnion<UnionCppGCManagedBase>>, old_slot: Ptr<TaggedUnion<UnionCppGCManagedBase>>) = Self::transfer_3::<allocator<TaggedUnion<UnionCppGCManagedBase>>>);
#[cfg(feature = "v8")]
rt::forward!(common_policy_traits<FlatHashSetPolicy<V<None_>>> as raw_hash_set::Transfer<ZoneAllocator<V<None_>>, V<None_>, false>: transfer(alloc_: Ptr<ZoneAllocator<V<None_>>>, new_slot: Ptr<V<None_>>, old_slot: Ptr<V<None_>>) = Self::transfer_3::<ZoneAllocator<V<None_>>>);

pub trait Element<T, U>: Sized {
    unsafe fn element(slot: Ptr<T>) -> Ptr<U>;
}

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsRank2Fn = CommonPolicyTraitsRank2<
    FlatHashMapPolicy<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2OpIndex =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2StoreObservability =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2Phi =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>>;

#[cfg(not(feature = "libv8.so"))]
pub type CommonPolicyTraitsRank2FnPair =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2HeapObject =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2Bool =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<OpIndex, SnapshotTableKey<bool, NoKeyData>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2MapMaskAndOr =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2ValueType =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2MaybeSnapshot =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2Register =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<Ptr<DeoptFrame>, pair<Register, i32>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2SnapshotTableSnapshot =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2ValueNode =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>>;

pub type CommonPolicyTraitsRank2U8 = CommonPolicyTraitsRank2<map_slot_policy<u32, SmallVector<u8, 8>>>;

pub trait Transfer<Allocator, T, const N: bool>: Sized {
    unsafe fn transfer(alloc_: Ptr<Allocator>, new_slot: Ptr<T>, old_slot: Ptr<T>) -> false_type;
}
