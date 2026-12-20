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
// From third_party/abseil-cpp/absl/container/internal/container_memory.h

use crate::lib::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::functional::{EqualToU8, equal_to};
use crate::lib::memory::{allocator, allocator_traits, default_delete, unique_ptr};
use crate::lib::new::launder;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_0, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{PairRawHashSetIteratorBool_10, PairStringBasicStringMoveOnlyAny, pair, piecewise_construct_t};
use crate::lib::vector::vector;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::IS_LAYOUT_COMPATIBLE_VALUE;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType, EqualElement, EqualElementU8, HashElement, HashElementString, HashKey, HashKeyDFAState,
    HashKeyFastTypeIdType, HashKeyI32U32, HashKeyI32Vector, HashKeyI8, HashKeyRegexp, HashKeySnapshotScopeId,
    HashKeyStringBasicString, HashKeyStringDictionaryEntry, HashKeyU16, HashKeyU16Vector, HashKeyU8, HashKeyU8Vector,
    MapSlotPolicyMoveOnlyAny, MapSlotTypeMoveOnlyAny, is_destruction_trivial,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqHash, StringEq, StringHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{EmplaceDecomposable, raw_hash_set_2};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashI32, HashU16, HashU8, HashWithSeed};
use crate::third_party::fuzztest::src::fuzztest::internal::any::MoveOnlyAny;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::re2::src::re2::dfa::{DFAState, StateEqual, StateHash};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::{PrefilterEqual, PrefilterHash};
use crate::third_party::re2::src::re2::regexp::Regexp;

#[repr(C, align(2))]
#[derive(Clone, Copy)]
pub struct AlignedType2 {
    /// When alignment is sufficient for the allocated memory to store pointers,
    /// include a pointer member so that swisstable backing arrays end up in the
    /// pointer-containing partition for heap partitioning.
    pub pointer: i8,
}

/// Allocates at least n bytes aligned to the specified alignment.
/// Alignment must be a power of 2. It must be positive.
///
/// Note that many allocators don't honor alignment requirements above certain
/// threshold (usually either alignof(std::max_align_t) or alignof(void*)).
/// Allocate() doesn't apply alignment corrections. If the underlying allocator
/// returns insufficiently alignment pointer, that's what you are going to get.
pub unsafe fn allocate(alloc_: *mut allocator<i8>, n: usize) -> *mut rt::c_void {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator::<AlignedType<1, i8>>::new::<i8>(*alloc_);
    let p = allocator_traits::<allocator<AlignedType<1, i8>>>::allocate_allocator_2(
        &raw mut my_mem_alloc,
        n.wrapping_add(size_of::<AlignedType<1, i8>>()).wrapping_sub(1),
    ) as *mut rt::c_void;
    p
}

/// The pointer must have been previously obtained by calling
/// Allocate<Alignment>(alloc, n).
pub unsafe fn deallocate(alloc_: *mut allocator<i8>, p: *mut rt::c_void, n: usize) {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator::<AlignedType<1, i8>>::new::<i8>(*alloc_);
    allocator_traits::<allocator<AlignedType<1, i8>>>::deallocate::<AlignedType<1, i8>>(
        &raw mut my_mem_alloc,
        p as *mut AlignedType<1, i8>,
        n.wrapping_add(size_of::<AlignedType<1, i8>>()).wrapping_sub(1),
    );
}

/// A helper function for implementing apply() in set policies.
pub unsafe fn decompose_value_i8(f: EqualElement<i8, equal_to<u8>>, arg: *mut u8) -> bool {
    let key = arg as *const u8;
    f.call(*key, arg)
}

pub unsafe fn decompose_value_u8_equal_element(
    f: *mut EqualElementU8,
    arg: *mut DictionaryEntry<vector<u8, allocator<u8>>>,
) -> bool {
    let key = arg as *const DictionaryEntry<vector<u8, allocator<u8>>>;
    EqualElementU8::call_u8(f, key, arg)
}

pub unsafe fn decompose_value_i32(f: EqualElement<i32, equal_to<u32>>, arg: *mut u32) -> bool {
    let key = arg as *const u32;
    f.call(*key, arg)
}

pub unsafe fn decompose_value_dfa_state(f: EqualElement<*mut DFAState, StateEqual>, arg: *mut *mut DFAState) -> bool {
    let key = arg as *const *mut DFAState;
    f.call(*key, arg)
}

