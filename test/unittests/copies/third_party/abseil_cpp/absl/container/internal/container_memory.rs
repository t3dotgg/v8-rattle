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

use std::marker::PhantomData;
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::functional::equal_to;
use crate::lib::memory::{AllocatorStringPairFn, allocator, allocator_traits};
use crate::lib::new::launder;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_1, tuple_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{PairStringBasicStringMoveOnlyAny, pair, piecewise_construct_t};
use crate::lib::vector::vector;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::IS_LAYOUT_COMPATIBLE_VALUE;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType, EqualElement, HashElement, HashKey, HashKeyDFAState, HashKeyFastTypeIdType, HashKeyI32U32,
    HashKeyI32Vector, HashKeyI8, HashKeyRegexp, HashKeySnapshotScopeId, HashKeyStringBasicString,
    HashKeyStringDictionaryEntry, HashKeyU16, HashKeyU16Vector, HashKeyU8, HashKeyU8Vector, MapSlotPolicyMoveOnlyAny,
    MapSlotTypeMoveOnlyAny, map_slot_policy, map_slot_type, pair_const_first, type_erased_apply_to_slot_fn,
    type_erased_apply_to_slot_fn_0,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqHash, StringEq};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashI32, HashU16, HashU8, HashWithSeed};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::re2::src::re2::dfa::{DFAState, StateEqual, StateHash};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::{PrefilterEqual, PrefilterHash};
use crate::third_party::re2::src::re2::regexp::Regexp;
use rt::{Place as _, Ptr, Text as _};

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
pub unsafe fn allocate(alloc_: Ptr<allocator<i8>>, n: usize) -> Ptr<rt::c_void> {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator::<AlignedType<1, i8>>::new(*alloc_);
    let p = allocator_traits::<allocator<AlignedType<1, i8>>>::allocate(
        my_mem_alloc.p(),
        n.wrapping_add(size_of::<AlignedType<1, i8>>()).wrapping_sub(1),
    )
    .cast::<rt::c_void>();
    p
}

/// The pointer must have been previously obtained by calling
/// Allocate<Alignment>(alloc, n).
pub unsafe fn deallocate(alloc_: Ptr<allocator<i8>>, p: Ptr<rt::c_void>, n: usize) {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator::<AlignedType<1, i8>>::new(*alloc_);
    allocator_traits::<allocator<AlignedType<1, i8>>>::deallocate(
        my_mem_alloc.p(),
        p.cast(),
        n.wrapping_add(size_of::<AlignedType<1, i8>>()).wrapping_sub(1),
    );
}

/// A helper function for implementing apply() in map policies.
pub unsafe fn decompose_pair(
    f: Ptr<EqualElement<string, StringEq, Ptr<string>>>,
    p: Ptr<pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call(pair_const_first(p), p.first.p(), p.second.p())
}

/// A helper function for implementing apply() in set policies.
pub unsafe fn decompose_value(f: EqualElement<string_view, StringEq>, arg: Ptr<string>) -> bool {
    let key = arg;
    f.call_string(key, arg)
}

impl map_slot_policy<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>> {
    #[inline]
    pub unsafe fn construct_ptr_fn(
        alloc_: Ptr<AllocatorStringPairFn>,
        slot: Ptr<map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<string>>>,
        args_3: Ptr<tuple_2<Ptr<Option<unsafe fn()>>, Ptr<Option<unsafe fn()>>>>,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<AllocatorStringPairFn>::construct_with_3_args::<
                pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
                _,
                _,
                _,
                _,
            >(*alloc_, slot.mutable_value(), *args, *args_2, *args_3);
        } else {
            allocator_traits::<AllocatorStringPairFn>::construct_with_3_args(
                *alloc_,
                slot.value.p(),
                *args,
                *args_2,
                *args_3,
            );
        }
    }
}

impl MapSlotPolicyMoveOnlyAny {
    #[inline]
    pub unsafe fn transfer_string_basic_string(
        alloc_: Ptr<allocator<PairStringBasicStringMoveOnlyAny>>,
        new_slot: Ptr<MapSlotTypeMoveOnlyAny>,
        old_slot: Ptr<MapSlotTypeMoveOnlyAny>,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_value_type::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder(new_slot.value.p()).cast::<rt::c_void>(),
                old_slot.value.p().cast::<rt::c_void>(),
                size_of::<PairStringBasicStringMoveOnlyAny>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::construct_string_move_string_pair(
                *alloc_,
                new_slot.mutable_value(),
                old_slot.mutable_value(),
            );
        } else {
            allocator_traits::<allocator<PairStringBasicStringMoveOnlyAny>>::construct_with_arg::<
                _,
                PairStringBasicStringMoveOnlyAny,
                _,
                _,
                0,
                0,
                false,
            >(*alloc_, new_slot.value.p(), old_slot.value.p());
        }
        Self::destroy::<PairStringBasicStringMoveOnlyAny>(alloc_, old_slot);
        is_relocatable
    }
}

impl HashElement<Hash<u8>, true, 0> {
    #[inline]
    pub unsafe fn call_u8(&self, key: i8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_i8(Hash::<u8> { _empty: 0, _of: PhantomData }, key, self.seed)
    }
}

impl HashElement<Hash<u32>, true, 0> {
    #[inline]
    pub unsafe fn call_u32(&self, key: i32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_i32(Hash::<u32> { _empty: 0, _of: PhantomData }, key, self.seed)
    }
}

