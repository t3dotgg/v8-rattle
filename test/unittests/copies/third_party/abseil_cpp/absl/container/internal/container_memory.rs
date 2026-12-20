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
use crate::lib::functional::equal_to;
use crate::lib::memory::{AllocatorAlignedType, allocator, allocator_traits};
use crate::lib::new::launder;
use crate::lib::string::basic_string;
use crate::lib::tuple::{TupleStringViewMove, tuple, tuple_2, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    PairStringBasicStringConstFn, PairStringBasicStringConstMoveOnlyAny, pair, piecewise_construct_t,
};
use crate::lib::vector::{VectorI32Allocator, VectorU16Allocator, VectorWasmType};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::IS_LAYOUT_COMPATIBLE_VALUE;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType, EqualElement, EqualElementFastTypeIdType, EqualElementI32U32, EqualElementI8,
    EqualElementSnapshotScopeId, EqualElementStringBasicString, EqualElementStringView, EqualElementU16,
    EqualElementU8, EqualElementU8VectorDictionaryEntry, HashElementFastTypeIdType, HashElementHashEqHash_11,
    HashElementHashEqHash_12, HashElementI32VectorDictionaryEntryHash, HashElementPrefilterHash,
    HashElementSnapshotScopeId, HashElementStateHash, HashElementString, HashElementStringHash, HashElementU16Hash,
    HashElementU16VectorDictionaryEntryHash, HashElementU32, HashElementU8Hash, HashElementU8VectorDictionaryEntryHash,
    HashKeyDFAStateHashEqHash, HashKeyDFAStateStateHash, HashKeyFastTypeIdType, HashKeyI32U32,
    HashKeyI32VectorDictionaryEntry, HashKeyI8, HashKeyPrefilter, HashKeyRegexp, HashKeySnapshotScopeId,
    HashKeyStringBasicString, HashKeyStringDictionaryEntry, HashKeyU16, HashKeyU16VectorDictionaryEntry, HashKeyU8,
    HashKeyU8VectorDictionaryEntry, MapSlotPolicyFnPair, MapSlotPolicyMoveOnlyAny, MapSlotTypeFnPair,
    MapSlotTypeMoveOnlyAny, is_destruction_trivial,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqHash, StringEq, StringHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetEmplaceDecomposableString, RawHashSetIteratorStringFlatHashSetPolicy,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashString, HashWithSeed};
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
    let mut my_mem_alloc = AllocatorAlignedType::new::<i8>(*alloc_);
    let p = allocator_traits::<AllocatorAlignedType>::allocate_allocator_ref(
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
    let mut my_mem_alloc = AllocatorAlignedType::new::<i8>(*alloc_);
    allocator_traits::<AllocatorAlignedType>::deallocate::<AlignedType<1, i8>>(
        &raw mut my_mem_alloc,
        p as *mut AlignedType<1, i8>,
        n.wrapping_add(size_of::<AlignedType<1, i8>>()).wrapping_sub(1),
    );
}

/// A helper function for implementing apply() in set policies.
pub unsafe fn decompose_value_i8(f: EqualElementI8, arg: *mut u8) -> bool {
    let key = arg as *const u8;
    f.call_u8_equal_to(*key, arg)
}

pub unsafe fn decompose_value_u8_vector_dictionary_entry_equal_element(
    f: *mut EqualElementU8VectorDictionaryEntry,
    arg: *mut DictionaryEntry<VectorWasmType>,
) -> bool {
    let key = arg as *const DictionaryEntry<VectorWasmType>;
    EqualElementU8VectorDictionaryEntry::call_u8_vector_dictionary_entry_equal_to(f, key, arg)
}

pub unsafe fn decompose_value_i32(f: EqualElementI32U32, arg: *mut u32) -> bool {
    let key = arg as *const u32;
    f.call_u32_equal_to(*key, arg)
}

pub unsafe fn decompose_value_dfa_state(f: EqualElement<*mut DFAState, StateEqual>, arg: *mut *mut DFAState) -> bool {
    let key = arg as *const *mut DFAState;
    f.call_state_equal(*key, arg)
}

