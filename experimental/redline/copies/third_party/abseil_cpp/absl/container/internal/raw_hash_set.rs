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
// An open-addressing
// [https://en.wikipedia.org/wiki/Open_addressing]
// hashtable with quadratic probing.
//
// This is a low level hashtable on top of which different interfaces can be
// implemented, like flat_hash_set, node_hash_set, string_hash_set, etc.
//
// The table interface is similar to that of std::unordered_set. Notable
// differences are that most member functions support heterogeneous keys when
// BOTH the hash and eq functions are marked as transparent. They do so by
// providing a typedef called `is_transparent`.
//
// When heterogeneous lookup is enabled, functions that take key_type act as if
// they have an overload set like:
//
//   iterator find(const key_type& key);
//   template <class K>
//   iterator find(const K& key);
//
//   size_type erase(const key_type& key);
//   template <class K>
//   size_type erase(const K& key);
//
//   std::pair<iterator, iterator> equal_range(const key_type& key);
//   template <class K>
//   std::pair<iterator, iterator> equal_range(const K& key);
//
// When heterogeneous lookup is disabled, only the explicit `key_type` overloads
// exist.
//
// In addition the pointer to element and iterator stability guarantees are
// weaker: all iterators and pointers are invalidated after a new element is
// inserted.
//
// IMPLEMENTATION DETAILS
//
// # Table Layout
//
// A raw_hash_set's backing array consists of control bytes followed by slots
// that may or may not contain objects.
//
// The layout of the backing array, for `capacity` slots, is thus, as a
// pseudo-struct:
//
//   struct BackingArray {
//     // Sampling handler. This field isn't present when the sampling is
//     // disabled or this allocation hasn't been selected for sampling.
//     HashtablezInfoHandle infoz_;  // optional
//     // Additional number that can be added to growth_left_lower_bound.
//     // Only stored for tables with large capacities.
//     uint64_t growth_left_overflow;  // optional
//     // Control bytes for the "real" slots.
//     ctrl_t ctrl[capacity];
//     // Always `ctrl_t::kSentinel`. This is used by iterators to find when to
//     // stop and serves no other purpose.
//     ctrl_t sentinel;
//     // A copy of the first `kWidth - 1` elements of `ctrl`. This is used so
//     // that if a probe sequence picks a value near the end of `ctrl`,
//     // `Group` will have valid control bytes to look at.
//     ctrl_t clones[kWidth - 1];
//     // The actual slot data.
//     slot_type slots[capacity];
//   };
//
// The length of this array is computed by `RawHashSetLayout::alloc_size` below.
//
// Control bytes (`ctrl_t`) are bytes (collected into groups of a
// platform-specific size) that define the state of the corresponding slot in
// the slot array. Group manipulation is tightly optimized to be as efficient
// as possible: SSE and friends on x86, clever bit operations on other arches.
//
//      Group 1         Group 2        Group 3
// +---------------+---------------+---------------+
// | | | | | | | | | | | | | | | | | | | | | | | | |
// +---------------+---------------+---------------+
//
// Each control byte is either a special value for empty slots, deleted slots
// (sometimes called *tombstones*), and a special end-of-table marker used by
// iterators, or, if occupied, seven bits (H2) from the hash of the value in the
// corresponding slot.
//
// Storing control bytes in a separate array also has beneficial cache effects,
// since more logical slots will fit into a cache line.
//
// # Small Object Optimization (SOO)
//
// When the size/alignment of the value_type and the capacity of the table are
// small, we enable small object optimization and store the values inline in
// the raw_hash_set object. This optimization allows us to avoid
// allocation/deallocation as well as cache/dTLB misses.
//
// # Hashing
//
// We compute two separate hashes, `H1` and `H2`, from the hash of an object.
// `H1(hash(x))` is an index into `slots`, and essentially the starting point
// for the probe sequence. `H2(hash(x))` is a 7-bit value used to filter out
// objects that cannot possibly be the one we are looking for.
//
// # Table operations.
//
// The key operations are `insert`, `find`, and `erase`.
//
// Since `insert` and `erase` are implemented in terms of `find`, we describe
// `find` first. To `find` a value `x`, we compute `hash(x)`. From
// `H1(hash(x))` and the capacity, we construct a `probe_seq` that visits every
// group of slots in some interesting order.
//
// We now walk through these indices. At each index, we select the entire group
// starting with that index and extract potential candidates: occupied slots
// with a control byte equal to `H2(hash(x))`. If we find an empty slot in the
// group, we stop and return an error. Each candidate slot `y` is compared with
// `x`; if `x == y`, we are done and return `&y`; otherwise we continue to the
// next probe index. Tombstones effectively behave like full slots that never
// match the value we're looking for.
//
// The `H2` bits ensure when we compare a slot to an object with `==`, we are
// likely to have actually found the object.  That is, the chance is low that
// `==` is called and returns `false`.  Thus, when we search for an object, we
// are unlikely to call `==` many times.  This likelyhood can be analyzed as
// follows (assuming that H2 is a random enough hash function).
//
// Let's assume that there are `k` "wrong" objects that must be examined in a
// probe sequence.  For example, when doing a `find` on an object that is in the
// table, `k` is the number of objects between the start of the probe sequence
// and the final found object (not including the final found object).  The
// expected number of objects with an H2 match is then `k/128`.  Measurements
// and analysis indicate that even at high load factors, `k` is less than 32,
// meaning that the number of "false positive" comparisons we must perform is
// less than 1/8 per `find`.
//
// From third_party/abseil-cpp/absl/container/internal/raw_hash_set.h

use crate::experimental::redline::copies::lib::__iterator::distance::{distance_14fa, distance_const_iterator};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Binding_ptr_ptr, op_eq___wrap_iter_const_Binding_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__memory::allocator::{
    allocator_8b30, allocator_Binding_ptr, allocator_const_Binding_ptr, allocator_const_Node_ptr, allocator_f0e1,
    allocator_pair_const_Node_ptr_Node_ptr,
};
use crate::experimental::redline::copies::lib::__type_traits::is_convertible::is_convertible_1135;
use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_pair_Binding_ptr_ptr_bool_62493, __Cr_pair_Binding_ptr_ptr_bool_e87a9,
    __Cr_pair_const_Node_ptr_Node_ptr_7c215, __Cr_pair_iterator_bool_417eb, __Cr_pair_iterator_bool_4edbe,
    __Cr_pair_iterator_bool_941b1, __Cr_pair_iterator_bool_c777e, pair_9287, pair_9496, pair_Node_ptr_ptr_bool,
    pair_const_Scope_ptr_e19f, pair_const_string_view_Binding_ptr, pair_ebbf, pair_string_view_ptr_bool,
};
use crate::experimental::redline::copies::lib::tuple::tuple_Scope_ptr_ref;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    common_policy_traits_0c7d, common_policy_traits_1230, common_policy_traits_517e, common_policy_traits_53d9,
    common_policy_traits_FlatHashSetPolicy_Binding_ptr, common_policy_traits_FlatHashSetPolicy_const_Node_ptr,
    common_policy_traits_FlatHashSetPolicy_string_view,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_Identifier_ptr_Eq, EqualElement_Node_ptr_Eq, EqualElement_Scope_ptr_Eq, HashKey_Hash_Node_ptr_1_0,
    HashKey_Hash_Scope_ptr_1_0, TypeErasedApplyToSlotFn_Hash_Binding_ptr_1_0,
    TypeErasedApplyToSlotFn_Hash_Scope_ptr_1_0, TypeErasedApplyToSlotFn_Hash_const_Binding_ptr_1_0,
    TypeErasedApplyToSlotFn_Hash_const_Node_ptr_1_0, TypeErasedApplyToSlotFn_StringHash_string_view_1_0,
    container_internal_EqualElement_Binding_ptr_Eq_12aac, container_internal_EqualElement_Binding_ptr_Eq_ead08,
    container_internal_HashElement_Hash_1_0_543a9, container_internal_HashElement_Hash_1_0_638e7,
    container_internal_HashElement_Hash_1_0_87fa2, container_internal_HashElement_Hash_1_0_fd2cf,
    container_internal_HashKey_Hash_Binding_ptr_1_0_28521, container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb,
    map_slot_type_Scope_ptr_c694, map_slot_type_const_Node_ptr_Node_ptr, map_slot_type_string_view_Binding_ptr,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Binding_ptr_Eq, HashEq_Binding_ptr_Hash, HashEq_Scope_ptr_Eq, HashEq_Scope_ptr_Hash,
    HashEq_const_Binding_ptr_Eq, HashEq_const_Binding_ptr_Hash, HashEq_const_Node_ptr_Eq, HashEq_const_Node_ptr_Hash,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::{
    hash_policy_traits_28f1, hash_policy_traits_6670, hash_policy_traits_6820, hash_policy_traits_92f3,
    hash_policy_traits_FlatHashSetPolicy_Binding_ptr, hash_policy_traits_FlatHashSetPolicy_const_Node_ptr,
    hash_policy_traits_FlatHashSetPolicy_string_view,
};
use crate::experimental::redline::fast::ast::{Identifier, Node};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__type_traits::is_convertible::is_convertible_6011;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::prefetch::PrefetchToLocalCache;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_280ac;
use crate::lib::tuple::tuple;
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memset;
use crate::src::copies::lib::__memory::allocator::allocator_string_view;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_string_StringEq, EqualElement_string_view_StringEq, HashElement_StringHash_1_0,
    HashKey_StringHash_string_view_1_0,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy_P_16_8_8_16_kP_, AllocPolicy_P_24_8_8_24_kP_, AllocPolicy_P_8_8_8_8_kP_, TransferNRelocatable_16,
    TransferNRelocatable_24,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashtableTypeInfo;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{StringEq, StringHash};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    BitMask_u32_16, GroupSse2Impl, IsEmptyOrDeleted, NonIterableBitMask_u32_16, ctrl_t, ctrl_t_, op_ne,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AssertIsFull_void, AssertIsValidForComparison_void, AssertSameContainer_void, CommonFields,
    CommonFieldsGenerationInfoDisabled, Destruct_0, Destruct_1, DtorPolicy, EraseMetaOnlyLarge, EraseMetaOnlySmall,
    FitsInSooSlot, GrowSooTableToNextCapacityAndPrepareInsert_8_1, H2, HashSetIteratorGenerationInfoDisabled,
    HashtableCapacity, InsertIteratorControl, IsValidCapacity, NextCapacity, PolicyFunctions, PrepareInsertLarge,
    PrepareInsertLargeGenerationsEnabled, PrepareInsertSmallNonSoo, ProbeCapacity, ReserveTableToFitNewSize,
    SooCapacity, SooControl, SwisstableGenerationsEnabled, TransferNRelocatable_8, TryFindNewIndexWithoutProbing_void,
    full_soo_tag_t, kProbedElementIndexSentinel, probe, probe_seq_16,
};

