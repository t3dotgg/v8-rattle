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

use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::memory::{AllocatorU32, ConstructAt, allocator};
use crate::lib::new::launder;
use crate::lib::string::string;
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{NewPiecewiseConstructT, pair, piecewise_construct_t};
use crate::src::base::lazy_instance;
use crate::src::base::small_vector::SmallVector;
use crate::src::heap::memory_pool::ConstructMove;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{map_slot_policy, map_slot_type};
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::internal::node_slot_policy::{DeleteElement, node_slot_policy};
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{MapMaskAndOr, OffsetListTraits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    MaybeSnapshot, NoKeyData, SnapshotTableKey, SnapshotTableKeyOpIndex, SnapshotTableKeyStoreObservability,
    SnapshotTableSnapshot,
};
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register::Register;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, NodeBase, Phi, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::union::UnionCppGCManagedBase;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::btree;

/// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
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
    common_policy_traits<FlatHashMapPolicy<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRegister = common_policy_traits<FlatHashMapPolicy<*mut DeoptFrame, pair<Register, i32>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsSnapshotTableSnapshot =
    common_policy_traits<FlatHashMapPolicy<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsValueNode =
    common_policy_traits<FlatHashMapPolicy<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>>;

pub type CommonPolicyTraitsU8 = common_policy_traits<map_slot_policy<u32, SmallVector<u8, 8>>>;

/// Use go/ranked-overloads for dispatching.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonPolicyTraitsRank0<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonPolicyTraitsRank1<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonPolicyTraitsRank2<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
}

