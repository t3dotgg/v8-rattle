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
// From third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h

use crate::lib::absl::functional::function_ref::{FunctionRef, New};
use crate::lib::functional::equal_to;
use crate::lib::memory::{ConstructAtChunkSourceChunk, ConstructWithU1, allocator};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::iterator;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    DecomposePair, FlatHashMapPolicy, FlatHashMapPolicyBase,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{DecomposeValue, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    Call, CallAstRawString, CallWithHeapObjectHeader, CallWithHeapObjectHeaderConst, CallWithLhs, CallWithLhsJsObject,
    CallWithLhsString, CallWithLhsStringView, CallWithValue, EqualElement, HashElement, HashKey, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EmplaceDecomposable, EqualTo, FindOrPrepareInsert, FindOrPrepareInsertSmall, FindOrPrepareInsertSmallI32,
    FindOrPrepareInsertSoo, FindOrPrepareInsertSooDfaState, RawHashSetIteratorZoneAllocator, ToSlot, Value, Value_2,
    Value_3, raw_hash_set_2, raw_hash_set_2_2, raw_hash_set_iterator, raw_hash_set_iterator_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashWithSeed_2};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Binding;
#[cfg(feature = "redline")]
use crate::lib::utility::{PairRawHashSetIteratorBool_3, PairRawHashSetIteratorBool_4};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Item;
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy;
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::FindOrPrepareInsertSmallString;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalVariable;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairRawHashSetIteratorBool_13, PairRawHashSetIteratorBool_14, PairRawHashSetIteratorBool_15,
    PairRawHashSetIteratorBool_16, PairRawHashSetIteratorBool_2, PairRawHashSetIteratorBool_5,
    PairRawHashSetIteratorBool_6, PairStringV,
};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index;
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
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::ElidedStringPart;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register::Register;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, NodeBase, Phi, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{KeyEqualSafe, ObjectHasher};
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::union::UnionCppGCManagedBase;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyElidedStringPart;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBaseData, RawHashSetBlockIndex, RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo,
    RawHashSetIteratorMemoryAddress, RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData,
    RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex, RawHashSetOpIndexDoublyThreadedList,
    RawHashSetOpIndexSnapshotTableKey, raw_hash_set,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::Eq;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{PairRawHashSetIteratorBool_10, PairRawHashSetIteratorBool_8};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashWithSeedWithValue, MixingHashState};

/// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits<Policy> {
    pub _empty: u8,
    pub _of: PhantomData<Policy>,
}

#[cfg(feature = "unittests")]
pub type HashPolicyTraitsFn = hash_policy_traits<
    FlatHashMapPolicy<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsOpIndex =
    hash_policy_traits<FlatHashMapPolicy<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsStoreObservability =
    hash_policy_traits<FlatHashMapPolicy<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsPhi = hash_policy_traits<FlatHashMapPolicy<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>>;

#[cfg(not(feature = "libv8.so"))]
pub type HashPolicyTraitsFnPair =
    hash_policy_traits<FlatHashMapPolicy<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsHeapObject =
    hash_policy_traits<FlatHashMapPolicy<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsBool = hash_policy_traits<FlatHashMapPolicy<OpIndex, SnapshotTableKey<bool, NoKeyData>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsMapMaskAndOr =
    hash_policy_traits<FlatHashMapPolicy<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsValueType =
    hash_policy_traits<FlatHashMapPolicy<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsMaybeSnapshot =
    hash_policy_traits<FlatHashMapPolicy<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsRegister = hash_policy_traits<FlatHashMapPolicy<Ptr<DeoptFrame>, pair<Register, i32>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsSnapshotTableSnapshot =
    hash_policy_traits<FlatHashMapPolicy<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsValueNode =
    hash_policy_traits<FlatHashMapPolicy<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>>;

impl<Policy: Copy> hash_policy_traits<Policy> {
    /// Provides generalized access to the key for elements, both for elements in
    /// the table and for elements that have not yet been inserted (or even
    /// constructed).  We would like an API that allows us to say: `key(args...)`
    /// but we cannot do that for all cases, so we use this more general API that
    /// can be used for many things, including the following:
    ///
    ///   - Given an element in a table, get its key.
    ///   - Given an element initializer, get its key.
    ///   - Given `emplace()` arguments, get the element key.
    ///
    /// Implementations of this must adhere to a very strict technical
    /// specification around aliasing and consuming arguments:
    ///
    /// Let `value_type` be the result type of `element()` without ref- and
    /// cv-qualifiers. The first argument is a functor, the rest are constructor
    /// arguments for `value_type`. Returns `std::forward<F>(f)(k, xs...)`, where
    /// `k` is the element key, and `xs...` are the new constructor arguments for
    /// `value_type`. It's allowed for `k` to alias `xs...`, and for both to alias
    /// `ts...`. The key won't be touched once `xs...` are used to construct an
    /// element; `ts...` won't be touched at all, which allows `apply()` to consume
    /// any rvalues among them.
    ///
    /// If `value_type` is constructible from `Ts&&...`, `Policy::apply()` must not
    /// trigger a hard compile error unless it originates from `f`. In other words,
    /// `Policy::apply()` must be SFINAE-friendly. If `value_type` is not
    /// constructible from `Ts&&...`, either SFINAE or a hard compile error is OK.
    ///
    /// If `Ts...` is `[cv] value_type[&]` or `[cv] init_type[&]`,
    /// `Policy::apply()` must work. A compile error is not allowed, SFINAE or not.
    #[inline]
    pub unsafe fn apply<F: Copy, Ts0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(f: T, ts: Ptr<U>) -> V
    where
        W: Apply<T, U, V, F, Ts0, X>,
    {
        <W as Apply<T, U, V, F, Ts0, X>>::apply(f, ts)
    }
}