pub unsafe fn SelectReservationSizeForIterRange_const_iterator(
    first: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    last: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    reservation_size: usize,
) -> usize {
    if reservation_size != 0 {
        return reservation_size;
    }
    if (*(&mut rt::zeroed!(is_convertible_1135) as *mut is_convertible_1135 as *const false_type))
        .__Cr_to_bool_const_97821()
    {
        return distance_const_iterator(first, last) as usize;
    }
    0
}

pub unsafe fn SelectReservationSizeForIterRange_59a0(
    first: __wrap_iter_const_Binding_ptr_ptr,
    last: __wrap_iter_const_Binding_ptr_ptr,
    reservation_size: usize,
) -> usize {
    if reservation_size != 0 {
        return reservation_size;
    }
    if (*(&mut rt::zeroed!(is_convertible_6011) as *mut is_convertible_6011 as *const true_type))
        .__Cr_to_bool_const_2a3e1()
    {
        return distance_14fa(first, last) as usize;
    }
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocPolicy_P_16_8_16_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocPolicy_P_24_8_16_24 {
    pub _empty: u8,
}

impl AllocPolicy_P_16_8_16_16 {
    pub const kP: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 16,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 16,
            value_size: 16,
        },
    };
}

pub static AllocPolicy_P_16_8_16_16_kP_: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicy_P_16_8_16_16::kP);

impl AllocPolicy_P_24_8_16_24 {
    pub const kP: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 24,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 16,
            value_size: 24,
        },
    };
}

pub static AllocPolicy_P_24_8_16_24_kP_: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicy_P_24_8_16_24::kP);

impl DtorPolicy {
    #[inline]
    pub unsafe fn GetRef_23d8() -> *const Self { Self::R_2fbe() }

    #[inline]
    pub unsafe fn R_2fbe() -> *const Self { DtorPolicy_R_2fbe_p.p() }
}

pub static DtorPolicy_R_2fbe_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type_Scope_ptr_c694>() as u32,
    slot_align_mask: (align_of::<map_slot_type_Scope_ptr_c694>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_ae75::destroy_slot_fn_impl),
});

// A SwissTable.
//
// Policy: a policy defines how to perform different operations on
// the slots of the hashtable (see hash_policy_traits.h for the full interface
// of policy).
//
// Params...: a variadic list of parameters that allows us to omit default
//            types. This reduces the mangled name of the class and the size of
//            debug strings like __PRETTY_FUNCTION__. Default types do not give
//            any new information.
//
// Hash: a (possibly polymorphic) functor that hashes keys of the hashtable. The
// functor should accept a key and return size_t as hash. For best performance
// it is important that the hash function provides high entropy across all bits
// of the hash.
// This is the first element in `Params...` if it exists, or Policy::DefaultHash
// otherwise.
//
// Eq: a (possibly polymorphic) functor that compares two keys for equality. It
// should accept two (of possibly different type) keys and return a bool: true
// if they are equal, false if they are not. If two keys compare equal, then
// their hash values as defined by Hash MUST be equal.
// This is the second element in `Params...` if it exists, or Policy::DefaultEq
// otherwise.
//
// Allocator: an Allocator
// [https://en.cppreference.com/w/cpp/named_req/Allocator] with which
// the storage of the hashtable will be allocated and the elements will be
// constructed and destroyed.
// This is the third element in `Params...` if it exists, or
// Policy::DefaultAlloc otherwise.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_3ce2 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_ae75 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_5e23 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_f1e5 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_string_view {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(
            size_of::<map_slot_type_const_Node_ptr_Node_ptr>(),
            align_of::<map_slot_type_const_Node_ptr_Node_ptr>(),
        )
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(size_of::<map_slot_type_Scope_ptr_c694>(), align_of::<map_slot_type_Scope_ptr_c694>())
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(
            size_of::<map_slot_type_string_view_Binding_ptr>(),
            align_of::<map_slot_type_string_view_Binding_ptr>(),
        )
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool { FitsInSooSlot(size_of::<*const Binding>(), align_of::<*const Binding>()) }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn SooEnabled() -> bool { FitsInSooSlot(size_of::<*const Node>(), align_of::<*const Node>()) }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn SooEnabled() -> bool { FitsInSooSlot(size_of::<*mut Binding>(), align_of::<*mut Binding>()) }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn SooEnabled() -> bool { FitsInSooSlot(size_of::<string_view>(), align_of::<string_view>()) }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn DefaultCapacity() -> usize { if Self::SooEnabled() { SooCapacity() } else { 0 } }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn DefaultCapacity() -> usize { if Self::SooEnabled() { SooCapacity() } else { 0 } }

    // Whether this table is in SOO mode or non-SOO mode.
    #[inline]
    pub unsafe fn is_soo(this: *const Self) -> bool {
        Self::SooEnabled() && Self::maybe_invalid_capacity(this).is_small()
    }

    #[inline]
    pub unsafe fn is_full_soo(this: *const Self) -> bool { Self::is_soo(this) && !Self::empty_when_small(this) }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_3ce2_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut map_slot_type_const_Node_ptr_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_ae75_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut map_slot_type_Scope_ptr_c694,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_5e23_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut map_slot_type_string_view_Binding_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_f1e5_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut *const Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut *const Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_string_view_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut string_view,
}

impl raw_hash_set_3ce2_iterator {
    // PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215 {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_ae75_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_Scope_ptr_e19f {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_5e23_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_view_Binding_ptr {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const string_view {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_3ce2_iterator {
    // PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215 {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::op_deref(this)
    }
}

impl raw_hash_set_ae75_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_Scope_ptr_e19f {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::op_deref(this)
    }
}

impl raw_hash_set_5e23_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_view_Binding_ptr {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::op_deref(this)
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view_iterator {
    // PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<string_view>();
        }
        this
    }
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_12394(
    a: *const raw_hash_set_ae75_iterator,
    b: *const raw_hash_set_ae75_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_e0284(
    a: *const raw_hash_set_FlatHashSetPolicy_string_view_iterator,
    b: *const raw_hash_set_FlatHashSetPolicy_string_view_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_78b03(
    a: *const raw_hash_set_5e23_iterator,
    b: *const raw_hash_set_5e23_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_a7b05(
    a: *const raw_hash_set_3ce2_iterator,
    b: *const raw_hash_set_3ce2_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_fdff5(
    a: *const raw_hash_set_5e23_iterator,
    b: *const raw_hash_set_5e23_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_78b03(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_8f7fd(
    a: *const raw_hash_set_3ce2_iterator,
    b: *const raw_hash_set_3ce2_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_a7b05(a, b)
}

impl raw_hash_set_3ce2_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_ae75_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut map_slot_type_Scope_ptr_c694,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_5e23_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut map_slot_type_string_view_Binding_ptr,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_f1e5_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut *const Binding, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut *const Node, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut *mut Binding, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut string_view, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_3ce2_iterator {
    // For end() iterators.
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self {
            ctrl_: std::ptr::null_mut::<ctrl_t>(),
            slot_: std::ptr::null_mut::<map_slot_type_const_Node_ptr_Node_ptr>(),
        }
    }
}

impl raw_hash_set_ae75_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<map_slot_type_Scope_ptr_c694>() }
    }
}

impl raw_hash_set_5e23_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self {
            ctrl_: std::ptr::null_mut::<ctrl_t>(),
            slot_: std::ptr::null_mut::<map_slot_type_string_view_Binding_ptr>(),
        }
    }
}

impl raw_hash_set_f1e5_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<*const Binding>() }
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<*const Node>() }
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<*mut Binding>() }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<string_view>() }
    }
}

impl raw_hash_set_3ce2_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_ae75_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_5e23_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }

    // Fixes up `ctrl_` to point to a full or sentinel by advancing `ctrl_` and
    // `slot_` until they reach one.
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }
}

impl raw_hash_set_3ce2_iterator {
    // An equality check which skips ABSL Hardening iterator invalidation
    // checks.
    // Should be used when the lifetimes of the iterators are well-enough
    // understood to prove that they cannot be invalid.
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_ae75_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_5e23_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_f1e5_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_FlatHashSetPolicy_string_view_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_3ce2_iterator {
    // Dereferences the iterator without ABSL Hardening iterator invalidation
    // checks.
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215 {
        common_policy_traits_517e::element_7257(self.slot_)
    }
}

impl raw_hash_set_ae75_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair_const_Scope_ptr_e19f {
        common_policy_traits_53d9::element_55b1(self.slot_)
    }
}

impl raw_hash_set_5e23_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair_const_string_view_Binding_ptr {
        common_policy_traits_1230::element_45e1(self.slot_)
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const string_view {
        common_policy_traits_FlatHashSetPolicy_string_view::element_FlatHashSetPolicy_string_view(self.slot_)
    }
}

impl raw_hash_set_3ce2_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_const_Node_ptr_Node_ptr { self.slot_ }
}

impl raw_hash_set_ae75_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_Scope_ptr_c694 { self.slot_ }
}

impl raw_hash_set_5e23_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_string_view_Binding_ptr { self.slot_ }
}

impl raw_hash_set_f1e5_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut *const Binding { self.slot_ }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut *const Node { self.slot_ }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut *mut Binding { self.slot_ }
}