pub unsafe fn decompose_value_prefilter(
    f: EqualElement<*mut Prefilter, PrefilterEqual>,
    arg: *mut *mut Prefilter,
) -> bool {
    let key = arg as *const *mut Prefilter;
    f.call(*key, arg)
}

pub unsafe fn decompose_value_string_view(f: EqualElement<string_view, StringEq>, arg: *mut string) -> bool {
    let key = arg as *const string;
    f.call_string_eq_string(key, arg)
}

pub unsafe fn decompose_value_u8_hash(
    f: *mut HashElement<HashU8, true, 0>,
    arg: *mut DictionaryEntry<vector<u8, allocator<u8>>>,
) -> usize {
    let key = arg as *const DictionaryEntry<vector<u8, allocator<u8>>>;
    HashElement::<HashU8, true, 0>::call_0_u8_vector(f, key, arg)
}

pub unsafe fn decompose_value_u8(f: *mut HashElement<Hash<u8>, true, 0>, arg: *mut u8) -> usize {
    let key = arg as *const u8;
    HashElement::<Hash<u8>, true, 0>::call_0_u8(f, *key, arg)
}

pub unsafe fn decompose_value_u16(f: *mut HashElement<Hash<u16>, true, 0>, arg: *mut u16) -> usize {
    let key = arg as *const u16;
    HashElement::<Hash<u16>, true, 0>::call_0_u16(f, *key, arg)
}

pub unsafe fn decompose_value_emplace_decomposable(
    f: *mut EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<string>>>,
    arg: *mut string,
) -> PairRawHashSetIteratorBool_10 {
    let key = arg as *const string;
    EmplaceDecomposable::<raw_hash_set_2<FlatHashSetPolicy<string>>>::call_2::<
        *mut string,
        string,
        FlatHashSetPolicy<string>,
    >(f, key, arg)
}