impl HashElement<StateHash, false, 8> {
    #[inline]
    pub unsafe fn call(&self, key: Ptr<DFAState>, p2: Ptr<Ptr<DFAState>>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        StateHash { _empty: 0 }.call(key) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_state_hash(&self, key: Ptr<DFAState>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        StateHash { _empty: 0 }.call(key) ^ self.seed
    }
}

impl HashElement<PrefilterHash, false, 8> {
    #[inline]
    pub unsafe fn call(&self, key: Ptr<Prefilter>, p2: Ptr<Ptr<Prefilter>>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        PrefilterHash { _empty: 0 }.call(key) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_prefilter_hash(&self, key: Ptr<Prefilter>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        PrefilterHash { _empty: 0 }.call(key) ^ self.seed
    }
}

impl HashKey<StateHash, Ptr<DFAState>, false, 8> {
    #[inline]
    pub unsafe fn call(&self, seed: usize) -> usize {
        HashElement::<StateHash, false, 8>::new(StateHash { _empty: 0 }, seed).call_state_hash(self.key)
    }

    pub unsafe fn get_hash_plain_dfa_state(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKey<PrefilterHash, Ptr<Prefilter>, false, 8> {
    #[inline]
    pub unsafe fn call(&self, seed: usize) -> usize {
        HashElement::<PrefilterHash, false, 8>::new(PrefilterHash { _empty: 0 }, seed).call_prefilter_hash(self.key)
    }

    pub unsafe fn get_hash_plain_prefilter(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyDFAState {
    pub unsafe fn get_hash_plain_dfa_state(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyRegexp {
    pub unsafe fn get_hash_plain_regexp(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyStringBasicString {
    pub unsafe fn get_hash_plain_string_basic_string(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFastTypeIdType {
    pub unsafe fn get_hash_plain_fast_type_id_type(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStringDictionaryEntry {
    pub unsafe fn get_hash_plain_string_dictionary_entry(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyI32Vector {
    pub unsafe fn get_hash_plain_i32_vector(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyU8Vector {
    pub unsafe fn get_hash_plain_u8_vector(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyU16Vector {
    pub unsafe fn get_hash_plain_u16_vector(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyI8 {
    pub unsafe fn get_hash_plain_i8(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyU8 {
    pub unsafe fn get_hash_plain_u8(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyI32U32 {
    pub unsafe fn get_hash_plain_i32(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyU16 {
    pub unsafe fn get_hash_plain_u16(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeySnapshotScopeId {
    pub unsafe fn get_hash_plain_snapshot_scope_id(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl EqualElement<i8, equal_to<u8>> {
    #[inline]
    pub unsafe fn call_u8(self, lhs: u8, p2: Ptr<u8>) -> bool {
        return equal_to::<u8> { _empty: 0, _of: PhantomData }.call_2(lhs, self.rhs as u8);
    }
}

impl EqualElement<i32, equal_to<u32>> {
    #[inline]
    pub unsafe fn call_u32(self, lhs: u32, p2: Ptr<u32>) -> bool {
        return equal_to::<u32> { _empty: 0, _of: PhantomData }.call_2(lhs, self.rhs as u32);
    }
}

impl EqualElement<Ptr<DFAState>, StateEqual> {
    #[inline]
    pub unsafe fn call(self, lhs: Ptr<DFAState>, p2: Ptr<Ptr<DFAState>>) -> bool {
        return StateEqual { _empty: 0 }.call(lhs, self.rhs);
    }
}

impl EqualElement<Ptr<Prefilter>, PrefilterEqual> {
    #[inline]
    pub unsafe fn call(self, lhs: Ptr<Prefilter>, p2: Ptr<Ptr<Prefilter>>) -> bool {
        return PrefilterEqual { _empty: 0 }.call(lhs, self.rhs);
    }
}

impl EqualElement<string, StringEq, Ptr<string>> {
    #[inline]
    pub unsafe fn call(
        &self,
        lhs: Ptr<string>,
        p2: Ptr<string>,
        p3: Ptr<pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
    ) -> bool {
        return StringEq { _empty: 0 }.call(lhs.to_basic_string_view(), self.rhs.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_string(&self, lhs: Ptr<string>, p2: Ptr<string>) -> bool {
        return StringEq { _empty: 0 }.call(lhs.to_basic_string_view(), self.rhs.to_basic_string_view());
    }
}

impl EqualElement<string_view, StringEq> {
    #[inline]
    pub unsafe fn call_string(self, lhs: Ptr<string>, p2: Ptr<string>) -> bool {
        return StringEq { _empty: 0 }.call(lhs.to_basic_string_view(), self.rhs);
    }
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_hash_eq_hash_dfa_state(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<DFAState>>, Ptr<DFAState>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_hash_eq_hash_regexp(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<Regexp>>, Ptr<Regexp>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_fast_type_id_type(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<Hash<FastTypeIdType>, FastTypeIdType, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_string(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn_0::<Hash<DictionaryEntry<string>>, DictionaryEntry<string>>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_i32(p0: *const rt::c_void, p1: *mut rt::c_void, p2: usize) -> usize {
    type_erased_apply_to_slot_fn_0::<HashI32, DictionaryEntry<vector<i32, allocator<i32>>>>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_u8_vector(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn_0::<HashU8, DictionaryEntry<vector<u8, allocator<u8>>>>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_u16_vector(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn_0::<HashU16, DictionaryEntry<vector<u16, allocator<u16>>>>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_u8_hash(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<Hash<u8>, u8, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_u16_hash(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<Hash<u16>, u16, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_snapshot_scope_id(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<Hash<SnapshotScopeId>, SnapshotScopeId, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_state_hash(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<StateHash, Ptr<DFAState>, false, 8>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_prefilter_hash(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<PrefilterHash, Ptr<Prefilter>, false, 8>(Ptr::new(p0), Ptr::new(p1), p2)
}