impl<T: Copy, U: Copy> common_policy_traits<FlatHashMapPolicy<T, U>> {
    /// PRECONDITION: `slot` is UNINITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_2<Alloc: Copy, V: Copy, W: Copy, Args0: Copy, Args1: Copy>(
        alloc_: *mut Alloc,
        slot: *mut map_slot_type<T, U>,
        args: V,
        args_2: *mut W,
    ) where
        map_slot_policy<T, U>: flat_hash_map::Construct<Alloc, T, U, V, W, Args0, Args1>,
    {
        FlatHashMapPolicy::<T, U>::construct::<Alloc, V, W, Args0, Args1>(alloc_, slot, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_zone_allocator<Args1: Copy, Args0: Copy>(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        slot: *mut map_slot_type<T, U>,
        args: *mut T,
        args_2: *mut Args1,
    ) where
        *mut pair<T, U>: ConstructAt<T, *mut Args1, Args0, Args1> + ConstructAt<T, *mut Args1, Args0, Args1>,
    {
        FlatHashMapPolicy::<T, U>::construct_zone_allocator::<Args1, Args0>(alloc_, slot, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_tuple_pair_zone_allocator<Args1: Copy, V: Copy>(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut tuple_0,
    ) where
        pair<T, U>: NewPiecewiseConstructT<Args1, V> + NewPiecewiseConstructT<Args1, V>,
    {
        FlatHashMapPolicy::<T, U>::construct_zone_allocator_piecewise_construct_t::<Args1, V>(
            alloc_, slot, args, args_2, args_3,
        );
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
    pub unsafe fn transfer_allocator_2(
        alloc_: *mut allocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
    ) {
        Self::transfer_impl_allocator(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_zone_allocator(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
    ) where
        U: ConstructMove<*mut U, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self::transfer_impl_zone_allocator(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_allocator<const N: usize>(
        alloc_: *mut allocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
    ) where
        U: ConstructMove<*mut U, N, (), (), (), (), (), (), (), (), (), ()> + Destroy<(), (), (), 0, 0, 0>,
    {
        Self::transfer_impl_allocator_2::<N>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_zone_allocator_2<const N: bool>(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
    ) {
        Self::transfer_impl_zone_allocator_2::<N>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_allocator(
        alloc_: *mut allocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<T, U>>,
    ) -> false_type {
        FlatHashMapPolicy::<T, U>::transfer_allocator(alloc_, new_slot, old_slot)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_zone_allocator(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<T, U>>,
    ) -> false_type
    where
        U: ConstructMove<*mut U, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        FlatHashMapPolicy::<T, U>::transfer_zone_allocator(alloc_, new_slot, old_slot)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_allocator_2<const N: usize>(
        alloc_: *mut allocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<T, U>>,
    ) -> false_type
    where
        U: ConstructMove<*mut U, N, (), (), (), (), (), (), (), (), (), ()> + Destroy<(), (), (), 0, 0, 0>,
    {
        FlatHashMapPolicy::<T, U>::transfer_allocator_2::<N>(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_zone_allocator_2<const N: bool>(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<T, U>>,
    ) -> false_type {
        FlatHashMapPolicy::<T, U>::transfer_zone_allocator_2::<N>(alloc_, new_slot, old_slot)
    }
}

impl<T: Copy, U: Copy> common_policy_traits<FlatHashMapPolicy<*const T, U>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_pair<Args1: Copy>(
        alloc_: *mut allocator<pair<*const T, U>>,
        slot: *mut map_slot_type<*const T, U>,
        args: *mut *const T,
        args_2: *mut U,
    ) where
        *mut pair<*const T, U>:
            ConstructAt<*const T, *mut U, *mut *const T, Args1> + ConstructAt<*const T, *mut U, *mut *const T, Args1>,
    {
        FlatHashMapPolicy::<*const T, U>::construct_pair::<Args1>(alloc_, slot, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair(
        alloc_: *mut allocator<pair<*const T, U>>,
        new_slot: *mut map_slot_type<*const T, U>,
        old_slot: *mut map_slot_type<*const T, U>,
    ) {
        Self::transfer_impl_pair(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<*const T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_pair(
        alloc_: *mut allocator<pair<*const T, U>>,
        new_slot: *mut map_slot_type<*const T, U>,
        old_slot: *mut map_slot_type<*const T, U>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<*const T, U>>,
    ) -> false_type {
        FlatHashMapPolicy::<*const T, U>::transfer_pair(alloc_, new_slot, old_slot)
    }
}

impl<Policy: Copy> common_policy_traits<Policy> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct_tuple<
        Alloc: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Args1: Copy,
        Args2: Copy,
        Y: Copy,
    >(
        alloc_: *mut Alloc,
        slot: *mut T,
        args: U,
        args_2: V,
        args_3: W,
    ) where
        X: ConstructAllocateOp<Alloc, T, U, V, W, Args1, Args2, Y>,
    {
        <X as ConstructAllocateOp<Alloc, T, U, V, W, Args1, Args2, Y>>::construct(alloc_, slot, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn construct<Alloc: Copy, T: Copy, U: Copy, V: Copy, Args0: Copy>(
        alloc_: *mut Alloc,
        slot: *mut T,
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
    pub unsafe fn destroy<Alloc: Copy, T: Copy>(alloc_: *mut Alloc, slot: *mut T) -> false_type
    where
        Policy: flat_hash_map::Destroy<Alloc, T>,
    {
        <Policy as flat_hash_map::Destroy<Alloc, T>>::destroy(alloc_, slot)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn destroy_allocator<T: Copy>(alloc_: *mut allocator<T>, slot: *mut *mut T)
    where
        Policy: DeleteElement<T, allocator<T>>,
    {
        node_slot_policy::<*mut T, Policy>::destroy(alloc_, slot);
    }

    #[inline]
    pub unsafe fn transfer<Alloc: Copy, T: Copy, U: Copy, const N: bool>(
        alloc_: *mut Alloc,
        new_slot: *mut T,
        old_slot: *mut T,
    ) where
        U: Transfer<Alloc, T, N>,
    {
        Self::transfer_impl::<Alloc, T, U, N>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<Policy> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    /// Note: we use remove_const_t so that the two overloads have different args
    /// in the case of sets with explicitly const value_types.
    #[inline]
    pub unsafe fn element<T: Copy, U: Copy, V: Copy>(slot: *mut T) -> *mut U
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
        alloc_: *mut Alloc,
        new_slot: *mut T,
        old_slot: *mut T,
        p4: CommonPolicyTraitsRank2<Policy>,
    ) -> false_type
    where
        U: Transfer<Alloc, T, N>,
    {
        <U as Transfer<Alloc, T, N>>::transfer(alloc_, new_slot, old_slot)
    }
}

impl<T: Copy> common_policy_traits<FlatHashMapPolicy<i32, T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_i32(
        alloc_: *mut allocator<pair<i32, T>>,
        slot: *mut map_slot_type<i32, T>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1<*const i32>,
        args_3: *mut tuple_0,
    ) where
        T: lazy_instance::Construct,
    {
        FlatHashMapPolicy::<i32, T>::construct_i32(alloc_, slot, args, args_2, args_3);
    }
}

impl<T: Copy, Args1: Copy> common_policy_traits<FlatHashMapPolicy<T, Args1>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_allocator<U: Copy>(
        alloc_: *mut allocator<pair<T, Args1>>,
        slot: *mut map_slot_type<T, Args1>,
        args: *const U,
        args_2: *mut Args1,
    ) where
        *mut pair<T, Args1>: ConstructAt<U, *mut Args1, *const U, Args1> + ConstructAt<U, *mut Args1, *const U, Args1>,
    {
        FlatHashMapPolicy::<T, Args1>::construct_allocator::<U>(alloc_, slot, args, args_2);
    }
}

impl<T: Copy> common_policy_traits<FlatHashSetPolicy<*const T>> {
    #[inline]
    pub unsafe fn construct_ptr(alloc_: *mut allocator<*const T>, slot: *mut *const T, args: *mut T) {
        FlatHashSetPolicy::<*const T>::construct_ptr(alloc_, slot, args);
    }
}

impl<T: Copy> common_policy_traits<FlatHashSetPolicy<T>> {
    #[inline]
    pub unsafe fn construct_allocator<U: Copy>(alloc_: *mut allocator<T>, slot: *mut T, args: U)
    where
        T: NewWithZone<U, (), false, (), (), false>,
    {
        FlatHashSetPolicy::<T>::construct_allocator::<U>(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn transfer_2<Alloc: Copy>(alloc_: *mut Alloc, new_slot: *mut T, old_slot: *mut T) {
        Self::transfer_impl_common_policy_traits_rank1::<Alloc>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank1::<FlatHashSetPolicy<T>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_ptr(alloc_: *mut allocator<T>, new_slot: *mut T, old_slot: *mut T)
    where
        T: NewWithZone<*mut T, (), false, (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        Self::transfer_impl_allocator(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank0::<FlatHashSetPolicy<T>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_3<Alloc: Copy>(alloc_: *mut Alloc, new_slot: *mut T, old_slot: *mut T) {
        Self::transfer_impl_common_policy_traits_rank1_2::<Alloc>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank1::<FlatHashSetPolicy<T>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// This overload returns true_type for the trait below.
    /// The conditional_t is to make the enabler type dependent.
    #[inline]
    pub unsafe fn transfer_impl_common_policy_traits_rank1<Alloc: Copy>(
        p1: *mut Alloc,
        new_slot: *mut T,
        old_slot: *mut T,
        p4: CommonPolicyTraitsRank1<FlatHashSetPolicy<T>>,
    ) -> false_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder::<*mut T>(Self::element::<T, T, FlatHashSetPolicy<T>>(new_slot)).write_unaligned(*Self::element::<
            T,
            T,
            FlatHashSetPolicy<T>,
        >(old_slot));
        false_type { _empty: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn transfer_impl_common_policy_traits_rank1_2<Alloc: Copy>(
        p1: *mut Alloc,
        new_slot: *mut T,
        old_slot: *mut T,
        p4: CommonPolicyTraitsRank1<FlatHashSetPolicy<T>>,
    ) -> false_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        rt::memcpy_inline(
            launder::<*mut T>(Self::element::<T, T, FlatHashSetPolicy<T>>(new_slot)) as *mut rt::c_void,
            Self::element::<T, T, FlatHashSetPolicy<T>>(old_slot) as *const rt::c_void,
            size_of::<T>(),
        );
        false_type { _empty: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn transfer_impl_allocator(
        alloc_: *mut allocator<T>,
        new_slot: *mut T,
        old_slot: *mut T,
        p4: CommonPolicyTraitsRank0<FlatHashSetPolicy<T>>,
    ) where
        T: NewWithZone<*mut T, (), false, (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        Self::construct_allocator::<*mut T>(alloc_, new_slot, Self::element::<T, T, FlatHashSetPolicy<T>>(old_slot));
        Self::destroy::<allocator<T>, T>(alloc_, old_slot);
    }
}

#[cfg(feature = "v8")]
impl common_policy_traits<FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>> {
    #[inline]
    pub unsafe fn construct_js_object<T: Copy>(
        alloc_: *mut allocator<TaggedUnion<UnionCppGCManagedBase>>,
        slot: *mut TaggedUnion<UnionCppGCManagedBase>,
        args: Tagged<T>,
    ) {
        FlatHashSetPolicy::<TaggedUnion<UnionCppGCManagedBase>>::construct_js_object::<T>(alloc_, slot, args);
    }
}

impl<T: Copy> common_policy_traits<FlatHashMapPolicy<string, T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_string_pair(
        alloc_: *mut allocator<pair<string, T>>,
        new_slot: *mut map_slot_type<string, T>,
        old_slot: *mut map_slot_type<string, T>,
    ) {
        Self::transfer_impl_string_pair(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<string, T>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_string_pair(
        alloc_: *mut allocator<pair<string, T>>,
        new_slot: *mut map_slot_type<string, T>,
        old_slot: *mut map_slot_type<string, T>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<string, T>>,
    ) -> false_type {
        FlatHashMapPolicy::<string, T>::transfer_string_pair(alloc_, new_slot, old_slot)
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait ConstructAllocateOp<Allocator, T, U, V, W, Args1, Args2, X>: Sized {
    unsafe fn construct(alloc_: *mut Allocator, slot: *mut T, args: U, args_2: V, args_3: W);
}

pub trait Construct<T, T_2, U, Args0>: Sized {
    unsafe fn construct(alloc_: *mut T, slot: *mut T_2, args: U);
}

#[cfg(feature = "v8")]
rt::forward!(CommonPolicyTraitsU8 as btree::Construct<tuple_1<*const u32>>: construct(alloc_: *mut AllocatorU32, slot: *mut map_slot_type<u32, SmallVector<u8, 8>>, args: *const piecewise_construct_t, args_2: *mut tuple_1<*const u32>, args_3: *mut tuple_0) = Self::construct_u32_tuple);
#[cfg(feature = "v8")]
rt::forward!(CommonPolicyTraitsU8 as btree::Construct<tuple_1_2<*mut u32>>: construct(alloc_: *mut AllocatorU32, slot: *mut map_slot_type<u32, SmallVector<u8, 8>>, args: *const piecewise_construct_t, args_2: *mut tuple_1_2<*mut u32>, args_3: *mut tuple_0) = Self::construct_u32_move);

pub trait Element<T, U>: Sized {
    unsafe fn element(slot: *mut T) -> *mut U;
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
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2Register =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut DeoptFrame, pair<Register, i32>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2SnapshotTableSnapshot =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2ValueNode =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>>;

pub type CommonPolicyTraitsRank2U8 = CommonPolicyTraitsRank2<map_slot_policy<u32, SmallVector<u8, 8>>>;

pub trait Transfer<Allocator, T, const N: bool>: Sized {
    unsafe fn transfer(alloc_: *mut Allocator, new_slot: *mut T, old_slot: *mut T) -> false_type;
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../../embed/third_party/abseil_cpp/absl/container/internal/common_policy_traits.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