impl raw_hash_set_FlatHashSetPolicy_string_view_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut string_view { self.slot_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_5e23_const_iterator {
    pub inner_: raw_hash_set_5e23_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_f1e5_const_iterator {
    pub inner_: raw_hash_set_f1e5_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_const_Node_ptr_const_iterator {
    pub inner_: raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_Binding_ptr_const_iterator {
    pub inner_: raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_string_view_const_iterator {
    pub inner_: raw_hash_set_FlatHashSetPolicy_string_view_iterator,
}

impl raw_hash_set_5e23_const_iterator {
    // Implicit construction from iterator.
    #[inline]
    pub unsafe fn new(i: raw_hash_set_5e23_iterator) -> Self { Self { inner_: i } }
}

impl raw_hash_set_f1e5_const_iterator {
    #[inline]
    pub unsafe fn new(i: raw_hash_set_f1e5_iterator) -> Self { Self { inner_: i } }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr_const_iterator {
    #[inline]
    pub unsafe fn new(i: raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator) -> Self { Self { inner_: i } }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr_const_iterator {
    #[inline]
    pub unsafe fn new(i: raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator) -> Self { Self { inner_: i } }
}

impl raw_hash_set_FlatHashSetPolicy_string_view_const_iterator {
    #[inline]
    pub unsafe fn new(i: raw_hash_set_FlatHashSetPolicy_string_view_iterator) -> Self { Self { inner_: i } }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const string_view {
        raw_hash_set_FlatHashSetPolicy_string_view_iterator::op_deref(&raw const (*this).inner_)
    }
}

impl raw_hash_set_5e23_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_view_Binding_ptr {
        raw_hash_set_5e23_iterator::op_arrow(&raw const (*this).inner_)
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view_const_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        raw_hash_set_FlatHashSetPolicy_string_view_iterator::op_inc(&raw mut (*this).inner_);
        this
    }
}

#[inline]
pub unsafe fn container_internal_op_eq_const_iterator_ref_const_iterator_ref_ac645(
    a: *const raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    b: *const raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
) -> bool {
    container_internal_op_eq_iterator_ref_iterator_ref_e0284(&raw const (*a).inner_, &raw const (*b).inner_)
}

#[inline]
pub unsafe fn container_internal_op_eq_const_iterator_ref_const_iterator_ref_cc3fa(
    a: *const raw_hash_set_5e23_const_iterator,
    b: *const raw_hash_set_5e23_const_iterator,
) -> bool {
    container_internal_op_eq_iterator_ref_iterator_ref_78b03(&raw const (*a).inner_, &raw const (*b).inner_)
}

#[inline]
pub unsafe fn container_internal_op_ne_const_iterator_ref_const_iterator_ref_d283e(
    a: *const raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    b: *const raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
) -> bool {
    !container_internal_op_eq_const_iterator_ref_const_iterator_ref_ac645(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_const_iterator_ref_const_iterator_ref_1b2af(
    a: *const raw_hash_set_5e23_const_iterator,
    b: *const raw_hash_set_5e23_const_iterator,
) -> bool {
    !container_internal_op_eq_const_iterator_ref_const_iterator_ref_cc3fa(a, b)
}

impl raw_hash_set_5e23_const_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner_.unchecked_equals(b.inner_) }
}

impl raw_hash_set_f1e5_const_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner_.unchecked_equals(b.inner_) }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr_const_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner_.unchecked_equals(b.inner_) }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr_const_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner_.unchecked_equals(b.inner_) }
}

impl raw_hash_set_FlatHashSetPolicy_string_view_const_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner_.unchecked_equals(b.inner_) }
}

impl raw_hash_set_5e23_const_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_string_view_Binding_ptr { self.inner_.slot() }
}

