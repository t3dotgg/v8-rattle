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

use crate::lib::utility::pair;
use crate::src::base::small_vector::SmallVector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    DecomposePairEmplaceDecomposable, FlatHashMapPolicy, FlatHashMapPolicyBase,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{CallWith2Args, CallWithArgs};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::EmplaceDecomposable;
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::FindOrPrepareInsertSmallString;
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
use crate::src::objects::tagged::TaggedHeapObject;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::functional::function_ref::{FunctionRef, New};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{Call, HashElement, HashKey};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    Construct, EqualTo, Value, raw_hash_set_2, raw_hash_set_iterator,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

/// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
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
    hash_policy_traits<FlatHashMapPolicy<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsRegister = hash_policy_traits<FlatHashMapPolicy<*mut DeoptFrame, pair<Register, i32>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsSnapshotTableSnapshot =
    hash_policy_traits<FlatHashMapPolicy<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsValueNode =
    hash_policy_traits<FlatHashMapPolicy<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>>;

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
    pub unsafe fn apply<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        F: Copy,
        Ts0: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        f: T,
        ts: U,
    ) -> V
    where
        W: Apply<T, U, V, F, Ts0, T2_2, T2_3, Z, T2>,
    {
        <W as Apply<T, U, V, F, Ts0, T2_2, T2_3, Z, T2>>::apply(f, ts)
    }
}

impl<T: Copy, U: Copy> hash_policy_traits<FlatHashMapPolicy<T, U>> {
    #[inline]
    pub unsafe fn apply_emplace_decomposable<V: Copy, W: Copy, X: Copy, Y: Copy, Ts0: Copy, Ts1: Copy, Z: Copy>(
        f: *mut EmplaceDecomposable<V>,
        ts: W,
        ts_2: *mut X,
    ) -> pair<Y, bool>
    where
        *mut EmplaceDecomposable<V>: DecomposePairEmplaceDecomposable<W, X, Y, Ts0, Ts1, Z>,
    {
        FlatHashMapPolicyBase::apply_emplace_decomposable::<V, W, X, Y, Ts0, Ts1, Z>(f, ts, ts_2)
    }

    #[inline]
    pub unsafe fn apply_flat_hash_map_policy<F: Copy, V: Copy, W: Copy, X: Copy>(f: *mut F, ts: *mut pair<T, U>) -> V
    where
        F: CallWith2Args<*const T, *const T, U, V, T, W, X, (), ()>,
    {
        FlatHashMapPolicyBase::apply_2::<F, T, U, V, W, X>(f, ts)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> hash_policy_traits<FlatHashSetPolicy<T>> {
    #[inline]
    pub unsafe fn apply_flat_hash_set_policy<F: Copy, U: Copy, Ts0: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        f: *mut F,
        ts: *mut T,
    ) -> U
    where
        F: CallWithArgs<*const T, T, U, Ts0, V, W, X, Y>,
    {
        FlatHashSetPolicy::<T>::apply_2::<F, U, Ts0, V, W, X, Y>(f, ts)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> hash_policy_traits<FlatHashSetPolicy<DictionaryEntry<T>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn apply_dictionary_entry(
        f: *mut EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>>,
        ts: *const DictionaryEntry<T>,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>, bool>
    where
        raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>: FindOrPrepareInsertSmallString<T>
            + EqualTo<*const DictionaryEntry<T>, DictionaryEntry<T>, DictionaryEntry<T>, (), ()>
            + Construct<DictionaryEntry<T>, *const DictionaryEntry<T>, *const DictionaryEntry<T>>,
        HashElement<Hash<DictionaryEntry<T>>, true, 0>: Call<*const DictionaryEntry<T>, DictionaryEntry<T>>,
        FlatHashSetPolicy<DictionaryEntry<T>>: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>: New<
                *mut HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
                HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
            >,
    {
        FlatHashSetPolicy::<DictionaryEntry<T>>::apply_dictionary_entry(f, ts)
    }
}

impl<T: Copy> hash_policy_traits<FlatHashMapPolicy<i32, T>> {
    /// Returns the "value" (as opposed to the "key") portion of the element. Used
    /// by maps to implement `operator[]`, `at()` and `insert_or_assign()`.
    #[inline]
    pub unsafe fn value(elem: *mut pair<i32, T>) -> *mut T { FlatHashMapPolicyBase::value_mut::<i32, T>(elem) }
}

pub trait Apply<T, U, V, F, Args0, W, X, Y, Z>: Sized {
    unsafe fn apply(f: T, args: U) -> V;
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../../embed/third_party/abseil_cpp/absl/container/internal/hash_policy_traits.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