impl MapSlotPolicyMoveOnlyAny {
    #[inline]
    pub unsafe fn construct_ptr(
        alloc_: *mut allocator<PairStringBasicStringMoveOnlyAny>,
        slot: *mut MapSlotTypeMoveOnlyAny,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut string_view>,
        args_3: *mut tuple_0,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<PairStringBasicStringMoveOnlyAny>>::construct_string_ref_pair(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_2,
                *args_3,
            );
        } else {
            allocator_traits::<allocator<PairStringBasicStringMoveOnlyAny>>::construct_string_ref_pair(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_2,
                *args_3,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_string_basic_string(
        alloc_: *mut allocator<PairStringBasicStringMoveOnlyAny>,
        slot: *mut MapSlotTypeMoveOnlyAny,
    ) -> false_type {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<PairStringBasicStringMoveOnlyAny>>::destroy_pair_5::<string, MoveOnlyAny>(
                *alloc_,
                (*slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<PairStringBasicStringMoveOnlyAny>>::destroy_pair_5::<string, MoveOnlyAny>(
                *alloc_,
                &raw mut (*slot).value,
            );
        }
        is_destruction_trivial()
    }

    #[inline]
    pub unsafe fn transfer_string_basic_string(
        alloc_: *mut allocator<PairStringBasicStringMoveOnlyAny>,
        new_slot: *mut MapSlotTypeMoveOnlyAny,
        old_slot: *mut MapSlotTypeMoveOnlyAny,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_bool::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut PairStringBasicStringMoveOnlyAny>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<PairStringBasicStringMoveOnlyAny>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<PairStringBasicStringMoveOnlyAny>>::construct_pair_pair(
                *alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<PairStringBasicStringMoveOnlyAny>>::construct_string_move_allocator_ref_2::<
                unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>,
            >(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        Self::destroy_string_basic_string(alloc_, old_slot);
        is_relocatable
    }
}

impl HashElement<StringHash, true, 0> {
    #[inline]
    pub unsafe fn call_0_string(this: *const Self, key: *const string, p2: *mut string) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string(StringHash { _empty: 0 }, key, (*this).seed)
    }
}

impl HashElement<HashU8, true, 0> {
    #[inline]
    pub unsafe fn call_0_u8_vector(
        this: *const Self,
        key: *const DictionaryEntry<vector<u8, allocator<u8>>>,
        p2: *mut DictionaryEntry<vector<u8, allocator<u8>>>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u8_vector(HashU8 { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_u8_vector(this: *const Self, key: *const DictionaryEntry<vector<u8, allocator<u8>>>) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u8_vector(HashU8 { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }
}

impl HashElement<Hash<u8>, true, 0> {
    #[inline]
    pub unsafe fn call_u8_i8(this: *const Self, key: i8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_i8(Hash::<u8> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_0_u8(this: *const Self, key: u8, p2: *mut u8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u8(Hash::<u8> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_u8_u8(this: *const Self, key: u8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u8(Hash::<u8> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }
}

impl HashElement<Hash<u32>, true, 0> {
    #[inline]
    pub unsafe fn call_u32_i32(this: *const Self, key: i32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_i32_u32(
            Hash::<u32> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElement<Hash<u16>, true, 0> {
    #[inline]
    pub unsafe fn call_0_u16(this: *const Self, key: u16, p2: *mut u16) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u16(Hash::<u16> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_u16(this: *const Self, key: u16) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u16(Hash::<u16> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }
}

impl HashElement<StateHash, false, 8> {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *mut DFAState, p2: *mut *mut DFAState) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        StateHash { _empty: 0 }.call(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_dfa_state(this: *const Self, key: *mut DFAState) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        StateHash { _empty: 0 }.call(key) ^ (*this).seed
    }
}

impl HashElement<PrefilterHash, false, 8> {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *mut Prefilter, p2: *mut *mut Prefilter) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        PrefilterHash { _empty: 0 }.call(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_prefilter(this: *const Self, key: *mut Prefilter) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        PrefilterHash { _empty: 0 }.call(key) ^ (*this).seed
    }
}

impl HashKey<StateHash, *mut DFAState, false, 8> {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement::<StateHash, false, 8>::call_dfa_state(
            &HashElement::<StateHash, false, 8>::new(StateHash { _empty: 0 }, seed),
            (*this).key,
        )
    }

    /// Static version of the above to pass to type erased functions.
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey<PrefilterHash, *mut Prefilter, false, 8> {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement::<PrefilterHash, false, 8>::call_prefilter(
            &HashElement::<PrefilterHash, false, 8>::new(PrefilterHash { _empty: 0 }, seed),
            (*this).key,
        )
    }

    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyDFAState {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyRegexp {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStringBasicString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyFastTypeIdType {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStringDictionaryEntry {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyI32Vector {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyU8Vector {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyU16Vector {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyI8 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyU8 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyI32U32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyU16 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeySnapshotScopeId {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl EqualElement<FastTypeIdType, equal_to<FastTypeIdType>> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: FastTypeIdType,
        p2: *const FastTypeIdType,
        p3: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) -> bool {
        return equal_to::<FastTypeIdType> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

impl EqualElement<i8, equal_to<u8>> {
    #[inline]
    pub unsafe fn call(self, lhs: u8, p2: *mut u8) -> bool {
        return equal_to::<u8> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, self.rhs as u8);
    }
}

impl EqualElementU8 {
    #[inline]
    pub unsafe fn call_u8(
        this: *const Self,
        lhs: *const DictionaryEntry<vector<u8, allocator<u8>>>,
        p2: *mut DictionaryEntry<vector<u8, allocator<u8>>>,
    ) -> bool {
        return EqualToU8 { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

impl EqualElement<i32, equal_to<u32>> {
    #[inline]
    pub unsafe fn call(self, lhs: u32, p2: *mut u32) -> bool {
        return equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, self.rhs as u32);
    }
}

impl EqualElement<*mut DFAState, StateEqual> {
    #[inline]
    pub unsafe fn call(self, lhs: *mut DFAState, p2: *mut *mut DFAState) -> bool {
        return StateEqual { _empty: 0 }.call(lhs, self.rhs);
    }
}

impl EqualElement<*mut Prefilter, PrefilterEqual> {
    #[inline]
    pub unsafe fn call(self, lhs: *mut Prefilter, p2: *mut *mut Prefilter) -> bool {
        return PrefilterEqual { _empty: 0 }.call(lhs, self.rhs);
    }
}

impl EqualElement<string, StringEq, *const string> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: *const string,
        p2: *const string,
        p3: *mut pair<Option<unsafe fn()>, Option<unsafe fn()>>,
    ) -> bool {
        return StringEq { _empty: 0 }.call(string::to_string_view(lhs), string::to_string_view((*this).rhs));
    }

    #[inline]
    pub unsafe fn call_string_eq_i8_string(this: *const Self, lhs: *const string, p2: *mut string) -> bool {
        return StringEq { _empty: 0 }.call(string::to_string_view(lhs), string::to_string_view((*this).rhs));
    }
}

impl EqualElement<string_view, StringEq> {
    #[inline]
    pub unsafe fn call_string_eq_string(self, lhs: *const string, p2: *mut string) -> bool {
        return StringEq { _empty: 0 }.call(string::to_string_view(lhs), self.rhs);
    }
}

impl EqualElement<u8, equal_to<u8>> {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: u8, p2: *mut u8) -> bool {
        return equal_to::<u8> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

impl EqualElement<u16, equal_to<u16>> {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: u16, p2: *mut u16) -> bool {
        return equal_to::<u16> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

impl EqualElement<SnapshotScopeId, equal_to<SnapshotScopeId>> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: SnapshotScopeId,
        p2: *const SnapshotScopeId,
        p3: *mut *mut SnapshotSourceScopeData,
    ) -> bool {
        return equal_to::<SnapshotScopeId> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

/// Type erased function to apply `Fn` to data inside of the `slot`.
/// The data is expected to have type `T`.
pub unsafe fn type_erased_apply_to_slot_fn_hash_eq_hash_dfa_state(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut DFAState>;
    HashElement::<HashEqHash<*mut DFAState>, true, 0>::call::<DFAState>(
        &HashElement::<HashEqHash<*mut DFAState>, true, 0>::new(*f, seed),
        *(slot as *const *mut DFAState),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_hash_eq_hash_regexp(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut Regexp>;
    HashElement::<HashEqHash<*mut Regexp>, true, 0>::call::<Regexp>(
        &HashElement::<HashEqHash<*mut Regexp>, true, 0>::new(*f, seed),
        *(slot as *const *mut Regexp),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_fast_type_id_type(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<FastTypeIdType>;
    HashElement::<Hash<FastTypeIdType>, true, 0>::call_3::<FastTypeIdType>(
        &HashElement::<Hash<FastTypeIdType>, true, 0>::new(*f, seed),
        *(slot as *const FastTypeIdType),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_string(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<DictionaryEntry<string>>;
    HashElementString::call::<*const DictionaryEntry<string>>(
        &HashElementString::new(*f, seed),
        slot as *const DictionaryEntry<string>,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_i32(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const HashI32;
    HashElement::<HashI32, true, 0>::call::<*const DictionaryEntry<vector<i32, allocator<i32>>>>(
        &HashElement::<HashI32, true, 0>::new(*f, seed),
        slot as *const DictionaryEntry<vector<i32, allocator<i32>>>,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_u8_vector(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashU8;
    HashElement::<HashU8, true, 0>::call_u8_vector(
        &HashElement::<HashU8, true, 0>::new(*f, seed),
        slot as *const DictionaryEntry<vector<u8, allocator<u8>>>,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_u16_vector(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashU16;
    HashElement::<HashU16, true, 0>::call::<*const DictionaryEntry<vector<u16, allocator<u16>>>>(
        &HashElement::<HashU16, true, 0>::new(*f, seed),
        slot as *const DictionaryEntry<vector<u16, allocator<u16>>>,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_u8_hash(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<u8>;
    HashElement::<Hash<u8>, true, 0>::call_u8_u8(&HashElement::<Hash<u8>, true, 0>::new(*f, seed), *(slot as *const u8))
}

pub unsafe fn type_erased_apply_to_slot_fn_u16_hash(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<u16>;
    HashElement::<Hash<u16>, true, 0>::call_u16(
        &HashElement::<Hash<u16>, true, 0>::new(*f, seed),
        *(slot as *const u16),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_snapshot_scope_id(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<SnapshotScopeId>;
    HashElement::<Hash<SnapshotScopeId>, true, 0>::call_2(
        &HashElement::<Hash<SnapshotScopeId>, true, 0>::new(*f, seed),
        *(slot as *const SnapshotScopeId),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_state_hash(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const StateHash;
    HashElement::<StateHash, false, 8>::call_dfa_state(
        &HashElement::<StateHash, false, 8>::new(*f, seed),
        *(slot as *const *mut DFAState),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_prefilter_hash(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const PrefilterHash;
    HashElement::<PrefilterHash, false, 8>::call_prefilter(
        &HashElement::<PrefilterHash, false, 8>::new(*f, seed),
        *(slot as *const *mut Prefilter),
    )
}