pub unsafe fn decompose_value_prefilter(
    f: EqualElement<*mut Prefilter, PrefilterEqual>,
    arg: *mut *mut Prefilter,
) -> bool {
    let key = arg as *const *mut Prefilter;
    f.call_prefilter_equal(*key, arg)
}

pub unsafe fn decompose_value_string_view(f: EqualElementStringView, arg: *mut basic_string<i8>) -> bool {
    let key = arg as *const basic_string<i8>;
    f.call_string_eq_string(key, arg)
}

pub unsafe fn decompose_value_u8_vector_dictionary_entry_hash_hash_element(
    f: *mut HashElementU8VectorDictionaryEntryHash,
    arg: *mut DictionaryEntry<VectorWasmType>,
) -> usize {
    let key = arg as *const DictionaryEntry<VectorWasmType>;
    HashElementU8VectorDictionaryEntryHash::call_u8_vector_dictionary_entry_u8_vector_dictionary_entry_ref(f, key, arg)
}

pub unsafe fn decompose_value_u8_hash_hash_element(f: *mut HashElementU8Hash, arg: *mut u8) -> usize {
    let key = arg as *const u8;
    HashElementU8Hash::call_u8_u8_ref(f, *key, arg)
}

pub unsafe fn decompose_value_u16(f: *mut HashElementU16Hash, arg: *mut u16) -> usize {
    let key = arg as *const u16;
    HashElementU16Hash::call_u16_u16_ref(f, *key, arg)
}

pub unsafe fn decompose_value_emplace_decomposable(
    f: *mut RawHashSetEmplaceDecomposableString,
    arg: *mut basic_string<i8>,
) -> pair<RawHashSetIteratorStringFlatHashSetPolicy, bool> {
    let key = arg as *const basic_string<i8>;
    RawHashSetEmplaceDecomposableString::call_3::<
        *mut basic_string<i8>,
        basic_string<i8>,
        FlatHashSetPolicy<basic_string<i8>>,
    >(f, key, arg)
}