impl<T: Copy, U: Copy> hash_policy_traits<FlatHashMapPolicy<T, U>> {
    #[inline]
    pub unsafe fn apply_flat_hash_map_policy<Ts0: Copy, Ts1: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        f: Ptr<EmplaceDecomposable<V>>,
        ts: Ptr<T>,
        ts_2: Ptr<W>,
    ) -> pair<X, bool>
    where
        EmplaceDecomposable<V>: CallAstRawString<T, W, X, Ts0, Ts1, Y>,
    {
        FlatHashMapPolicyBase::apply_2::<Ts0, Ts1, _, _, _, X, Y>(f, ts, ts_2)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn apply_emplace_decomposable(
        f: Ptr<
            EmplaceDecomposable<raw_hash_set<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>>,
        >,
        ts: Ptr<pair<T, U>>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Hash<T>,
            equal_to<T>,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        raw_hash_set<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<T, map_slot_type<T, U>> + ToSlot<map_slot_type<T, U>>,
        HashElement<Hash<T>, true, 0>: Call<T, T>,
        FlatHashMapPolicy<T, U>: Value_2<Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>,
        pair<T, U>: ConstructWithU1<T, U, T, U> + ConstructWithU1<T, U, T, U>,
        Self: crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
                Ptr<EqualElement<T, equal_to<T>>>,
                pair<T, U>,
                bool,
                EqualElement<T, equal_to<T>>,
                Ptr<pair<T, U>>,
                (),
            >,
        FunctionRef<unsafe fn(usize, usize) -> usize>: New<HashKey<Hash<T>, T, true, 0>, HashKey<Hash<T>, T, true, 0>>,
    {
        FlatHashMapPolicyBase::apply_emplace_decomposable_pair::<T, U>(f, ts)
    }

    #[inline]
    pub unsafe fn apply_hash_element<V: Copy>(f: Ptr<HashElement<V, true, 0>>, ts: Ptr<pair<T, U>>) -> usize
    where
        HashElement<V, true, 0>: CallWithHeapObjectHeaderConst<Ptr<T>, T, U, Ptr<T>, Ptr<U>>,
    {
        FlatHashMapPolicyBase::apply_hash_element(f, ts)
    }

    #[inline]
    pub unsafe fn apply_equal_element<V: Copy>(f: EqualElement<T, V>, ts: Ptr<pair<T, U>>) -> bool
    where
        EqualElement<T, V>: CallWithLhsStringView<T, U, Ptr<T>, Ptr<U>>,
    {
        FlatHashMapPolicyBase::apply_equal_element(f, ts)
    }
}

impl<T: Copy, U: Copy> hash_policy_traits<FlatHashMapPolicy<Ptr<T>, U>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn apply_ptr<Ts1: Copy>(
        f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashMapPolicy<Ptr<T>, U>>>>,
        ts: Ptr<Ptr<T>>,
        ts_2: Ptr<U>,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<Ptr<T>, U>, map_slot_type<Ptr<T>, U>>, bool>
    where
        raw_hash_set_2<FlatHashMapPolicy<Ptr<T>, U>>: FindOrPrepareInsertSmallI32<Ptr<T>, map_slot_type<Ptr<T>, U>>
            + EqualTo<Ptr<T>, map_slot_type<Ptr<T>, U>, Ptr<T>>,
        HashEqHash<Ptr<T>>: HashWithSeed_2<T, Ptr<T>>,
        FlatHashMapPolicy<Ptr<T>, U>: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            New<HashKey<HashEqHash<Ptr<T>>, Ptr<T>, true, 0>, HashKey<HashEqHash<Ptr<T>>, Ptr<T>, true, 0>>,
        pair<Ptr<T>, U>:
            iterator::New<Ptr<T>, Ptr<U>, Ptr<Ptr<T>>, Ts1> + iterator::New<Ptr<T>, Ptr<U>, Ptr<Ptr<T>>, Ts1>,
    {
        FlatHashMapPolicyBase::apply_3::<Ts1, _, _>(f, ts, ts_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hash_policy_traits<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn apply_ptrrtcvoid(
        f: Ptr<EqualElement<Ptr<rt::c_void>, HashEqEq<Ptr<Isolate>>>>,
        ts: Ptr<pair<Ptr<Isolate>, vector<T, allocator<T>>>>,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ptrrtcvoid(f, ts)
    }
}

impl<T: Copy> hash_policy_traits<FlatHashSetPolicy<T>> {
    #[inline]
    pub unsafe fn apply_equal_element<U: Copy>(f: Ptr<EqualElement<T, U, Ptr<T>>>, ts: Ptr<T>) -> bool
    where
        EqualElement<T, U, Ptr<T>>: CallWithLhs<Ptr<T>, T, Ptr<T>>,
    {
        FlatHashSetPolicy::<T>::apply_equal_element::<U>(f, ts)
    }

    #[inline]
    pub unsafe fn apply_hash_element<U: Copy>(f: Ptr<HashElement<U, true, 0>>, ts: Ptr<T>) -> usize
    where
        HashElement<U, true, 0>: CallWithHeapObjectHeader<Ptr<T>, T, Ptr<T>>,
    {
        FlatHashSetPolicy::<T>::apply_hash_element::<U>(f, ts)
    }

    #[inline]
    pub unsafe fn apply_emplace_decomposable<U: Copy>(
        f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<T>>>>,
        ts: Ptr<T>,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool>
    where
        raw_hash_set_2<FlatHashSetPolicy<T>>: FindOrPrepareInsert<T, T, U>,
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>,
    {
        FlatHashSetPolicy::<T>::apply_emplace_decomposable::<U>(f, ts)
    }
}

impl<T: Copy> hash_policy_traits<FlatHashMapPolicy<i32, T>> {
    /// Returns the "value" (as opposed to the "key") portion of the element. Used
    /// by maps to implement `operator[]`, `at()` and `insert_or_assign()`.
    #[inline]
    pub unsafe fn value(elem: Ptr<pair<i32, T>>) -> Ptr<T> { FlatHashMapPolicyBase::value_mut(elem) }
}

pub trait Apply<T, U, V, F, Args0, W>: Sized {
    unsafe fn apply(f: T, args: Ptr<U>) -> V;
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<T>,
        pair<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
        U,
        T,
        Ptr<pair<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>>,
        (),
    > for HashPolicyTraitsFn
where
    Ptr<T>: DecomposePair<
            FastTypeIdType,
            Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
            U,
            T,
            Ptr<pair<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn apply(
        f: Ptr<T>,
        ts: Ptr<pair<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>>,
    ) -> U {
        HashPolicyTraitsFn::apply::<
            T,
            Ptr<pair<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>>,
            Ptr<T>,
            pair<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
            U,
            FlatHashMapPolicyBase,
            (),
        >(f, ts)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<T, pair<Ptr<U>, V>, W, X, Y, ()>
    for hash_policy_traits<FlatHashMapPolicy<Ptr<U>, V>>
where
    T: DecomposePair<Ptr<U>, V, W, X, Y, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: T, ts: Ptr<pair<Ptr<U>, V>>) -> W {
        hash_policy_traits::<FlatHashMapPolicy<Ptr<U>, V>>::apply::<
            X,
            Y,
            T,
            pair<Ptr<U>, V>,
            W,
            FlatHashMapPolicyBase,
            (),
        >(f, ts)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<T>,
        pair<i32, U>,
        V,
        T,
        Ptr<pair<i32, U>>,
        (),
    > for hash_policy_traits<FlatHashMapPolicy<i32, U>>
where
    Ptr<T>: DecomposePair<i32, U, V, T, Ptr<pair<i32, U>>, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<pair<i32, U>>) -> V {
        hash_policy_traits::<FlatHashMapPolicy<i32, U>>::apply::<
            T,
            Ptr<pair<i32, U>>,
            Ptr<T>,
            pair<i32, U>,
            V,
            FlatHashMapPolicyBase,
            (),
        >(f, ts)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<T>,
        pair<pair<U, V>, W>,
        X,
        T,
        Ptr<pair<pair<U, V>, W>>,
        Z,
    > for hash_policy_traits<Y>
where
    Z: Apply<Ptr<T>, pair<pair<U, V>, W>, X, T, Ptr<pair<pair<U, V>, W>>, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<pair<pair<U, V>, W>>) -> X {
        hash_policy_traits::<Y>::apply::<T, Ptr<pair<pair<U, V>, W>>, Ptr<T>, pair<pair<U, V>, W>, X, Z, ()>(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        EqualElement<T, StringEq>,
        pair<string, U>,
        bool,
        EqualElement<T, StringEq>,
        Ptr<pair<string, U>>,
        (),
    > for hash_policy_traits<FlatHashMapPolicy<string, U>>
where
    EqualElement<T, StringEq>: CallWithLhsString<U, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn apply(f: EqualElement<T, StringEq>, ts: Ptr<pair<string, U>>) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<string, U>>::apply::<
            EqualElement<T, StringEq>,
            Ptr<pair<string, U>>,
            EqualElement<T, StringEq>,
            pair<string, U>,
            bool,
            FlatHashMapPolicyBase,
            (),
        >(f, ts)
    }
}

#[cfg(feature = "redline")]
rt::forward!(hash_policy_traits<FlatHashMapPolicy<string_view, Ptr<Binding>>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<HashElement<StringHash, true, 0>>, pair<string_view, Ptr<Binding>>, usize, HashElement<StringHash, true, 0>, Ptr<pair<string_view, Ptr<Binding>>>, ()>: apply(f: Ptr<HashElement<StringHash, true, 0>>, ts: Ptr<pair<string_view, Ptr<Binding>>>) -> usize = Self::apply::<HashElement<StringHash, true, 0>, Ptr<pair<string_view, Ptr<Binding>>>, Ptr<HashElement<StringHash, true, 0>>, pair<string_view, Ptr<Binding>>, usize, FlatHashMapPolicyBase, ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<T>, pair<u32, U>, V, T, W, ()>
    for hash_policy_traits<FlatHashMapPolicy<u32, U>>
where
    Ptr<T>: DecomposePair<u32, U, V, T, W, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<pair<u32, U>>) -> V {
        hash_policy_traits::<FlatHashMapPolicy<u32, U>>::apply::<T, W, Ptr<T>, pair<u32, U>, V, FlatHashMapPolicyBase, ()>(
            f, ts,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<T>, pair<usize, U>, V, T, W, X>
    for hash_policy_traits<FlatHashMapPolicy<usize, U>>
where
    Ptr<T>: DecomposePair<usize, U, V, T, W, X>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<pair<usize, U>>) -> V {
        hash_policy_traits::<FlatHashMapPolicy<usize, U>>::apply::<
            T,
            W,
            Ptr<T>,
            pair<usize, U>,
            V,
            FlatHashMapPolicyBase,
            X,
        >(f, ts)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<T>,
        pair<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>,
        U,
        T,
        Ptr<pair<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>,
        (),
    > for hash_policy_traits<FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>
where
    Ptr<T>: DecomposePair<
            SnapshotScopeId,
            Ptr<SnapshotSourceScopeData>,
            U,
            T,
            Ptr<pair<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<pair<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>) -> U {
        hash_policy_traits::<FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>::apply::<
            T,
            Ptr<pair<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>,
            Ptr<T>,
            pair<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>,
            U,
            FlatHashMapPolicyBase,
            (),
        >(f, ts)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashPolicyTraitsHeapObject as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<HashElement<ObjectHasher, false, 8>, pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>, usize, HashElement<ObjectHasher, false, 8>, Ptr<pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>, ()>: apply(f: HashElement<ObjectHasher, false, 8>, ts: Ptr<pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>) -> usize = Self::apply::<HashElement<ObjectHasher, false, 8>, Ptr<pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>, HashElement<ObjectHasher, false, 8>, pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>, usize, FlatHashMapPolicyBase, ()>);

impl<T: Copy, U: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<T>,
        pair<WasmCodePointer, u32>,
        U,
        T,
        Ptr<pair<WasmCodePointer, u32>>,
        (),
    > for hash_policy_traits<FlatHashMapPolicy<WasmCodePointer, u32>>
where
    Ptr<T>: DecomposePair<WasmCodePointer, u32, U, T, Ptr<pair<WasmCodePointer, u32>>, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<pair<WasmCodePointer, u32>>) -> U {
        hash_policy_traits::<FlatHashMapPolicy<WasmCodePointer, u32>>::apply::<
            T,
            Ptr<pair<WasmCodePointer, u32>>,
            Ptr<T>,
            pair<WasmCodePointer, u32>,
            U,
            FlatHashMapPolicyBase,
            (),
        >(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<T>,
        pair<BlockIndex, OptionalVariable>,
        U,
        T,
        Ptr<pair<BlockIndex, OptionalVariable>>,
        (),
    > for hash_policy_traits<FlatHashMapPolicy<BlockIndex, OptionalVariable>>
where
    Ptr<T>: DecomposePair<BlockIndex, OptionalVariable, U, T, Ptr<pair<BlockIndex, OptionalVariable>>, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<pair<BlockIndex, OptionalVariable>>) -> U {
        hash_policy_traits::<FlatHashMapPolicy<BlockIndex, OptionalVariable>>::apply::<
            T,
            Ptr<pair<BlockIndex, OptionalVariable>>,
            Ptr<T>,
            pair<BlockIndex, OptionalVariable>,
            U,
            FlatHashMapPolicyBase,
            (),
        >(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<T>,
        pair<OpIndex, U>,
        V,
        T,
        Ptr<pair<OpIndex, U>>,
        (),
    > for hash_policy_traits<FlatHashMapPolicy<OpIndex, U>>
where
    Ptr<T>: DecomposePair<OpIndex, U, V, T, Ptr<pair<OpIndex, U>>, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<pair<OpIndex, U>>) -> V {
        hash_policy_traits::<FlatHashMapPolicy<OpIndex, U>>::apply::<
            T,
            Ptr<pair<OpIndex, U>>,
            Ptr<T>,
            pair<OpIndex, U>,
            V,
            FlatHashMapPolicyBase,
            (),
        >(f, ts)
    }
}

#[cfg(feature = "v8")]
rt::forward!(hash_policy_traits<FlatHashMapPolicy<OpIndex, BlockIndex>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<RawHashSetBlockIndex>>, pair<OpIndex, BlockIndex>, pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex, bool>, EmplaceDecomposable<RawHashSetBlockIndex>, pair<OpIndex, BlockIndex>, ()>: apply(f: Ptr<EmplaceDecomposable<RawHashSetBlockIndex>>, ts: Ptr<pair<OpIndex, BlockIndex>>) -> pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex, bool> = Self::apply::<EmplaceDecomposable<RawHashSetBlockIndex>, pair<OpIndex, BlockIndex>, Ptr<EmplaceDecomposable<RawHashSetBlockIndex>>, pair<OpIndex, BlockIndex>, pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex, bool>, FlatHashMapPolicyBase, ()>);

#[cfg(feature = "v8")]
impl<T: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<
            EmplaceDecomposable<
                raw_hash_set<
                    FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
                    Hash<OpIndex>,
                    equal_to<OpIndex>,
                    ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
                >,
            >,
        >,
        pair<OpIndex, SnapshotTableKey<T, NoKeyData>>,
        pair<
            RawHashSetIteratorZoneAllocator<
                FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
                Hash<OpIndex>,
                equal_to<OpIndex>,
                ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
                map_slot_type<OpIndex, SnapshotTableKey<T, NoKeyData>>,
            >,
            bool,
        >,
        EmplaceDecomposable<
            raw_hash_set<
                FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
                Hash<OpIndex>,
                equal_to<OpIndex>,
                ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
            >,
        >,
        pair<OpIndex, SnapshotTableKey<T, NoKeyData>>,
        (),
    > for hash_policy_traits<FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>>
where
    raw_hash_set<
        FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
        Hash<OpIndex>,
        equal_to<OpIndex>,
        ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
    >: ToSlot<map_slot_type<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
    FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>:
        Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>>,
{
    #[inline(always)]
    unsafe fn apply(
        f: Ptr<
            EmplaceDecomposable<
                raw_hash_set<
                    FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
                    Hash<OpIndex>,
                    equal_to<OpIndex>,
                    ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
                >,
            >,
        >,
        ts: Ptr<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
            map_slot_type<OpIndex, SnapshotTableKey<T, NoKeyData>>,
        >,
        bool,
    > {
        hash_policy_traits::<FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>>::apply::<
            EmplaceDecomposable<
                raw_hash_set<
                    FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
                    Hash<OpIndex>,
                    equal_to<OpIndex>,
                    ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
                >,
            >,
            pair<OpIndex, SnapshotTableKey<T, NoKeyData>>,
            Ptr<
                EmplaceDecomposable<
                    raw_hash_set<
                        FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
                        Hash<OpIndex>,
                        equal_to<OpIndex>,
                        ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
                    >,
                >,
            >,
            pair<OpIndex, SnapshotTableKey<T, NoKeyData>>,
            pair<
                RawHashSetIteratorZoneAllocator<
                    FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
                    Hash<OpIndex>,
                    equal_to<OpIndex>,
                    ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
                    map_slot_type<OpIndex, SnapshotTableKey<T, NoKeyData>>,
                >,
                bool,
            >,
            FlatHashMapPolicyBase,
            (),
        >(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<T>, PairStringV, U, T, V, ()>
    for hash_policy_traits<FlatHashMapPolicyElidedStringPart>
where
    Ptr<T>: DecomposePair<index::V<String>, pair<ElidedStringPart, ElidedStringPart>, U, T, V, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<PairStringV>) -> U {
        hash_policy_traits::<FlatHashMapPolicyElidedStringPart>::apply::<
            T,
            V,
            Ptr<T>,
            PairStringV,
            U,
            FlatHashMapPolicyBase,
            (),
        >(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<T>,
        pair<ObjectField, Key>,
        U,
        T,
        V,
        (),
    > for hash_policy_traits<FlatHashMapPolicy<ObjectField, Key>>
where
    Ptr<T>: DecomposePair<ObjectField, Key, U, T, V, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<pair<ObjectField, Key>>) -> U {
        hash_policy_traits::<FlatHashMapPolicy<ObjectField, Key>>::apply::<
            T,
            V,
            Ptr<T>,
            pair<ObjectField, Key>,
            U,
            FlatHashMapPolicyBase,
            (),
        >(f, ts)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        T,
        Ptr<U>,
        bool,
        EqualElement<Ptr<V>, W>,
        Ptr<Ptr<U>>,
        (),
    > for hash_policy_traits<FlatHashSetPolicy<Ptr<U>>>
where
    T: DecomposeValue<Ptr<U>, bool, EqualElement<Ptr<V>, W>, Ptr<Ptr<U>>, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: T, ts: Ptr<Ptr<U>>) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<Ptr<U>>>::apply::<
            EqualElement<Ptr<V>, W>,
            Ptr<Ptr<U>>,
            T,
            Ptr<U>,
            bool,
            FlatHashSetPolicy<Ptr<U>>,
            (),
        >(f, ts)
    }
}

impl<T: Copy, const N: bool, const M: usize, U: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<HashElement<T, N, M>>,
        Ptr<U>,
        usize,
        HashElement<T, N, M>,
        Ptr<Ptr<U>>,
        (),
    > for hash_policy_traits<FlatHashSetPolicy<Ptr<U>>>
where
    HashElement<T, N, M>: CallWithHeapObjectHeader<Ptr<U>, Ptr<U>, Ptr<Ptr<U>>>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<HashElement<T, N, M>>, ts: Ptr<Ptr<U>>) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<Ptr<U>>>::apply::<
            HashElement<T, N, M>,
            Ptr<Ptr<U>>,
            Ptr<HashElement<T, N, M>>,
            Ptr<U>,
            usize,
            FlatHashSetPolicy<Ptr<U>>,
            (),
        >(f, ts)
    }
}

#[cfg(feature = "v8")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<Ptr<HeapObjectHeader>>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>>, Ptr<HeapObjectHeader>, PairRawHashSetIteratorBool_2, EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>, Ptr<HeapObjectHeader>, ()>: apply(f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>>, ts: Ptr<Ptr<HeapObjectHeader>>) -> PairRawHashSetIteratorBool_2 = Self::apply::<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>, Ptr<HeapObjectHeader>, Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>>, Ptr<HeapObjectHeader>, PairRawHashSetIteratorBool_2, FlatHashSetPolicy<Ptr<HeapObjectHeader>>, HashEqHash<Ptr<HeapObjectHeader>>>);
#[cfg(feature = "redline")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<Ptr<Binding>>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>>>>, Ptr<Binding>, PairRawHashSetIteratorBool_3, EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>>>, Ptr<Ptr<Binding>>, ()>: apply(f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>>>>, ts: Ptr<Ptr<Binding>>) -> PairRawHashSetIteratorBool_3 = Self::apply::<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>>>, Ptr<Ptr<Binding>>, Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>>>>, Ptr<Binding>, PairRawHashSetIteratorBool_3, FlatHashSetPolicy<Ptr<Binding>>, HashEqHash<Ptr<Binding>>>);
#[cfg(feature = "redline")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<Ptr<Node>>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Node>>>>>, Ptr<Node>, PairRawHashSetIteratorBool_4, EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Node>>>>, Ptr<Ptr<Node>>, ()>: apply(f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Node>>>>>, ts: Ptr<Ptr<Node>>) -> PairRawHashSetIteratorBool_4 = Self::apply::<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Node>>>>, Ptr<Ptr<Node>>, Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Node>>>>>, Ptr<Node>, PairRawHashSetIteratorBool_4, FlatHashSetPolicy<Ptr<Node>>, HashEqHash<Ptr<Node>>>);
#[cfg(feature = "v8")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<Ptr<AstRawString>>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<AstRawString>>>>>, Ptr<AstRawString>, PairRawHashSetIteratorBool_5, EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<AstRawString>>>>, Ptr<AstRawString>, ()>: apply(f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<AstRawString>>>>>, ts: Ptr<Ptr<AstRawString>>) -> PairRawHashSetIteratorBool_5 = Self::apply::<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<AstRawString>>>>, Ptr<AstRawString>, Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<AstRawString>>>>>, Ptr<AstRawString>, PairRawHashSetIteratorBool_5, FlatHashSetPolicy<Ptr<AstRawString>>, HashEqHash<Ptr<AstRawString>>>);
#[cfg(feature = "v8")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<Ptr<PackNode>>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<PackNode>>>>>, Ptr<PackNode>, PairRawHashSetIteratorBool_6, EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<PackNode>>>>, Ptr<PackNode>, ()>: apply(f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<PackNode>>>>>, ts: Ptr<Ptr<PackNode>>) -> PairRawHashSetIteratorBool_6 = Self::apply::<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<PackNode>>>>, Ptr<PackNode>, Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<PackNode>>>>>, Ptr<PackNode>, PairRawHashSetIteratorBool_6, FlatHashSetPolicy<Ptr<PackNode>>, HashEqHash<Ptr<PackNode>>>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<T>, i32, U, T, V, X>
    for hash_policy_traits<FlatHashSetPolicy<W>>
where
    Ptr<T>: DecomposeValue<i32, U, T, V, X>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<i32>) -> U {
        hash_policy_traits::<FlatHashSetPolicy<W>>::apply::<T, V, Ptr<T>, i32, U, FlatHashSetPolicy<W>, X>(f, ts)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<EmplaceDecomposable<raw_hash_set_2_2<FlatHashSetPolicy<Ptr<T>>, U, V>>>,
        Ptr<T>,
        pair<raw_hash_set_iterator_2<FlatHashSetPolicy<Ptr<T>>, U, V, Ptr<T>>, bool>,
        EmplaceDecomposable<raw_hash_set_2_2<FlatHashSetPolicy<Ptr<T>>, U, V>>,
        Ptr<W>,
        (),
    > for hash_policy_traits<FlatHashSetPolicy<Ptr<T>>>
where
    raw_hash_set_2_2<FlatHashSetPolicy<Ptr<T>>, U, V>: FindOrPrepareInsertSooDfaState<Ptr<T>, Ptr<T>>,
    HashElement<U, false, 8>: Call<Ptr<T>, Ptr<T>>,
    EqualElement<Ptr<T>, V>: CallWithLhsJsObject<Ptr<T>, Ptr<Ptr<T>>>,
    FlatHashSetPolicy<Ptr<T>>: Value_3<U, V>,
    Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<W>, 0, 0, false>,
    FunctionRef<unsafe fn(usize, usize) -> usize>: New<HashKey<U, Ptr<T>, false, 8>, HashKey<U, Ptr<T>, false, 8>>,
{
    #[inline(always)]
    unsafe fn apply(
        f: Ptr<EmplaceDecomposable<raw_hash_set_2_2<FlatHashSetPolicy<Ptr<T>>, U, V>>>,
        ts: Ptr<Ptr<T>>,
    ) -> pair<raw_hash_set_iterator_2<FlatHashSetPolicy<Ptr<T>>, U, V, Ptr<T>>, bool> {
        hash_policy_traits::<FlatHashSetPolicy<Ptr<T>>>::apply::<
            EmplaceDecomposable<raw_hash_set_2_2<FlatHashSetPolicy<Ptr<T>>, U, V>>,
            Ptr<W>,
            Ptr<EmplaceDecomposable<raw_hash_set_2_2<FlatHashSetPolicy<Ptr<T>>, U, V>>>,
            Ptr<T>,
            pair<raw_hash_set_iterator_2<FlatHashSetPolicy<Ptr<T>>, U, V, Ptr<T>>, bool>,
            FlatHashSetPolicy<Ptr<T>>,
            (),
        >(f, ts)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<T, string_view, U, V, W, X>
    for hash_policy_traits<FlatHashSetPolicy<string_view>>
where
    T: DecomposeValue<string_view, U, V, W, X>,
{
    #[inline(always)]
    unsafe fn apply(f: T, ts: Ptr<string_view>) -> U {
        hash_policy_traits::<FlatHashSetPolicy<string_view>>::apply::<
            V,
            W,
            T,
            string_view,
            U,
            FlatHashSetPolicy<string_view>,
            X,
        >(f, ts)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<T, u8, U, V, W, X>
    for hash_policy_traits<FlatHashSetPolicy<u8>>
where
    T: DecomposeValue<u8, U, V, W, X>,
{
    #[inline(always)]
    unsafe fn apply(f: T, ts: Ptr<u8>) -> U {
        hash_policy_traits::<FlatHashSetPolicy<u8>>::apply::<V, W, T, u8, U, FlatHashSetPolicy<u8>, X>(f, ts)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<u8>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<u8>>>>, i8, PairRawHashSetIteratorBool_10, EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<u8>>>, Ptr<i8>, ()>: apply(f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<u8>>>>, ts: Ptr<i8>) -> PairRawHashSetIteratorBool_10 = Self::apply::<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<u8>>>, Ptr<i8>, Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<u8>>>>, i8, PairRawHashSetIteratorBool_10, FlatHashSetPolicy<u8>, Hash<u8>>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<T, u32, U, V, W, X>
    for hash_policy_traits<FlatHashSetPolicy<u32>>
where
    T: DecomposeValue<u32, U, V, W, X>,
{
    #[inline(always)]
    unsafe fn apply(f: T, ts: Ptr<u32>) -> U {
        hash_policy_traits::<FlatHashSetPolicy<u32>>::apply::<V, W, T, u32, U, FlatHashSetPolicy<u32>, X>(f, ts)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<T>, u16, U, T, V, W>
    for hash_policy_traits<FlatHashSetPolicy<u16>>
where
    Ptr<T>: DecomposeValue<u16, U, T, V, W>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<u16>) -> U {
        hash_policy_traits::<FlatHashSetPolicy<u16>>::apply::<T, V, Ptr<T>, u16, U, FlatHashSetPolicy<u16>, W>(f, ts)
    }
}

#[cfg(feature = "v8")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<Ptr<Isolate>>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Isolate>>>>>, Ptr<Isolate>, PairRawHashSetIteratorBool_13, EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Isolate>>>>, Ptr<Isolate>, ()>: apply(f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Isolate>>>>>, ts: Ptr<Ptr<Isolate>>) -> PairRawHashSetIteratorBool_13 = Self::apply::<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Isolate>>>>, Ptr<Isolate>, Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Isolate>>>>>, Ptr<Isolate>, PairRawHashSetIteratorBool_13, FlatHashSetPolicy<Ptr<Isolate>>, HashEqHash<Ptr<Isolate>>>);
#[cfg(feature = "v8")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<Ptr<NormalPage>>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<NormalPage>>>>>, Ptr<NormalPage>, PairRawHashSetIteratorBool_14, EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<NormalPage>>>>, Ptr<NormalPage>, ()>: apply(f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<NormalPage>>>>>, ts: Ptr<Ptr<NormalPage>>) -> PairRawHashSetIteratorBool_14 = Self::apply::<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<NormalPage>>>>, Ptr<NormalPage>, Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<NormalPage>>>>>, Ptr<NormalPage>, PairRawHashSetIteratorBool_14, FlatHashSetPolicy<Ptr<NormalPage>>, HashEqHash<Ptr<NormalPage>>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<T, Tagged<U>, V, W, X, ()>
    for hash_policy_traits<FlatHashSetPolicy<Y>>
where
    T: DecomposeValue<Tagged<U>, V, W, X, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: T, ts: Ptr<Tagged<U>>) -> V {
        hash_policy_traits::<FlatHashSetPolicy<Y>>::apply::<W, X, T, Tagged<U>, V, FlatHashSetPolicy<Y>, ()>(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        T,
        TaggedUnion<UnionCppGCManagedBase>,
        U,
        T,
        Ptr<TaggedUnion<UnionCppGCManagedBase>>,
        (),
    > for hash_policy_traits<FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>>
where
    T: DecomposeValue<TaggedUnion<UnionCppGCManagedBase>, U, T, Ptr<TaggedUnion<UnionCppGCManagedBase>>, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: T, ts: Ptr<TaggedUnion<UnionCppGCManagedBase>>) -> U {
        hash_policy_traits::<FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>>::apply::<
            T,
            Ptr<TaggedUnion<UnionCppGCManagedBase>>,
            T,
            TaggedUnion<UnionCppGCManagedBase>,
            U,
            FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>,
            (),
        >(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<T>,
        V<None_>,
        U,
        T,
        Ptr<V<None_>>,
        (),
    > for hash_policy_traits<FlatHashSetPolicy<V<None_>>>
where
    Ptr<T>: DecomposeValue<V<None_>, U, T, Ptr<V<None_>>, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<V<None_>>) -> U {
        hash_policy_traits::<FlatHashSetPolicy<V<None_>>>::apply::<
            T,
            Ptr<V<None_>>,
            Ptr<T>,
            V<None_>,
            U,
            FlatHashSetPolicy<V<None_>>,
            (),
        >(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<
            EmplaceDecomposable<
                raw_hash_set<FlatHashSetPolicy<Ptr<T>>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<Ptr<T>>>,
            >,
        >,
        Ptr<U>,
        pair<
            RawHashSetIteratorZoneAllocator<
                FlatHashSetPolicy<Ptr<T>>,
                HashEqHash<Ptr<T>>,
                HashEqEq<Ptr<T>>,
                ZoneAllocator<Ptr<T>>,
                Ptr<T>,
            >,
            bool,
        >,
        EmplaceDecomposable<
            raw_hash_set<FlatHashSetPolicy<Ptr<T>>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<Ptr<T>>>,
        >,
        Ptr<V>,
        (),
    > for hash_policy_traits<FlatHashSetPolicy<Ptr<T>>>
where
    raw_hash_set<FlatHashSetPolicy<Ptr<T>>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<Ptr<T>>>:
        raw_hash_map::FindOrPrepareInsert<Ptr<U>, Ptr<T>, ()>,
    Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<U>, Ptr<V>, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn apply(
        f: Ptr<
            EmplaceDecomposable<
                raw_hash_set<FlatHashSetPolicy<Ptr<T>>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<Ptr<T>>>,
            >,
        >,
        ts: Ptr<Ptr<U>>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashSetPolicy<Ptr<T>>,
            HashEqHash<Ptr<T>>,
            HashEqEq<Ptr<T>>,
            ZoneAllocator<Ptr<T>>,
            Ptr<T>,
        >,
        bool,
    > {
        hash_policy_traits::<FlatHashSetPolicy<Ptr<T>>>::apply::<
            EmplaceDecomposable<
                raw_hash_set<FlatHashSetPolicy<Ptr<T>>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<Ptr<T>>>,
            >,
            Ptr<V>,
            Ptr<
                EmplaceDecomposable<
                    raw_hash_set<
                        FlatHashSetPolicy<Ptr<T>>,
                        HashEqHash<Ptr<T>>,
                        HashEqEq<Ptr<T>>,
                        ZoneAllocator<Ptr<T>>,
                    >,
                >,
            >,
            Ptr<U>,
            pair<
                RawHashSetIteratorZoneAllocator<
                    FlatHashSetPolicy<Ptr<T>>,
                    HashEqHash<Ptr<T>>,
                    HashEqEq<Ptr<T>>,
                    ZoneAllocator<Ptr<T>>,
                    Ptr<T>,
                >,
                bool,
            >,
            FlatHashSetPolicy<Ptr<T>>,
            (),
        >(f, ts)
    }
}

#[cfg(feature = "v8")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<Ptr<InlinedAllocation>>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<InlinedAllocation>>>>>, Ptr<InlinedAllocation>, PairRawHashSetIteratorBool_15, EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<InlinedAllocation>>>>, Ptr<InlinedAllocation>, ()>: apply(f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<InlinedAllocation>>>>>, ts: Ptr<Ptr<InlinedAllocation>>) -> PairRawHashSetIteratorBool_15 = Self::apply::<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<InlinedAllocation>>>>, Ptr<InlinedAllocation>, Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<InlinedAllocation>>>>>, Ptr<InlinedAllocation>, PairRawHashSetIteratorBool_15, FlatHashSetPolicy<Ptr<InlinedAllocation>>, HashEqHash<Ptr<InlinedAllocation>>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<ValueNode>>>>>,
        Ptr<T>,
        PairRawHashSetIteratorBool_16,
        EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<ValueNode>>>>,
        Ptr<U>,
        (),
    > for hash_policy_traits<FlatHashSetPolicy<Ptr<ValueNode>>>
where
    raw_hash_set_2<FlatHashSetPolicy<Ptr<ValueNode>>>: FindOrPrepareInsertSoo<Ptr<T>, Ptr<ValueNode>>,
    Ptr<Ptr<ValueNode>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<U>, 0, 0, false>,
    HashEqHash<Ptr<ValueNode>>: HashWithSeed_2<T, Ptr<T>>,
    HashEqEq<Ptr<ValueNode>>: CallWithValue<ValueNode, T, Ptr<T>>,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        New<HashKey<HashEqHash<Ptr<ValueNode>>, Ptr<T>, true, 0>, HashKey<HashEqHash<Ptr<ValueNode>>, Ptr<T>, true, 0>>,
{
    #[inline(always)]
    unsafe fn apply(
        f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<ValueNode>>>>>,
        ts: Ptr<Ptr<T>>,
    ) -> PairRawHashSetIteratorBool_16 {
        hash_policy_traits::<FlatHashSetPolicy<Ptr<ValueNode>>>::apply::<
            EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<ValueNode>>>>,
            Ptr<U>,
            Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<ValueNode>>>>>,
            Ptr<T>,
            PairRawHashSetIteratorBool_16,
            FlatHashSetPolicy<Ptr<ValueNode>>,
            HashEqHash<Ptr<ValueNode>>,
        >(f, ts)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy, U: Copy, V: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<T>, Item, U, T, V, ()>
    for hash_policy_traits<NodeHashSetPolicy>
where
    NodeHashSetPolicy: Apply<Ptr<T>, Item, U, T, V, ()>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<T>, ts: Ptr<Item>) -> U {
        hash_policy_traits::<NodeHashSetPolicy>::apply::<T, V, Ptr<T>, Item, U, NodeHashSetPolicy, ()>(f, ts)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashPolicyTraitsOpIndex as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<RawHashSetOpIndexDoublyThreadedList>>, pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>, pair<RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo, bool>, EmplaceDecomposable<RawHashSetOpIndexDoublyThreadedList>, pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>, ()>: apply(f: Ptr<EmplaceDecomposable<RawHashSetOpIndexDoublyThreadedList>>, ts: Ptr<pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>) -> pair<RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo, bool> = Self::apply_emplace_decomposable);
#[cfg(feature = "v8")]
rt::forward!(hash_policy_traits<FlatHashMapPolicy<OpIndex, BaseData>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<RawHashSetBaseData>>, pair<OpIndex, BaseData>, pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData, bool>, EmplaceDecomposable<RawHashSetBaseData>, pair<OpIndex, BaseData>, ()>: apply(f: Ptr<EmplaceDecomposable<RawHashSetBaseData>>, ts: Ptr<pair<OpIndex, BaseData>>) -> pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData, bool> = Self::apply_emplace_decomposable);
#[cfg(feature = "unittests")]
rt::forward!(HashPolicyTraitsFnPair as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EqualElement<string, StringEq, Ptr<string>>>, pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>, bool, EqualElement<string, StringEq, Ptr<string>>, Ptr<pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>, ()>: apply(f: Ptr<EqualElement<string, StringEq, Ptr<string>>>, ts: Ptr<pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>) -> bool = Self::apply_string_flat_hash_map_policy);

#[cfg(feature = "v8")]
impl<T: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<HashElement<StringHash, true, 0>>,
        pair<string, T>,
        usize,
        HashElement<StringHash, true, 0>,
        Ptr<pair<string, T>>,
        (),
    > for hash_policy_traits<FlatHashMapPolicy<string, T>>
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<HashElement<StringHash, true, 0>>, ts: Ptr<pair<string, T>>) -> usize {
        hash_policy_traits::<FlatHashMapPolicy<string, T>>::apply_hash_element::<StringHash>(f, ts)
    }
}

#[cfg(feature = "v8")]
rt::forward!(hash_policy_traits<FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<HashElement<Hash<MemoryAddress>, true, 0>>, pair<MemoryAddress, SnapshotTableKeyOpIndex>, usize, HashElement<Hash<MemoryAddress>, true, 0>, Ptr<pair<MemoryAddress, SnapshotTableKeyOpIndex>>, ()>: apply(f: Ptr<HashElement<Hash<MemoryAddress>, true, 0>>, ts: Ptr<pair<MemoryAddress, SnapshotTableKeyOpIndex>>) -> usize = Self::apply_hash_element::<Hash<MemoryAddress>>);
#[cfg(feature = "redline")]
rt::forward!(hash_policy_traits<FlatHashMapPolicy<string_view, Ptr<Binding>>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<EqualElement<string_view, StringEq>, pair<string_view, Ptr<Binding>>, bool, EqualElement<string_view, StringEq>, Ptr<pair<string_view, Ptr<Binding>>>, ()>: apply(f: EqualElement<string_view, StringEq>, ts: Ptr<pair<string_view, Ptr<Binding>>>) -> bool = Self::apply_equal_element::<StringEq>);
#[cfg(feature = "v8")]
rt::forward!(HashPolicyTraitsHeapObject as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<EqualElement<TaggedHeapObject, KeyEqualSafe>, pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>, bool, EqualElement<TaggedHeapObject, KeyEqualSafe>, Ptr<pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>, ()>: apply(f: EqualElement<TaggedHeapObject, KeyEqualSafe>, ts: Ptr<pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>) -> bool = Self::apply_equal_element::<KeyEqualSafe>);
#[cfg(feature = "v8")]
rt::forward!(hash_policy_traits<FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EqualElement<MemoryAddress, equal_to<MemoryAddress>, Ptr<MemoryAddress>>>, pair<MemoryAddress, SnapshotTableKeyOpIndex>, bool, EqualElement<MemoryAddress, equal_to<MemoryAddress>, Ptr<MemoryAddress>>, Ptr<pair<MemoryAddress, SnapshotTableKeyOpIndex>>, ()>: apply(f: Ptr<EqualElement<MemoryAddress, equal_to<MemoryAddress>, Ptr<MemoryAddress>>>, ts: Ptr<pair<MemoryAddress, SnapshotTableKeyOpIndex>>) -> bool = Self::apply_memory_address_memory_address);
#[cfg(feature = "v8")]
rt::forward!(hash_policy_traits<FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<RawHashSetOpIndexSnapshotTableKey>>, pair<MemoryAddress, SnapshotTableKeyOpIndex>, pair<RawHashSetIteratorMemoryAddress, bool>, EmplaceDecomposable<RawHashSetOpIndexSnapshotTableKey>, pair<MemoryAddress, SnapshotTableKeyOpIndex>, ()>: apply(f: Ptr<EmplaceDecomposable<RawHashSetOpIndexSnapshotTableKey>>, ts: Ptr<pair<MemoryAddress, SnapshotTableKeyOpIndex>>) -> pair<RawHashSetIteratorMemoryAddress, bool> = Self::apply_memory_address_emplace_decomposable);
#[cfg(feature = "v8")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<Ptr<HeapObjectHeader>>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>>, Ptr<HeapObjectHeader>, PairRawHashSetIteratorBool_2, EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>, Ptr<Ptr<HeapObjectHeader>>, ()>: apply(f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>>, ts: Ptr<Ptr<HeapObjectHeader>>) -> PairRawHashSetIteratorBool_2 = Self::apply_heap_object_header);

#[cfg(feature = "unittests")]
impl<T: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<EqualElement<DictionaryEntry<T>, equal_to<DictionaryEntry<T>>, Ptr<DictionaryEntry<T>>>>,
        DictionaryEntry<T>,
        bool,
        EqualElement<DictionaryEntry<T>, equal_to<DictionaryEntry<T>>, Ptr<DictionaryEntry<T>>>,
        Ptr<DictionaryEntry<T>>,
        (),
    > for hash_policy_traits<FlatHashSetPolicy<DictionaryEntry<T>>>
where
    Ptr<DictionaryEntry<T>>: Eq<T>,
{
    #[inline(always)]
    unsafe fn apply(
        f: Ptr<EqualElement<DictionaryEntry<T>, equal_to<DictionaryEntry<T>>, Ptr<DictionaryEntry<T>>>>,
        ts: Ptr<DictionaryEntry<T>>,
    ) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<DictionaryEntry<T>>>::apply_equal_element::<equal_to<DictionaryEntry<T>>>(
            f, ts,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<string>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EqualElement<string, StringEq, Ptr<string>>>, string, bool, EqualElement<string, StringEq, Ptr<string>>, Ptr<string>, ()>: apply(f: Ptr<EqualElement<string, StringEq, Ptr<string>>>, ts: Ptr<string>) -> bool = Self::apply_equal_element::<StringEq>);

#[cfg(feature = "unittests")]
impl<T: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<HashElement<Hash<DictionaryEntry<T>>, true, 0>>,
        DictionaryEntry<T>,
        usize,
        HashElement<Hash<DictionaryEntry<T>>, true, 0>,
        Ptr<DictionaryEntry<T>>,
        (),
    > for hash_policy_traits<FlatHashSetPolicy<DictionaryEntry<T>>>
where
    MixingHashState: HashWithSeedWithValue<Ptr<DictionaryEntry<T>>, DictionaryEntry<T>>,
{
    #[inline(always)]
    unsafe fn apply(f: Ptr<HashElement<Hash<DictionaryEntry<T>>, true, 0>>, ts: Ptr<DictionaryEntry<T>>) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<DictionaryEntry<T>>>::apply_hash_element::<Hash<DictionaryEntry<T>>>(
            f, ts,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<string>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<HashElement<StringHash, true, 0>>, string, usize, HashElement<StringHash, true, 0>, Ptr<string>, ()>: apply(f: Ptr<HashElement<StringHash, true, 0>>, ts: Ptr<string>) -> usize = Self::apply_hash_element::<StringHash>);

#[cfg(feature = "unittests")]
impl<T: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<
        Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>>>,
        DictionaryEntry<T>,
        pair<raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>, bool>,
        EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>>,
        Ptr<DictionaryEntry<T>>,
        (),
    > for hash_policy_traits<FlatHashSetPolicy<DictionaryEntry<T>>>
where
    raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>: FindOrPrepareInsertSmallString<T>,
    MixingHashState: HashWithSeedWithValue<Ptr<DictionaryEntry<T>>, DictionaryEntry<T>>,
    FlatHashSetPolicy<DictionaryEntry<T>>: Value,
    Ptr<DictionaryEntry<T>>: Eq<T>,
    DictionaryEntry<T>: NewWithZone<Ptr<DictionaryEntry<T>>, false, (), (), (), false>,
    FunctionRef<unsafe fn(usize, usize) -> usize>: New<
            HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, Ptr<DictionaryEntry<T>>>,
            HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, Ptr<DictionaryEntry<T>>>,
        >,
{
    #[inline(always)]
    unsafe fn apply(
        f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>>>,
        ts: Ptr<DictionaryEntry<T>>,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>, bool> {
        hash_policy_traits::<FlatHashSetPolicy<DictionaryEntry<T>>>::apply_emplace_decomposable::<()>(f, ts)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<string>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<string>>>>, string, PairRawHashSetIteratorBool_8, EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<string>>>, Ptr<string>, ()>: apply(f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<string>>>>, ts: Ptr<string>) -> PairRawHashSetIteratorBool_8 = Self::apply_emplace_decomposable::<string>);
#[cfg(feature = "redline")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<Ptr<Binding>>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>>>>, Ptr<Binding>, PairRawHashSetIteratorBool_3, EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>>>, Ptr<Binding>, ()>: apply(f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>>>>, ts: Ptr<Ptr<Binding>>) -> PairRawHashSetIteratorBool_3 = Self::apply_binding);
#[cfg(feature = "unittests")]
rt::forward!(hash_policy_traits<FlatHashSetPolicy<string>> as crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Apply<EqualElement<string_view, StringEq>, string, bool, EqualElement<string_view, StringEq>, Ptr<string>, ()>: apply(f: EqualElement<string_view, StringEq>, ts: Ptr<string>) -> bool = Self::apply_string_flat_hash_set_policy);
