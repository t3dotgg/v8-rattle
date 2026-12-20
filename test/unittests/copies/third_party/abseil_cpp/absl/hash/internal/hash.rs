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
// -----------------------------------------------------------------------------
// File: hash.h
// -----------------------------------------------------------------------------
//
// From third_party/abseil-cpp/absl/hash/internal/hash.h

use crate::lib::__optional::optional::optional_usize;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::{AbslHashValue_MixingHashState, FastTypeIdType};
use crate::lib::third_party::abseil_cpp::absl::base::internal::unaligned_access::UnalignedLoad32;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32, vector_u8};
use crate::src::copies::third_party::abseil_cpp::absl::hash::internal::hash::{
    HashImpl_string_view, HashImpl_u32, Hash_u32,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_i32;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Regexp_ptr_Hash, HashEq_State_ptr_Hash,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{
    CombineRaw, CombineRawImpl, HashSelect_UniquelyRepresentedProbe, HashStateBase_MixingHashState, HashWithSeed,
    MixingHashState,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    AbslHashValue_MixingHashState_string, AbslHashValue_MixingHashState_vector_i32,
    AbslHashValue_MixingHashState_vector_u16, AbslHashValue_MixingHashState_vector_u8, DictionaryEntry_string,
    DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::prefilter::{Prefilter, Prefilter_Op};
use crate::third_party::re2::src::re2::regexp::Regexp;

impl HashWithSeed {
    #[inline]
    pub unsafe fn hash_Hash_State_ptr(
        self,
        hasher: HashEq_State_ptr_Hash,
        value: *mut DFA_State,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_State_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Regexp_ptr(self, hasher: HashEq_Regexp_ptr_Hash, value: *mut Regexp, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Regexp_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_f283(self, hasher: Hash_FastTypeIdType, value: FastTypeIdType, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_FastTypeIdType)).hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_cf59(self, hasher: Hash_const_State_ptr, value: *const DFA_State, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_const_State_ptr)).hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_7bf7(self, hasher: Hash_const_Regexp_ptr, value: *const Regexp, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_const_Regexp_ptr)).hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_843b(
        self,
        hasher: Hash_DictionaryEntry_string,
        value: *const DictionaryEntry_string,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_DictionaryEntry_string)).hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_6d9d(
        self,
        hasher: Hash_DictionaryEntry_vector_i32,
        value: *const DictionaryEntry_vector_i32,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_DictionaryEntry_vector_i32)).hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_0362(
        self,
        hasher: Hash_DictionaryEntry_vector_u8,
        value: *const DictionaryEntry_vector_u8,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_DictionaryEntry_vector_u8)).hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_3736(
        self,
        hasher: Hash_DictionaryEntry_vector_u16,
        value: *const DictionaryEntry_vector_u16,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_DictionaryEntry_vector_u16)).hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_u8_i8(self, hasher: Hash_u8, value: i8, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_u8)).hash_with_seed(value as u8, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_u8_u8(self, hasher: Hash_u8, value: u8, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_u8)).hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_u32_i32(self, hasher: Hash_u32, value: i32, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_u32)).hash_with_seed(value as u32, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_u16_u16(self, hasher: Hash_u16, value: u16, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_u16)).hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_2735(self, hasher: Hash_SnapshotScopeId, value: SnapshotScopeId, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_SnapshotScopeId)).hash_with_seed(value, seed)
    }
}

// Convenience function that combines `hash_state` with the byte representation
// of `value`.
pub unsafe fn hash_bytes_MixingHashState_Op_0(
    hash_state: MixingHashState,
    value: *const Prefilter_Op,
) -> MixingHashState {
    let start = value as *const u8;
    let v: usize = UnalignedLoad32(start as *const rt::c_void) as usize;
    rt::zeroed!(CombineRaw).call_MixingHashState(hash_state, v)
}