impl MapSlotPolicyFnPair {
    #[inline]
    pub unsafe fn construct_ptr_string(
        alloc_: *mut allocator<PairStringBasicStringConstFn>,
        slot: *mut MapSlotTypeFnPair,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*mut basic_string<i8>>,
        args_5: *mut tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<PairStringBasicStringConstFn>>::construct_ref_tuple_move_tuple::<
                allocator<PairStringBasicStringConstFn>,
                basic_string<i8>,
                pair<Option<unsafe fn()>, Option<unsafe fn()>>,
                *mut basic_string<i8>,
                tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
                0,
            >(*alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            allocator_traits::<allocator<PairStringBasicStringConstFn>>::construct_ref_tuple_move_tuple::<
                allocator<PairStringBasicStringConstFn>,
                basic_string<i8>,
                pair<Option<unsafe fn()>, Option<unsafe fn()>>,
                *mut basic_string<i8>,
                tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
                0,
            >(*alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
        }
    }
}

impl MapSlotPolicyMoveOnlyAny {
    #[inline]
    pub unsafe fn construct_ptr_string(
        alloc_: *mut allocator<PairStringBasicStringConstMoveOnlyAny>,
        slot: *mut MapSlotTypeMoveOnlyAny,
        args: *const piecewise_construct_t,
        args_4: *mut TupleStringViewMove,
        args_5: *mut tuple_5,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<PairStringBasicStringConstMoveOnlyAny>>::construct_string_pair_allocator_ref(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_4,
                *args_5,
            );
        } else {
            allocator_traits::<allocator<PairStringBasicStringConstMoveOnlyAny>>::construct_string_pair_allocator_ref(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_4,
                *args_5,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_string_basic_string(
        alloc_: *mut allocator<PairStringBasicStringConstMoveOnlyAny>,
        slot: *mut MapSlotTypeMoveOnlyAny,
    ) -> integral_constant<bool> {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<PairStringBasicStringConstMoveOnlyAny>>::destroy_pair_6::<
                basic_string<i8>,
                MoveOnlyAny,
            >(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits::<allocator<PairStringBasicStringConstMoveOnlyAny>>::destroy_pair_6::<
                basic_string<i8>,
                MoveOnlyAny,
            >(*alloc_, &raw mut (*slot).value);
        }
        is_destruction_trivial()
    }

    #[inline]
    pub unsafe fn transfer_string_basic_string(
        alloc_: *mut allocator<PairStringBasicStringConstMoveOnlyAny>,
        new_slot: *mut MapSlotTypeMoveOnlyAny,
        old_slot: *mut MapSlotTypeMoveOnlyAny,
    ) -> integral_constant<bool> {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
        Self::emplace(new_slot);
        if is_relocatable.to_bool::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut PairStringBasicStringConstMoveOnlyAny>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<PairStringBasicStringConstMoveOnlyAny>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<PairStringBasicStringConstMoveOnlyAny>>::construct_pair_move_pair_allocator_ref(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<PairStringBasicStringConstMoveOnlyAny>>::construct_ref_4::<
                allocator<PairStringBasicStringConstMoveOnlyAny>,
                PairStringBasicStringConstMoveOnlyAny,
                *mut PairStringBasicStringConstMoveOnlyAny,
                0,
                0,
            >(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        Self::destroy_string_basic_string(alloc_, old_slot);
        is_relocatable
    }
}

impl HashElementStringHash {
    #[inline]
    pub unsafe fn call_string_string_ref(
        this: *const Self,
        key: *const basic_string<i8>,
        p2: *mut basic_string<i8>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string(StringHash { _empty: 0 }, key, (*this).seed)
    }
}

impl HashElementU8VectorDictionaryEntryHash {
    #[inline]
    pub unsafe fn call_u8_vector_dictionary_entry_u8_vector_dictionary_entry_ref(
        this: *const Self,
        key: *const DictionaryEntry<VectorWasmType>,
        p2: *mut DictionaryEntry<VectorWasmType>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u8_vector_dictionary_entry(
            Hash::<DictionaryEntry<VectorWasmType>> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_u8_vector_dictionary_entry_u8_vector_dictionary_entry_hash(
        this: *const Self,
        key: *const DictionaryEntry<VectorWasmType>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u8_vector_dictionary_entry(
            Hash::<DictionaryEntry<VectorWasmType>> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElementU8Hash {
    #[inline]
    pub unsafe fn call_i8(this: *const Self, key: i8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_i8(Hash::<u8> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_u8_u8_ref(this: *const Self, key: u8, p2: *mut u8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u8(Hash::<u8> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_u8_u8_hash(this: *const Self, key: u8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u8(Hash::<u8> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }
}

impl HashElementU32 {
    #[inline]
    pub unsafe fn call_i32_u32(this: *const Self, key: i32) -> usize {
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

impl HashElementU16Hash {
    #[inline]
    pub unsafe fn call_u16_u16_ref(this: *const Self, key: u16, p2: *mut u16) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u16(Hash::<u16> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_u16_u16_hash(this: *const Self, key: u16) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u16(Hash::<u16> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }
}

impl HashElementStateHash {
    #[inline]
    pub unsafe fn call_dfa_state_dfa_state(this: *const Self, key: *mut DFAState, p2: *mut *mut DFAState) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        StateHash { _empty: 0 }.call(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_dfa_state_state_hash(this: *const Self, key: *mut DFAState) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        StateHash { _empty: 0 }.call(key) ^ (*this).seed
    }
}

impl HashElementPrefilterHash {
    #[inline]
    pub unsafe fn call_prefilter_prefilter(this: *const Self, key: *mut Prefilter, p2: *mut *mut Prefilter) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        PrefilterHash { _empty: 0 }.call(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_prefilter_prefilter_hash(this: *const Self, key: *mut Prefilter) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        PrefilterHash { _empty: 0 }.call(key) ^ (*this).seed
    }
}

impl HashKeyDFAStateStateHash {
    #[inline]
    pub unsafe fn call_state_hash(this: *const Self, seed: usize) -> usize {
        HashElementStateHash::call_dfa_state_state_hash(
            &HashElementStateHash::new_2(StateHash { _empty: 0 }, seed),
            (*this).key,
        )
    }

    /// Static version of the above to pass to type erased functions.
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_state_hash(data as *const Self, seed)
    }
}

impl HashKeyPrefilter {
    #[inline]
    pub unsafe fn call_prefilter_hash(this: *const Self, seed: usize) -> usize {
        HashElementPrefilterHash::call_prefilter_prefilter_hash(
            &HashElementPrefilterHash::new_2(PrefilterHash { _empty: 0 }, seed),
            (*this).key,
        )
    }

    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_prefilter_hash(data as *const Self, seed)
    }
}

impl HashKeyDFAStateHashEqHash {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyRegexp {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyStringBasicString {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call_usize(data as *const Self, seed) }
}

impl HashKeyFastTypeIdType {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyStringDictionaryEntry {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyI32VectorDictionaryEntry {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyU8VectorDictionaryEntry {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyU16VectorDictionaryEntry {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyI8 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyU8 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyI32U32 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeyU16 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl HashKeySnapshotScopeId {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_2(data as *const Self, seed)
    }
}

impl EqualElementFastTypeIdType {
    #[inline]
    pub unsafe fn call_fast_type_id_type(
        this: *const Self,
        lhs: FastTypeIdType,
        p2: *const FastTypeIdType,
        p3: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) -> bool {
        return equal_to::<FastTypeIdType> { _empty: 0, _of: std::marker::PhantomData }.call_2(lhs, (*this).rhs);
    }
}

impl EqualElementI8 {
    #[inline]
    pub unsafe fn call_u8_equal_to(self, lhs: u8, p2: *mut u8) -> bool {
        return equal_to::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_5(lhs, self.rhs as u8);
    }
}

impl EqualElementU8VectorDictionaryEntry {
    #[inline]
    pub unsafe fn call_u8_vector_dictionary_entry_equal_to(
        this: *const Self,
        lhs: *const DictionaryEntry<VectorWasmType>,
        p2: *mut DictionaryEntry<VectorWasmType>,
    ) -> bool {
        return equal_to::<DictionaryEntry<VectorWasmType>> { _empty: 0, _of: std::marker::PhantomData }
            .call_u8(lhs, (*this).rhs);
    }
}

impl EqualElementI32U32 {
    #[inline]
    pub unsafe fn call_u32_equal_to(self, lhs: u32, p2: *mut u32) -> bool {
        return equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_5(lhs, self.rhs as u32);
    }
}

impl EqualElement<*mut DFAState, StateEqual> {
    #[inline]
    pub unsafe fn call_state_equal(self, lhs: *mut DFAState, p2: *mut *mut DFAState) -> bool {
        return StateEqual { _empty: 0 }.call(lhs, self.rhs);
    }
}

impl EqualElement<*mut Prefilter, PrefilterEqual> {
    #[inline]
    pub unsafe fn call_prefilter_equal(self, lhs: *mut Prefilter, p2: *mut *mut Prefilter) -> bool {
        return PrefilterEqual { _empty: 0 }.call(lhs, self.rhs);
    }
}

impl EqualElementStringBasicString {
    #[inline]
    pub unsafe fn call_string_basic_string(
        this: *const Self,
        lhs: *const basic_string<i8>,
        p2: *const basic_string<i8>,
        p3: *mut pair<Option<unsafe fn()>, Option<unsafe fn()>>,
    ) -> bool {
        return StringEq { _empty: 0 }
            .call(<basic_string<i8>>::to_string_view(lhs), <basic_string<i8>>::to_string_view((*this).rhs));
    }

    #[inline]
    pub unsafe fn call_string_eq_i8_string(
        this: *const Self,
        lhs: *const basic_string<i8>,
        p2: *mut basic_string<i8>,
    ) -> bool {
        return StringEq { _empty: 0 }
            .call(<basic_string<i8>>::to_string_view(lhs), <basic_string<i8>>::to_string_view((*this).rhs));
    }
}

impl EqualElementStringView {
    #[inline]
    pub unsafe fn call_string_eq_string(self, lhs: *const basic_string<i8>, p2: *mut basic_string<i8>) -> bool {
        return StringEq { _empty: 0 }.call(<basic_string<i8>>::to_string_view(lhs), self.rhs);
    }
}

impl EqualElementU8 {
    #[inline]
    pub unsafe fn call_u8_equal_to(this: *const Self, lhs: u8, p2: *mut u8) -> bool {
        return equal_to::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_5(lhs, (*this).rhs);
    }
}

impl EqualElementU16 {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, lhs: u16, p2: *mut u16) -> bool {
        return equal_to::<u16> { _empty: 0, _of: std::marker::PhantomData }.call_5(lhs, (*this).rhs);
    }
}

impl EqualElementSnapshotScopeId {
    #[inline]
    pub unsafe fn call_snapshot_scope_id(
        this: *const Self,
        lhs: SnapshotScopeId,
        p2: *const SnapshotScopeId,
        p3: *mut *mut SnapshotSourceScopeData,
    ) -> bool {
        return equal_to::<SnapshotScopeId> { _empty: 0, _of: std::marker::PhantomData }
            .call_snapshot_scope_id(lhs, (*this).rhs);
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
    HashElementHashEqHash_11::call_ptr_2::<DFAState>(
        &HashElementHashEqHash_11::new(*f, seed),
        *(slot as *const *mut DFAState),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_hash_eq_hash_regexp(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut Regexp>;
    HashElementHashEqHash_12::call_ptr_2::<Regexp>(
        &HashElementHashEqHash_12::new(*f, seed),
        *(slot as *const *mut Regexp),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_fast_type_id_type(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<FastTypeIdType>;
    HashElementFastTypeIdType::call_5::<FastTypeIdType>(
        &HashElementFastTypeIdType::new(*f, seed),
        *(slot as *const FastTypeIdType),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_string(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const HashString;
    HashElementString::call::<*const DictionaryEntry<basic_string<i8>>>(
        &HashElementString::new(*f, seed),
        slot as *const DictionaryEntry<basic_string<i8>>,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_i32(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<DictionaryEntry<VectorI32Allocator>>;
    HashElementI32VectorDictionaryEntryHash::call::<*const DictionaryEntry<VectorI32Allocator>>(
        &HashElementI32VectorDictionaryEntryHash::new(*f, seed),
        slot as *const DictionaryEntry<VectorI32Allocator>,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_u8_vector_dictionary_entry_hash(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<DictionaryEntry<VectorWasmType>>;
    HashElementU8VectorDictionaryEntryHash::call_u8_vector_dictionary_entry_u8_vector_dictionary_entry_hash(
        &HashElementU8VectorDictionaryEntryHash::new(*f, seed),
        slot as *const DictionaryEntry<VectorWasmType>,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_u16_vector_dictionary_entry_hash(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<DictionaryEntry<VectorU16Allocator>>;
    HashElementU16VectorDictionaryEntryHash::call::<*const DictionaryEntry<VectorU16Allocator>>(
        &HashElementU16VectorDictionaryEntryHash::new(*f, seed),
        slot as *const DictionaryEntry<VectorU16Allocator>,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_u8_hash(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<u8>;
    HashElementU8Hash::call_u8_u8_hash(&HashElementU8Hash::new(*f, seed), *(slot as *const u8))
}

pub unsafe fn type_erased_apply_to_slot_fn_u16_hash(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<u16>;
    HashElementU16Hash::call_u16_u16_hash(&HashElementU16Hash::new(*f, seed), *(slot as *const u16))
}

pub unsafe fn type_erased_apply_to_slot_fn_snapshot_scope_id(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<SnapshotScopeId>;
    HashElementSnapshotScopeId::call_6(&HashElementSnapshotScopeId::new(*f, seed), *(slot as *const SnapshotScopeId))
}

pub unsafe fn type_erased_apply_to_slot_fn_state_hash(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const StateHash;
    HashElementStateHash::call_dfa_state_state_hash(
        &HashElementStateHash::new_2(*f, seed),
        *(slot as *const *mut DFAState),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_prefilter_hash(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const PrefilterHash;
    HashElementPrefilterHash::call_prefilter_prefilter_hash(
        &HashElementPrefilterHash::new_2(*f, seed),
        *(slot as *const *mut Prefilter),
    )
}
