// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashmap.h

use crate::src::ast::ast::{CalculateEmitStoreClosure, Call_2, Literal};
use crate::src::ast::ast_value_factory::{
    AstRawString, AstRawStringMapMatcher, AstValueFactoryGetStringClosure, AstValueFactoryGetStringClosure_2,
};
use crate::src::base::hashmap_entry;
use crate::src::base::flags::FlagsFooEnum;
use crate::src::base::hashmap_entry::{
    HASH_VALUE_MASK, NoHashMapValue, TemplateHashMapEntry, TemplateHashMapEntryAstRawString, TemplateHashMapEntryMap,
    TemplateHashMapEntryName, TemplateHashMapEntrySharedFunctionInfo,
};
use crate::src::base::logging::fatal;
use crate::src::base::platform::memory::{free, malloc};
use crate::src::compiler::compilation_dependencies::HandleValueEqual;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::refs_map::AddressMatcher;
use crate::src::debug::debug_coverage::SharedToCounterMapAddClosure;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::interpreter::bytecode_generator::Accessors;
use crate::src::interpreter::constant_array_builder::{
    ConstantArrayBuilderInsertClosure, ConstantArrayBuilderInsertClosure_2, ConstantArrayBuilderInsertClosure_3,
    ConstantArrayBuilderInsertClosure_4,
};
use crate::src::objects::keys::NameComparator;
use crate::src::objects::name::Name;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::UnionPropertyCell;
use crate::src::zone::zone::ZoneAllocationPolicy;

// The reason we write our own hash map instead of using unordered_map in STL,
// is that STL containers use a mutex pool on debug build, which will lead to
// deadlock when we are using async signal handler.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultAllocationPolicy {
    pub _empty: u8,
}

impl DefaultAllocationPolicy {
    #[inline(always)]
    pub unsafe fn allocate_array<T: Copy>(this: *mut Self, length: usize) -> *mut T {
        malloc(length.wrapping_mul(size_of::<T>())) as *mut T
    }

    #[inline(always)]
    pub unsafe fn delete_array<T: Copy>(this: *mut Self, p: *mut T, length: usize) { free(p as *mut rt::c_void); }
}

pub trait AllocateArray<T>: Sized {
    unsafe fn allocate_array(this: *mut Self, length: usize) -> *mut T;
}

impl<T: Copy> AllocateArray<T> for DefaultAllocationPolicy {
    #[inline(always)]
    unsafe fn allocate_array(this: *mut Self, length: usize) -> *mut T {
        DefaultAllocationPolicy::allocate_array::<T>(this, length)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl<Key, Value, MatchFun, AllocationPolicy, T> {
    /// To support matcher and allocator that may not be possible to
    /// default-construct, we have to store their instances. Using this to store
    /// all internal state of the hash map and using private inheritance to store
    /// matcher and allocator lets us take advantage of an empty base class
    /// optimization to avoid extra space in the common case when MatchFun and
    /// AllocationPolicy have no state.
    /// TODO(ishell): Once we reach C++20, consider removing the Impl struct and
    /// adding match and allocator as [[no_unique_address]] fields.
    pub impl_: T,
    pub _of: std::marker::PhantomData<(Key, Value, MatchFun, AllocationPolicy)>,
}

pub type TemplateHashMapImplAstRawStringMapMatcher = TemplateHashMapImpl<
    *const AstRawString,
    NoHashMapValue,
    AstRawStringMapMatcher,
    DefaultAllocationPolicy,
    TemplateHashMapImplImplAstRawStringMapMatcher,
>;

pub type TemplateHashMapImplIsizeIsize =
    TemplateHashMapImpl<isize, u32, KeyEqualityMatcher<isize>, ZoneAllocationPolicy, TemplateHashMapImplImplIsizeIsize>;

pub type TemplateHashMapImplIsizeUsize = TemplateHashMapImpl<
    usize,
    u32,
    KeyEqualityMatcher<isize>,
    DefaultAllocationPolicy,
    TemplateHashMapImplImplIsizeUsize,
>;

pub type TemplateHashMapImplAddressMatcher = TemplateHashMapImpl<
    usize,
    *mut ObjectData,
    AddressMatcher,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplAddressMatcher,
>;

pub type TemplateHashMapImplNameComparator =
    TemplateHashMapImpl<Handle<Name>, i32, NameComparator, ZoneAllocationPolicy, TemplateHashMapImplImplNameComparator>;

pub type TemplateHashMapImplHandleValueEqual = TemplateHashMapImpl<
    Handle<UnionPropertyCell>,
    FlagsFooEnum,
    HandleValueEqual,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplHandleValueEqual,
>;

pub type TemplateHashMapImplLiteral = TemplateHashMapImpl<
    *mut Literal,
    i32,
    HashEqualityThenKeyMatcher<*mut Literal>,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplLiteral,
>;

pub type TemplateHashMapImplObject = TemplateHashMapImpl<
    Tagged<SharedFunctionInfo>,
    u32,
    KeyEqualityMatcher<TaggedObject>,
    DefaultAllocationPolicy,
    TemplateHashMapImplImplObject,
>;

pub type TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy = TemplateHashMapImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
    DefaultAllocationPolicy,
    TemplateHashMapImplImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy,
>;

pub type TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy = TemplateHashMapImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy,
>;

pub type TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy = TemplateHashMapImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    KeyEqualityMatcher<*mut rt::c_void>,
    DefaultAllocationPolicy,
    TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
>;

pub type TemplateHashMapImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy = TemplateHashMapImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    KeyEqualityMatcher<*mut rt::c_void>,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy,
>;

/// To support matcher and allocator that may not be possible to
/// default-construct, we have to store their instances. Using this to store
/// all internal state of the hash map and using private inheritance to store
/// matcher and allocator lets us take advantage of an empty base class
/// optimization to avoid extra space in the common case when MatchFun and
/// AllocationPolicy have no state.
/// TODO(ishell): Once we reach C++20, consider removing the Impl struct and
/// adding match and allocator as [[no_unique_address]] fields.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImplImplDefaultAllocationPolicy<Key, Value, MatchFun, T = TemplateHashMapEntry<Key, Key>> {
    pub map: *mut T,
    pub capacity: u32,
    pub occupancy: u32,
    pub _of: std::marker::PhantomData<(Key, Value, MatchFun)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T = AllocationPolicy> {
    pub base: T,
    pub map: *mut TemplateHashMapEntry<Key, Value>,
    pub capacity: u32,
    pub occupancy: u32,
    pub _of: std::marker::PhantomData<(MatchFun, AllocationPolicy)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImplImplZoneAllocationPolicy<Key, Value, MatchFun> {
    pub base_match_fun: MatchFun,
    pub base_allocation_policy: ZoneAllocationPolicy,
    pub map: *mut TemplateHashMapEntry<Key, Value>,
    pub capacity: u32,
    pub occupancy: u32,
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, T: Copy>
    TemplateHashMapImplImplDefaultAllocationPolicy<Key, Value, MatchFun, T>
{
    #[inline]
    pub unsafe fn new(match_: MatchFun, allocator: DefaultAllocationPolicy) -> Self {
        Self { map: std::ptr::null_mut::<T>(), capacity: 0, occupancy: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const MatchFun { this as *const MatchFun }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut DefaultAllocationPolicy { this as *mut DefaultAllocationPolicy }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy> TemplateHashMapImplImpl<Key, Value, MatchFun, ZoneAllocationPolicy> {
    #[inline]
    pub unsafe fn new(match_: MatchFun, allocator: ZoneAllocationPolicy) -> Self {
        Self {
            base: allocator,
            map: std::ptr::null_mut::<TemplateHashMapEntry<Key, Value>>(),
            capacity: 0,
            occupancy: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        *(this as *mut ZoneAllocationPolicy) = (*other).base;
        (*this).map = (*other).map;
        (*this).capacity = (*other).capacity;
        (*this).occupancy = (*other).occupancy;
        (*other).map = std::ptr::null_mut::<TemplateHashMapEntry<Key, Value>>();
        (*other).capacity = 0;
        (*other).occupancy = 0;
        this
    }

    #[inline]
    pub unsafe fn match_mut(this: *mut Self) -> *mut MatchFun { this as *mut MatchFun }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy> TemplateHashMapImplImplZoneAllocationPolicy<Key, Value, MatchFun> {
    #[inline]
    pub unsafe fn new(match_: MatchFun, allocator: ZoneAllocationPolicy) -> Self {
        Self {
            base_match_fun: match_,
            base_allocation_policy: allocator,
            map: std::ptr::null_mut::<TemplateHashMapEntry<Key, Value>>(),
            capacity: 0,
            occupancy: 0,
        }
    }

    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const MatchFun { this as *const MatchFun }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut ZoneAllocationPolicy { &raw mut (*this).base_allocation_policy }
}

impl TemplateHashMapImplImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy {
    #[inline]
    pub unsafe fn new_void(
        match_: HashEqualityThenKeyMatcher<*mut rt::c_void>,
        allocator: DefaultAllocationPolicy,
    ) -> Self {
        Self {
            base: match_,
            map: std::ptr::null_mut::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>(),
            capacity: 0,
            occupancy: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, AllocationPolicy: Copy, T: Copy>
    TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T>
{
    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const MatchFun { this as *const MatchFun }

    #[inline]
    pub unsafe fn allocator_mut(this: *mut Self) -> *mut AllocationPolicy { this as *mut AllocationPolicy }
}

impl TemplateHashMapImplImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy {
    #[inline]
    pub unsafe fn allocator(this: *const Self) -> *const ZoneAllocationPolicy { this as *const ZoneAllocationPolicy }
}

/// The default capacity.  This is used by the call sites which want
/// to pass in a non-default AllocationPolicy but want to use the
/// default value of capacity specified by the implementation.
pub const DEFAULT_HASH_MAP_CAPACITY: u32 = 8;

impl TemplateHashMapImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        TemplateHashMapImplImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy::assign_move(
            &raw mut (*this).impl_,
            &raw mut (*other).impl_,
        );
        this
    }

    #[inline]
    pub unsafe fn allocator(this: *const Self) -> ZoneAllocationPolicy {
        *TemplateHashMapImplImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy::allocator(&raw const (*this).impl_)
    }

    pub unsafe fn probe_void_ptr_key_equality_matcher(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity_2(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists(map.add(i))
            && !(*TemplateHashMapImplImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy::match_(
                &raw const (*this).impl_,
            ))
            .call(
                hash,
                TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(map.add(i)),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity_2(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy>
    TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        ZoneAllocationPolicy,
        TemplateHashMapImplImpl<Key, Value, MatchFun, ZoneAllocationPolicy>,
    >
{
    /// Empties the map and makes it unusable for allocation.
    #[inline]
    pub unsafe fn invalidate(this: *mut Self) {
        <TemplateHashMapImplImpl<Key, Value, MatchFun, ZoneAllocationPolicy>>::assign_move(
            &raw mut (*this).impl_,
            &mut <TemplateHashMapImplImpl<Key, Value, MatchFun, ZoneAllocationPolicy>>::new(
                *<TemplateHashMapImplImpl<Key, Value, MatchFun, ZoneAllocationPolicy>>::match_mut(
                    &raw mut (*this).impl_,
                ),
                ZoneAllocationPolicy::new(),
            ),
        );
    }

    pub unsafe fn resize(this: *mut Self)
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, Value>> + Resize,
    {
        let old_map = (*this).impl_.map;
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::initialize(this, Self::capacity_2(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists_2() {
                let mut new_entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Value>>>::probe(
                    this,
                    &raw const (*entry).key,
                    (*entry).hash_2(),
                );
                new_entry = Self::fill_empty_entry_2(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    (*entry).hash_2(),
                );
                n -= 1;
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, T: Copy>
    TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        DefaultAllocationPolicy,
        TemplateHashMapImplImplDefaultAllocationPolicy<Key, Value, MatchFun, T>,
    >
{
    /// The number of (non-empty) entries in the table.
    #[inline]
    pub unsafe fn occupancy_2(this: *const Self) -> u32 { (*this).impl_.occupancy }

    /// The capacity of the table. The implementation
    /// makes sure that occupancy is at most 80% of
    /// the table capacity.
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).impl_.map.is_null() {
            DefaultAllocationPolicy::delete_array::<T>(
                TemplateHashMapImplImplDefaultAllocationPolicy::<Key, Value, MatchFun, T>::allocator(
                    &raw mut (*this).impl_,
                ),
                (*this).impl_.map,
                Self::capacity(this) as usize,
            );
        }
    }

    /// Empties the hash map (occupancy() == 0).
    pub unsafe fn clear_2(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset((*this).impl_.map as *mut rt::c_void, 0i32, Self::capacity(this) as usize * size_of::<T>());
        (*this).impl_.occupancy = 0;
    }

    pub unsafe fn fill_empty_entry<const N: u32>(
        this: *mut Self,
        mut entry: *mut T,
        key: *const Key,
        value: Value,
        mut hash: u32,
    ) -> *mut T
    where
        T: hashmap_entry::New<Key, Value>,
        Self: Resize_2 + Probe<Key, T>,
    {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= N;
        rt::new_at(entry, <T as hashmap_entry::New<Key, Value>>::new(*key, value, hash));
        (*this).impl_.occupancy = (*this).impl_.occupancy.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy_2(this).wrapping_add(Self::occupancy_2(this) / 4) >= Self::capacity(this) {
            <Self as Resize_2>::resize(this);
            entry = <Self as Probe<Key, T>>::probe(this, key, hash);
        }
        entry
    }

    pub unsafe fn initialize_2(this: *mut Self, capacity: u32) {
        (*this).impl_.map = DefaultAllocationPolicy::allocate_array::<T>(
            TemplateHashMapImplImplDefaultAllocationPolicy::<Key, Value, MatchFun, T>::allocator(
                &raw mut (*this).impl_,
            ),
            capacity as usize,
        );
        if (*this).impl_.map.is_null() {
            fatal!(c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity = capacity;
        Self::clear_2(this);
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, AllocationPolicy: Copy, T: Copy>
    TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        AllocationPolicy,
        TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T>,
    >
{
    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy }

    #[inline]
    pub unsafe fn capacity_2(this: *const Self) -> u32 { (*this).impl_.capacity }

    #[inline]
    pub unsafe fn map_end(this: *const Self) -> *mut TemplateHashMapEntry<Key, Value> {
        (*this).impl_.map.offset((*this).impl_.capacity as isize)
    }

    pub unsafe fn clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map as *mut rt::c_void,
            0i32,
            Self::capacity_2(this) as usize * size_of::<TemplateHashMapEntry<Key, Value>>(),
        );
        (*this).impl_.occupancy = 0;
    }

    /// Iteration
    ///
    /// for (Entry* p = map.start(); p != nullptr; p = map.Next(p)) {
    ///   ...
    /// }
    ///
    /// If entries are inserted during iteration, the effect of
    /// calling Next() is undefined.
    pub unsafe fn start(this: *const Self) -> *mut TemplateHashMapEntry<Key, Value>
    where
        Self: Next<Key, Value>,
    {
        <Self as Next<Key, Value>>::next(this, (*this).impl_.map.sub(1))
    }

    pub unsafe fn fill_empty_entry_2(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry<Key, Value>,
        key: *const Key,
        value: Value,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<Key, Value>
    where
        Self: Resize + Probe<Key, TemplateHashMapEntry<Key, Value>>,
    {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= HASH_VALUE_MASK;
        rt::new_at(entry, TemplateHashMapEntry::<Key, Value>::new(*key, value, hash));
        (*this).impl_.occupancy = (*this).impl_.occupancy.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity_2(this) {
            <Self as Resize>::resize(this);
            entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Value>>>::probe(this, key, hash);
        }
        entry
    }

    pub unsafe fn initialize(this: *mut Self, capacity: u32)
    where
        AllocationPolicy: AllocateArray<TemplateHashMapEntry<Key, Value>>,
    {
        (*this).impl_.map = <AllocationPolicy as AllocateArray<TemplateHashMapEntry<Key, Value>>>::allocate_array(
            TemplateHashMapImplImpl::<Key, Value, MatchFun, AllocationPolicy, T>::allocator_mut(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map.is_null() {
            fatal!(c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity = capacity;
        Self::clear(this);
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy>
    TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        ZoneAllocationPolicy,
        TemplateHashMapImplImplZoneAllocationPolicy<Key, Value, MatchFun>,
    >
{
    #[inline]
    pub unsafe fn occupancy_3(this: *const Self) -> u32 { (*this).impl_.occupancy }

    #[inline]
    pub unsafe fn capacity_3(this: *const Self) -> u32 { (*this).impl_.capacity }

    pub unsafe fn clear_3(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map as *mut rt::c_void,
            0i32,
            Self::capacity_3(this) as usize * size_of::<TemplateHashMapEntry<Key, Value>>(),
        );
        (*this).impl_.occupancy = 0;
    }

    pub unsafe fn fill_empty_entry_3(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry<Key, Value>,
        key: *const Key,
        value: Value,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<Key, Value>
    where
        Self: Resize_3 + Probe<Key, TemplateHashMapEntry<Key, Value>>,
    {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= HASH_VALUE_MASK;
        rt::new_at(entry, TemplateHashMapEntry::<Key, Value>::new(*key, value, hash));
        (*this).impl_.occupancy = (*this).impl_.occupancy.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy_3(this).wrapping_add(Self::occupancy_3(this) / 4) >= Self::capacity_3(this) {
            <Self as Resize_3>::resize(this);
            entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Value>>>::probe(this, key, hash);
        }
        entry
    }

    pub unsafe fn initialize_3(this: *mut Self, capacity: u32) {
        (*this).impl_.map = ZoneAllocationPolicy::allocate_array::<TemplateHashMapEntry<Key, Value>>(
            TemplateHashMapImplImplZoneAllocationPolicy::<Key, Value, MatchFun>::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map.is_null() {
            fatal!(c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity = capacity;
        Self::clear_3(this);
    }
}

impl TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy {
    #[inline]
    pub unsafe fn map_end_void(this: *const Self) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        (*this).impl_.map.offset((*this).impl_.capacity as isize)
    }

    /// If an entry with matching key is found, returns that entry.
    /// If no matching entry is found, a new entry is inserted with
    /// corresponding key, key hash, and default initialized value.
    pub unsafe fn lookup_or_insert_void(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        Self::lookup_or_insert_with_value_func_lookup_or_insert_closure::<{ HASH_VALUE_MASK }>(
            this,
            key,
            hash,
            &TemplateHashMapImplLookupOrInsertClosureVoidDefaultAllocationPolicyVoidPtrKeyEqualityMatcher {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        )
    }

    pub unsafe fn remove_void(
        this: *mut Self,
        mut p: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
    ) -> *mut rt::c_void {
        let value = (*p).value;
        // To remove an entry we need to ensure that it does not create an empty
        // entry that will cause the search for another entry to stop too soon. If all
        // the entries between the entry to remove and the next empty slot have their
        // initial position inside this interval, clearing the entry to remove will
        // not break the search. If, while searching for the next empty entry, an
        // entry is encountered which does not have its initial position between the
        // entry to remove and the position looked at, then this entry can be moved to
        // the place of the entry to remove without breaking the search for it. The
        // entry made vacant by this move is now the entry to remove and the process
        // starts over.
        // Algorithm from http://en.wikipedia.org/wiki/Open_addressing.

        // This guarantees loop termination as there is at least one empty entry so
        // eventually the removed entry will have an empty entry after it.
        // p is the candidate entry to clear. q is used to scan forwards.
        let mut q = p; // Start at the entry to remove.
        loop {
            // Move q to the next entry.
            q = q.add(1);
            if q == Self::map_end_void(this) {
                q = (*this).impl_.map;
            }
            // All entries between p and q have their initial position between p and q
            // and the entry p can be cleared without breaking the search for these
            // entries.
            if !TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists(q) {
                break;
            }
            // Find the initial position for the entry at position q.
            let r = (*this).impl_.map.offset(
                (TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(q)
                    & Self::capacity(this).wrapping_sub(1)) as isize,
            );
            // If the entry at position q has its initial position outside the range
            // between p and q it can be moved forward to position p and will still be
            // found. There is now a new candidate entry for clearing.
            if (q > p && (r <= p || r > q)) || (q < p && (r <= p && r > q)) {
                TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::assign(p, q);
                p = q;
            }
        }
        // Clear the entry which is allowed to en emptied.
        TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::clear(p);
        (*this).impl_.occupancy = (*this).impl_.occupancy.wrapping_sub(1);
        value
    }

    pub unsafe fn start_void(this: *const Self) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        Self::next(this, (*this).impl_.map.sub(1))
    }

    pub unsafe fn probe_void_ptr_key_equality_matcher(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists(map.add(i))
            && !(*TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::match_(
                &raw const (*this).impl_,
            ))
            .call(
                hash,
                TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(map.add(i)),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn resize_void_ptr_key_equality_matcher(this: *mut Self) {
        let old_map = (*this).impl_.map;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy_2(this);
        // Allocate larger map.
        Self::initialize_2(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists(entry) {
                let mut new_entry = Self::probe_void_ptr_key_equality_matcher(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(entry),
                );
                new_entry = Self::fill_empty_entry::<{ HASH_VALUE_MASK }>(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(entry),
                );
                n -= 1;
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::delete_array::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>(
            TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::allocator(&raw mut (*this).impl_),
            old_map,
            old_capacity as usize,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImplLookupOrInsertClosure<Key, Value, MatchFun, AllocationPolicy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Key, Value, MatchFun, AllocationPolicy)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImplLookupOrInsertClosure_2<Key, Value, MatchFun, AllocationPolicy, Func> {
    pub key: *const Key,
    pub _of: std::marker::PhantomData<(Value, MatchFun, AllocationPolicy, Func)>,
}

pub trait MapEnd<Key, Value>: Sized {
    unsafe fn map_end(this: *const Self) -> *mut TemplateHashMapEntry<Key, Value>;
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, AllocationPolicy: Copy, T: Copy> MapEnd<Key, Value>
    for TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        AllocationPolicy,
        TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T>,
    >
{
    #[inline(always)]
    unsafe fn map_end(this: *const Self) -> *mut TemplateHashMapEntry<Key, Value> {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            AllocationPolicy,
            TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T>,
        >::map_end(this)
    }
}

impl MapEnd<*mut rt::c_void, *mut rt::c_void> for TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy {
    #[inline(always)]
    unsafe fn map_end(this: *const Self) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::map_end_void(this)
    }
}

pub type TemplateHashMapImplImplAstRawStringMapMatcher = TemplateHashMapImplImplDefaultAllocationPolicy<
    *const AstRawString,
    NoHashMapValue,
    AstRawStringMapMatcher,
    TemplateHashMapEntryAstRawString,
>;

pub type TemplateHashMapImplImplIsizeIsize =
    TemplateHashMapImplImpl<isize, u32, KeyEqualityMatcher<isize>, ZoneAllocationPolicy>;

pub type TemplateHashMapImplImplIsizeUsize = TemplateHashMapImplImplDefaultAllocationPolicy<
    usize,
    u32,
    KeyEqualityMatcher<isize>,
    TemplateHashMapEntry<usize, u32>,
>;

pub type TemplateHashMapImplImplAddressMatcher =
    TemplateHashMapImplImpl<usize, *mut ObjectData, AddressMatcher, ZoneAllocationPolicy>;

pub type TemplateHashMapImplImplNameComparator =
    TemplateHashMapImplImplZoneAllocationPolicy<Handle<Name>, i32, NameComparator>;

pub type TemplateHashMapImplImplHandleValueEqual =
    TemplateHashMapImplImpl<Handle<UnionPropertyCell>, FlagsFooEnum, HandleValueEqual, ZoneAllocationPolicy>;

pub type TemplateHashMapImplImplLiteral =
    TemplateHashMapImplImplZoneAllocationPolicy<*mut Literal, i32, HashEqualityThenKeyMatcher<*mut Literal>>;

pub type TemplateHashMapImplImplObject = TemplateHashMapImplImplDefaultAllocationPolicy<
    Tagged<SharedFunctionInfo>,
    u32,
    KeyEqualityMatcher<TaggedObject>,
    TemplateHashMapEntrySharedFunctionInfo,
>;

pub type TemplateHashMapImplImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy = TemplateHashMapImplImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
    DefaultAllocationPolicy,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
>;

pub type TemplateHashMapImplImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy =
    TemplateHashMapImplImplZoneAllocationPolicy<
        *mut rt::c_void,
        *mut rt::c_void,
        HashEqualityThenKeyMatcher<*mut rt::c_void>,
    >;

pub type TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy =
    TemplateHashMapImplImplDefaultAllocationPolicy<
        *mut rt::c_void,
        *mut rt::c_void,
        KeyEqualityMatcher<*mut rt::c_void>,
    >;

pub type TemplateHashMapImplImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy = TemplateHashMapImplImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    KeyEqualityMatcher<*mut rt::c_void>,
    ZoneAllocationPolicy,
>;

pub trait New<MatchFun, AllocationPolicy>: Sized {
    unsafe fn new(match_: MatchFun, allocator: AllocationPolicy) -> Self;
}

impl<MatchFun: Copy, Key: Copy, Value: Copy, T: Copy> New<MatchFun, DefaultAllocationPolicy>
    for TemplateHashMapImplImplDefaultAllocationPolicy<Key, Value, MatchFun, T>
{
    #[inline(always)]
    unsafe fn new(match_: MatchFun, allocator: DefaultAllocationPolicy) -> Self {
        TemplateHashMapImplImplDefaultAllocationPolicy::<Key, Value, MatchFun, T>::new(match_, allocator)
    }
}

impl<MatchFun: Copy, Key: Copy, Value: Copy> New<MatchFun, ZoneAllocationPolicy>
    for TemplateHashMapImplImpl<Key, Value, MatchFun, ZoneAllocationPolicy>
{
    #[inline(always)]
    unsafe fn new(match_: MatchFun, allocator: ZoneAllocationPolicy) -> Self {
        <TemplateHashMapImplImpl<Key, Value, MatchFun, ZoneAllocationPolicy>>::new(match_, allocator)
    }
}

impl<MatchFun: Copy, Key: Copy, Value: Copy> New<MatchFun, ZoneAllocationPolicy>
    for TemplateHashMapImplImplZoneAllocationPolicy<Key, Value, MatchFun>
{
    #[inline(always)]
    unsafe fn new(match_: MatchFun, allocator: ZoneAllocationPolicy) -> Self {
        TemplateHashMapImplImplZoneAllocationPolicy::<Key, Value, MatchFun>::new(match_, allocator)
    }
}

impl New<HashEqualityThenKeyMatcher<*mut rt::c_void>, DefaultAllocationPolicy>
    for TemplateHashMapImplImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy
{
    #[inline(always)]
    unsafe fn new(match_: HashEqualityThenKeyMatcher<*mut rt::c_void>, allocator: DefaultAllocationPolicy) -> Self {
        TemplateHashMapImplImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy::new_void(match_, allocator)
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, AllocationPolicy: Copy, T: Copy>
    TemplateHashMapImpl<Key, Value, MatchFun, AllocationPolicy, T>
{
    /// initial_capacity is the size of the initial hash map;
    /// it must be a power of 2 (and thus must not be 0).
    pub unsafe fn construct_with_initial_capacity(
        this: *mut Self,
        initial_capacity: u32,
        match_: MatchFun,
        allocator: AllocationPolicy,
    ) where
        T: New<MatchFun, AllocationPolicy>,
        Self: Initialize,
    {
        (*this).impl_ = <T as New<MatchFun, AllocationPolicy>>::new(match_, allocator);
        <Self as Initialize>::initialize(this, initial_capacity);
    }

    /// If an entry with matching key is found, returns that entry.
    /// Otherwise, nullptr is returned.
    pub unsafe fn lookup_2(this: *const Self, key: *const Key, hash: u32) -> *mut TemplateHashMapEntry<Key, Value>
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, Value>>,
    {
        let entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Value>>>::probe(this, key, hash);
        if (*entry).exists_2() { entry } else { std::ptr::null_mut::<TemplateHashMapEntry<Key, Value>>() }
    }

    pub unsafe fn lookup_or_insert_2<const N: u32>(
        this: *mut Self,
        key: *const Key,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<Key, Value>
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, Value>>
            + FillEmptyEntry<TemplateHashMapEntry<Key, Value>, Key, Value, N>,
        TemplateHashMapImplLookupOrInsertClosure<Key, Value, MatchFun, AllocationPolicy>: Call_2<Value>,
    {
        Self::lookup_or_insert_with_value_func::<
            TemplateHashMapImplLookupOrInsertClosure<Key, Value, MatchFun, AllocationPolicy>,
            N,
        >(
            this,
            key,
            hash,
            &TemplateHashMapImplLookupOrInsertClosure::<Key, Value, MatchFun, AllocationPolicy> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        )
    }

    /// If an entry with matching key is found, returns that entry.
    /// If no matching entry is found, a new entry is inserted with
    /// corresponding key, key hash, and value created by func.
    pub unsafe fn lookup_or_insert_with_value_func<Func: Copy, const N: u32>(
        this: *mut Self,
        key: *const Key,
        hash: u32,
        value_func: *const Func,
    ) -> *mut TemplateHashMapEntry<Key, Value>
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, Value>>
            + FillEmptyEntry<TemplateHashMapEntry<Key, Value>, Key, Value, N>,
        Func: Call_2<Value>,
    {
        Self::lookup_or_insert_with_key_func::<Func, N>(
            this,
            key,
            hash,
            &TemplateHashMapImplLookupOrInsertClosure_2::<Key, Value, MatchFun, AllocationPolicy, Func> {
                key,
                _of: std::marker::PhantomData,
            },
            value_func,
        )
    }

    /// Heterogeneous version of lookup_or_insert, which allows a
    /// different lookup key type than the hashmap's key type.
    /// The requirement is that MatchFun has an overload:
    ///
    ///   operator()(const LookupKey& lookup_key, const Key& entry_key)
    ///
    /// If an entry with matching key is found, returns that entry.
    /// If no matching entry is found, a new entry is inserted with
    /// a key created by key_func, key hash, and value created by
    /// value_func.
    pub unsafe fn lookup_or_insert_with_key_func<ValueFunc: Copy, const N: u32>(
        this: *mut Self,
        lookup_key: *const Key,
        hash: u32,
        key_func: *const TemplateHashMapImplLookupOrInsertClosure_2<Key, Value, MatchFun, AllocationPolicy, ValueFunc>,
        value_func: *const ValueFunc,
    ) -> *mut TemplateHashMapEntry<Key, Value>
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, Value>>
            + FillEmptyEntry<TemplateHashMapEntry<Key, Value>, Key, Value, N>,
        ValueFunc: Call_2<Value>,
    {
        // Find a matching entry.
        let entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Value>>>::probe(this, lookup_key, hash);
        if (*entry).exists_2() {
            return entry;
        }
        <Self as FillEmptyEntry<TemplateHashMapEntry<Key, Value>, Key, Value, N>>::fill_empty_entry(
            this,
            entry,
            &TemplateHashMapImplLookupOrInsertClosure_2::<Key, Value, MatchFun, AllocationPolicy, ValueFunc>::call(
                key_func,
            ),
            <ValueFunc as Call_2<Value>>::call(value_func),
            hash,
        )
    }
}

impl TemplateHashMapImplAstRawStringMapMatcher {
    /// Clones the given hashmap and creates a copy with the same entries.
    pub unsafe fn construct_ast_raw_string(this: *mut Self, original: *const Self, allocator: DefaultAllocationPolicy) {
        (*this).impl_ = TemplateHashMapImplImplAstRawStringMapMatcher::new(
            *TemplateHashMapImplImplAstRawStringMapMatcher::match_(&raw const (*original).impl_),
            allocator,
        );
        (*this).impl_.capacity = Self::capacity(original);
        (*this).impl_.occupancy = Self::occupancy_2(original);
        (*this).impl_.map = DefaultAllocationPolicy::allocate_array::<TemplateHashMapEntryAstRawString>(
            TemplateHashMapImplImplAstRawStringMapMatcher::allocator(&raw mut (*this).impl_),
            Self::capacity(this) as usize,
        );
        rt::memcpy(
            (*this).impl_.map as *mut rt::c_void,
            (*original).impl_.map as *const rt::c_void,
            Self::capacity(this) as usize * size_of::<TemplateHashMapEntryAstRawString>(),
        );
    }

    pub unsafe fn lookup_or_insert_with_key_func_ast_raw_string(
        this: *mut Self,
        lookup_key: *const *mut AstRawString,
        hash: u32,
        key_func: *const AstValueFactoryGetStringClosure_2,
        value_func: *const AstValueFactoryGetStringClosure,
    ) -> *mut TemplateHashMapEntryAstRawString {
        // Find a matching entry.
        let entry = Self::probe_ast_raw_string_map_matcher_2(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::fill_empty_entry::<{ TemplateHashMapEntryAstRawString::HASH_VALUE_MASK }>(
            this,
            entry,
            &AstValueFactoryGetStringClosure_2::call(key_func) as *const *mut AstRawString
                as *const *const AstRawString,
            AstValueFactoryGetStringClosure::call(value_func),
            hash,
        )
    }

    pub unsafe fn insert_new_ast_raw_string(
        this: *mut Self,
        key: *const *const AstRawString,
        hash: u32,
    ) -> *mut TemplateHashMapEntryAstRawString {
        let entry = Self::probe_ast_raw_string_map_matcher(this, key, hash);
        Self::fill_empty_entry::<{ TemplateHashMapEntryAstRawString::HASH_VALUE_MASK }>(
            this,
            entry,
            key,
            rt::zeroed!(NoHashMapValue),
            hash,
        )
    }

    pub unsafe fn probe_ast_raw_string_map_matcher(
        this: *const Self,
        key: *const *const AstRawString,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntryAstRawString {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImplImplAstRawStringMapMatcher::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash(),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn probe_ast_raw_string_map_matcher_2(
        this: *const Self,
        key: *const *mut AstRawString,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntryAstRawString {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImplImplAstRawStringMapMatcher::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash(),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn resize_ast_raw_string_map_matcher(this: *mut Self) {
        let old_map = (*this).impl_.map;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy_2(this);
        // Allocate larger map.
        Self::initialize_2(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists() {
                let mut new_entry =
                    Self::probe_ast_raw_string_map_matcher(this, &raw const (*entry).key, (*entry).hash());
                new_entry = Self::fill_empty_entry::<{ TemplateHashMapEntryAstRawString::HASH_VALUE_MASK }>(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    NoHashMapValue { _empty: 0 },
                    (*entry).hash(),
                );
                n -= 1;
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::delete_array::<TemplateHashMapEntryAstRawString>(
            TemplateHashMapImplImplAstRawStringMapMatcher::allocator(&raw mut (*this).impl_),
            old_map,
            old_capacity as usize,
        );
    }
}

impl<Key: Copy, T: Copy, MatchFun: Copy>
    TemplateHashMapImpl<
        Key,
        *mut T,
        MatchFun,
        ZoneAllocationPolicy,
        TemplateHashMapImplImpl<Key, *mut T, MatchFun, ZoneAllocationPolicy>,
    >
{
    pub unsafe fn construct(this: *mut Self, original: *const Self, allocator: ZoneAllocationPolicy) {
        (*this).impl_ = <TemplateHashMapImplImpl<Key, *mut T, MatchFun, ZoneAllocationPolicy>>::new(
            *<TemplateHashMapImplImpl<Key, *mut T, MatchFun, ZoneAllocationPolicy>>::match_(
                &raw const (*original).impl_,
            ),
            allocator,
        );
        (*this).impl_.capacity = Self::capacity_2(original);
        (*this).impl_.occupancy = Self::occupancy(original);
        (*this).impl_.map = ZoneAllocationPolicy::allocate_array::<TemplateHashMapEntry<Key, *mut T>>(
            <TemplateHashMapImplImpl<Key, *mut T, MatchFun, ZoneAllocationPolicy>>::allocator_mut(
                &raw mut (*this).impl_,
            ),
            Self::capacity_2(this) as usize,
        );
        rt::memcpy(
            (*this).impl_.map as *mut rt::c_void,
            (*original).impl_.map as *const rt::c_void,
            Self::capacity_2(this) as usize * size_of::<TemplateHashMapEntry<Key, *mut T>>(),
        );
    }

    pub unsafe fn resize_3(this: *mut Self)
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, *mut T>> + Resize,
    {
        let old_map = (*this).impl_.map;
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::initialize(this, Self::capacity_2(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry::<Key, *mut T>::exists(entry) {
                let mut new_entry = <Self as Probe<Key, TemplateHashMapEntry<Key, *mut T>>>::probe(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry::<Key, *mut T>::hash(entry),
                );
                new_entry = Self::fill_empty_entry_2(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry::<Key, *mut T>::hash(entry),
                );
                n -= 1;
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy {
    pub unsafe fn destroy_void(this: *mut Self) {
        if !(*this).impl_.map.is_null() {
            DefaultAllocationPolicy::delete_array::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>(
                TemplateHashMapImplImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy::allocator_mut(
                    &raw mut (*this).impl_,
                ),
                (*this).impl_.map,
                Self::capacity_2(this) as usize,
            );
        }
    }

    pub unsafe fn probe_void_ptr_hash_equality_then_key_matcher(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity_2(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists(map.add(i))
            && !(*TemplateHashMapImplImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy::match_(
                &raw const (*this).impl_,
            ))
            .call(
                hash,
                TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(map.add(i)),
                key,
                &raw const (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity_2(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn resize_void_ptr_hash_equality_then_key_matcher(this: *mut Self) {
        let old_map = (*this).impl_.map;
        let old_capacity = Self::capacity_2(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::initialize(this, Self::capacity_2(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists(entry) {
                let mut new_entry = Self::probe_void_ptr_hash_equality_then_key_matcher(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(entry),
                );
                new_entry = Self::fill_empty_entry_2(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(entry),
                );
                n -= 1;
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::delete_array::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>(
            TemplateHashMapImplImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy::allocator_mut(
                &raw mut (*this).impl_,
            ),
            old_map,
            old_capacity as usize,
        );
    }
}

impl<Key: Copy, T: Copy, MatchFun: Copy, AllocationPolicy: Copy, U: Copy>
    TemplateHashMapImpl<Key, *mut T, MatchFun, AllocationPolicy, U>
{
    pub unsafe fn lookup(this: *const Self, key: *const Key, hash: u32) -> *mut TemplateHashMapEntry<Key, *mut T>
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, *mut T>>,
    {
        let entry = <Self as Probe<Key, TemplateHashMapEntry<Key, *mut T>>>::probe(this, key, hash);
        if TemplateHashMapEntry::<Key, *mut T>::exists(entry) {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry<Key, *mut T>>()
        }
    }

    /// Removes the entry with matching key.
    /// It returns the value of the deleted entry
    /// or null if there is no value for such key.
    pub unsafe fn remove_key(this: *mut Self, key: *const Key, hash: u32) -> *mut T
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, *mut T>> + Remove<Key, T>,
    {
        // Lookup the entry for the key to remove.
        let p = <Self as Probe<Key, TemplateHashMapEntry<Key, *mut T>>>::probe(this, key, hash);
        if !TemplateHashMapEntry::<Key, *mut T>::exists(p) {
            // Key not found nothing to remove.
            return std::ptr::null_mut::<T>();
        }
        <Self as Remove<Key, T>>::remove(this, p)
    }
}

impl<MatchFun: Copy, AllocationPolicy: Copy, T: Copy>
    TemplateHashMapImpl<*mut rt::c_void, *mut rt::c_void, MatchFun, AllocationPolicy, T>
{
    pub unsafe fn lookup_or_insert(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>
    where
        Self: Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>
            + FillEmptyEntry<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>, *mut rt::c_void, *mut rt::c_void, 0>,
    {
        Self::lookup_or_insert_with_value_func_lookup_or_insert_closure::<0>(
            this,
            key,
            hash,
            &TemplateHashMapImplLookupOrInsertClosure::<*mut rt::c_void, *mut rt::c_void, MatchFun, AllocationPolicy> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        )
    }

    pub unsafe fn lookup_or_insert_with_value_func_lookup_or_insert_closure<const N: u32>(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
        value_func: *const TemplateHashMapImplLookupOrInsertClosure<
            *mut rt::c_void,
            *mut rt::c_void,
            MatchFun,
            AllocationPolicy,
        >,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>
    where
        Self: Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>
            + FillEmptyEntry<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>, *mut rt::c_void, *mut rt::c_void, N>,
    {
        Self::lookup_or_insert_with_key_func_void::<N>(
            this,
            key,
            hash,
            &TemplateHashMapImplLookupOrInsertClosure_2::<
                *mut rt::c_void,
                *mut rt::c_void,
                MatchFun,
                AllocationPolicy,
                TemplateHashMapImplLookupOrInsertClosure<*mut rt::c_void, *mut rt::c_void, MatchFun, AllocationPolicy>,
            > {
                key,
                _of: std::marker::PhantomData,
            },
            value_func,
        )
    }

    pub unsafe fn lookup_or_insert_with_key_func_void<const N: u32>(
        this: *mut Self,
        lookup_key: *const *mut rt::c_void,
        hash: u32,
        key_func: *const TemplateHashMapImplLookupOrInsertClosure_2<
            *mut rt::c_void,
            *mut rt::c_void,
            MatchFun,
            AllocationPolicy,
            TemplateHashMapImplLookupOrInsertClosure<*mut rt::c_void, *mut rt::c_void, MatchFun, AllocationPolicy>,
        >,
        value_func: *const TemplateHashMapImplLookupOrInsertClosure<
            *mut rt::c_void,
            *mut rt::c_void,
            MatchFun,
            AllocationPolicy,
        >,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>
    where
        Self: Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>
            + FillEmptyEntry<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>, *mut rt::c_void, *mut rt::c_void, N>,
    {
        // Find a matching entry.
        let entry = <Self as Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>>::probe(
            this, lookup_key, hash,
        );
        if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists(entry) {
            return entry;
        }
        <Self as FillEmptyEntry<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>, *mut rt::c_void, *mut rt::c_void, N>>::fill_empty_entry(this, entry, &TemplateHashMapImplLookupOrInsertClosure_2::<*mut rt::c_void, *mut rt::c_void, MatchFun, AllocationPolicy, TemplateHashMapImplLookupOrInsertClosure<*mut rt::c_void, *mut rt::c_void, MatchFun, AllocationPolicy>>::call(key_func), TemplateHashMapImplLookupOrInsertClosure::<*mut rt::c_void, *mut rt::c_void, MatchFun, AllocationPolicy>::call(value_func), hash)
    }

    pub unsafe fn next(
        this: *const Self,
        mut entry: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>
    where
        Self: MapEnd<*mut rt::c_void, *mut rt::c_void>,
    {
        let end = <Self as MapEnd<*mut rt::c_void, *mut rt::c_void>>::map_end(this)
            as *const TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>;
        entry = entry.add(1);
        while (entry as *const TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>) < end {
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists(entry) {
                return entry;
            }
            entry = entry.add(1);
        }
        std::ptr::null_mut::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>()
    }
}

impl TemplateHashMapImplLookupOrInsertClosureU32 {
    #[inline]
    pub unsafe fn call_usize(this: *const Self) -> u32 { 0 }
}

impl TemplateHashMapImplLookupOrInsertClosureI32 {
    #[inline]
    pub unsafe fn call_name(this: *const Self) -> i32 { 0 }
}

impl TemplateHashMapImplLookupOrInsertClosureDependencyGroup {
    #[inline]
    pub unsafe fn call_map(this: *const Self) -> FlagsFooEnum { FlagsFooEnum::new() }
}

impl<MatchFun: Copy, AllocationPolicy: Copy>
    TemplateHashMapImplLookupOrInsertClosure<*mut rt::c_void, *mut rt::c_void, MatchFun, AllocationPolicy>
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

pub type TemplateHashMapImplLookupOrInsertClosureU32 =
    TemplateHashMapImplLookupOrInsertClosure<usize, u32, KeyEqualityMatcher<isize>, DefaultAllocationPolicy>;

pub type TemplateHashMapImplLookupOrInsertClosureVoidDefaultAllocationPolicyVoidPtrKeyEqualityMatcher =
    TemplateHashMapImplLookupOrInsertClosure<
        *mut rt::c_void,
        *mut rt::c_void,
        KeyEqualityMatcher<*mut rt::c_void>,
        DefaultAllocationPolicy,
    >;

pub type TemplateHashMapImplLookupOrInsertClosureVoidZoneAllocationPolicyVoidPtrKeyEqualityMatcher =
    TemplateHashMapImplLookupOrInsertClosure<
        *mut rt::c_void,
        *mut rt::c_void,
        KeyEqualityMatcher<*mut rt::c_void>,
        ZoneAllocationPolicy,
    >;

pub type TemplateHashMapImplLookupOrInsertClosureI32 =
    TemplateHashMapImplLookupOrInsertClosure<Handle<Name>, i32, NameComparator, ZoneAllocationPolicy>;

pub type TemplateHashMapImplLookupOrInsertClosureDependencyGroup = TemplateHashMapImplLookupOrInsertClosure<
    Handle<UnionPropertyCell>,
    FlagsFooEnum,
    HandleValueEqual,
    ZoneAllocationPolicy,
>;

pub type TemplateHashMapImplLookupOrInsertClosureVoidZoneAllocationPolicyVoidPtrHashEqualityThenKeyMatcher =
    TemplateHashMapImplLookupOrInsertClosure<
        *mut rt::c_void,
        *mut rt::c_void,
        HashEqualityThenKeyMatcher<*mut rt::c_void>,
        ZoneAllocationPolicy,
    >;

pub type TemplateHashMapImplLookupOrInsertClosureVoidDefaultAllocationPolicyVoidPtrHashEqualityThenKeyMatcher =
    TemplateHashMapImplLookupOrInsertClosure<
        *mut rt::c_void,
        *mut rt::c_void,
        HashEqualityThenKeyMatcher<*mut rt::c_void>,
        DefaultAllocationPolicy,
    >;

impl Call_2<u32> for TemplateHashMapImplLookupOrInsertClosureU32 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> u32 { TemplateHashMapImplLookupOrInsertClosureU32::call_usize(this) }
}

impl Call_2<i32> for TemplateHashMapImplLookupOrInsertClosureI32 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> i32 { TemplateHashMapImplLookupOrInsertClosureI32::call_name(this) }
}

impl Call_2<FlagsFooEnum> for TemplateHashMapImplLookupOrInsertClosureDependencyGroup {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> FlagsFooEnum {
        TemplateHashMapImplLookupOrInsertClosureDependencyGroup::call_map(this)
    }
}

impl TemplateHashMapImplObject {
    pub unsafe fn lookup_or_insert_with_value_func_add_closure(
        this: *mut Self,
        key: *const Tagged<SharedFunctionInfo>,
        hash: u32,
        value_func: *const SharedToCounterMapAddClosure,
    ) -> *mut TemplateHashMapEntrySharedFunctionInfo {
        Self::lookup_or_insert_with_key_func_shared_function_info(
            this,
            key,
            hash,
            &TemplateHashMapImplLookupOrInsertClosureSharedFunctionInfo { key, _of: std::marker::PhantomData },
            value_func,
        )
    }

    pub unsafe fn lookup_or_insert_with_key_func_shared_function_info(
        this: *mut Self,
        lookup_key: *const Tagged<SharedFunctionInfo>,
        hash: u32,
        key_func: *const TemplateHashMapImplLookupOrInsertClosureSharedFunctionInfo,
        value_func: *const SharedToCounterMapAddClosure,
    ) -> *mut TemplateHashMapEntrySharedFunctionInfo {
        // Find a matching entry.
        let entry = Self::probe_object(this, lookup_key, hash);
        if (*entry).exists_2() {
            return entry;
        }
        Self::fill_empty_entry::<{ HASH_VALUE_MASK }>(
            this,
            entry,
            &TemplateHashMapImplLookupOrInsertClosureSharedFunctionInfo::call(key_func),
            SharedToCounterMapAddClosure::call(value_func) as u32,
            hash,
        )
    }

    pub unsafe fn probe_object(
        this: *const Self,
        key: *const Tagged<SharedFunctionInfo>,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntrySharedFunctionInfo {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists_2()
            && !(*TemplateHashMapImplImplObject::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash_2(),
                TaggedObject::from_tagged_impl((*key).base.base),
                TaggedObject::from_tagged_impl((*map.add(i)).key.base.base),
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, AllocationPolicy: Copy, Func: Copy>
    TemplateHashMapImplLookupOrInsertClosure_2<Key, Value, MatchFun, AllocationPolicy, Func>
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> Key { *(*this).key }
}

pub type TemplateHashMapImplLookupOrInsertClosureName = TemplateHashMapImplLookupOrInsertClosure_2<
    Handle<Name>,
    i32,
    NameComparator,
    ZoneAllocationPolicy,
    TemplateHashMapImplLookupOrInsertClosureI32,
>;

pub type TemplateHashMapImplLookupOrInsertClosureMap = TemplateHashMapImplLookupOrInsertClosure_2<
    Handle<UnionPropertyCell>,
    FlagsFooEnum,
    HandleValueEqual,
    ZoneAllocationPolicy,
    TemplateHashMapImplLookupOrInsertClosureDependencyGroup,
>;

pub type TemplateHashMapImplLookupOrInsertClosureSharedFunctionInfo = TemplateHashMapImplLookupOrInsertClosure_2<
    Tagged<SharedFunctionInfo>,
    u32,
    KeyEqualityMatcher<TaggedObject>,
    DefaultAllocationPolicy,
    SharedToCounterMapAddClosure,
>;

pub type TemplateHashMapImplLookupOrInsertClosureLiteral = TemplateHashMapImplLookupOrInsertClosure_2<
    *mut Literal,
    i32,
    HashEqualityThenKeyMatcher<*mut Literal>,
    ZoneAllocationPolicy,
    CalculateEmitStoreClosure,
>;

pub type TemplateHashMapImplLookupOrInsertClosureVoidVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy =
    TemplateHashMapImplLookupOrInsertClosure_2<
        *mut rt::c_void,
        *mut rt::c_void,
        HashEqualityThenKeyMatcher<*mut rt::c_void>,
        DefaultAllocationPolicy,
        TemplateHashMapImplLookupOrInsertClosureVoidDefaultAllocationPolicyVoidPtrHashEqualityThenKeyMatcher,
    >;

pub type TemplateHashMapImplLookupOrInsertClosureVoidVoidPtrKeyEqualityMatcherDefaultAllocationPolicy =
    TemplateHashMapImplLookupOrInsertClosure_2<
        *mut rt::c_void,
        *mut rt::c_void,
        KeyEqualityMatcher<*mut rt::c_void>,
        DefaultAllocationPolicy,
        TemplateHashMapImplLookupOrInsertClosureVoidDefaultAllocationPolicyVoidPtrKeyEqualityMatcher,
    >;

pub type TemplateHashMapImplLookupOrInsertClosureVoidVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy =
    TemplateHashMapImplLookupOrInsertClosure_2<
        *mut rt::c_void,
        *mut rt::c_void,
        HashEqualityThenKeyMatcher<*mut rt::c_void>,
        ZoneAllocationPolicy,
        TemplateHashMapImplLookupOrInsertClosureVoidZoneAllocationPolicyVoidPtrHashEqualityThenKeyMatcher,
    >;

pub type TemplateHashMapImplLookupOrInsertClosureVoidVoidPtrKeyEqualityMatcherZoneAllocationPolicy =
    TemplateHashMapImplLookupOrInsertClosure_2<
        *mut rt::c_void,
        *mut rt::c_void,
        KeyEqualityMatcher<*mut rt::c_void>,
        ZoneAllocationPolicy,
        TemplateHashMapImplLookupOrInsertClosureVoidZoneAllocationPolicyVoidPtrKeyEqualityMatcher,
    >;

pub type TemplateHashMapImplLookupOrInsertClosureIsize = TemplateHashMapImplLookupOrInsertClosure_2<
    isize,
    u32,
    KeyEqualityMatcher<isize>,
    ZoneAllocationPolicy,
    ConstantArrayBuilderInsertClosure_2,
>;

pub type TemplateHashMapImplLookupOrInsertClosureIsize_2 = TemplateHashMapImplLookupOrInsertClosure_2<
    isize,
    u32,
    KeyEqualityMatcher<isize>,
    ZoneAllocationPolicy,
    ConstantArrayBuilderInsertClosure_3,
>;

pub type TemplateHashMapImplLookupOrInsertClosureIsize_3 = TemplateHashMapImplLookupOrInsertClosure_2<
    isize,
    u32,
    KeyEqualityMatcher<isize>,
    ZoneAllocationPolicy,
    ConstantArrayBuilderInsertClosure,
>;

pub type TemplateHashMapImplLookupOrInsertClosureIsize_4 = TemplateHashMapImplLookupOrInsertClosure_2<
    isize,
    u32,
    KeyEqualityMatcher<isize>,
    ZoneAllocationPolicy,
    ConstantArrayBuilderInsertClosure_4,
>;

pub type TemplateHashMapImplLookupOrInsertClosureUsize = TemplateHashMapImplLookupOrInsertClosure_2<
    usize,
    u32,
    KeyEqualityMatcher<isize>,
    DefaultAllocationPolicy,
    TemplateHashMapImplLookupOrInsertClosureU32,
>;

impl<Key: Copy, T: Copy, MatchFun: Copy, AllocationPolicy: Copy, U: Copy>
    TemplateHashMapImpl<
        Key,
        *mut T,
        MatchFun,
        AllocationPolicy,
        TemplateHashMapImplImpl<Key, *mut T, MatchFun, AllocationPolicy, U>,
    >
{
    pub unsafe fn insert_new(this: *mut Self, key: *const Key, hash: u32) -> *mut TemplateHashMapEntry<Key, *mut T>
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, *mut T>> + Resize,
    {
        let entry = <Self as Probe<Key, TemplateHashMapEntry<Key, *mut T>>>::probe(this, key, hash);
        Self::fill_empty_entry_2(this, entry, key, std::ptr::null_mut::<T>(), hash)
    }

    pub unsafe fn remove(this: *mut Self, mut p: *mut TemplateHashMapEntry<Key, *mut T>) -> *mut T {
        let value = (*p).value;
        // To remove an entry we need to ensure that it does not create an empty
        // entry that will cause the search for another entry to stop too soon. If all
        // the entries between the entry to remove and the next empty slot have their
        // initial position inside this interval, clearing the entry to remove will
        // not break the search. If, while searching for the next empty entry, an
        // entry is encountered which does not have its initial position between the
        // entry to remove and the position looked at, then this entry can be moved to
        // the place of the entry to remove without breaking the search for it. The
        // entry made vacant by this move is now the entry to remove and the process
        // starts over.
        // Algorithm from http://en.wikipedia.org/wiki/Open_addressing.

        // This guarantees loop termination as there is at least one empty entry so
        // eventually the removed entry will have an empty entry after it.
        // p is the candidate entry to clear. q is used to scan forwards.
        let mut q = p; // Start at the entry to remove.
        loop {
            // Move q to the next entry.
            q = q.add(1);
            if q == Self::map_end(this) {
                q = (*this).impl_.map;
            }
            // All entries between p and q have their initial position between p and q
            // and the entry p can be cleared without breaking the search for these
            // entries.
            if !TemplateHashMapEntry::<Key, *mut T>::exists(q) {
                break;
            }
            // Find the initial position for the entry at position q.
            let r = (*this).impl_.map.offset(
                (TemplateHashMapEntry::<Key, *mut T>::hash(q) & Self::capacity_2(this).wrapping_sub(1)) as isize,
            );
            // If the entry at position q has its initial position outside the range
            // between p and q it can be moved forward to position p and will still be
            // found. There is now a new candidate entry for clearing.
            if (q > p && (r <= p || r > q)) || (q < p && (r <= p && r > q)) {
                TemplateHashMapEntry::<Key, *mut T>::assign(p, q);
                p = q;
            }
        }
        // Clear the entry which is allowed to en emptied.
        TemplateHashMapEntry::<Key, *mut T>::clear(p);
        (*this).impl_.occupancy = (*this).impl_.occupancy.wrapping_sub(1);
        value
    }
}

pub trait Remove<Key, T>: Sized {
    unsafe fn remove(this: *mut Self, p: *mut TemplateHashMapEntry<Key, *mut T>) -> *mut T;
}

impl<Key: Copy, T: Copy, MatchFun: Copy, AllocationPolicy: Copy, U: Copy> Remove<Key, T>
    for TemplateHashMapImpl<
        Key,
        *mut T,
        MatchFun,
        AllocationPolicy,
        TemplateHashMapImplImpl<Key, *mut T, MatchFun, AllocationPolicy, U>,
    >
{
    #[inline(always)]
    unsafe fn remove(this: *mut Self, p: *mut TemplateHashMapEntry<Key, *mut T>) -> *mut T {
        TemplateHashMapImpl::<
            Key,
            *mut T,
            MatchFun,
            AllocationPolicy,
            TemplateHashMapImplImpl<Key, *mut T, MatchFun, AllocationPolicy, U>,
        >::remove(this, p)
    }
}

impl Remove<*mut rt::c_void, rt::c_void> for TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy {
    #[inline(always)]
    unsafe fn remove(
        this: *mut Self,
        p: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
    ) -> *mut rt::c_void {
        TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::remove_void(this, p)
    }
}

pub trait Next<Key, Value>: Sized {
    unsafe fn next(
        this: *const Self,
        entry: *mut TemplateHashMapEntry<Key, Value>,
    ) -> *mut TemplateHashMapEntry<Key, Value>;
}

impl TemplateHashMapImplHandleValueEqual {
    pub unsafe fn next_map(this: *const Self, mut entry: *mut TemplateHashMapEntryMap) -> *mut TemplateHashMapEntryMap {
        let end = Self::map_end(this) as *const TemplateHashMapEntryMap;
        entry = entry.add(1);
        while (entry as *const TemplateHashMapEntryMap) < end {
            if (*entry).exists_2() {
                return entry;
            }
            entry = entry.add(1);
        }
        std::ptr::null_mut::<TemplateHashMapEntryMap>()
    }

    pub unsafe fn probe_handle_value_equal(
        this: *const Self,
        key: *const Handle<UnionPropertyCell>,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntryMap {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity_2(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists_2()
            && !(*TemplateHashMapImplImplHandleValueEqual::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash_2(),
                DirectHandle::<UnionPropertyCell>::from_handle(*key),
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity_2(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl Next<Handle<UnionPropertyCell>, FlagsFooEnum> for TemplateHashMapImplHandleValueEqual {
    #[inline(always)]
    unsafe fn next(this: *const Self, entry: *mut TemplateHashMapEntryMap) -> *mut TemplateHashMapEntryMap {
        TemplateHashMapImplHandleValueEqual::next_map(this, entry)
    }
}

impl<MatchFun: Copy, AllocationPolicy: Copy, T: Copy> Next<*mut rt::c_void, *mut rt::c_void>
    for TemplateHashMapImpl<*mut rt::c_void, *mut rt::c_void, MatchFun, AllocationPolicy, T>
where
    Self: MapEnd<*mut rt::c_void, *mut rt::c_void>,
{
    #[inline(always)]
    unsafe fn next(
        this: *const Self,
        entry: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        TemplateHashMapImpl::<*mut rt::c_void, *mut rt::c_void, MatchFun, AllocationPolicy, T>::next(this, entry)
    }
}

pub trait Probe<Key, T>: Sized {
    unsafe fn probe(this: *const Self, key: *const Key, hash: u32) -> *mut T;
}

impl TemplateHashMapImplIsizeIsize {
    pub unsafe fn probe_isize(
        this: *const Self,
        key: *const isize,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity_2(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists_2()
            && !(*TemplateHashMapImplImplIsizeIsize::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash_2(),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity_2(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImplIsizeUsize {
    pub unsafe fn probe_isize(
        this: *const Self,
        key: *const usize,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<usize, u32> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists_2()
            && !(*TemplateHashMapImplImplIsizeUsize::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash_2(),
                *key as isize,
                (*map.add(i)).key as isize,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImplAddressMatcher {
    pub unsafe fn probe_address_matcher(
        this: *const Self,
        key: *const usize,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<usize, *mut ObjectData> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity_2(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while TemplateHashMapEntry::<usize, *mut ObjectData>::exists(map.add(i))
            && !(*TemplateHashMapImplImplAddressMatcher::match_(&raw const (*this).impl_)).call(
                hash,
                TemplateHashMapEntry::<usize, *mut ObjectData>::hash(map.add(i)),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity_2(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImplNameComparator {
    pub unsafe fn probe_name_comparator(
        this: *const Self,
        key: *const Handle<Name>,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntryName {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity_3(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists_2()
            && !(*TemplateHashMapImplImplNameComparator::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash_2(),
                DirectHandle::<Name>::from_handle(*key),
                DirectHandle::<Name>::from_handle((*map.add(i)).key),
            )
        {
            i = i.wrapping_add(1) & Self::capacity_3(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImplLiteral {
    pub unsafe fn probe_literal(
        this: *const Self,
        key: *const *mut Literal,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut Literal, i32> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity_3(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists_2()
            && !(*TemplateHashMapImplImplLiteral::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash_2(),
                key,
                &raw const (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity_3(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy {
    pub unsafe fn probe_void_ptr_hash_equality_then_key_matcher(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity_3(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists(map.add(i))
            && !(*TemplateHashMapImplImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy::match_(
                &raw const (*this).impl_,
            ))
            .call(
                hash,
                TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(map.add(i)),
                key,
                &raw const (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity_3(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn resize_void_ptr_hash_equality_then_key_matcher(this: *mut Self) {
        let old_map = (*this).impl_.map;
        let mut n = Self::occupancy_3(this);
        // Allocate larger map.
        Self::initialize_3(this, Self::capacity_3(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists(entry) {
                let mut new_entry = Self::probe_void_ptr_hash_equality_then_key_matcher(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(entry),
                );
                new_entry = Self::fill_empty_entry_3(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(entry),
                );
                n -= 1;
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl Probe<*const AstRawString, TemplateHashMapEntryAstRawString> for TemplateHashMapImplAstRawStringMapMatcher {
    #[inline(always)]
    unsafe fn probe(
        this: *const Self,
        key: *const *const AstRawString,
        hash: u32,
    ) -> *mut TemplateHashMapEntryAstRawString {
        TemplateHashMapImplAstRawStringMapMatcher::probe_ast_raw_string_map_matcher(this, key, hash)
    }
}

impl Probe<isize, TemplateHashMapEntry<isize, u32>> for TemplateHashMapImplIsizeIsize {
    #[inline(always)]
    unsafe fn probe(this: *const Self, key: *const isize, hash: u32) -> *mut TemplateHashMapEntry<isize, u32> {
        TemplateHashMapImplIsizeIsize::probe_isize(this, key, hash)
    }
}

impl Probe<usize, TemplateHashMapEntry<usize, u32>> for TemplateHashMapImplIsizeUsize {
    #[inline(always)]
    unsafe fn probe(this: *const Self, key: *const usize, hash: u32) -> *mut TemplateHashMapEntry<usize, u32> {
        TemplateHashMapImplIsizeUsize::probe_isize(this, key, hash)
    }
}

impl Probe<usize, TemplateHashMapEntry<usize, *mut ObjectData>> for TemplateHashMapImplAddressMatcher {
    #[inline(always)]
    unsafe fn probe(
        this: *const Self,
        key: *const usize,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<usize, *mut ObjectData> {
        TemplateHashMapImplAddressMatcher::probe_address_matcher(this, key, hash)
    }
}

impl Probe<Handle<Name>, TemplateHashMapEntryName> for TemplateHashMapImplNameComparator {
    #[inline(always)]
    unsafe fn probe(this: *const Self, key: *const Handle<Name>, hash: u32) -> *mut TemplateHashMapEntryName {
        TemplateHashMapImplNameComparator::probe_name_comparator(this, key, hash)
    }
}

impl Probe<Handle<UnionPropertyCell>, TemplateHashMapEntryMap> for TemplateHashMapImplHandleValueEqual {
    #[inline(always)]
    unsafe fn probe(
        this: *const Self,
        key: *const Handle<UnionPropertyCell>,
        hash: u32,
    ) -> *mut TemplateHashMapEntryMap {
        TemplateHashMapImplHandleValueEqual::probe_handle_value_equal(this, key, hash)
    }
}

impl Probe<*mut Literal, TemplateHashMapEntry<*mut Literal, i32>> for TemplateHashMapImplLiteral {
    #[inline(always)]
    unsafe fn probe(
        this: *const Self,
        key: *const *mut Literal,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut Literal, i32> {
        TemplateHashMapImplLiteral::probe_literal(this, key, hash)
    }
}

impl Probe<Tagged<SharedFunctionInfo>, TemplateHashMapEntrySharedFunctionInfo> for TemplateHashMapImplObject {
    #[inline(always)]
    unsafe fn probe(
        this: *const Self,
        key: *const Tagged<SharedFunctionInfo>,
        hash: u32,
    ) -> *mut TemplateHashMapEntrySharedFunctionInfo {
        TemplateHashMapImplObject::probe_object(this, key, hash)
    }
}

impl Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>
    for TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy
{
    #[inline(always)]
    unsafe fn probe(
        this: *const Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy::probe_void_ptr_hash_equality_then_key_matcher(this, key, hash)
    }
}

impl Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>
    for TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy
{
    #[inline(always)]
    unsafe fn probe(
        this: *const Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy::probe_void_ptr_hash_equality_then_key_matcher(this, key, hash)
    }
}

impl Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>
    for TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy
{
    #[inline(always)]
    unsafe fn probe(
        this: *const Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::probe_void_ptr_key_equality_matcher(
            this, key, hash,
        )
    }
}

impl Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>
    for TemplateHashMapImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy
{
    #[inline(always)]
    unsafe fn probe(
        this: *const Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        TemplateHashMapImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy::probe_void_ptr_key_equality_matcher(
            this, key, hash,
        )
    }
}

pub trait FillEmptyEntry<T, Key, Value, const N: u32>: Sized {
    unsafe fn fill_empty_entry(this: *mut Self, entry: *mut T, key: *const Key, value: Value, hash: u32) -> *mut T;
}

impl<T: Copy, Key: Copy, Value: Copy, MatchFun: Copy, const N: u32> FillEmptyEntry<T, Key, Value, N>
    for TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        DefaultAllocationPolicy,
        TemplateHashMapImplImplDefaultAllocationPolicy<Key, Value, MatchFun, T>,
    >
where
    T: hashmap_entry::New<Key, Value>,
    Self: Resize_2 + Probe<Key, T>,
{
    #[inline(always)]
    unsafe fn fill_empty_entry(this: *mut Self, entry: *mut T, key: *const Key, value: Value, hash: u32) -> *mut T {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            DefaultAllocationPolicy,
            TemplateHashMapImplImplDefaultAllocationPolicy<Key, Value, MatchFun, T>,
        >::fill_empty_entry::<N>(this, entry, key, value, hash)
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, AllocationPolicy: Copy, T: Copy>
    FillEmptyEntry<TemplateHashMapEntry<Key, Value>, Key, Value, 0>
    for TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        AllocationPolicy,
        TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T>,
    >
where
    Self: Resize + Probe<Key, TemplateHashMapEntry<Key, Value>>,
{
    #[inline(always)]
    unsafe fn fill_empty_entry(
        this: *mut Self,
        entry: *mut TemplateHashMapEntry<Key, Value>,
        key: *const Key,
        value: Value,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<Key, Value> {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            AllocationPolicy,
            TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T>,
        >::fill_empty_entry_2(this, entry, key, value, hash)
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy> FillEmptyEntry<TemplateHashMapEntry<Key, Value>, Key, Value, 0>
    for TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        ZoneAllocationPolicy,
        TemplateHashMapImplImplZoneAllocationPolicy<Key, Value, MatchFun>,
    >
where
    Self: Resize_3 + Probe<Key, TemplateHashMapEntry<Key, Value>>,
{
    #[inline(always)]
    unsafe fn fill_empty_entry(
        this: *mut Self,
        entry: *mut TemplateHashMapEntry<Key, Value>,
        key: *const Key,
        value: Value,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<Key, Value> {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            ZoneAllocationPolicy,
            TemplateHashMapImplImplZoneAllocationPolicy<Key, Value, MatchFun>,
        >::fill_empty_entry_3(this, entry, key, value, hash)
    }
}

pub trait Initialize: Sized {
    unsafe fn initialize(this: *mut Self, capacity: u32);
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, T: Copy> Initialize
    for TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        DefaultAllocationPolicy,
        TemplateHashMapImplImplDefaultAllocationPolicy<Key, Value, MatchFun, T>,
    >
{
    #[inline(always)]
    unsafe fn initialize(this: *mut Self, capacity: u32) {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            DefaultAllocationPolicy,
            TemplateHashMapImplImplDefaultAllocationPolicy<Key, Value, MatchFun, T>,
        >::initialize_2(this, capacity)
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, AllocationPolicy: Copy, T: Copy> Initialize
    for TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        AllocationPolicy,
        TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T>,
    >
where
    AllocationPolicy: AllocateArray<TemplateHashMapEntry<Key, Value>>,
{
    #[inline(always)]
    unsafe fn initialize(this: *mut Self, capacity: u32) {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            AllocationPolicy,
            TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T>,
        >::initialize(this, capacity)
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy> Initialize
    for TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        ZoneAllocationPolicy,
        TemplateHashMapImplImplZoneAllocationPolicy<Key, Value, MatchFun>,
    >
{
    #[inline(always)]
    unsafe fn initialize(this: *mut Self, capacity: u32) {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            ZoneAllocationPolicy,
            TemplateHashMapImplImplZoneAllocationPolicy<Key, Value, MatchFun>,
        >::initialize_3(this, capacity)
    }
}

pub trait Resize_2: Sized {
    unsafe fn resize(this: *mut Self);
}

pub trait Resize: Sized {
    unsafe fn resize(this: *mut Self);
}

impl<Key: Copy, T: Copy>
    TemplateHashMapImpl<
        Key,
        u32,
        KeyEqualityMatcher<T>,
        DefaultAllocationPolicy,
        TemplateHashMapImplImplDefaultAllocationPolicy<Key, u32, KeyEqualityMatcher<T>, TemplateHashMapEntry<Key, u32>>,
    >
{
    pub unsafe fn resize_2(this: *mut Self)
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, u32>>,
    {
        let old_map = (*this).impl_.map;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy_2(this);
        // Allocate larger map.
        Self::initialize_2(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists_2() {
                let mut new_entry = <Self as Probe<Key, TemplateHashMapEntry<Key, u32>>>::probe(
                    this,
                    &raw const (*entry).key,
                    (*entry).hash_2(),
                );
                new_entry = Self::fill_empty_entry::<{ HASH_VALUE_MASK }>(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    (*entry).hash_2(),
                );
                n -= 1;
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::delete_array::<TemplateHashMapEntry<Key, u32>>(
            TemplateHashMapImplImplDefaultAllocationPolicy::<
                Key,
                u32,
                KeyEqualityMatcher<T>,
                TemplateHashMapEntry<Key, u32>,
            >::allocator(&raw mut (*this).impl_),
            old_map,
            old_capacity as usize,
        );
    }
}

impl<Key: Copy, MatchFun: Copy>
    TemplateHashMapImpl<
        Key,
        i32,
        MatchFun,
        ZoneAllocationPolicy,
        TemplateHashMapImplImplZoneAllocationPolicy<Key, i32, MatchFun>,
    >
{
    pub unsafe fn resize_4(this: *mut Self)
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, i32>>,
    {
        let old_map = (*this).impl_.map;
        let mut n = Self::occupancy_3(this);
        // Allocate larger map.
        Self::initialize_3(this, Self::capacity_3(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists_2() {
                let mut new_entry = <Self as Probe<Key, TemplateHashMapEntry<Key, i32>>>::probe(
                    this,
                    &raw const (*entry).key,
                    (*entry).hash_2(),
                );
                new_entry = Self::fill_empty_entry_3(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    (*entry).hash_2(),
                );
                n -= 1;
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

pub trait Resize_3: Sized {
    unsafe fn resize(this: *mut Self);
}

impl Resize_2 for TemplateHashMapImplAstRawStringMapMatcher {
    #[inline(always)]
    unsafe fn resize(this: *mut Self) {
        TemplateHashMapImplAstRawStringMapMatcher::resize_ast_raw_string_map_matcher(this)
    }
}

impl Resize for TemplateHashMapImplIsizeIsize {
    #[inline(always)]
    unsafe fn resize(this: *mut Self) { TemplateHashMapImplIsizeIsize::resize(this) }
}

impl Resize for TemplateHashMapImplHandleValueEqual {
    #[inline(always)]
    unsafe fn resize(this: *mut Self) { TemplateHashMapImplHandleValueEqual::resize(this) }
}

impl<Key: Copy, T: Copy> Resize_2
    for TemplateHashMapImpl<
        Key,
        u32,
        KeyEqualityMatcher<T>,
        DefaultAllocationPolicy,
        TemplateHashMapImplImplDefaultAllocationPolicy<Key, u32, KeyEqualityMatcher<T>, TemplateHashMapEntry<Key, u32>>,
    >
where
    Self: Probe<Key, TemplateHashMapEntry<Key, u32>>,
{
    #[inline(always)]
    unsafe fn resize(this: *mut Self) {
        TemplateHashMapImpl::<
            Key,
            u32,
            KeyEqualityMatcher<T>,
            DefaultAllocationPolicy,
            TemplateHashMapImplImplDefaultAllocationPolicy<
                Key,
                u32,
                KeyEqualityMatcher<T>,
                TemplateHashMapEntry<Key, u32>,
            >,
        >::resize_2(this)
    }
}

impl Resize for TemplateHashMapImplAddressMatcher {
    #[inline(always)]
    unsafe fn resize(this: *mut Self) { TemplateHashMapImplAddressMatcher::resize_3(this) }
}

impl Resize for TemplateHashMapImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy {
    #[inline(always)]
    unsafe fn resize(this: *mut Self) {
        TemplateHashMapImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy::resize_3(this)
    }
}

impl<Key: Copy, MatchFun: Copy> Resize_3
    for TemplateHashMapImpl<
        Key,
        i32,
        MatchFun,
        ZoneAllocationPolicy,
        TemplateHashMapImplImplZoneAllocationPolicy<Key, i32, MatchFun>,
    >
where
    Self: Probe<Key, TemplateHashMapEntry<Key, i32>>,
{
    #[inline(always)]
    unsafe fn resize(this: *mut Self) {
        TemplateHashMapImpl::<
            Key,
            i32,
            MatchFun,
            ZoneAllocationPolicy,
            TemplateHashMapImplImplZoneAllocationPolicy<Key, i32, MatchFun>,
        >::resize_4(this)
    }
}

impl Resize for TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy {
    #[inline(always)]
    unsafe fn resize(this: *mut Self) {
        TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy::resize_void_ptr_hash_equality_then_key_matcher(this)
    }
}

impl Resize_3 for TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy {
    #[inline(always)]
    unsafe fn resize(this: *mut Self) {
        TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy::resize_void_ptr_hash_equality_then_key_matcher(this)
    }
}

impl Resize_2 for TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy {
    #[inline(always)]
    unsafe fn resize(this: *mut Self) {
        TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::resize_void_ptr_key_equality_matcher(this)
    }
}

/// Match function which compares hashes before executing a (potentially
/// expensive) key comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEqualityThenKeyMatcher<Key> {
    pub match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
    pub _of: std::marker::PhantomData<Key>,
}

impl<T: Copy> HashEqualityThenKeyMatcher<*mut T> {
    #[inline]
    pub unsafe fn new(match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>) -> Self {
        Self { match_, _of: std::marker::PhantomData }
    }
}

impl HashEqualityThenKeyMatcher<*mut Literal> {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: *const *mut Literal, key2: *const *mut Literal) -> bool {
        hash1 == hash2 && rt::known(self.match_)(*key1 as *mut rt::c_void, *key2 as *mut rt::c_void)
    }
}

impl HashEqualityThenKeyMatcher<*mut rt::c_void> {
    #[inline]
    pub unsafe fn call(
        self,
        hash1: u32,
        hash2: u32,
        key1: *const *mut rt::c_void,
        key2: *const *mut rt::c_void,
    ) -> bool {
        hash1 == hash2 && rt::known(self.match_)(*key1, *key2)
    }
}

/// Hashmap<void*, void*> which takes a custom key comparison function pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomMatcherTemplateHashMapImpl<
    AllocationPolicy,
    T = TemplateHashMapImplImpl<
        *mut rt::c_void,
        *mut rt::c_void,
        HashEqualityThenKeyMatcher<*mut rt::c_void>,
        AllocationPolicy,
        HashEqualityThenKeyMatcher<*mut rt::c_void>,
    >,
> {
    pub base: TemplateHashMapImpl<
        *mut rt::c_void,
        *mut rt::c_void,
        HashEqualityThenKeyMatcher<*mut rt::c_void>,
        AllocationPolicy,
        T,
    >,
    pub _of: std::marker::PhantomData<AllocationPolicy>,
}

impl CustomMatcherTemplateHashMapImpl<DefaultAllocationPolicy> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy::destroy_void(
            this as *mut TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherDefaultAllocationPolicy,
        );
    }
}

impl<AllocationPolicy: Copy, T: Copy> CustomMatcherTemplateHashMapImpl<AllocationPolicy, T> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
        capacity: u32,
        allocator: AllocationPolicy,
    ) where
        T: New<HashEqualityThenKeyMatcher<*mut rt::c_void>, AllocationPolicy>,
        TemplateHashMapImpl<
            *mut rt::c_void,
            *mut rt::c_void,
            HashEqualityThenKeyMatcher<*mut rt::c_void>,
            AllocationPolicy,
            T,
        >: Initialize,
    {
        TemplateHashMapImpl::<
            *mut rt::c_void,
            *mut rt::c_void,
            HashEqualityThenKeyMatcher<*mut rt::c_void>,
            AllocationPolicy,
            T,
        >::construct_with_initial_capacity(
            this as *mut TemplateHashMapImpl<
                *mut rt::c_void,
                *mut rt::c_void,
                HashEqualityThenKeyMatcher<*mut rt::c_void>,
                AllocationPolicy,
                T,
            >,
            capacity,
            HashEqualityThenKeyMatcher::<*mut rt::c_void>::new(match_),
            allocator,
        );
    }
}

/// Match function which compares keys directly by equality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyEqualityMatcher<Key> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Key>,
}

impl KeyEqualityMatcher<isize> {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: isize, key2: isize) -> bool { key1 == key2 }
}

impl KeyEqualityMatcher<TaggedObject> {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: TaggedObject, key2: TaggedObject) -> bool {
        key1.base.eq(key2.base)
    }
}

impl KeyEqualityMatcher<*mut rt::c_void> {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: *mut rt::c_void, key2: *mut rt::c_void) -> bool {
        key1 == key2
    }
}

/// Hashmap<void*, void*> which compares the key pointers directly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTemplateHashMapImpl<
    AllocationPolicy,
    T = TemplateHashMapImplImpl<
        *mut rt::c_void,
        *mut rt::c_void,
        KeyEqualityMatcher<*mut rt::c_void>,
        AllocationPolicy,
        AllocationPolicy,
    >,
> {
    pub base:
        TemplateHashMapImpl<*mut rt::c_void, *mut rt::c_void, KeyEqualityMatcher<*mut rt::c_void>, AllocationPolicy, T>,
    pub _of: std::marker::PhantomData<AllocationPolicy>,
}

impl
    PointerTemplateHashMapImpl<
        DefaultAllocationPolicy,
        TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::destroy(
            this as *mut TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
        );
    }
}

impl<AllocationPolicy: Copy, T: Copy> PointerTemplateHashMapImpl<AllocationPolicy, T> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, capacity: u32, allocator: AllocationPolicy)
    where
        T: New<KeyEqualityMatcher<*mut rt::c_void>, AllocationPolicy>,
        TemplateHashMapImpl<*mut rt::c_void, *mut rt::c_void, KeyEqualityMatcher<*mut rt::c_void>, AllocationPolicy, T>:
            Initialize,
    {
        TemplateHashMapImpl::<*mut rt::c_void, *mut rt::c_void, KeyEqualityMatcher<*mut rt::c_void>, AllocationPolicy, T>::construct_with_initial_capacity(this as *mut TemplateHashMapImpl<*mut rt::c_void, *mut rt::c_void, KeyEqualityMatcher<*mut rt::c_void>, AllocationPolicy, T>, capacity, rt::zeroed!(KeyEqualityMatcher<*mut rt::c_void>), allocator);
    }
}

impl PointerTemplateHashMapImpl<ZoneAllocationPolicy> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self, allocator: ZoneAllocationPolicy) {
        TemplateHashMapImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy::construct(
            this as *mut TemplateHashMapImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy,
            other as *const TemplateHashMapImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy,
            allocator,
        );
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        TemplateHashMapImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy::assign_move(
            &raw mut (*this).base,
            other as *mut TemplateHashMapImplVoidPtrKeyEqualityMatcherZoneAllocationPolicy,
        );
        this
    }
}

/// A hash map for pointer keys and values with an STL-like interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMap<Value> {
    pub base: TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy,
    pub _of: std::marker::PhantomData<Value>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct value_type<Value> {
    pub first: *mut Literal,
    pub second: *mut Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapIterator<Value> {
    pub map: *const TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy,
    pub entry: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
    pub _of: std::marker::PhantomData<Value>,
}

impl<T: Copy> TemplateHashMapIterator<Accessors<T>> {
    #[inline]
    pub unsafe fn arrow(this: *mut Self) -> *mut value_type<Accessors<T>> {
        (*this).entry as *mut value_type<Accessors<T>>
    }

    #[inline]
    pub unsafe fn new(
        map: *const TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy,
        entry: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
    ) -> Self {
        Self { map, entry, _of: std::marker::PhantomData }
    }
}

impl<T: Copy> TemplateHashMap<Accessors<T>> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
        allocator: ZoneAllocationPolicy,
    ) {
        TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy::construct_with_initial_capacity(
            this as *mut TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy,
            DEFAULT_HASH_MAP_CAPACITY,
            HashEqualityThenKeyMatcher::<*mut rt::c_void>::new(match_),
            allocator,
        );
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, key: *mut Literal, insert: bool) -> TemplateHashMapIterator<Accessors<T>> {
        if insert {
            return TemplateHashMapIterator::new(
                this as *const TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy,
                TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy::lookup_or_insert(
                    this as *mut TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy,
                    &(key as *mut rt::c_void),
                    Literal::hash(key),
                ),
            );
        }
        TemplateHashMapIterator::new(
            this as *const TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy,
            TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy::lookup(
                this as *const TemplateHashMapImplVoidPtrHashEqualityThenKeyMatcherZoneAllocationPolicy,
                &(key as *mut rt::c_void),
                Literal::hash(key),
            ),
        )
    }
}