// AbslHashValue() for hashing bool values
//
// We use SFINAE to ensure that this overload only accepts bool, not types that
// are convertible to bool.
pub unsafe fn AbslHashValue_MixingHashState_bool(hash_state: MixingHashState, value: bool) -> MixingHashState {
    // We use ~size_t{} instead of 1 so that all bits are different between
    // true/false instead of only 1.
    HashStateBase_MixingHashState::combine_usize(hash_state, &if value { !0 } else { 0 })
}

// AbslHashValue() for hashing pointers
pub unsafe fn AbslHashValue_MixingHashState_const_State_ptr(
    hash_state: MixingHashState,
    ptr: *const DFA_State,
) -> MixingHashState {
    let v = ptr as usize;
    // Due to alignment, pointers tend to have low bits as zero, and the next few
    // bits follow a pattern since they are also multiples of some base value.
    // The PointerAlignment test verifies that our mixing is good enough to handle
    // these cases.
    HashStateBase_MixingHashState::combine_usize(hash_state, &raw const v)
}

pub unsafe fn AbslHashValue_MixingHashState_const_Regexp_ptr(
    hash_state: MixingHashState,
    ptr: *const Regexp,
) -> MixingHashState {
    let v = ptr as usize;
    // Due to alignment, pointers tend to have low bits as zero, and the next few
    // bits follow a pattern since they are also multiples of some base value.
    // The PointerAlignment test verifies that our mixing is good enough to handle
    // these cases.
    HashStateBase_MixingHashState::combine_usize(hash_state, &raw const v)
}

pub unsafe fn AbslHashValue_MixingHashState_const_void_ptr(
    hash_state: MixingHashState,
    ptr: *const rt::c_void,
) -> MixingHashState {
    let v = ptr as usize;
    // Due to alignment, pointers tend to have low bits as zero, and the next few
    // bits follow a pattern since they are also multiples of some base value.
    // The PointerAlignment test verifies that our mixing is good enough to handle
    // these cases.
    HashStateBase_MixingHashState::combine_usize(hash_state, &raw const v)
}

// AbslHashValue for hashing std::vector
//
// Do not use this for vector<bool> on platforms that have a working
// implementation of std::hash. It does not have a .data(), and a fallback for
// std::hash<> is most likely faster.
pub unsafe fn AbslHashValue_MixingHashState_6b74(
    hash_state: MixingHashState,
    vector: *const vector_i32,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_contiguous_i32(
        hash_state,
        vector_i32::data_const(vector),
        vector_i32::size(vector),
    )
}

pub unsafe fn AbslHashValue_MixingHashState_u8_allocator_u8(
    hash_state: MixingHashState,
    vector: *const vector_u8,
) -> MixingHashState {
    MixingHashState::combine_contiguous(hash_state, vector_u8::data_const(vector), vector_u8::size(vector))
}

pub unsafe fn AbslHashValue_MixingHashState_0c22(
    hash_state: MixingHashState,
    vector: *const __Cr_vector_u16_afb8d,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_contiguous_u16(
        hash_state,
        __Cr_vector_u16_afb8d::data_const(vector),
        __Cr_vector_u16_afb8d::size(vector),
    )
}

// AbslHashValue for hashing std::optional
pub unsafe fn AbslHashValue_MixingHashState_usize(
    mut hash_state: MixingHashState,
    opt: *const optional_usize,
) -> MixingHashState {
    if (*opt).__Cr_to_bool_const_8ddb6() {
        hash_state =
            HashStateBase_MixingHashState::combine_usize(hash_state, optional_usize::__Cr_op_deref_const_fee27(opt));
    }
    HashStateBase_MixingHashState::combine_bool(
        hash_state,
        (*opt).base.base.base.base.base.__Cr_has_value_const_914d6(),
    )
}

// Mixes all values in the range [data, data+size) into the hash state.
// This overload accepts only uniquely-represented types, and hashes them by
// hashing the entire range of bytes.
pub unsafe fn hash_range_or_bytes_MixingHashState_i32(
    hash_state: MixingHashState,
    data: *const i32,
    size: usize,
) -> MixingHashState {
    let bytes = data as *const u8;
    MixingHashState::combine_contiguous(hash_state, bytes, size_of::<i32>().wrapping_mul(size))
}

pub unsafe fn hash_range_or_bytes_MixingHashState_u16(
    hash_state: MixingHashState,
    data: *const u16,
    size: usize,
) -> MixingHashState {
    let bytes = data as *const u8;
    MixingHashState::combine_contiguous(hash_state, bytes, size_of::<u16>().wrapping_mul(size))
}

impl HashSelect_UniquelyRepresentedProbe {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_Op(state: MixingHashState, value: *const Prefilter_Op) -> MixingHashState {
        hash_bytes_MixingHashState_Op_0(state, value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_FastTypeIdType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_Span_const_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_const_State_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_const_Regexp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_const_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_DictionaryEntry_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_DictionaryEntry_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_DictionaryEntry_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_DictionaryEntry_vector_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_State {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_Prefilter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_optional_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_vector_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_SnapshotScopeId {
    pub _empty: u8,
}

impl HashSelect_HashValueProbe_FastTypeIdType {
    // The std::conditional_t<false, H, T> test is to enable SFINAE by making T
    // be a dependent type.
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: FastTypeIdType) -> MixingHashState {
        AbslHashValue_MixingHashState(state, value)
    }
}

impl HashSelect_HashValueProbe_Span_const_i32 {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: Span_const_i32) -> MixingHashState {
        crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::AbslHashValue_MixingHashState(
            state, value,
        )
    }
}

impl HashSelect_HashValueProbe_bool {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: bool) -> MixingHashState {
        AbslHashValue_MixingHashState_bool(state, value)
    }
}

impl HashSelect_HashValueProbe_const_State_ptr {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: *const DFA_State) -> MixingHashState {
        AbslHashValue_MixingHashState_const_State_ptr(state, value)
    }
}

impl HashSelect_HashValueProbe_const_Regexp_ptr {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: *const Regexp) -> MixingHashState {
        AbslHashValue_MixingHashState_const_Regexp_ptr(state, value)
    }
}

impl HashSelect_HashValueProbe_const_void_ptr {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: *const rt::c_void) -> MixingHashState {
        AbslHashValue_MixingHashState_const_void_ptr(state, value)
    }
}

impl HashSelect_HashValueProbe_DictionaryEntry_string {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(
        state: MixingHashState,
        value: *const DictionaryEntry_string,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState_string(state, value)
    }
}

impl HashSelect_HashValueProbe_DictionaryEntry_vector_i32 {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(
        state: MixingHashState,
        value: *const DictionaryEntry_vector_i32,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState_vector_i32(state, value)
    }
}

impl HashSelect_HashValueProbe_DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(
        state: MixingHashState,
        value: *const DictionaryEntry_vector_u8,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState_vector_u8(state, value)
    }
}

impl HashSelect_HashValueProbe_DictionaryEntry_vector_u16 {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(
        state: MixingHashState,
        value: *const DictionaryEntry_vector_u16,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState_vector_u16(state, value)
    }
}

impl HashSelect_HashValueProbe_State {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: *const DFA_State) -> MixingHashState {
        crate::third_party::re2::src::re2::dfa::AbslHashValue_MixingHashState(state, value)
    }
}

impl HashSelect_HashValueProbe_Prefilter {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: *const Prefilter) -> MixingHashState {
        crate::third_party::re2::src::re2::prefilter::AbslHashValue_MixingHashState(state, value)
    }
}

impl HashSelect_HashValueProbe_optional_usize {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: optional_usize) -> MixingHashState {
        AbslHashValue_MixingHashState_usize(state, &raw const value)
    }
}

impl HashSelect_HashValueProbe_string {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: *const string) -> MixingHashState {
        crate::src::copies::third_party::abseil_cpp::absl::hash::internal::hash::AbslHashValue_MixingHashState(
            state,
            string::to_string_view(value),
        )
    }
}

impl HashSelect_HashValueProbe_vector_i32 {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: *const vector_i32) -> MixingHashState {
        AbslHashValue_MixingHashState_6b74(state, value)
    }
}

impl HashSelect_HashValueProbe_vector_u8 {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: *const vector_u8) -> MixingHashState {
        AbslHashValue_MixingHashState_u8_allocator_u8(state, value)
    }
}

impl HashSelect_HashValueProbe_vector_u16 {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(
        state: MixingHashState,
        value: *const __Cr_vector_u16_afb8d,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState_0c22(state, value)
    }
}

impl HashSelect_HashValueProbe_SnapshotScopeId {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: SnapshotScopeId) -> MixingHashState {
        crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::AbslHashValue_MixingHashState(
            state,
            &raw const value,
        )
    }
}

impl MixingHashState {
    #[inline]
    pub unsafe fn hash_State(value: *const DFA_State) -> usize { Self::hash_with_seed_State_0(value, Self::Seed()) }

    #[inline]
    pub unsafe fn hash_Prefilter(value: *const Prefilter) -> usize {
        Self::hash_with_seed_Prefilter_0(value, Self::Seed())
    }

    #[inline]
    pub unsafe fn hash_string_view(value: string_view) -> usize {
        Self::hash_with_seed_string_view_0(value, Self::Seed())
    }

    // For performance reasons in non-opt mode, we specialize this for
    // integral types.
    // Otherwise we would be instantiating and calling dozens of functions for
    // something that is just one multiplication and a couple xor's.
    // The result should be the same as running the whole algorithm, but faster.
    #[inline]
    pub unsafe fn hash_with_seed_u8_0(value: u8, seed: usize) -> usize { CombineRawImpl(seed, value as usize) }

    #[inline]
    pub unsafe fn hash_with_seed_u16_0(value: u16, seed: usize) -> usize { CombineRawImpl(seed, value as usize) }

    #[inline]
    pub unsafe fn hash_with_seed_FastTypeIdType_0(value: FastTypeIdType, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_FastTypeIdType(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_const_State_ptr_0(value: *const DFA_State, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_const_State_ptr(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_const_Regexp_ptr_0(value: *const Regexp, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_const_Regexp_ptr(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_DictionaryEntry_string_0(value: *const DictionaryEntry_string, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_DictionaryEntry_string(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_DictionaryEntry_vector_i32_0(
        value: *const DictionaryEntry_vector_i32,
        seed: usize,
    ) -> usize {
        HashStateBase_MixingHashState::combine_DictionaryEntry_vector_i32(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_DictionaryEntry_vector_u8_0(
        value: *const DictionaryEntry_vector_u8,
        seed: usize,
    ) -> usize {
        HashStateBase_MixingHashState::combine_DictionaryEntry_vector_u8(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_DictionaryEntry_vector_u16_0(
        value: *const DictionaryEntry_vector_u16,
        seed: usize,
    ) -> usize {
        HashStateBase_MixingHashState::combine_DictionaryEntry_vector_u16(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_State_0(value: *const DFA_State, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_State(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_Prefilter_0(value: *const Prefilter, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_Prefilter(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_SnapshotScopeId_0(value: SnapshotScopeId, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_SnapshotScopeId(Self::new(seed), value).state_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_FastTypeIdType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_const_State_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_const_Regexp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_DictionaryEntry_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_DictionaryEntry_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_DictionaryEntry_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_DictionaryEntry_vector_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_State {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_Prefilter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_SnapshotScopeId {
    pub _empty: u8,
}

impl HashImpl_State {
    #[inline]
    pub unsafe fn call(self, value: *const DFA_State) -> usize { MixingHashState::hash_State(value) }
}

impl HashImpl_Prefilter {
    #[inline]
    pub unsafe fn call(self, value: *const Prefilter) -> usize { MixingHashState::hash_Prefilter(value) }
}

impl HashImpl_string_view {
    #[inline]
    pub unsafe fn call(self, value: string_view) -> usize { MixingHashState::hash_string_view(value) }
}

impl HashImpl_FastTypeIdType {
    #[inline]
    pub unsafe fn hash_with_seed(self, value: FastTypeIdType, seed: usize) -> usize {
        MixingHashState::hash_with_seed_FastTypeIdType_0(value, seed)
    }
}

impl HashImpl_const_State_ptr {
    #[inline]
    pub unsafe fn hash_with_seed(self, value: *const DFA_State, seed: usize) -> usize {
        MixingHashState::hash_with_seed_const_State_ptr_0(value, seed)
    }
}

impl HashImpl_const_Regexp_ptr {
    #[inline]
    pub unsafe fn hash_with_seed(self, value: *const Regexp, seed: usize) -> usize {
        MixingHashState::hash_with_seed_const_Regexp_ptr_0(value, seed)
    }
}

impl HashImpl_DictionaryEntry_string {
    #[inline]
    pub unsafe fn hash_with_seed(self, value: *const DictionaryEntry_string, seed: usize) -> usize {
        MixingHashState::hash_with_seed_DictionaryEntry_string_0(value, seed)
    }
}

impl HashImpl_DictionaryEntry_vector_i32 {
    #[inline]
    pub unsafe fn hash_with_seed(self, value: *const DictionaryEntry_vector_i32, seed: usize) -> usize {
        MixingHashState::hash_with_seed_DictionaryEntry_vector_i32_0(value, seed)
    }
}

impl HashImpl_DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn hash_with_seed(self, value: *const DictionaryEntry_vector_u8, seed: usize) -> usize {
        MixingHashState::hash_with_seed_DictionaryEntry_vector_u8_0(value, seed)
    }
}

impl HashImpl_DictionaryEntry_vector_u16 {
    #[inline]
    pub unsafe fn hash_with_seed(self, value: *const DictionaryEntry_vector_u16, seed: usize) -> usize {
        MixingHashState::hash_with_seed_DictionaryEntry_vector_u16_0(value, seed)
    }
}

impl HashImpl_u8 {
    #[inline]
    pub unsafe fn hash_with_seed(self, value: u8, seed: usize) -> usize {
        MixingHashState::hash_with_seed_u8_0(value, seed)
    }
}

impl HashImpl_u16 {
    #[inline]
    pub unsafe fn hash_with_seed(self, value: u16, seed: usize) -> usize {
        MixingHashState::hash_with_seed_u16_0(value, seed)
    }
}

impl HashImpl_SnapshotScopeId {
    #[inline]
    pub unsafe fn hash_with_seed(self, value: SnapshotScopeId, seed: usize) -> usize {
        MixingHashState::hash_with_seed_SnapshotScopeId_0(value, seed)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_FastTypeIdType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_const_State_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_const_Regexp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_DictionaryEntry_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_DictionaryEntry_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_DictionaryEntry_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_DictionaryEntry_vector_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_State {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_Prefilter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_SnapshotScopeId {
    pub _empty: u8,
}

impl HashStateBase_MixingHashState {
    pub unsafe fn combine_FastTypeIdType(state: MixingHashState, value: FastTypeIdType) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_FastTypeIdType::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_Span_const_i32(state: MixingHashState, value: Span_const_i32) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_Span_const_i32::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_bool(state: MixingHashState, value: bool) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_bool::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_const_State_ptr(state: MixingHashState, value: *const DFA_State) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_const_State_ptr::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_const_Regexp_ptr(state: MixingHashState, value: *const Regexp) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_const_Regexp_ptr::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_const_void_ptr(state: MixingHashState, value: *const rt::c_void) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_const_void_ptr::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_DictionaryEntry_string(
        state: MixingHashState,
        value: *const DictionaryEntry_string,
    ) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_DictionaryEntry_string::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_DictionaryEntry_vector_i32(
        state: MixingHashState,
        value: *const DictionaryEntry_vector_i32,
    ) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_DictionaryEntry_vector_i32::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_DictionaryEntry_vector_u8(
        state: MixingHashState,
        value: *const DictionaryEntry_vector_u8,
    ) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_DictionaryEntry_vector_u8::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_DictionaryEntry_vector_u16(
        state: MixingHashState,
        value: *const DictionaryEntry_vector_u16,
    ) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_DictionaryEntry_vector_u16::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_i32_i32(state: MixingHashState, value: *const i32, values: *const i32) -> MixingHashState {
        Self::combine_i32(HashSelect_UniquelyRepresentedProbe::Invoke_MixingHashState_i32(state, value), values)
    }

    pub unsafe fn combine_State(state: MixingHashState, value: *const DFA_State) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_State::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_Op(state: MixingHashState, value: *const Prefilter_Op) -> MixingHashState {
        Self::combine(HashSelect_UniquelyRepresentedProbe::Invoke_MixingHashState_Op(state, value))
    }

    pub unsafe fn combine_Prefilter(state: MixingHashState, value: *const Prefilter) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_Prefilter::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_optional_usize_string(
        state: MixingHashState,
        value: optional_usize,
        values: *const string,
    ) -> MixingHashState {
        Self::combine_string(HashSelect_HashValueProbe_optional_usize::Invoke_MixingHashState(state, value), values)
    }

    pub unsafe fn combine_optional_usize_vector_i32(
        state: MixingHashState,
        value: optional_usize,
        values: *const vector_i32,
    ) -> MixingHashState {
        Self::combine_vector_i32(HashSelect_HashValueProbe_optional_usize::Invoke_MixingHashState(state, value), values)
    }

    pub unsafe fn combine_optional_usize_vector_u8(
        state: MixingHashState,
        value: optional_usize,
        values: *const vector_u8,
    ) -> MixingHashState {
        Self::combine_vector_u8(HashSelect_HashValueProbe_optional_usize::Invoke_MixingHashState(state, value), values)
    }

    pub unsafe fn combine_optional_usize_vector_u16(
        state: MixingHashState,
        value: optional_usize,
        values: *const __Cr_vector_u16_afb8d,
    ) -> MixingHashState {
        Self::combine_vector_u16(HashSelect_HashValueProbe_optional_usize::Invoke_MixingHashState(state, value), values)
    }

    pub unsafe fn combine_string(state: MixingHashState, value: *const string) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_string::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_vector_i32(state: MixingHashState, value: *const vector_i32) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_vector_i32::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_vector_u8(state: MixingHashState, value: *const vector_u8) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_vector_u8::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_vector_u16(state: MixingHashState, value: *const __Cr_vector_u16_afb8d) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_vector_u16::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_u32_Span_const_i32(
        state: MixingHashState,
        value: *const u32,
        values: Span_const_i32,
    ) -> MixingHashState {
        Self::combine_Span_const_i32(
            HashSelect_UniquelyRepresentedProbe::Invoke_MixingHashState_u32(state, value),
            values,
        )
    }

    pub unsafe fn combine_SnapshotScopeId(state: MixingHashState, value: SnapshotScopeId) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_SnapshotScopeId::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_contiguous_i32(state: MixingHashState, data: *const i32, size: usize) -> MixingHashState {
        hash_range_or_bytes_MixingHashState_i32(state, data, size)
    }

    pub unsafe fn combine_contiguous_u16(state: MixingHashState, data: *const u16, size: usize) -> MixingHashState {
        hash_range_or_bytes_MixingHashState_u16(state, data, size)
    }
}