impl raw_hash_set_3ce2 {
    // Note: can't use `= default` due to non-default noexcept (causes
    // problems for some compilers). NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_1() } }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_1() } }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        reservation_size: usize,
        hash: HashEq_const_Binding_ptr_Hash,
        eq: HashEq_const_Binding_ptr_Eq,
        alloc_: allocator_const_Binding_ptr,
    ) {
        (*this).common_ = CommonFields::CreateDefault_1();
        _ = allocator_i8::new_const_Binding_ptr(alloc_);
        if reservation_size > Self::DefaultCapacity() {
            ReserveTableToFitNewSize(Self::common(this), Self::GetPolicyFunctions(), reservation_size);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        reservation_size: usize,
        hash: StringHash,
        eq: StringEq,
        alloc_: allocator_string_view,
    ) {
        (*this).common_ = CommonFields::CreateDefault_0();
        _ = allocator_i8::new_string_view(alloc_);
        if reservation_size > Self::DefaultCapacity() {
            ReserveTableToFitNewSize(Self::common(this), Self::GetPolicyFunctions(), reservation_size);
        }
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn ctor_f317(
        this: *mut Self,
        first: __wrap_iter_const_Binding_ptr_ptr,
        last: __wrap_iter_const_Binding_ptr_ptr,
        reservation_size: usize,
        hash: HashEq_const_Binding_ptr_Hash,
        eq: HashEq_const_Binding_ptr_Eq,
        alloc_: allocator_const_Binding_ptr,
    ) {
        Self::ctor(this, SelectReservationSizeForIterRange_59a0(first, last, reservation_size), hash, eq, alloc_);
        Self::insert_f1f1(this, first, last);
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn ctor_const_iterator(
        this: *mut Self,
        first: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
        last: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
        reservation_size: usize,
        hash: *const StringHash,
        eq: *const StringEq,
        alloc_: *const allocator_string_view,
    ) {
        Self::ctor(
            this,
            SelectReservationSizeForIterRange_const_iterator(first, last, reservation_size),
            *hash,
            *eq,
            *alloc_,
        );
        Self::insert_const_iterator(this, first, last);
    }

    #[inline(never)]
    pub unsafe fn new_raw_hash_set_FlatHashSetPolicy_string_view_ref(that: *mut Self) -> Self {
        let this = Self {
            common_: if common_policy_traits_FlatHashSetPolicy_string_view::transfer_uses_memcpy()
                || !Self::is_full_soo(that)
            {
                *Self::common(that)
            } else {
                CommonFields::new_full_soo_tag_t(
                    full_soo_tag_t { _empty: 0 },
                    (*Self::common(that)).soo_has_tried_sampling(),
                )
            },
        };
        _ = *Self::hash_ref(that);
        _ = *Self::eq_ref(that);
        _ = *Self::char_alloc_ref(that);
        *Self::common(that) = CommonFields::CreateDefault_0();
        this
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        if Self::empty(this) {
            return Self::end(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator(this);
        }
        let mut it = raw_hash_set_FlatHashSetPolicy_string_view_iterator::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_FlatHashSetPolicy_string_view_iterator::skip_empty_or_deleted(&raw mut it);
        it
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_3ce2_iterator {
        raw_hash_set_3ce2_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_ae75_iterator {
        raw_hash_set_ae75_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_5e23_iterator {
        raw_hash_set_5e23_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_f1e5_iterator {
        raw_hash_set_f1e5_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
        raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator {
        raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        raw_hash_set_FlatHashSetPolicy_string_view_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> raw_hash_set_FlatHashSetPolicy_string_view_const_iterator {
        raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::new(Self::begin(this as *mut Self))
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> raw_hash_set_5e23_const_iterator {
        raw_hash_set_5e23_const_iterator::new(Self::end(this as *mut Self))
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> raw_hash_set_f1e5_const_iterator {
        raw_hash_set_f1e5_const_iterator::new(Self::end(this as *mut Self))
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> raw_hash_set_FlatHashSetPolicy_const_Node_ptr_const_iterator {
        raw_hash_set_FlatHashSetPolicy_const_Node_ptr_const_iterator::new(Self::end(this as *mut Self))
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> raw_hash_set_FlatHashSetPolicy_Binding_ptr_const_iterator {
        raw_hash_set_FlatHashSetPolicy_Binding_ptr_const_iterator::new(Self::end(this as *mut Self))
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> raw_hash_set_FlatHashSetPolicy_string_view_const_iterator {
        raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::new(Self::end(this as *mut Self))
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    // This overload kicks in when the argument is a bitfield or an lvalue of
    // insertable and decomposable type.
    //
    //   union { int n : 1; };
    //   flat_hash_set<int> s;
    //   s.insert(n);
    //
    //   flat_hash_set<std::string> s;
    //   const char* p = "hello";
    //   s.insert(p);
    //
    #[inline]
    pub unsafe fn insert_Node_ptr_0(this: *mut Self, value: *const *mut Node) -> __Cr_pair_iterator_bool_4edbe {
        Self::emplace_Node_ptr_ref_0(this, value)
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    // This overload kicks in when the argument is an rvalue of init_type. Its
    // purpose is to handle brace-init-list arguments.
    //
    //   flat_hash_map<std::string, int> s;
    //   s.insert({"abc", 42});
    #[inline]
    pub unsafe fn insert(this: *mut Self, mut value: *mut Binding) -> __Cr_pair_iterator_bool_c777e {
        Self::emplace_Binding_ptr_0(this, &raw mut value)
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn insert(this: *mut Self, mut value: string_view) -> __Cr_pair_iterator_bool_941b1 {
        Self::emplace_string_view_0(this, &raw mut value)
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn insert_f1f1(
        this: *mut Self,
        first: __wrap_iter_const_Binding_ptr_ptr,
        last: __wrap_iter_const_Binding_ptr_ptr,
    ) {
        Self::insert_range_7a5a(this, first, last);
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn insert_const_iterator(
        this: *mut Self,
        first: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
        last: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    ) {
        Self::insert_range_const_iterator(this, first, last);
    }
}

impl raw_hash_set_f1e5 {
    // This overload kicks in if we can deduce the key from args. This enables us
    // to avoid constructing value_type if an entry with the same key already
    // exists.
    //
    // For example:
    //
    //   flat_hash_map<std::string, std::string> m = {{"abc", "def"}};
    //   // Creates no std::string copies and makes no heap allocations.
    //   m.emplace("abc", "xyz");
    #[inline]
    pub unsafe fn emplace_Binding_ptr_ref_0(
        this: *mut Self,
        args: *const *mut Binding,
    ) -> __Cr_pair_iterator_bool_417eb {
        hash_policy_traits_6820::apply_95b7(&mut raw_hash_set_f1e5_EmplaceDecomposable { s: this }, args)
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn emplace_Node_ptr_ref_0(this: *mut Self, args: *const *mut Node) -> __Cr_pair_iterator_bool_4edbe {
        hash_policy_traits_FlatHashSetPolicy_const_Node_ptr::apply_2b9e(
            &mut raw_hash_set_FlatHashSetPolicy_const_Node_ptr_EmplaceDecomposable { s: this },
            args,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn emplace_Binding_ptr_0(this: *mut Self, args: *mut *mut Binding) -> __Cr_pair_iterator_bool_c777e {
        hash_policy_traits_FlatHashSetPolicy_Binding_ptr::apply_b959(
            &mut raw_hash_set_FlatHashSetPolicy_Binding_ptr_EmplaceDecomposable { s: this },
            args,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn emplace_string_view_ref_0(
        this: *mut Self,
        args: *const string_view,
    ) -> __Cr_pair_iterator_bool_941b1 {
        hash_policy_traits_FlatHashSetPolicy_string_view::apply_b657(
            &mut raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable { s: this },
            args,
        )
    }

    #[inline]
    pub unsafe fn emplace_string_view_0(this: *mut Self, args: *mut string_view) -> __Cr_pair_iterator_bool_941b1 {
        hash_policy_traits_FlatHashSetPolicy_string_view::apply_733c(
            &mut raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable { s: this },
            args,
        )
    }
}

impl raw_hash_set_5e23 {
    // Extension API: support for heterogeneous keys.
    //
    //   std::unordered_set<std::string> s;
    //   // Turns "abc" into std::string.
    //   s.erase("abc");
    //
    //   flat_hash_set<std::string> s;
    //   // Uses "abc" directly without copying it into std::string.
    //   s.erase("abc");
    #[inline]
    pub unsafe fn erase_string_view(this: *mut Self, key: *const string_view) -> usize {
        let it = Self::find_string_view(this, key);
        if it.unchecked_equals(Self::end(this)) {
            return 0;
        }
        Self::erase(this, it);
        1
    }

    // This overload is necessary because otherwise erase<K>(const K&) would be
    // a better match if non-const iterator is passed as an argument.
    #[inline]
    pub unsafe fn erase(this: *mut Self, it: raw_hash_set_5e23_iterator) {
        raw_hash_set_5e23_iterator::assert_is_full(&raw const it, c"erase()".as_ptr());
        Self::erase_meta_only(this, raw_hash_set_5e23_const_iterator::new(it));
    }
}

impl raw_hash_set_f1e5 {
    // Extension API: support for heterogeneous keys.
    //
    //   std::unordered_set<std::string> s;
    //   // Turns "abc" into std::string.
    //   s.count("abc");
    //
    //   ch_set<std::string> s;
    //   // Uses "abc" directly without copying it into std::string.
    //   s.count("abc");
    #[inline]
    pub unsafe fn count_Binding_ptr(this: *const Self, key: *const *mut Binding) -> usize {
        (if Self::contains_Binding_ptr(this, key) { 1i32 } else { 0i32 }) as usize
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn count_Identifier_ptr(this: *const Self, key: *const *mut Identifier) -> usize {
        (if Self::contains_Identifier_ptr(this, key) { 1i32 } else { 0i32 }) as usize
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn count_Binding_ptr(this: *const Self, key: *const *mut Binding) -> usize {
        (if Self::contains_Binding_ptr(this, key) { 1i32 } else { 0i32 }) as usize
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn count_string(this: *const Self, key: *const string) -> usize {
        (if Self::contains_string(this, key) { 1i32 } else { 0i32 }) as usize
    }

    #[inline]
    pub unsafe fn count_string_view(this: *const Self, key: *const string_view) -> usize {
        (if Self::contains_string_view(this, key) { 1i32 } else { 0i32 }) as usize
    }
}

impl raw_hash_set_3ce2 {
    // The API of find() has one extension: the type of the key argument doesn't
    // have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn find_Identifier_ptr(this: *mut Self, key: *const *mut Identifier) -> raw_hash_set_3ce2_iterator {
        if Self::is_small(this) {
            return Self::find_small_Identifier_ptr(this, key);
        }
        Self::find_large_Identifier_ptr(this, *key)
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn find_Scope_ptr(this: *mut Self, key: *const *mut Scope) -> raw_hash_set_ae75_iterator {
        if Self::is_small(this) {
            return Self::find_small_Scope_ptr(this, key);
        }
        Self::find_large_Scope_ptr(this, *key)
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn find_string_view(this: *mut Self, key: *const string_view) -> raw_hash_set_5e23_iterator {
        if Self::is_small(this) {
            return Self::find_small_string_view(this, key);
        }
        Self::find_large_string_view(this, *key)
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn find_Binding_ptr(this: *mut Self, key: *const *mut Binding) -> raw_hash_set_f1e5_iterator {
        if Self::is_small(this) {
            return Self::find_small_Binding_ptr(this, key);
        }
        Self::find_large_Binding_ptr(this, *key)
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn find_Identifier_ptr(
        this: *mut Self,
        key: *const *mut Identifier,
    ) -> raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
        if Self::is_small(this) {
            return Self::find_small_Identifier_ptr(this, key);
        }
        Self::find_large_Identifier_ptr(this, *key)
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn find_Binding_ptr(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator {
        if Self::is_small(this) {
            return Self::find_small_Binding_ptr(this, key);
        }
        Self::find_large_Binding_ptr(this, *key)
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn find_string(
        this: *mut Self,
        key: *const string,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        if Self::is_small(this) {
            return Self::find_small_string(this, key);
        }
        Self::find_large_string_view(this, string::to_string_view(key))
    }

    #[inline]
    pub unsafe fn find_string_view(
        this: *mut Self,
        key: *const string_view,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        if Self::is_small(this) {
            return Self::find_small_string_view(this, key);
        }
        Self::find_large_string_view(this, *key)
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn find_string_view_const(
        this: *const Self,
        key: *const string_view,
    ) -> raw_hash_set_5e23_const_iterator {
        raw_hash_set_5e23_const_iterator::new(Self::find_string_view(this as *mut Self, key))
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn find_Binding_ptr_const(
        this: *const Self,
        key: *const *mut Binding,
    ) -> raw_hash_set_f1e5_const_iterator {
        raw_hash_set_f1e5_const_iterator::new(Self::find_Binding_ptr(this as *mut Self, key))
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn find_Identifier_ptr_const(
        this: *const Self,
        key: *const *mut Identifier,
    ) -> raw_hash_set_FlatHashSetPolicy_const_Node_ptr_const_iterator {
        raw_hash_set_FlatHashSetPolicy_const_Node_ptr_const_iterator::new(Self::find_Identifier_ptr(
            this as *mut Self,
            key,
        ))
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn find_Binding_ptr_const(
        this: *const Self,
        key: *const *mut Binding,
    ) -> raw_hash_set_FlatHashSetPolicy_Binding_ptr_const_iterator {
        raw_hash_set_FlatHashSetPolicy_Binding_ptr_const_iterator::new(Self::find_Binding_ptr(this as *mut Self, key))
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn find_string_const(
        this: *const Self,
        key: *const string,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_const_iterator {
        raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::new(Self::find_string(this as *mut Self, key))
    }

    #[inline]
    pub unsafe fn find_string_view_const(
        this: *const Self,
        key: *const string_view,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_const_iterator {
        raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::new(Self::find_string_view(this as *mut Self, key))
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn contains_string_view(this: *const Self, key: *const string_view) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find_string_view_const(this, key).unchecked_equals(Self::end_const(this))
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn contains_Binding_ptr(this: *const Self, key: *const *mut Binding) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find_Binding_ptr_const(this, key).unchecked_equals(Self::end_const(this))
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn contains_Identifier_ptr(this: *const Self, key: *const *mut Identifier) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find_Identifier_ptr_const(this, key).unchecked_equals(Self::end_const(this))
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn contains_Binding_ptr(this: *const Self, key: *const *mut Binding) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find_Binding_ptr_const(this, key).unchecked_equals(Self::end_const(this))
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn contains_string(this: *const Self, key: *const string) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find_string_const(this, key).unchecked_equals(Self::end_const(this))
    }

    #[inline]
    pub unsafe fn contains_string_view(this: *const Self, key: *const string_view) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find_string_view_const(this, key).unchecked_equals(Self::end_const(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_f1e5_EmplaceDecomposable {
    pub s: *mut raw_hash_set_f1e5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_const_Node_ptr_EmplaceDecomposable {
    pub s: *mut raw_hash_set_FlatHashSetPolicy_const_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_Binding_ptr_EmplaceDecomposable {
    pub s: *mut raw_hash_set_FlatHashSetPolicy_Binding_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable {
    pub s: *mut raw_hash_set_FlatHashSetPolicy_string_view,
}

impl raw_hash_set_f1e5_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_Binding_ptr_Binding_ptr_ref(
        this: *const Self,
        key: *const *mut Binding,
        args: *const *mut Binding,
    ) -> __Cr_pair_iterator_bool_417eb {
        let res = raw_hash_set_f1e5::find_or_prepare_insert_Binding_ptr((*this).s, key);
        if res.second {
            raw_hash_set_f1e5::emplace_at_Binding_ptr_ref((*this).s, res.first, *args);
        }
        __Cr_pair_iterator_bool_417eb::new_iterator_bool_ref_0(
            raw_hash_set_f1e5::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_Node_ptr_Node_ptr_ref(
        this: *const Self,
        key: *const *mut Node,
        args: *const *mut Node,
    ) -> __Cr_pair_iterator_bool_4edbe {
        let res = raw_hash_set_FlatHashSetPolicy_const_Node_ptr::find_or_prepare_insert_Node_ptr((*this).s, key);
        if res.second {
            raw_hash_set_FlatHashSetPolicy_const_Node_ptr::emplace_at_Node_ptr_ref((*this).s, res.first, *args);
        }
        __Cr_pair_iterator_bool_4edbe::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashSetPolicy_const_Node_ptr::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_Binding_ptr_Binding_ptr(
        this: *const Self,
        key: *const *mut Binding,
        args: *mut *mut Binding,
    ) -> __Cr_pair_iterator_bool_c777e {
        let res = raw_hash_set_FlatHashSetPolicy_Binding_ptr::find_or_prepare_insert_Binding_ptr((*this).s, key);
        if res.second {
            raw_hash_set_FlatHashSetPolicy_Binding_ptr::emplace_at_Binding_ptr((*this).s, res.first, *args);
        }
        __Cr_pair_iterator_bool_c777e::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashSetPolicy_Binding_ptr::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_string_view_string_view_ref(
        this: *const Self,
        key: *const string_view,
        args: *const string_view,
    ) -> __Cr_pair_iterator_bool_941b1 {
        let res = raw_hash_set_FlatHashSetPolicy_string_view::find_or_prepare_insert_string_view((*this).s, key);
        if res.second {
            raw_hash_set_FlatHashSetPolicy_string_view::emplace_at_string_view_ref((*this).s, res.first, *args);
        }
        __Cr_pair_iterator_bool_941b1::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashSetPolicy_string_view::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn call_string_view_string_view(
        this: *const Self,
        key: *const string_view,
        args: *mut string_view,
    ) -> __Cr_pair_iterator_bool_941b1 {
        let res = raw_hash_set_FlatHashSetPolicy_string_view::find_or_prepare_insert_string_view((*this).s, key);
        if res.second {
            raw_hash_set_FlatHashSetPolicy_string_view::emplace_at_string_view((*this).s, res.first, *args);
        }
        __Cr_pair_iterator_bool_941b1::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashSetPolicy_string_view::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn construct_Node_ptr_ref_Node_ptr(
        this: *mut Self,
        slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
        args: *const *mut Node,
        args_3: *mut *mut Node,
    ) {
        let mut alloc_ = allocator_pair_const_Node_ptr_Node_ptr::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_517e::construct_57df(&raw mut alloc_, slot, args, args_3);
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn construct_3195(
        this: *mut Self,
        slot: *mut map_slot_type_Scope_ptr_c694,
        args: *const piecewise_construct_t,
        args_3: *mut tuple_Scope_ptr_ref,
        args_4: *mut tuple,
    ) {
        let mut alloc_ = allocator_8b30::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_53d9::construct_c963(&raw mut alloc_, slot, args, args_3, args_4);
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn construct_string_view_ref_Binding_ptr(
        this: *mut Self,
        slot: *mut map_slot_type_string_view_Binding_ptr,
        args: *const string_view,
        args_3: *mut *mut Binding,
    ) {
        let mut alloc_ = allocator_f0e1::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_1230::construct_143f(&raw mut alloc_, slot, args, args_3);
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn construct_Binding_ptr_ref(this: *mut Self, slot: *mut *const Binding, args: *mut Binding) {
        let mut alloc_ = allocator_const_Binding_ptr::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_0c7d::construct_d32f(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn construct_Node_ptr_ref(this: *mut Self, slot: *mut *const Node, args: *mut Node) {
        let mut alloc_ = allocator_const_Node_ptr::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_const_Node_ptr::construct_2422(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn construct_Binding_ptr(this: *mut Self, slot: *mut *mut Binding, args: *mut Binding) {
        let mut alloc_ = allocator_Binding_ptr::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_Binding_ptr::construct_519e(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn construct_string_view_ref(this: *mut Self, slot: *mut string_view, args: string_view) {
        let mut alloc_ = allocator_string_view::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_string_view::construct_3fc1(&raw mut alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_string_view(this: *mut Self, slot: *mut string_view, args: string_view) {
        let mut alloc_ = allocator_string_view::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_string_view::construct_1b19(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, slot: *mut map_slot_type_Scope_ptr_c694) {
        let mut alloc_ = allocator_8b30::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_53d9::destroy_3cd0(&raw mut alloc_, slot);
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn transfer(
        this: *mut Self,
        to: *mut map_slot_type_const_Node_ptr_Node_ptr,
        from: *mut map_slot_type_const_Node_ptr_Node_ptr,
    ) {
        let mut alloc_ = allocator_pair_const_Node_ptr_Node_ptr::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_517e::transfer_216d(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn transfer(
        this: *mut Self,
        to: *mut map_slot_type_Scope_ptr_c694,
        from: *mut map_slot_type_Scope_ptr_c694,
    ) {
        let mut alloc_ = allocator_8b30::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_53d9::transfer_960b(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn transfer(
        this: *mut Self,
        to: *mut map_slot_type_string_view_Binding_ptr,
        from: *mut map_slot_type_string_view_Binding_ptr,
    ) {
        let mut alloc_ = allocator_f0e1::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_1230::transfer_6e6a(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut *const Binding, from: *mut *const Binding) {
        let mut alloc_ = allocator_const_Binding_ptr::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_0c7d::transfer_allocator_const_Binding_ptr(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut *const Node, from: *mut *const Node) {
        let mut alloc_ = allocator_const_Node_ptr::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_const_Node_ptr::transfer_allocator_const_Node_ptr(
            &raw mut alloc_,
            to,
            from,
        );
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut *mut Binding, from: *mut *mut Binding) {
        let mut alloc_ = allocator_Binding_ptr::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_Binding_ptr::transfer_allocator_Binding_ptr(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut string_view, from: *mut string_view) {
        let mut alloc_ = allocator_string_view::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_string_view::transfer_allocator_string_view(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_3ce2 {
    // TODO(b/289225379): consider having a helper class that has the impls for
    // SOO functionality.
    #[inline(always)]
    pub unsafe fn find_small_Identifier_ptr(
        this: *mut Self,
        key: *const *mut Identifier,
    ) -> raw_hash_set_3ce2_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_Identifier_ptr(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_ae75 {
    #[inline(always)]
    pub unsafe fn find_small_Scope_ptr(this: *mut Self, key: *const *mut Scope) -> raw_hash_set_ae75_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_Scope_ptr(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_5e23 {
    #[inline(always)]
    pub unsafe fn find_small_string_view(this: *mut Self, key: *const string_view) -> raw_hash_set_5e23_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_string_view(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_f1e5 {
    #[inline(always)]
    pub unsafe fn find_small_Binding_ptr(this: *mut Self, key: *const *mut Binding) -> raw_hash_set_f1e5_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_Binding_ptr(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline(always)]
    pub unsafe fn find_small_Identifier_ptr(
        this: *mut Self,
        key: *const *mut Identifier,
    ) -> raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_Identifier_ptr(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline(always)]
    pub unsafe fn find_small_Binding_ptr(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_Binding_ptr(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline(always)]
    pub unsafe fn find_small_string(
        this: *mut Self,
        key: *const string,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        if Self::empty_when_small(this) || !Self::equal_to_string(this, key, Self::single_slot(this)) {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }

    #[inline(always)]
    pub unsafe fn find_small_string_view(
        this: *mut Self,
        key: *const string_view,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_string_view(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn find_large_Identifier_ptr(this: *mut Self, key: *mut Identifier) -> raw_hash_set_3ce2_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Identifier_ptr(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_Identifier_ptr(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn find_large_Scope_ptr(this: *mut Self, key: *mut Scope) -> raw_hash_set_ae75_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Scope_ptr(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_Scope_ptr(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn find_large_string_view(this: *mut Self, key: string_view) -> raw_hash_set_5e23_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_string_view(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn find_large_Binding_ptr(this: *mut Self, key: *mut Binding) -> raw_hash_set_f1e5_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Binding_ptr(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_Binding_ptr(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn find_large_Identifier_ptr(
        this: *mut Self,
        key: *mut Identifier,
    ) -> raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Identifier_ptr(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_Identifier_ptr(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn find_large_Binding_ptr(
        this: *mut Self,
        key: *mut Binding,
    ) -> raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Binding_ptr(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_Binding_ptr(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn find_large_string_view(
        this: *mut Self,
        key: string_view,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_string_view(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_f1e5 {
    // Returns true if the table needs to be sampled. This keeps track of whether
    // sampling has already been evaluated and ensures that it can only return
    // true on its first evaluation. All subsequent calls will return false.
    //
    // This should be called on insertion into an empty SOO table and in copy
    // construction when the size can fit in SOO capacity.
    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits_0c7d::destroy_is_trivial_allocator_const_Binding_ptr()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits_FlatHashSetPolicy_const_Node_ptr::destroy_is_trivial_allocator_const_Node_ptr()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits_FlatHashSetPolicy_Binding_ptr::destroy_is_trivial_allocator_Binding_ptr()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_5e23 {
    // Erases, but does not destroy, the value pointed to by `it`.
    //
    // This merely updates the pertinent control byte. This can be used in
    // conjunction with Policy::transfer to move the object to another place.
    #[inline]
    pub unsafe fn erase_meta_only(this: *mut Self, it: raw_hash_set_5e23_const_iterator) {
        if Self::is_small(this) {
            Self::erase_meta_only_small(this);
            return;
        }
        Self::erase_meta_only_large(this, it);
    }

    #[inline]
    pub unsafe fn erase_meta_only_small(this: *mut Self) {
        EraseMetaOnlySmall(Self::common(this), Self::SooEnabled(), size_of::<map_slot_type_string_view_Binding_ptr>());
    }

    #[inline]
    pub unsafe fn erase_meta_only_large(this: *mut Self, it: raw_hash_set_5e23_const_iterator) {
        EraseMetaOnlyLarge(
            Self::common(this),
            rt::ptr_diff(it.slot(), Self::slot_array(this, Self::capacity(this))) as usize,
            size_of::<map_slot_type_string_view_Binding_ptr>(),
        );
    }
}

impl raw_hash_set_3ce2 {
    #[inline(always)]
    pub unsafe fn equal_to_Identifier_ptr(
        this: *const Self,
        key: *mut Identifier,
        slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
    ) -> bool {
        hash_policy_traits_6670::apply_9d06(
            &mut {
                let mut v_1 = rt::room!(EqualElement_Identifier_ptr_Eq);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_517e::element_7257(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn equal_to_Node_ptr(
        this: *const Self,
        key: *mut Node,
        slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
    ) -> bool {
        hash_policy_traits_6670::apply_db70(
            &mut {
                let mut v_1 = rt::room!(EqualElement_Node_ptr_Eq);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_517e::element_7257(slot),
        )
    }
}

impl raw_hash_set_ae75 {
    #[inline(always)]
    pub unsafe fn equal_to_Scope_ptr(
        this: *const Self,
        key: *mut Scope,
        slot: *mut map_slot_type_Scope_ptr_c694,
    ) -> bool {
        hash_policy_traits_28f1::apply_30b0(
            &mut {
                let mut v_1 = rt::room!(EqualElement_Scope_ptr_Eq);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_53d9::element_55b1(slot),
        )
    }
}

impl raw_hash_set_5e23 {
    #[inline(always)]
    pub unsafe fn equal_to_string_view(
        this: *const Self,
        key: string_view,
        slot: *mut map_slot_type_string_view_Binding_ptr,
    ) -> bool {
        hash_policy_traits_92f3::apply_f772(
            {
                let mut v_1 = rt::room!(EqualElement_string_view_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_1230::element_45e1(slot),
        )
    }
}

impl raw_hash_set_f1e5 {
    #[inline(always)]
    pub unsafe fn equal_to_Binding_ptr(this: *const Self, key: *mut Binding, slot: *mut *const Binding) -> bool {
        hash_policy_traits_6820::apply_e1bf(
            &mut {
                let mut v_1 = rt::room!(container_internal_EqualElement_Binding_ptr_Eq_12aac);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_0c7d::element_4fd1(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline(always)]
    pub unsafe fn equal_to_Identifier_ptr(this: *const Self, key: *mut Identifier, slot: *mut *const Node) -> bool {
        hash_policy_traits_FlatHashSetPolicy_const_Node_ptr::apply_98d8(
            &mut {
                let mut v_1 = rt::room!(EqualElement_Identifier_ptr_Eq);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_const_Node_ptr::element_FlatHashSetPolicy_const_Node_ptr(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn equal_to_Node_ptr(this: *const Self, key: *mut Node, slot: *mut *const Node) -> bool {
        hash_policy_traits_FlatHashSetPolicy_const_Node_ptr::apply_c4b4(
            &mut {
                let mut v_1 = rt::room!(EqualElement_Node_ptr_Eq);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_const_Node_ptr::element_FlatHashSetPolicy_const_Node_ptr(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline(always)]
    pub unsafe fn equal_to_Binding_ptr(this: *const Self, key: *mut Binding, slot: *mut *mut Binding) -> bool {
        hash_policy_traits_FlatHashSetPolicy_Binding_ptr::apply_342f(
            &mut {
                let mut v_1 = rt::room!(container_internal_EqualElement_Binding_ptr_Eq_ead08);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_Binding_ptr::element_FlatHashSetPolicy_Binding_ptr(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline(always)]
    pub unsafe fn equal_to_string(this: *const Self, key: *const string, slot: *mut string_view) -> bool {
        hash_policy_traits_FlatHashSetPolicy_string_view::apply_f9b2(
            &mut {
                let mut v_1 = rt::room!(EqualElement_string_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref_const(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_string_view::element_FlatHashSetPolicy_string_view(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn equal_to_string_view(this: *const Self, key: string_view, slot: *mut string_view) -> bool {
        hash_policy_traits_FlatHashSetPolicy_string_view::apply_42c7(
            {
                let mut v_1 = rt::room!(EqualElement_string_view_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref_const(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_string_view::element_FlatHashSetPolicy_string_view(slot),
        )
    }
}

impl raw_hash_set_3ce2 {
    #[inline(always)]
    pub unsafe fn hash_of_Identifier_ptr(this: *const Self, key: *mut Identifier) -> usize {
        container_internal_HashElement_Hash_1_0_fd2cf::call_Identifier_ptr(
            &container_internal_HashElement_Hash_1_0_fd2cf::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_Node_ptr(this: *const Self, key: *mut Node) -> usize {
        container_internal_HashElement_Hash_1_0_fd2cf::call_Node_ptr(
            &container_internal_HashElement_Hash_1_0_fd2cf::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

impl raw_hash_set_ae75 {
    #[inline(always)]
    pub unsafe fn hash_of_Scope_ptr(this: *const Self, key: *mut Scope) -> usize {
        container_internal_HashElement_Hash_1_0_638e7::call_Scope_ptr(
            &container_internal_HashElement_Hash_1_0_638e7::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

impl raw_hash_set_5e23 {
    #[inline(always)]
    pub unsafe fn hash_of_string_view(this: *const Self, key: string_view) -> usize {
        HashElement_StringHash_1_0::call_string_view(
            &HashElement_StringHash_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_f1e5 {
    #[inline(always)]
    pub unsafe fn hash_of_Binding_ptr(this: *const Self, key: *mut Binding) -> usize {
        container_internal_HashElement_Hash_1_0_87fa2::call_Binding_ptr(
            &container_internal_HashElement_Hash_1_0_87fa2::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline(always)]
    pub unsafe fn hash_of_Identifier_ptr(this: *const Self, key: *mut Identifier) -> usize {
        container_internal_HashElement_Hash_1_0_fd2cf::call_Identifier_ptr(
            &container_internal_HashElement_Hash_1_0_fd2cf::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_Node_ptr(this: *const Self, key: *mut Node) -> usize {
        container_internal_HashElement_Hash_1_0_fd2cf::call_Node_ptr(
            &container_internal_HashElement_Hash_1_0_fd2cf::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline(always)]
    pub unsafe fn hash_of_Binding_ptr(this: *const Self, key: *mut Binding) -> usize {
        container_internal_HashElement_Hash_1_0_543a9::call_Binding_ptr(
            &container_internal_HashElement_Hash_1_0_543a9::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline(always)]
    pub unsafe fn hash_of_string_view(this: *const Self, key: string_view) -> usize {
        HashElement_StringHash_1_0::call_string_view(
            &HashElement_StringHash_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_3ce2 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut map_slot_type_const_Node_ptr_Node_ptr) -> usize {
        hash_policy_traits_6670::apply_10ad(
            &mut container_internal_HashElement_Hash_1_0_fd2cf::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_517e::element_7257(slot),
        )
    }
}

impl raw_hash_set_ae75 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut map_slot_type_Scope_ptr_c694) -> usize {
        hash_policy_traits_28f1::apply_7ea5(
            &mut container_internal_HashElement_Hash_1_0_638e7::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_53d9::element_55b1(slot),
        )
    }
}

impl raw_hash_set_5e23 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut map_slot_type_string_view_Binding_ptr) -> usize {
        hash_policy_traits_92f3::apply_06ae(
            &mut HashElement_StringHash_1_0::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_1230::element_45e1(slot),
        )
    }
}

impl raw_hash_set_f1e5 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut *const Binding) -> usize {
        hash_policy_traits_6820::apply_e176(
            &mut container_internal_HashElement_Hash_1_0_87fa2::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_0c7d::element_4fd1(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut *const Node) -> usize {
        hash_policy_traits_FlatHashSetPolicy_const_Node_ptr::apply_2137(
            &mut container_internal_HashElement_Hash_1_0_fd2cf::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_FlatHashSetPolicy_const_Node_ptr::element_FlatHashSetPolicy_const_Node_ptr(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut *mut Binding) -> usize {
        hash_policy_traits_FlatHashSetPolicy_Binding_ptr::apply_9d33(
            &mut container_internal_HashElement_Hash_1_0_543a9::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_FlatHashSetPolicy_Binding_ptr::element_FlatHashSetPolicy_Binding_ptr(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut string_view) -> usize {
        hash_policy_traits_FlatHashSetPolicy_string_view::apply_eeb6(
            &mut HashElement_StringHash_1_0::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_FlatHashSetPolicy_string_view::element_FlatHashSetPolicy_string_view(slot),
        )
    }
}

impl raw_hash_set_3ce2 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type_const_Node_ptr_Node_ptr {
        buf as *mut map_slot_type_const_Node_ptr_Node_ptr
    }
}

impl raw_hash_set_ae75 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type_Scope_ptr_c694 {
        buf as *mut map_slot_type_Scope_ptr_c694
    }
}

impl raw_hash_set_5e23 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type_string_view_Binding_ptr {
        buf as *mut map_slot_type_string_view_Binding_ptr
    }
}

impl raw_hash_set_f1e5 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut *const Binding { buf as *mut *const Binding }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut *const Node { buf as *mut *const Node }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut *mut Binding { buf as *mut *mut Binding }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut string_view { buf as *mut string_view }
}

impl raw_hash_set_f1e5 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_Binding_ptr(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> __Cr_pair_Binding_ptr_ptr_bool_62493 {
        let mut force_sampling = false;
        let mut slot = Self::single_slot(this);
        if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return __Cr_pair_Binding_ptr_ptr_bool_62493::new_Binding_ptr_ptr_ref_bool_0(slot, true);
            }
            force_sampling = true;
        } else if Self::equal_to_Binding_ptr(this, *key, slot) {
            return __Cr_pair_Binding_ptr_ptr_bool_62493::new_Binding_ptr_ptr_ref_bool_0(slot, false);
        } else {
            force_sampling = false;
        }
        let mut hash_key: container_internal_HashKey_Hash_Binding_ptr_1_0_28521 = {
            let mut v_1 = rt::room!(container_internal_HashKey_Hash_Binding_ptr_1_0_28521);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot(GrowSooTableToNextCapacityAndPrepareInsert_8_1(
            Self::common(this),
            Self::GetPolicyFunctions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(container_internal_HashKey_Hash_Binding_ptr_1_0_28521::GetHash),
            force_sampling,
        ));
        __Cr_pair_Binding_ptr_ptr_bool_62493::new_Binding_ptr_ptr_ref_bool_0(slot, true)
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_Node_ptr(
        this: *mut Self,
        key: *const *mut Node,
    ) -> pair_Node_ptr_ptr_bool {
        let mut force_sampling = false;
        let mut slot = Self::single_slot(this);
        if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair_Node_ptr_ptr_bool::new_Node_ptr_ptr_ref_bool_0(slot, true);
            }
            force_sampling = true;
        } else if Self::equal_to_Node_ptr(this, *key, slot) {
            return pair_Node_ptr_ptr_bool::new_Node_ptr_ptr_ref_bool_0(slot, false);
        } else {
            force_sampling = false;
        }
        let mut hash_key: HashKey_Hash_Node_ptr_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_Node_ptr_1_0);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot(GrowSooTableToNextCapacityAndPrepareInsert_8_1(
            Self::common(this),
            Self::GetPolicyFunctions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_Node_ptr_1_0::GetHash),
            force_sampling,
        ));
        pair_Node_ptr_ptr_bool::new_Node_ptr_ptr_ref_bool_0(slot, true)
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_Binding_ptr(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> __Cr_pair_Binding_ptr_ptr_bool_e87a9 {
        let mut force_sampling = false;
        let mut slot = Self::single_slot(this);
        if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return __Cr_pair_Binding_ptr_ptr_bool_e87a9::new_Binding_ptr_ptr_ref_bool_0(slot, true);
            }
            force_sampling = true;
        } else if Self::equal_to_Binding_ptr(this, *key, slot) {
            return __Cr_pair_Binding_ptr_ptr_bool_e87a9::new_Binding_ptr_ptr_ref_bool_0(slot, false);
        } else {
            force_sampling = false;
        }
        let mut hash_key: container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb = {
            let mut v_1 = rt::room!(container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot(GrowSooTableToNextCapacityAndPrepareInsert_8_1(
            Self::common(this),
            Self::GetPolicyFunctions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb::GetHash),
            force_sampling,
        ));
        __Cr_pair_Binding_ptr_ptr_bool_e87a9::new_Binding_ptr_ptr_ref_bool_0(slot, true)
    }
}

impl raw_hash_set_3ce2 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_Node_ptr(this: *mut Self, key: *const *mut Node) -> pair_9287 {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot(this);
            if Self::equal_to_Node_ptr(this, *key, a_2) {
                return pair_9287::new_0b25(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_Hash_Node_ptr_1_0 = {
            let mut v_3 = rt::room!(HashKey_Hash_Node_ptr_1_0);
            _ = *Self::hash_ref(this);
            v_3.key = *key;
            v_3
        };
        pair_9287::new_0b25(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_Hash_Node_ptr_1_0::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_ae75 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_Scope_ptr(this: *mut Self, key: *const *mut Scope) -> pair_ebbf {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot(this);
            if Self::equal_to_Scope_ptr(this, *key, a_2) {
                return pair_ebbf::new_506d(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_Hash_Scope_ptr_1_0 = {
            let mut v_3 = rt::room!(HashKey_Hash_Scope_ptr_1_0);
            _ = *Self::hash_ref(this);
            v_3.key = *key;
            v_3
        };
        pair_ebbf::new_506d(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_Hash_Scope_ptr_1_0::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_5e23 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_view(this: *mut Self, key: *const string_view) -> pair_9496 {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot(this);
            if Self::equal_to_string_view(this, *key, a_2) {
                return pair_9496::new_cb84(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_StringHash_string_view_1_0 = {
            let mut v_3 = rt::room!(HashKey_StringHash_string_view_1_0);
            _ = *Self::hash_ref(this);
            v_3.key = *key;
            v_3
        };
        pair_9496::new_cb84(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_StringHash_string_view_1_0::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_f1e5 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_Binding_ptr(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> __Cr_pair_Binding_ptr_ptr_bool_62493 {
        Self::find_or_prepare_insert_soo_Binding_ptr(this, key)
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_Node_ptr(
        this: *mut Self,
        key: *const *mut Node,
    ) -> pair_Node_ptr_ptr_bool {
        Self::find_or_prepare_insert_soo_Node_ptr(this, key)
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_Binding_ptr(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> __Cr_pair_Binding_ptr_ptr_bool_e87a9 {
        Self::find_or_prepare_insert_soo_Binding_ptr(this, key)
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_view(
        this: *mut Self,
        key: *const string_view,
    ) -> pair_string_view_ptr_bool {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot(this);
            if Self::equal_to_string_view(this, *key, a_2) {
                return pair_string_view_ptr_bool::new_string_view_ptr_bool_0(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_StringHash_string_view_1_0 = {
            let mut v_3 = rt::room!(HashKey_StringHash_string_view_1_0);
            _ = *Self::hash_ref(this);
            v_3.key = *key;
            v_3
        };
        pair_string_view_ptr_bool::new_string_view_ptr_bool_0(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_StringHash_string_view_1_0::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_Node_ptr(this: *mut Self, key: *mut Node) -> pair_9287 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Node_ptr(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut map_slot_type_const_Node_ptr_Node_ptr =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_Node_ptr(this, key, slot) {
                        return pair_9287::new_53f9(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_Node_ptr_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_Node_ptr_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_9287::new_0b25(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_Scope_ptr(this: *mut Self, key: *mut Scope) -> pair_ebbf {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Scope_ptr(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut map_slot_type_Scope_ptr_c694 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_Scope_ptr(this, key, slot) {
                        return pair_ebbf::new_a3c2(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_Scope_ptr_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_Scope_ptr_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_ebbf::new_506d(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_string_view(this: *mut Self, key: string_view) -> pair_9496 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut map_slot_type_string_view_Binding_ptr =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_string_view(this, key, slot) {
                        return pair_9496::new_6cb0(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_434d(&mut {
                            let mut v_1 = rt::room!(HashKey_StringHash_string_view_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_9496::new_cb84(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_Binding_ptr(
        this: *mut Self,
        key: *mut Binding,
    ) -> __Cr_pair_Binding_ptr_ptr_bool_62493 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Binding_ptr(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut *const Binding =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_Binding_ptr(this, key, slot) {
                        return __Cr_pair_Binding_ptr_ptr_bool_62493::new_Binding_ptr_ptr_ref_bool_0(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_dc6d(&mut {
                            let mut v_1 = rt::room!(container_internal_HashKey_Hash_Binding_ptr_1_0_28521);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return __Cr_pair_Binding_ptr_ptr_bool_62493::new_Binding_ptr_ptr_bool_0(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_Node_ptr(this: *mut Self, key: *mut Node) -> pair_Node_ptr_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Node_ptr(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut *const Node =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_Node_ptr(this, key, slot) {
                        return pair_Node_ptr_ptr_bool::new_Node_ptr_ptr_ref_bool_0(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_Node_ptr_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_Node_ptr_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_Node_ptr_ptr_bool::new_Node_ptr_ptr_bool_0(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_Binding_ptr(
        this: *mut Self,
        key: *mut Binding,
    ) -> __Cr_pair_Binding_ptr_ptr_bool_e87a9 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Binding_ptr(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut *mut Binding =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_Binding_ptr(this, key, slot) {
                        return __Cr_pair_Binding_ptr_ptr_bool_e87a9::new_Binding_ptr_ptr_ref_bool_0(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_50b9(&mut {
                            let mut v_1 = rt::room!(container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return __Cr_pair_Binding_ptr_ptr_bool_e87a9::new_Binding_ptr_ptr_bool_0(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_string_view(
        this: *mut Self,
        key: string_view,
    ) -> pair_string_view_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut string_view =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_string_view(this, key, slot) {
                        return pair_string_view_ptr_bool::new_string_view_ptr_ref_bool_0(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_434d(&mut {
                            let mut v_1 = rt::room!(HashKey_StringHash_string_view_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_string_view_ptr_bool::new_string_view_ptr_bool_0(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn insert_range_7a5a(
        this: *mut Self,
        mut first: __wrap_iter_const_Binding_ptr_ptr,
        last: __wrap_iter_const_Binding_ptr_ptr,
    ) {
        while !op_eq___wrap_iter_const_Binding_ptr_ptr_ref(first, last) {
            Self::emplace_Binding_ptr_ref_0(this, first.op_deref());
            __wrap_iter_const_Binding_ptr_ptr::op_inc(&raw mut first);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn insert_range_const_iterator(
        this: *mut Self,
        mut first: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
        last: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    ) {
        while container_internal_op_ne_const_iterator_ref_const_iterator_ref_d283e(&raw const first, &raw const last) {
            Self::emplace_string_view_ref_0(
                this,
                raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::op_deref(&raw const first),
            );
            raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::op_inc(&raw mut first);
        }
    }
}

impl raw_hash_set_3ce2 {
    // Attempts to find `key` in the table; if it isn't found, returns an iterator
    // where the value can be inserted into, with the control byte already set to
    // `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert_Node_ptr(this: *mut Self, key: *const *mut Node) -> pair_9287 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_Node_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_Node_ptr(this, *key)
        }
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_Scope_ptr(this: *mut Self, key: *const *mut Scope) -> pair_ebbf {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_Scope_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_Scope_ptr(this, *key)
        }
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_string_view(this: *mut Self, key: *const string_view) -> pair_9496 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_string_view(this, key)
        } else {
            Self::find_or_prepare_insert_large_string_view(this, *key)
        }
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_Binding_ptr(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> __Cr_pair_Binding_ptr_ptr_bool_62493 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_Binding_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_Binding_ptr(this, *key)
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn find_or_prepare_insert_Node_ptr(this: *mut Self, key: *const *mut Node) -> pair_Node_ptr_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_Node_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_Node_ptr(this, *key)
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn find_or_prepare_insert_Binding_ptr(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> __Cr_pair_Binding_ptr_ptr_bool_e87a9 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_Binding_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_Binding_ptr(this, *key)
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn find_or_prepare_insert_string_view(
        this: *mut Self,
        key: *const string_view,
    ) -> pair_string_view_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_string_view(this, key)
        } else {
            Self::find_or_prepare_insert_large_string_view(this, *key)
        }
    }
}

impl raw_hash_set_3ce2 {
    // Constructs the value in the space pointed by the iterator. This only works
    // after an unsuccessful find_or_prepare_insert() and before any other
    // modifications happen in the raw_hash_set.
    //
    // PRECONDITION: iter was returned from find_or_prepare_insert(k), where k is
    // the key decomposed from `forward<Args>(args)...`, and the bool returned by
    // find_or_prepare_insert(k) was true.
    // POSTCONDITION: *m.iterator_at(i) == value_type(forward<Args>(args)...).
    #[inline]
    pub unsafe fn emplace_at_Node_ptr_ref_Node_ptr(
        this: *mut Self,
        slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
        args: *const *mut Node,
        args_3: *mut *mut Node,
    ) {
        Self::construct_Node_ptr_ref_Node_ptr(this, slot, args, args_3);
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn emplace_at_0368(
        this: *mut Self,
        slot: *mut map_slot_type_Scope_ptr_c694,
        args: *const piecewise_construct_t,
        args_3: *mut tuple_Scope_ptr_ref,
        args_4: *mut tuple,
    ) {
        Self::construct_3195(this, slot, args, args_3, args_4);
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn emplace_at_string_view_ref_Binding_ptr(
        this: *mut Self,
        slot: *mut map_slot_type_string_view_Binding_ptr,
        args: *const string_view,
        args_3: *mut *mut Binding,
    ) {
        Self::construct_string_view_ref_Binding_ptr(this, slot, args, args_3);
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn emplace_at_Binding_ptr_ref(this: *mut Self, slot: *mut *const Binding, args: *mut Binding) {
        Self::construct_Binding_ptr_ref(this, slot, args);
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn emplace_at_Node_ptr_ref(this: *mut Self, slot: *mut *const Node, args: *mut Node) {
        Self::construct_Node_ptr_ref(this, slot, args);
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn emplace_at_Binding_ptr(this: *mut Self, slot: *mut *mut Binding, args: *mut Binding) {
        Self::construct_Binding_ptr(this, slot, args);
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn emplace_at_string_view_ref(this: *mut Self, slot: *mut string_view, args: string_view) {
        Self::construct_string_view_ref(this, slot, args);
    }

    #[inline]
    pub unsafe fn emplace_at_string_view(this: *mut Self, slot: *mut string_view, args: string_view) {
        Self::construct_string_view(this, slot, args);
    }
}

impl raw_hash_set_3ce2 {
    // Special iterator that can be returned by insert/emplace functions.
    // It is non-iterable, meaning that std::next(it) always points to end().
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
    ) -> raw_hash_set_3ce2_iterator {
        raw_hash_set_3ce2_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut map_slot_type_Scope_ptr_c694,
    ) -> raw_hash_set_ae75_iterator {
        raw_hash_set_ae75_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut map_slot_type_string_view_Binding_ptr,
    ) -> raw_hash_set_5e23_iterator {
        raw_hash_set_5e23_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut *const Binding,
    ) -> raw_hash_set_f1e5_iterator {
        raw_hash_set_f1e5_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut *const Node,
    ) -> raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
        raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut *mut Binding,
    ) -> raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator {
        raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut string_view,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        raw_hash_set_FlatHashSetPolicy_string_view_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_3ce2_iterator {
        raw_hash_set_3ce2_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_ae75_iterator {
        raw_hash_set_ae75_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_5e23_iterator {
        raw_hash_set_5e23_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_f1e5_iterator {
        raw_hash_set_f1e5_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
        raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator {
        raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        raw_hash_set_FlatHashSetPolicy_string_view_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_3ce2 {
    // For use in raw_hash_map and friend functions.
    #[inline]
    pub unsafe fn unchecked_deref(it: raw_hash_set_3ce2_iterator) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215 {
        it.unchecked_deref()
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn unchecked_deref(it: raw_hash_set_ae75_iterator) -> *mut pair_const_Scope_ptr_e19f {
        it.unchecked_deref()
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn unchecked_deref(it: raw_hash_set_5e23_iterator) -> *mut pair_const_string_view_Binding_ptr {
        it.unchecked_deref()
    }
}

impl raw_hash_set_3ce2 {
    // Prefetch the heap-allocated memory region to resolve potential TLB and
    // cache misses. This is intended to overlap with execution of calculating the
    // hash for a key.
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_3ce2 {
    // For use when the capacity is potentially invalid we return
    // HashtableCapacity directly.
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut map_slot_type_const_Node_ptr_Node_ptr {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type_const_Node_ptr_Node_ptr
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut map_slot_type_Scope_ptr_c694 {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type_Scope_ptr_c694
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut map_slot_type_string_view_Binding_ptr {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type_string_view_Binding_ptr
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut *const Binding {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut *const Binding
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut *const Node {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut *const Node
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut *mut Binding {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut *mut Binding
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut string_view {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut string_view
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut map_slot_type_const_Node_ptr_Node_ptr {
        CommonFields::soo_data(Self::common(this)) as *mut map_slot_type_const_Node_ptr_Node_ptr
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut map_slot_type_Scope_ptr_c694 {
        CommonFields::soo_data(Self::common(this)) as *mut map_slot_type_Scope_ptr_c694
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut map_slot_type_string_view_Binding_ptr {
        CommonFields::soo_data(Self::common(this)) as *mut map_slot_type_string_view_Binding_ptr
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut *const Binding {
        CommonFields::soo_data(Self::common(this)) as *mut *const Binding
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut *const Node {
        CommonFields::soo_data(Self::common(this)) as *mut *const Node
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut *mut Binding {
        CommonFields::soo_data(Self::common(this)) as *mut *mut Binding
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut string_view {
        CommonFields::soo_data(Self::common(this)) as *mut string_view
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut map_slot_type_const_Node_ptr_Node_ptr {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut map_slot_type_Scope_ptr_c694 {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut map_slot_type_string_view_Binding_ptr {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut *const Binding {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut *const Node {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut *mut Binding {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut string_view {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_3ce2_iterator {
        raw_hash_set_3ce2_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_ae75_iterator {
        raw_hash_set_ae75_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_5e23_iterator {
        raw_hash_set_5e23_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_f1e5_iterator {
        raw_hash_set_f1e5_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
        raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator {
        raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        raw_hash_set_FlatHashSetPolicy_string_view_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut HashEq_const_Node_ptr_Hash {
        this as *mut HashEq_const_Node_ptr_Hash
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut HashEq_Scope_ptr_Hash { this as *mut HashEq_Scope_ptr_Hash }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut StringHash { this as *mut StringHash }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut HashEq_const_Binding_ptr_Hash {
        this as *mut HashEq_const_Binding_ptr_Hash
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut HashEq_const_Node_ptr_Hash {
        this as *mut HashEq_const_Node_ptr_Hash
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut HashEq_Binding_ptr_Hash { this as *mut HashEq_Binding_ptr_Hash }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut StringHash { this as *mut StringHash }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const HashEq_const_Node_ptr_Hash {
        this as *const HashEq_const_Node_ptr_Hash
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const HashEq_Scope_ptr_Hash {
        this as *const HashEq_Scope_ptr_Hash
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const StringHash { this as *const StringHash }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const HashEq_const_Binding_ptr_Hash {
        this as *const HashEq_const_Binding_ptr_Hash
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const HashEq_const_Node_ptr_Hash {
        this as *const HashEq_const_Node_ptr_Hash
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const HashEq_Binding_ptr_Hash {
        this as *const HashEq_Binding_ptr_Hash
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const StringHash { this as *const StringHash }

    #[inline]
    pub unsafe fn eq_ref(this: *mut Self) -> *mut StringEq { this as *mut StringEq }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const HashEq_const_Node_ptr_Eq {
        this as *const HashEq_const_Node_ptr_Eq
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const HashEq_Scope_ptr_Eq { this as *const HashEq_Scope_ptr_Eq }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const StringEq { this as *const StringEq }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const HashEq_const_Binding_ptr_Eq {
        this as *const HashEq_const_Binding_ptr_Eq
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const HashEq_const_Node_ptr_Eq {
        this as *const HashEq_const_Node_ptr_Eq
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const HashEq_Binding_ptr_Eq { this as *const HashEq_Binding_ptr_Eq }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn eq_ref_const(this: *const Self) -> *const StringEq { this as *const StringEq }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot(src);
        let mut dst_slot = Self::to_slot(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer(h, dst_slot, src_slot);
            count = count.wrapping_sub(1);
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot(slot));
    }
}

impl raw_hash_set_3ce2 {
    // TODO(b/382423690): Try to type erase entire function or at least type erase
    // by GetKey + Hash for memcpyable types.
    // TODO(b/382423690): Try to type erase for big slots: sizeof(slot_type) > 16.
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::kEmpty as i32, GroupSse2Impl::kWidth);
            memset(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut map_slot_type_const_Node_ptr_Node_ptr = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut map_slot_type_const_Node_ptr_Node_ptr = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::kEmpty as i32, GroupSse2Impl::kWidth);
            memset(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut map_slot_type_Scope_ptr_c694 = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut map_slot_type_Scope_ptr_c694 = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::kEmpty as i32, GroupSse2Impl::kWidth);
            memset(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut map_slot_type_string_view_Binding_ptr = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut map_slot_type_string_view_Binding_ptr = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::kEmpty as i32, GroupSse2Impl::kWidth);
            memset(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut *const Binding = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut *const Binding = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::kEmpty as i32, GroupSse2Impl::kWidth);
            memset(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut *const Node = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut *const Node = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut *mut Binding = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut *mut Binding = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut string_view = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut string_view = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_16_8() }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetRef_23d8() }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_24_8() }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_8_8() }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_8_8() }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_8_8() }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_16_8() }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_3ce2_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_ae75_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_5e23 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_5e23_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_f1e5 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_f1e5_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_const_Node_ptr_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_Binding_ptr_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_string_view_GetPolicyFunctions_value.p()
    }
}

pub static raw_hash_set_ae75_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type_Scope_ptr_c694>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_Hash_Scope_ptr_1_0),
    transfer_n: Some(raw_hash_set_ae75::transfer_n_slots_fn),
    alloc_policy: AllocPolicy_P_24_8_8_24_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_ae75::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_FlatHashSetPolicy_string_view_GetPolicyFunctions_value: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<string_view>() as u32,
        hasher_offset: 0,
        hash_slot: Some(TypeErasedApplyToSlotFn_StringHash_string_view_1_0),
        transfer_n: Some(TransferNRelocatable_16),
        alloc_policy: AllocPolicy_P_16_8_16_16_kP_.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_FlatHashSetPolicy_string_view::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static raw_hash_set_3ce2_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type_const_Node_ptr_Node_ptr>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_Hash_const_Node_ptr_1_0),
    transfer_n: Some(TransferNRelocatable_16),
    alloc_policy: AllocPolicy_P_16_8_8_16_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_3ce2::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_5e23_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type_string_view_Binding_ptr>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_StringHash_string_view_1_0),
    transfer_n: Some(TransferNRelocatable_24),
    alloc_policy: AllocPolicy_P_24_8_16_24_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_5e23::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_f1e5_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*const Binding>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_Hash_const_Binding_ptr_1_0),
    transfer_n: Some(TransferNRelocatable_8),
    alloc_policy: AllocPolicy_P_8_8_8_8_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_f1e5::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_FlatHashSetPolicy_const_Node_ptr_GetPolicyFunctions_value: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*const Node>() as u32,
        hasher_offset: 0,
        hash_slot: Some(TypeErasedApplyToSlotFn_Hash_const_Node_ptr_1_0),
        transfer_n: Some(TransferNRelocatable_8),
        alloc_policy: AllocPolicy_P_8_8_8_8_kP_.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_FlatHashSetPolicy_const_Node_ptr::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static raw_hash_set_FlatHashSetPolicy_Binding_ptr_GetPolicyFunctions_value: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*mut Binding>() as u32,
        hasher_offset: 0,
        hash_slot: Some(TypeErasedApplyToSlotFn_Hash_Binding_ptr_1_0),
        transfer_n: Some(TransferNRelocatable_8),
        alloc_policy: AllocPolicy_P_8_8_8_8_kP_.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_FlatHashSetPolicy_Binding_ptr::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });
