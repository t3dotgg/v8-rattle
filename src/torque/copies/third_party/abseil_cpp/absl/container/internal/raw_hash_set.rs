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

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::third_party::abseil_cpp::absl::base::prefetch::PrefetchToLocalCache;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_280ac;
use crate::lib::tuple::tuple;
use crate::src::torque::copies::lib::__functional::operations::{equal_to_Item, equal_to_pair_usize_Symbol_ptr};
use crate::src::torque::copies::lib::__memory::allocator::{allocator_Item, allocator_e390};
use crate::src::torque::copies::lib::__utility::pair::{
    __Cr_pair_iterator_bool_9a942, pair_61bd, pair_Item_ptr_ptr_bool, pair_a8b9, pair_usize_Symbol_ptr,
};
use crate::src::torque::copies::lib::tuple::tuple_pair_usize_Symbol_ptr_ref;
use crate::src::torque::copies::src::base::hashing::{hash_Item, hash_pair_usize_Symbol_ptr};
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    common_policy_traits_NodeHashSetPolicy_Item, common_policy_traits_e998,
};
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_9964, EqualElement_Item_equal_to_Item, HashElement_hash_Item_0_8,
    HashElement_hash_pair_usize_Symbol_ptr_0_8, HashKey_b7f8, HashKey_hash_Item_Item_0_8,
    TypeErasedDerefAndApplyToSlotFn_b879, TypeErasedDerefAndApplyToSlotFn_hash_Item_Item_0_8,
};
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::{
    hash_policy_traits_NodeHashSetPolicy_Item, hash_policy_traits_a6eb,
};
use crate::src::torque::earley_parser::Item;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashtableTypeInfo;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    BitMask_u32_16, GroupSse2Impl, NonIterableBitMask_u32_16, ctrl_t, ctrl_t_,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AssertIsFull_void, AssertIsValidForComparison_void, AssertSameContainer_void, CommonFields,
    CommonFieldsGenerationInfoDisabled, Destruct_1, DtorPolicy, FitsInSooSlot,
    GrowSooTableToNextCapacityAndPrepareInsert_8_1, H2, HashSetIteratorGenerationInfoDisabled, HashtableCapacity,
    InsertIteratorControl, IsValidCapacity, NextCapacity, PolicyFunctions, PrepareInsertLarge,
    PrepareInsertLargeGenerationsEnabled, ProbeCapacity, SooControl, SwisstableGenerationsEnabled,
    TransferNRelocatable_8, TryFindNewIndexWithoutProbing_void, kProbedElementIndexSentinel, probe, probe_seq_16,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocPolicy_P_8_8_16_40 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocPolicy_P_8_8_48_48 {
    pub _empty: u8,
}

impl AllocPolicy_P_8_8_16_40 {
    pub const kP: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 8,
            slot_align_mask: 7,
            soo_enabled: true,
            bits: 0,
            key_size: 16,
            value_size: 40,
        },
    };
}

pub static AllocPolicy_P_8_8_16_40_kP_: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicy_P_8_8_16_40::kP);

impl AllocPolicy_P_8_8_48_48 {
    pub const kP: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 8,
            slot_align_mask: 7,
            soo_enabled: true,
            bits: 0,
            key_size: 48,
            value_size: 48,
        },
    };
}

pub static AllocPolicy_P_8_8_48_48_kP_: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicy_P_8_8_48_48::kP);

impl DtorPolicy {
    #[inline]
    pub unsafe fn GetRef_f3ac() -> *const Self { Self::R_64e1() }

    #[inline]
    pub unsafe fn GetRef_b63b() -> *const Self { Self::R_27e5() }

    #[inline]
    pub unsafe fn R_64e1() -> *const Self { DtorPolicy_R_64e1_p.p() }

    #[inline]
    pub unsafe fn R_27e5() -> *const Self { DtorPolicy_R_27e5_p.p() }
}

pub static DtorPolicy_R_64e1_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<*mut pair_61bd>() as u32,
    slot_align_mask: (align_of::<*mut pair_61bd>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_e039::destroy_slot_fn_impl),
});

pub static DtorPolicy_R_27e5_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<*mut Item>() as u32,
    slot_align_mask: (align_of::<*mut Item>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_NodeHashSetPolicy_Item_hash_Item::destroy_slot_fn_impl),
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
pub struct raw_hash_set_e039 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

impl rt::Destroy for raw_hash_set_e039 {
    #[inline(always)]
    unsafe fn destroy(this: *mut raw_hash_set_e039) { raw_hash_set_e039::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

impl rt::Destroy for raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline(always)]
    unsafe fn destroy(this: *mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item) {
        raw_hash_set_NodeHashSetPolicy_Item_hash_Item::dtor(this)
    }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool { FitsInSooSlot(size_of::<*mut pair_61bd>(), align_of::<*mut pair_61bd>()) }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn SooEnabled() -> bool { FitsInSooSlot(size_of::<*mut Item>(), align_of::<*mut Item>()) }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_e039_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut *mut pair_61bd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut *mut Item,
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
    // PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const Item {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }

    // PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const Item {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::op_deref(this)
    }
}

#[inline]
pub unsafe fn op_eq(
    a: *const raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator,
    b: *const raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator,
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
pub unsafe fn op_ne(
    a: *const raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator,
    b: *const raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator,
) -> bool {
    !op_eq(a, b)
}

impl raw_hash_set_e039_iterator {
    #[inline]
    pub unsafe fn new(ctrl: *mut ctrl_t, slot: *mut *mut pair_61bd, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut *mut Item, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }

    // For end() iterators.
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<*mut Item>() }
    }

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

    // An equality check which skips ABSL Hardening iterator invalidation
    // checks.
    // Should be used when the lifetimes of the iterators are well-enough
    // understood to prove that they cannot be invalid.
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_e039_iterator {
    // Dereferences the iterator without ABSL Hardening iterator invalidation
    // checks.
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair_61bd { common_policy_traits_e998::element_7daa(self.slot_) }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const Item {
        common_policy_traits_NodeHashSetPolicy_Item::element_NodeHashSetPolicy_Item(self.slot_)
    }

    #[inline]
    pub unsafe fn slot(self) -> *mut *mut Item { self.slot_ }
}

impl raw_hash_set_e039 {
    // Note: can't use `= default` due to non-default noexcept (causes
    // problems for some compilers). NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_1() } }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_1() } }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
        raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }

    // This overload kicks in when the argument is an rvalue of init_type. Its
    // purpose is to handle brace-init-list arguments.
    //
    //   flat_hash_map<std::string, int> s;
    //   s.insert({"abc", 42});
    #[inline]
    pub unsafe fn insert(this: *mut Self, value: *const Item) -> __Cr_pair_iterator_bool_9a942 {
        Self::emplace_const_Item_0(this, value)
    }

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
    pub unsafe fn emplace_const_Item_0(this: *mut Self, args: *const Item) -> __Cr_pair_iterator_bool_9a942 {
        hash_policy_traits_NodeHashSetPolicy_Item::apply_7f2d(
            &mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable { s: this },
            args,
        )
    }

    // The API of find() has one extension: the type of the key argument doesn't
    // have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn find_Item(
        this: *mut Self,
        key: *const Item,
    ) -> raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
        if Self::is_small(this) {
            return Self::find_small_Item(this, key);
        }
        Self::find_large_Item_ref(this, key)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable {
    pub s: *mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item,
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_Item_const_Item(
        this: *const Self,
        key: *const Item,
        args: *const Item,
    ) -> __Cr_pair_iterator_bool_9a942 {
        let res = raw_hash_set_NodeHashSetPolicy_Item_hash_Item::find_or_prepare_insert_Item((*this).s, key);
        if res.second {
            raw_hash_set_NodeHashSetPolicy_Item_hash_Item::emplace_at_const_Item((*this).s, res.first, args);
        }
        __Cr_pair_iterator_bool_9a942::new_iterator_bool_ref_0(
            raw_hash_set_NodeHashSetPolicy_Item_hash_Item::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn construct_16b5(
        this: *mut Self,
        slot: *mut *mut pair_61bd,
        args: *const piecewise_construct_t,
        args_3: *mut tuple_pair_usize_Symbol_ptr_ref,
        args_4: *mut tuple,
    ) {
        let mut alloc_ = allocator_e390::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_e998::construct_436f(&raw mut alloc_, slot, args, args_3, args_4);
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn construct_const_Item(this: *mut Self, slot: *mut *mut Item, args: *const Item) {
        let mut alloc_ = allocator_Item::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_NodeHashSetPolicy_Item::construct_allocator_Item_const_Item(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, slot: *mut *mut pair_61bd) {
        let mut alloc_ = allocator_e390::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_e998::destroy_46b2(&raw mut alloc_, slot);
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, slot: *mut *mut Item) {
        let mut alloc_ = allocator_Item::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_NodeHashSetPolicy_Item::destroy_allocator_Item(&raw mut alloc_, slot);
    }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut *mut pair_61bd, from: *mut *mut pair_61bd) {
        let mut alloc_ = allocator_e390::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_e998::transfer_4188(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut *mut Item, from: *mut *mut Item) {
        let mut alloc_ = allocator_Item::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_NodeHashSetPolicy_Item::transfer_allocator_Item(&raw mut alloc_, to, from);
    }

    // TODO(b/289225379): consider having a helper class that has the impls for
    // SOO functionality.
    #[inline(always)]
    pub unsafe fn find_small_Item(
        this: *mut Self,
        key: *const Item,
    ) -> raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
        if Self::empty_when_small(this) || !Self::equal_to_Item(this, key, Self::single_slot(this)) {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }

    #[inline]
    pub unsafe fn find_large_Item_ref(
        this: *mut Self,
        key: *const Item,
    ) -> raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Item(this, key);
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
                    if Self::equal_to_Item(this, key, slot_array.add(offset)) {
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

impl raw_hash_set_e039 {
    // Returns true if the table needs to be sampled. This keeps track of whether
    // sampling has already been evaluated and ensures that it can only return
    // true on its first evaluation. All subsequent calls will return false.
    //
    // This should be called on insertion into an empty SOO table and in copy
    // construction when the size can fit in SOO capacity.
    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits_e998::destroy_is_trivial_cf04() || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits_NodeHashSetPolicy_Item::destroy_is_trivial_allocator_Item()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_e039 {
    #[inline(always)]
    pub unsafe fn equal_to_pair_usize_Symbol_ptr(
        this: *const Self,
        key: pair_usize_Symbol_ptr,
        slot: *mut *mut pair_61bd,
    ) -> bool {
        hash_policy_traits_a6eb::apply_e642(
            &mut {
                let mut v_1 = rt::room!(EqualElement_9964);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_e998::element_7daa(slot),
        )
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline(always)]
    pub unsafe fn equal_to_Item(this: *const Self, key: *const Item, slot: *mut *mut Item) -> bool {
        hash_policy_traits_NodeHashSetPolicy_Item::apply_c46a(
            &mut {
                let mut v_1 = rt::room!(EqualElement_Item_equal_to_Item);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_NodeHashSetPolicy_Item::element_NodeHashSetPolicy_Item(slot),
        )
    }
}

impl raw_hash_set_e039 {
    #[inline(always)]
    pub unsafe fn hash_of_pair_usize_Symbol_ptr(this: *const Self, key: *const pair_usize_Symbol_ptr) -> usize {
        HashElement_hash_pair_usize_Symbol_ptr_0_8::call_pair_usize_Symbol_ptr(
            &HashElement_hash_pair_usize_Symbol_ptr_0_8::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline(always)]
    pub unsafe fn hash_of_Item(this: *const Self, key: *const Item) -> usize {
        HashElement_hash_Item_0_8::call_Item(
            &HashElement_hash_Item_0_8::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_e039 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut *mut pair_61bd) -> usize {
        hash_policy_traits_a6eb::apply_6b06(
            &mut HashElement_hash_pair_usize_Symbol_ptr_0_8::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_e998::element_7daa(slot),
        )
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut *mut Item) -> usize {
        hash_policy_traits_NodeHashSetPolicy_Item::apply_fda0(
            &mut HashElement_hash_Item_0_8::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            common_policy_traits_NodeHashSetPolicy_Item::element_NodeHashSetPolicy_Item(slot),
        )
    }
}

impl raw_hash_set_e039 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut *mut pair_61bd { buf as *mut *mut pair_61bd }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut *mut Item { buf as *mut *mut Item }
}

impl raw_hash_set_e039 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_pair_usize_Symbol_ptr(
        this: *mut Self,
        key: *const pair_usize_Symbol_ptr,
    ) -> pair_a8b9 {
        let mut force_sampling = false;
        let mut slot = Self::single_slot(this);
        if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair_a8b9::new_93df(slot, true);
            }
            force_sampling = true;
        } else if Self::equal_to_pair_usize_Symbol_ptr(this, *key, slot) {
            return pair_a8b9::new_93df(slot, false);
        } else {
            force_sampling = false;
        }
        let mut hash_key: HashKey_b7f8 = {
            let mut v_1 = rt::room!(HashKey_b7f8);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot(GrowSooTableToNextCapacityAndPrepareInsert_8_1(
            Self::common(this),
            Self::GetPolicyFunctions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_b7f8::GetHash),
            force_sampling,
        ));
        pair_a8b9::new_93df(slot, true)
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_Item(this: *mut Self, key: *const Item) -> pair_Item_ptr_ptr_bool {
        let mut force_sampling = false;
        let mut slot = Self::single_slot(this);
        if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair_Item_ptr_ptr_bool::new_Item_ptr_ptr_ref_bool_0(slot, true);
            }
            force_sampling = true;
        } else if Self::equal_to_Item(this, key, slot) {
            return pair_Item_ptr_ptr_bool::new_Item_ptr_ptr_ref_bool_0(slot, false);
        } else {
            force_sampling = false;
        }
        let mut hash_key: HashKey_hash_Item_Item_0_8 = {
            let mut v_1 = rt::room!(HashKey_hash_Item_Item_0_8);
            _ = *Self::hash_ref(this);
            v_1.key = key;
            v_1
        };
        slot = Self::to_slot(GrowSooTableToNextCapacityAndPrepareInsert_8_1(
            Self::common(this),
            Self::GetPolicyFunctions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_hash_Item_Item_0_8::GetHash),
            force_sampling,
        ));
        pair_Item_ptr_ptr_bool::new_Item_ptr_ptr_ref_bool_0(slot, true)
    }
}

impl raw_hash_set_e039 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_pair_usize_Symbol_ptr(
        this: *mut Self,
        key: *const pair_usize_Symbol_ptr,
    ) -> pair_a8b9 {
        Self::find_or_prepare_insert_soo_pair_usize_Symbol_ptr(this, key)
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_Item(this: *mut Self, key: *const Item) -> pair_Item_ptr_ptr_bool {
        Self::find_or_prepare_insert_soo_Item(this, key)
    }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_pair_usize_Symbol_ptr(
        this: *mut Self,
        key: pair_usize_Symbol_ptr,
    ) -> pair_a8b9 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_pair_usize_Symbol_ptr(this, &raw const key);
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
                    let slot: *mut *mut pair_61bd =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_pair_usize_Symbol_ptr(this, key, slot) {
                        return pair_a8b9::new_93df(slot, false);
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
                        absl_FunctionRef_fn_280ac::new_b848(&mut {
                            let mut v_1 = rt::room!(HashKey_b7f8);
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
                return pair_a8b9::new_5e63(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_Item_ref(this: *mut Self, key: *const Item) -> pair_Item_ptr_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Item(this, key);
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
                    let slot: *mut *mut Item =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_Item(this, key, slot) {
                        return pair_Item_ptr_ptr_bool::new_Item_ptr_ptr_ref_bool_0(slot, false);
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
                        absl_FunctionRef_fn_280ac::new_HashKey_hash_Item_Item_0_8_void(&mut {
                            let mut v_1 = rt::room!(HashKey_hash_Item_Item_0_8);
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
                return pair_Item_ptr_ptr_bool::new_Item_ptr_ptr_bool_0(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_e039 {
    // Attempts to find `key` in the table; if it isn't found, returns an iterator
    // where the value can be inserted into, with the control byte already set to
    // `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert_pair_usize_Symbol_ptr(
        this: *mut Self,
        key: *const pair_usize_Symbol_ptr,
    ) -> pair_a8b9 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_pair_usize_Symbol_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_pair_usize_Symbol_ptr(this, *key)
        }
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn find_or_prepare_insert_Item(this: *mut Self, key: *const Item) -> pair_Item_ptr_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_Item(this, key)
        } else {
            Self::find_or_prepare_insert_large_Item_ref(this, key)
        }
    }
}

impl raw_hash_set_e039 {
    // Constructs the value in the space pointed by the iterator. This only works
    // after an unsuccessful find_or_prepare_insert() and before any other
    // modifications happen in the raw_hash_set.
    //
    // PRECONDITION: iter was returned from find_or_prepare_insert(k), where k is
    // the key decomposed from `forward<Args>(args)...`, and the bool returned by
    // find_or_prepare_insert(k) was true.
    // POSTCONDITION: *m.iterator_at(i) == value_type(forward<Args>(args)...).
    #[inline]
    pub unsafe fn emplace_at_a228(
        this: *mut Self,
        slot: *mut *mut pair_61bd,
        args: *const piecewise_construct_t,
        args_3: *mut tuple_pair_usize_Symbol_ptr_ref,
        args_4: *mut tuple,
    ) {
        Self::construct_16b5(this, slot, args, args_3, args_4);
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn emplace_at_const_Item(this: *mut Self, slot: *mut *mut Item, args: *const Item) {
        Self::construct_const_Item(this, slot, args);
    }
}

impl raw_hash_set_e039 {
    // Special iterator that can be returned by insert/emplace functions.
    // It is non-iterable, meaning that std::next(it) always points to end().
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut *mut pair_61bd,
    ) -> raw_hash_set_e039_iterator {
        raw_hash_set_e039_iterator::new(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut *mut Item,
    ) -> raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
        raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
        raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_e039 {
    // For use in raw_hash_map and friend functions.
    #[inline]
    pub unsafe fn unchecked_deref(it: raw_hash_set_e039_iterator) -> *mut pair_61bd { it.unchecked_deref() }

    // Prefetch the heap-allocated memory region to resolve potential TLB and
    // cache misses. This is intended to overlap with execution of calculating the
    // hash for a key.
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_e039 {
    // For use when the capacity is potentially invalid we return
    // HashtableCapacity directly.
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut *mut pair_61bd {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut *mut pair_61bd
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut *mut Item {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut *mut Item
    }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut *mut pair_61bd {
        CommonFields::soo_data(Self::common(this)) as *mut *mut pair_61bd
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut *mut Item {
        CommonFields::soo_data(Self::common(this)) as *mut *mut Item
    }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut *mut pair_61bd {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut *mut Item {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }

    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
        raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut hash_pair_usize_Symbol_ptr {
        this as *mut hash_pair_usize_Symbol_ptr
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut hash_Item { this as *mut hash_Item }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const hash_pair_usize_Symbol_ptr {
        this as *const hash_pair_usize_Symbol_ptr
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const hash_Item { this as *const hash_Item }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const equal_to_pair_usize_Symbol_ptr {
        this as *const equal_to_pair_usize_Symbol_ptr
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const equal_to_Item { this as *const equal_to_Item }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot(slot));
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot(slot));
    }
}

impl raw_hash_set_e039 {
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
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut *mut pair_61bd = old_slots_ptr.add(old_index);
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
                    let new_slot: *mut *mut pair_61bd = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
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
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut *mut Item = old_slots_ptr.add(old_index);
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
                    let new_slot: *mut *mut Item = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetRef_f3ac() }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetRef_b63b() }
}

impl raw_hash_set_e039 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_e039_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions {
        raw_hash_set_NodeHashSetPolicy_Item_hash_Item_GetPolicyFunctions_value.p()
    }
}

pub static raw_hash_set_e039_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*mut pair_61bd>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedDerefAndApplyToSlotFn_b879),
    transfer_n: Some(TransferNRelocatable_8),
    alloc_policy: AllocPolicy_P_8_8_16_40_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_e039::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_NodeHashSetPolicy_Item_hash_Item_GetPolicyFunctions_value: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*mut Item>() as u32,
        hasher_offset: 0,
        hash_slot: Some(TypeErasedDerefAndApplyToSlotFn_hash_Item_Item_0_8),
        transfer_n: Some(TransferNRelocatable_8),
        alloc_policy: AllocPolicy_P_8_8_48_48_kP_.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_NodeHashSetPolicy_Item_hash_Item::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });
