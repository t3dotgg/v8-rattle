// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashmap.h

use crate::src::ast::ast::Literal;
use crate::src::ast::ast_value_factory::{AstRawString, AstRawStringMapMatcher};
use crate::src::base::flags::Flags;
use crate::src::base::hashmap_entry::{
    HASH_VALUE_MASK, NoHashMapValue, TemplateHashMapEntry, TemplateHashMapEntryAstRawString, TemplateHashMapEntryMap,
};
use crate::src::base::logging::fatal;
use crate::src::base::platform::memory::{free, malloc};
use crate::src::compiler::compilation_dependencies::HandleValueEqual;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::refs_map::AddressMatcher;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::interpreter::bytecode_generator::Accessors;
use crate::src::objects::keys::NameComparator;
use crate::src::objects::name::Name;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::UnionContextCell;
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

pub type AstRawStringMap = TemplateHashMapImpl<
    *const AstRawString,
    NoHashMapValue,
    AstRawStringMapMatcher,
    DefaultAllocationPolicy,
    TemplateHashMapImplImplDefaultAllocationPolicy<
        *const AstRawString,
        NoHashMapValue,
        AstRawStringMapMatcher,
        TemplateHashMapEntryAstRawString,
    >,
>;

pub type TemplateHashMapImplIsizeIsize =
    TemplateHashMapImpl<isize, u32, KeyEqualityMatcher<isize>, ZoneAllocationPolicy, TemplateHashMapImplImplIsize>;

pub type TemplateHashMapImplIsizeUsize =
    TemplateHashMapImpl<usize, u32, KeyEqualityMatcher<isize>, DefaultAllocationPolicy, TemplateHashMapImplImplUsize>;

pub type TemplateHashMapImplAddressMatcher = TemplateHashMapImpl<
    usize,
    *mut ObjectData,
    AddressMatcher,
    ZoneAllocationPolicy,
    TemplateHashMapImplImpl<usize, *mut ObjectData, AddressMatcher, ZoneAllocationPolicy>,
>;

pub type TemplateHashMapImplNameComparator = TemplateHashMapImpl<
    Handle<Name>,
    i32,
    NameComparator,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplZoneAllocationPolicy<Handle<Name>, i32, NameComparator>,
>;

pub type TemplateHashMapImplHandleValueEqual = TemplateHashMapImpl<
    Handle<UnionContextCell>,
    Flags<u32, u32, u32>,
    HandleValueEqual,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplMap,
>;

pub type TemplateHashMapImplLiteral = TemplateHashMapImpl<
    *mut Literal,
    i32,
    HashEqualityThenKeyMatcher<*mut Literal>,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplZoneAllocationPolicy<*mut Literal, i32, HashEqualityThenKeyMatcher<*mut Literal>>,
>;

pub type TemplateHashMapImplObject = TemplateHashMapImpl<
    Tagged<SharedFunctionInfo>,
    u32,
    KeyEqualityMatcher<TaggedObject>,
    DefaultAllocationPolicy,
    TemplateHashMapImplImplSharedFunctionInfo,
>;

pub type TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy = TemplateHashMapImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
    DefaultAllocationPolicy,
    TemplateHashMapImplImplVoidHashEqualityThenKeyMatcher,
>;

pub type TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy = TemplateHashMapImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplZoneAllocationPolicy<
        *mut rt::c_void,
        *mut rt::c_void,
        HashEqualityThenKeyMatcher<*mut rt::c_void>,
    >,
>;

pub type TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy = TemplateHashMapImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    KeyEqualityMatcher<*mut rt::c_void>,
    DefaultAllocationPolicy,
    TemplateHashMapImplImplDefaultAllocationPolicy<
        *mut rt::c_void,
        *mut rt::c_void,
        KeyEqualityMatcher<*mut rt::c_void>,
    >,
>;

pub type TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy = TemplateHashMapImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    KeyEqualityMatcher<*mut rt::c_void>,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplVoidKeyEqualityMatcher,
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

impl TemplateHashMapImplImplVoidHashEqualityThenKeyMatcher {
    #[inline]
    pub unsafe fn new(match_: HashEqualityThenKeyMatcher<*mut rt::c_void>, allocator: DefaultAllocationPolicy) -> Self {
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

impl TemplateHashMapImplImplVoidKeyEqualityMatcher {
    #[inline]
    pub unsafe fn allocator(this: *const Self) -> *const ZoneAllocationPolicy { this as *const ZoneAllocationPolicy }
}

/// The default capacity.  This is used by the call sites which want
/// to pass in a non-default AllocationPolicy but want to use the
/// default value of capacity specified by the implementation.
pub const DEFAULT_HASH_MAP_CAPACITY: u32 = 8;

impl TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        TemplateHashMapImplImplVoidKeyEqualityMatcher::assign_move(&raw mut (*this).impl_, &raw mut (*other).impl_);
        this
    }

    #[inline]
    pub unsafe fn allocator(this: *const Self) -> ZoneAllocationPolicy {
        *TemplateHashMapImplImplVoidKeyEqualityMatcher::allocator(&raw const (*this).impl_)
    }

    pub unsafe fn probe_void_key_equality_matcher(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists_2(map.add(i))
            && !(*TemplateHashMapImplImplVoidKeyEqualityMatcher::match_(&raw const (*this).impl_)).call(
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
        Self::initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists() {
                let mut new_entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Value>>>::probe(
                    this,
                    &raw const (*entry).key,
                    (*entry).hash_2(),
                );
                new_entry =
                    Self::fill_empty_entry(this, new_entry, &raw const (*entry).key, (*entry).value, (*entry).hash_2());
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
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy }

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
    pub unsafe fn clear(this: *mut Self) {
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
        T: NewWithKey<Key, Value>,
        Self: Resize_2 + Probe<Key, T>,
    {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= N;
        rt::new_at(entry, <T as NewWithKey<Key, Value>>::new(*key, value, hash));
        (*this).impl_.occupancy = (*this).impl_.occupancy.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            <Self as Resize_2>::resize(this);
            entry = <Self as Probe<Key, T>>::probe(this, key, hash);
        }
        entry
    }

    pub unsafe fn initialize(this: *mut Self, capacity: u32) {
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
        Self::clear(this);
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
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity }

    #[inline]
    pub unsafe fn map_end(this: *const Self) -> *mut TemplateHashMapEntry<Key, Value> {
        (*this).impl_.map.offset((*this).impl_.capacity as isize)
    }

    pub unsafe fn clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map as *mut rt::c_void,
            0i32,
            Self::capacity(this) as usize * size_of::<TemplateHashMapEntry<Key, Value>>(),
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

    pub unsafe fn fill_empty_entry(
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
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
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
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity }

    pub unsafe fn clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map as *mut rt::c_void,
            0i32,
            Self::capacity(this) as usize * size_of::<TemplateHashMapEntry<Key, Value>>(),
        );
        (*this).impl_.occupancy = 0;
    }

    pub unsafe fn fill_empty_entry(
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
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            <Self as Resize_3>::resize(this);
            entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Value>>>::probe(this, key, hash);
        }
        entry
    }

    pub unsafe fn initialize(this: *mut Self, capacity: u32) {
        (*this).impl_.map = ZoneAllocationPolicy::allocate_array::<TemplateHashMapEntry<Key, Value>>(
            TemplateHashMapImplImplZoneAllocationPolicy::<Key, Value, MatchFun>::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map.is_null() {
            fatal!(c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity = capacity;
        Self::clear(this);
    }
}

impl TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy {
    #[inline]
    pub unsafe fn map_end(this: *const Self) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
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
        Self::lookup_or_insert_with_value_func::<{ HASH_VALUE_MASK }>(this, key, hash, || -> *mut rt::c_void {
            std::ptr::null_mut::<rt::c_void>()
        })
    }

    pub unsafe fn remove(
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
            if q == Self::map_end(this) {
                q = (*this).impl_.map;
            }
            // All entries between p and q have their initial position between p and q
            // and the entry p can be cleared without breaking the search for these
            // entries.
            if !TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists_2(q) {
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

    pub unsafe fn start(this: *const Self) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        Self::next(this, (*this).impl_.map.sub(1))
    }

    pub unsafe fn probe_void_key_equality_matcher(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists_2(map.add(i))
            && !(*<TemplateHashMapImplImplDefaultAllocationPolicy<
                *mut rt::c_void,
                *mut rt::c_void,
                KeyEqualityMatcher<*mut rt::c_void>,
            >>::match_(&raw const (*this).impl_))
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

    pub unsafe fn resize(this: *mut Self) {
        let old_map = (*this).impl_.map;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists_2(entry) {
                let mut new_entry = Self::probe_void_key_equality_matcher(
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
            <TemplateHashMapImplImplDefaultAllocationPolicy<
                *mut rt::c_void,
                *mut rt::c_void,
                KeyEqualityMatcher<*mut rt::c_void>,
            >>::allocator(&raw mut (*this).impl_),
            old_map,
            old_capacity as usize,
        );
    }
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

rt::forward!(TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy as MapEnd<*mut rt::c_void, *mut rt::c_void>: map_end(this: *const Self) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> = Self::map_end);

pub type TemplateHashMapImplImplIsize =
    TemplateHashMapImplImpl<isize, u32, KeyEqualityMatcher<isize>, ZoneAllocationPolicy>;

pub type TemplateHashMapImplImplUsize = TemplateHashMapImplImplDefaultAllocationPolicy<
    usize,
    u32,
    KeyEqualityMatcher<isize>,
    TemplateHashMapEntry<usize, u32>,
>;

pub type TemplateHashMapImplImplMap =
    TemplateHashMapImplImpl<Handle<UnionContextCell>, Flags<u32, u32, u32>, HandleValueEqual, ZoneAllocationPolicy>;

pub type TemplateHashMapImplImplSharedFunctionInfo = TemplateHashMapImplImplDefaultAllocationPolicy<
    Tagged<SharedFunctionInfo>,
    u32,
    KeyEqualityMatcher<TaggedObject>,
    TemplateHashMapEntry<Tagged<SharedFunctionInfo>, u32>,
>;

pub type TemplateHashMapImplImplVoidHashEqualityThenKeyMatcher = TemplateHashMapImplImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
    DefaultAllocationPolicy,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
>;

pub type TemplateHashMapImplImplVoidKeyEqualityMatcher = TemplateHashMapImplImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    KeyEqualityMatcher<*mut rt::c_void>,
    ZoneAllocationPolicy,
>;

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

rt::forward!(TemplateHashMapImplImplVoidHashEqualityThenKeyMatcher as New<HashEqualityThenKeyMatcher<*mut rt::c_void>, DefaultAllocationPolicy>: new(match_: HashEqualityThenKeyMatcher<*mut rt::c_void>, allocator: DefaultAllocationPolicy) -> Self = Self::new);

pub trait New<MatchFun, AllocationPolicy>: Sized {
    unsafe fn new(match_: MatchFun, allocator: AllocationPolicy) -> Self;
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
        if (*entry).exists() { entry } else { std::ptr::null_mut::<TemplateHashMapEntry<Key, Value>>() }
    }
}

pub trait Initialize: Sized {
    unsafe fn initialize(this: *mut Self, capacity: u32);
}

impl AstRawStringMap {
    /// Clones the given hashmap and creates a copy with the same entries.
    pub unsafe fn construct(this: *mut Self, original: *const Self, allocator: DefaultAllocationPolicy) {
        (*this).impl_ = TemplateHashMapImplImplDefaultAllocationPolicy::<
            *const AstRawString,
            NoHashMapValue,
            AstRawStringMapMatcher,
            TemplateHashMapEntryAstRawString,
        >::new(
            *TemplateHashMapImplImplDefaultAllocationPolicy::<
                *const AstRawString,
                NoHashMapValue,
                AstRawStringMapMatcher,
                TemplateHashMapEntryAstRawString,
            >::match_(&raw const (*original).impl_),
            allocator,
        );
        (*this).impl_.capacity = Self::capacity(original);
        (*this).impl_.occupancy = Self::occupancy(original);
        (*this).impl_.map = DefaultAllocationPolicy::allocate_array::<TemplateHashMapEntryAstRawString>(
            TemplateHashMapImplImplDefaultAllocationPolicy::<
                *const AstRawString,
                NoHashMapValue,
                AstRawStringMapMatcher,
                TemplateHashMapEntryAstRawString,
            >::allocator(&raw mut (*this).impl_),
            Self::capacity(this) as usize,
        );
        rt::memcpy(
            (*this).impl_.map as *mut rt::c_void,
            (*original).impl_.map as *const rt::c_void,
            Self::capacity(this) as usize * size_of::<TemplateHashMapEntryAstRawString>(),
        );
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
    pub unsafe fn lookup_or_insert_with_key_func(
        this: *mut Self,
        lookup_key: *const *mut AstRawString,
        hash: u32,
        key_func: impl Fn() -> *mut AstRawString + Copy,
        value_func: impl Fn() -> NoHashMapValue + Copy,
    ) -> *mut TemplateHashMapEntryAstRawString {
        // Find a matching entry.
        let entry = Self::probe_ast_raw_string_map_matcher_2(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::fill_empty_entry::<{ TemplateHashMapEntryAstRawString::HASH_VALUE_MASK }>(
            this,
            entry,
            &key_func() as *const *mut AstRawString as *const *const AstRawString,
            value_func(),
            hash,
        )
    }

    pub unsafe fn insert_new(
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
            && !(*TemplateHashMapImplImplDefaultAllocationPolicy::<
                *const AstRawString,
                NoHashMapValue,
                AstRawStringMapMatcher,
                TemplateHashMapEntryAstRawString,
            >::match_(&raw const (*this).impl_))
            .call(hash, (*map.add(i)).hash(), *key, (*map.add(i)).key)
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
            && !(*TemplateHashMapImplImplDefaultAllocationPolicy::<
                *const AstRawString,
                NoHashMapValue,
                AstRawStringMapMatcher,
                TemplateHashMapEntryAstRawString,
            >::match_(&raw const (*this).impl_))
            .call(hash, (*map.add(i)).hash(), *key, (*map.add(i)).key)
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn resize(this: *mut Self) {
        let old_map = (*this).impl_.map;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::initialize(this, Self::capacity(this).wrapping_mul(2));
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
            TemplateHashMapImplImplDefaultAllocationPolicy::<
                *const AstRawString,
                NoHashMapValue,
                AstRawStringMapMatcher,
                TemplateHashMapEntryAstRawString,
            >::allocator(&raw mut (*this).impl_),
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
        (*this).impl_.capacity = Self::capacity(original);
        (*this).impl_.occupancy = Self::occupancy(original);
        (*this).impl_.map = ZoneAllocationPolicy::allocate_array::<TemplateHashMapEntry<Key, *mut T>>(
            <TemplateHashMapImplImpl<Key, *mut T, MatchFun, ZoneAllocationPolicy>>::allocator_mut(
                &raw mut (*this).impl_,
            ),
            Self::capacity(this) as usize,
        );
        rt::memcpy(
            (*this).impl_.map as *mut rt::c_void,
            (*original).impl_.map as *const rt::c_void,
            Self::capacity(this) as usize * size_of::<TemplateHashMapEntry<Key, *mut T>>(),
        );
    }

    pub unsafe fn resize_2(this: *mut Self)
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, *mut T>> + Resize,
    {
        let old_map = (*this).impl_.map;
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry::<Key, *mut T>::exists_2(entry) {
                let mut new_entry = <Self as Probe<Key, TemplateHashMapEntry<Key, *mut T>>>::probe(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry::<Key, *mut T>::hash(entry),
                );
                new_entry = Self::fill_empty_entry(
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

impl TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy {
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).impl_.map.is_null() {
            DefaultAllocationPolicy::delete_array::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>(
                TemplateHashMapImplImplVoidHashEqualityThenKeyMatcher::allocator_mut(&raw mut (*this).impl_),
                (*this).impl_.map,
                Self::capacity(this) as usize,
            );
        }
    }

    pub unsafe fn probe_void_hash_equality_then_key_matcher(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists_2(map.add(i))
            && !(*TemplateHashMapImplImplVoidHashEqualityThenKeyMatcher::match_(&raw const (*this).impl_)).call(
                hash,
                TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(map.add(i)),
                key,
                &raw const (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn resize(this: *mut Self) {
        let old_map = (*this).impl_.map;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists_2(entry) {
                let mut new_entry = Self::probe_void_hash_equality_then_key_matcher(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(entry),
                );
                new_entry = Self::fill_empty_entry(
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
            TemplateHashMapImplImplVoidHashEqualityThenKeyMatcher::allocator_mut(&raw mut (*this).impl_),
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
        if TemplateHashMapEntry::<Key, *mut T>::exists_2(entry) {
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
        if !TemplateHashMapEntry::<Key, *mut T>::exists_2(p) {
            // Key not found nothing to remove.
            return std::ptr::null_mut::<T>();
        }
        <Self as Remove<Key, T>>::remove(this, p)
    }
}

pub trait Probe<Key, T>: Sized {
    unsafe fn probe(this: *const Self, key: *const Key, hash: u32) -> *mut T;
}

impl TemplateHashMapImplIsizeUsize {
    pub unsafe fn lookup_or_insert(
        this: *mut Self,
        key: *const usize,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<usize, u32> {
        Self::lookup_or_insert_with_value_func(this, key, hash, || -> u32 { 0 })
    }

    /// If an entry with matching key is found, returns that entry.
    /// If no matching entry is found, a new entry is inserted with
    /// corresponding key, key hash, and value created by func.
    pub unsafe fn lookup_or_insert_with_value_func(
        this: *mut Self,
        key: *const usize,
        hash: u32,
        value_func: impl Fn() -> u32 + Copy,
    ) -> *mut TemplateHashMapEntry<usize, u32> {
        Self::lookup_or_insert_with_key_func(this, key, hash, move || *key, value_func)
    }

    pub unsafe fn lookup_or_insert_with_key_func(
        this: *mut Self,
        lookup_key: *const usize,
        hash: u32,
        key_func: impl Fn() -> usize + Copy,
        value_func: impl Fn() -> u32 + Copy,
    ) -> *mut TemplateHashMapEntry<usize, u32> {
        // Find a matching entry.
        let entry = Self::probe_isize(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::fill_empty_entry::<{ HASH_VALUE_MASK }>(this, entry, &key_func(), value_func(), hash)
    }

    pub unsafe fn probe_isize(
        this: *const Self,
        key: *const usize,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<usize, u32> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImplImplUsize::match_(&raw const (*this).impl_)).call(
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

impl TemplateHashMapImplNameComparator {
    pub unsafe fn lookup_or_insert(
        this: *mut Self,
        key: *const Handle<Name>,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<Handle<Name>, i32> {
        Self::lookup_or_insert_with_value_func(this, key, hash, || -> i32 { 0 })
    }

    pub unsafe fn lookup_or_insert_with_value_func(
        this: *mut Self,
        key: *const Handle<Name>,
        hash: u32,
        value_func: impl Fn() -> i32 + Copy,
    ) -> *mut TemplateHashMapEntry<Handle<Name>, i32> {
        Self::lookup_or_insert_with_key_func(this, key, hash, move || *key, value_func)
    }

    pub unsafe fn lookup_or_insert_with_key_func(
        this: *mut Self,
        lookup_key: *const Handle<Name>,
        hash: u32,
        key_func: impl Fn() -> Handle<Name> + Copy,
        value_func: impl Fn() -> i32 + Copy,
    ) -> *mut TemplateHashMapEntry<Handle<Name>, i32> {
        // Find a matching entry.
        let entry = Self::probe_name_comparator(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::fill_empty_entry(this, entry, &key_func(), value_func(), hash)
    }

    pub unsafe fn probe_name_comparator(
        this: *const Self,
        key: *const Handle<Name>,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<Handle<Name>, i32> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImplImplZoneAllocationPolicy::<Handle<Name>, i32, NameComparator>::match_(
                &raw const (*this).impl_,
            ))
            .call(
                hash,
                (*map.add(i)).hash_2(),
                DirectHandle::<Name>::from_handle(*key),
                DirectHandle::<Name>::from_handle((*map.add(i)).key),
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImplHandleValueEqual {
    pub unsafe fn lookup_or_insert(
        this: *mut Self,
        key: *const Handle<UnionContextCell>,
        hash: u32,
    ) -> *mut TemplateHashMapEntryMap {
        Self::lookup_or_insert_with_value_func(this, key, hash, || Flags::<u32, u32, u32>::new())
    }

    pub unsafe fn lookup_or_insert_with_value_func(
        this: *mut Self,
        key: *const Handle<UnionContextCell>,
        hash: u32,
        value_func: impl Fn() -> Flags<u32, u32, u32> + Copy,
    ) -> *mut TemplateHashMapEntryMap {
        Self::lookup_or_insert_with_key_func(this, key, hash, move || *key, value_func)
    }

    pub unsafe fn lookup_or_insert_with_key_func(
        this: *mut Self,
        lookup_key: *const Handle<UnionContextCell>,
        hash: u32,
        key_func: impl Fn() -> Handle<UnionContextCell> + Copy,
        value_func: impl Fn() -> Flags<u32, u32, u32> + Copy,
    ) -> *mut TemplateHashMapEntryMap {
        // Find a matching entry.
        let entry = Self::probe_handle_value_equal(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::fill_empty_entry(this, entry, &key_func(), value_func(), hash)
    }

    pub unsafe fn next(this: *const Self, mut entry: *mut TemplateHashMapEntryMap) -> *mut TemplateHashMapEntryMap {
        let end = Self::map_end(this) as *const TemplateHashMapEntryMap;
        entry = entry.add(1);
        while (entry as *const TemplateHashMapEntryMap) < end {
            if (*entry).exists() {
                return entry;
            }
            entry = entry.add(1);
        }
        std::ptr::null_mut::<TemplateHashMapEntryMap>()
    }

    pub unsafe fn probe_handle_value_equal(
        this: *const Self,
        key: *const Handle<UnionContextCell>,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntryMap {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImplImplMap::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash_2(),
                DirectHandle::<UnionContextCell>::from_handle(*key),
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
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
        Self::lookup_or_insert_with_value_func::<0>(this, key, hash, || -> *mut rt::c_void {
            std::ptr::null_mut::<rt::c_void>()
        })
    }

    pub unsafe fn lookup_or_insert_with_value_func<const N: u32>(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
        value_func: impl Fn() -> *mut rt::c_void + Copy,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>
    where
        Self: Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>
            + FillEmptyEntry<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>, *mut rt::c_void, *mut rt::c_void, N>,
    {
        Self::lookup_or_insert_with_key_func::<N>(this, key, hash, move || *key, value_func)
    }

    pub unsafe fn lookup_or_insert_with_key_func<const N: u32>(
        this: *mut Self,
        lookup_key: *const *mut rt::c_void,
        hash: u32,
        key_func: impl Fn() -> *mut rt::c_void + Copy,
        value_func: impl Fn() -> *mut rt::c_void + Copy,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>
    where
        Self: Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>
            + FillEmptyEntry<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>, *mut rt::c_void, *mut rt::c_void, N>,
    {
        // Find a matching entry.
        let entry = <Self as Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>>::probe(
            this, lookup_key, hash,
        );
        if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists_2(entry) {
            return entry;
        }
        <Self as FillEmptyEntry<
            TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
            *mut rt::c_void,
            *mut rt::c_void,
            N,
        >>::fill_empty_entry(this, entry, &key_func(), value_func(), hash)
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
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists_2(entry) {
                return entry;
            }
            entry = entry.add(1);
        }
        std::ptr::null_mut::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>()
    }
}

impl TemplateHashMapImplIsizeIsize {
    pub unsafe fn lookup_or_insert_with_value_func(
        this: *mut Self,
        key: *const isize,
        hash: u32,
        value_func: impl Fn() -> u32 + Copy,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        Self::lookup_or_insert_with_key_func(this, key, hash, move || *key, value_func)
    }

    pub unsafe fn lookup_or_insert_with_key_func(
        this: *mut Self,
        lookup_key: *const isize,
        hash: u32,
        key_func: impl Fn() -> isize + Copy,
        value_func: impl Fn() -> u32 + Copy,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        // Find a matching entry.
        let entry = TemplateHashMapImplIsizeIsize::probe_isize(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::fill_empty_entry(this, entry, &key_func(), value_func(), hash)
    }
}

impl TemplateHashMapImplLiteral {
    pub unsafe fn lookup_or_insert_with_value_func(
        this: *mut Self,
        key: *const *mut Literal,
        hash: u32,
        value_func: impl Fn() -> i32 + Copy,
    ) -> *mut TemplateHashMapEntry<*mut Literal, i32> {
        Self::lookup_or_insert_with_key_func(this, key, hash, move || *key, value_func)
    }

    pub unsafe fn lookup_or_insert_with_key_func(
        this: *mut Self,
        lookup_key: *const *mut Literal,
        hash: u32,
        key_func: impl Fn() -> *mut Literal + Copy,
        value_func: impl Fn() -> i32 + Copy,
    ) -> *mut TemplateHashMapEntry<*mut Literal, i32> {
        // Find a matching entry.
        let entry = Self::probe_literal(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::fill_empty_entry(this, entry, &key_func(), value_func(), hash)
    }

    pub unsafe fn probe_literal(
        this: *const Self,
        key: *const *mut Literal,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut Literal, i32> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImplImplZoneAllocationPolicy::<
                *mut Literal,
                i32,
                HashEqualityThenKeyMatcher<*mut Literal>,
            >::match_(&raw const (*this).impl_))
            .call(hash, (*map.add(i)).hash_2(), key, &raw const (*map.add(i)).key)
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImplObject {
    pub unsafe fn lookup_or_insert_with_value_func(
        this: *mut Self,
        key: *const Tagged<SharedFunctionInfo>,
        hash: u32,
        value_func: impl Fn() -> i32 + Copy,
    ) -> *mut TemplateHashMapEntry<Tagged<SharedFunctionInfo>, u32> {
        Self::lookup_or_insert_with_key_func(this, key, hash, move || *key, value_func)
    }

    pub unsafe fn lookup_or_insert_with_key_func(
        this: *mut Self,
        lookup_key: *const Tagged<SharedFunctionInfo>,
        hash: u32,
        key_func: impl Fn() -> Tagged<SharedFunctionInfo> + Copy,
        value_func: impl Fn() -> i32 + Copy,
    ) -> *mut TemplateHashMapEntry<Tagged<SharedFunctionInfo>, u32> {
        // Find a matching entry.
        let entry = Self::probe_object(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::fill_empty_entry::<{ HASH_VALUE_MASK }>(this, entry, &key_func(), value_func() as u32, hash)
    }

    pub unsafe fn probe_object(
        this: *const Self,
        key: *const Tagged<SharedFunctionInfo>,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<Tagged<SharedFunctionInfo>, u32> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImplImplSharedFunctionInfo::match_(&raw const (*this).impl_)).call(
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

pub trait FillEmptyEntry<T, Key, Value, const N: u32>: Sized {
    unsafe fn fill_empty_entry(this: *mut Self, entry: *mut T, key: *const Key, value: Value, hash: u32) -> *mut T;
}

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
        Self::fill_empty_entry(this, entry, key, std::ptr::null_mut::<T>(), hash)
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
            if !TemplateHashMapEntry::<Key, *mut T>::exists_2(q) {
                break;
            }
            // Find the initial position for the entry at position q.
            let r = (*this)
                .impl_
                .map
                .offset((TemplateHashMapEntry::<Key, *mut T>::hash(q) & Self::capacity(this).wrapping_sub(1)) as isize);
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

rt::forward!(TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy as Remove<*mut rt::c_void, rt::c_void>: remove(this: *mut Self, p: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>) -> *mut rt::c_void = Self::remove);

pub trait Next<Key, Value>: Sized {
    unsafe fn next(
        this: *const Self,
        entry: *mut TemplateHashMapEntry<Key, Value>,
    ) -> *mut TemplateHashMapEntry<Key, Value>;
}

pub trait MapEnd<Key, Value>: Sized {
    unsafe fn map_end(this: *const Self) -> *mut TemplateHashMapEntry<Key, Value>;
}

rt::forward!(TemplateHashMapImplHandleValueEqual as Next<Handle<UnionContextCell>, Flags<u32, u32, u32>>: next(this: *const Self, entry: *mut TemplateHashMapEntryMap) -> *mut TemplateHashMapEntryMap = Self::next);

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

impl TemplateHashMapImplIsizeIsize {
    pub unsafe fn probe_isize(
        this: *const Self,
        key: *const isize,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImplImplIsize::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash_2(),
                *key,
                (*map.add(i)).key,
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
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while TemplateHashMapEntry::<usize, *mut ObjectData>::exists_2(map.add(i))
            && !(*<TemplateHashMapImplImpl<usize, *mut ObjectData, AddressMatcher, ZoneAllocationPolicy>>::match_(
                &raw const (*this).impl_,
            ))
            .call(
                hash,
                TemplateHashMapEntry::<usize, *mut ObjectData>::hash(map.add(i)),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy {
    pub unsafe fn probe_void_hash_equality_then_key_matcher(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map;
        while TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists_2(map.add(i))
            && !(*TemplateHashMapImplImplZoneAllocationPolicy::<
                *mut rt::c_void,
                *mut rt::c_void,
                HashEqualityThenKeyMatcher<*mut rt::c_void>,
            >::match_(&raw const (*this).impl_))
            .call(
                hash,
                TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(map.add(i)),
                key,
                &raw const (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn resize(this: *mut Self) {
        let old_map = (*this).impl_.map;
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::exists_2(entry) {
                let mut new_entry = Self::probe_void_hash_equality_then_key_matcher(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::hash(entry),
                );
                new_entry = Self::fill_empty_entry(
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

rt::forward!(AstRawStringMap as Probe<*const AstRawString, TemplateHashMapEntryAstRawString>: probe(this: *const Self, key: *const *const AstRawString, hash: u32) -> *mut TemplateHashMapEntryAstRawString = Self::probe_ast_raw_string_map_matcher);
rt::forward!(TemplateHashMapImplIsizeIsize as Probe<isize, TemplateHashMapEntry<isize, u32>>: probe(this: *const Self, key: *const isize, hash: u32) -> *mut TemplateHashMapEntry<isize, u32> = Self::probe_isize);
rt::forward!(TemplateHashMapImplIsizeUsize as Probe<usize, TemplateHashMapEntry<usize, u32>>: probe(this: *const Self, key: *const usize, hash: u32) -> *mut TemplateHashMapEntry<usize, u32> = Self::probe_isize);
rt::forward!(TemplateHashMapImplAddressMatcher as Probe<usize, TemplateHashMapEntry<usize, *mut ObjectData>>: probe(this: *const Self, key: *const usize, hash: u32) -> *mut TemplateHashMapEntry<usize, *mut ObjectData> = Self::probe_address_matcher);
rt::forward!(TemplateHashMapImplNameComparator as Probe<Handle<Name>, TemplateHashMapEntry<Handle<Name>, i32>>: probe(this: *const Self, key: *const Handle<Name>, hash: u32) -> *mut TemplateHashMapEntry<Handle<Name>, i32> = Self::probe_name_comparator);
rt::forward!(TemplateHashMapImplHandleValueEqual as Probe<Handle<UnionContextCell>, TemplateHashMapEntryMap>: probe(this: *const Self, key: *const Handle<UnionContextCell>, hash: u32) -> *mut TemplateHashMapEntryMap = Self::probe_handle_value_equal);
rt::forward!(TemplateHashMapImplLiteral as Probe<*mut Literal, TemplateHashMapEntry<*mut Literal, i32>>: probe(this: *const Self, key: *const *mut Literal, hash: u32) -> *mut TemplateHashMapEntry<*mut Literal, i32> = Self::probe_literal);
rt::forward!(TemplateHashMapImplObject as Probe<Tagged<SharedFunctionInfo>, TemplateHashMapEntry<Tagged<SharedFunctionInfo>, u32>>: probe(this: *const Self, key: *const Tagged<SharedFunctionInfo>, hash: u32) -> *mut TemplateHashMapEntry<Tagged<SharedFunctionInfo>, u32> = Self::probe_object);
rt::forward!(TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy as Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>: probe(this: *const Self, key: *const *mut rt::c_void, hash: u32) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> = Self::probe_void_hash_equality_then_key_matcher);
rt::forward!(TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy as Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>: probe(this: *const Self, key: *const *mut rt::c_void, hash: u32) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> = Self::probe_void_hash_equality_then_key_matcher);
rt::forward!(TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy as Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>: probe(this: *const Self, key: *const *mut rt::c_void, hash: u32) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> = Self::probe_void_key_equality_matcher);
rt::forward!(TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy as Probe<*mut rt::c_void, TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>: probe(this: *const Self, key: *const *mut rt::c_void, hash: u32) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> = Self::probe_void_key_equality_matcher);

pub trait NewWithKey<Key, Value>: Sized {
    unsafe fn new(key: Key, value: Value, hash: u32) -> Self;
}

pub trait Resize_2: Sized {
    unsafe fn resize(this: *mut Self);
}

pub trait Resize: Sized {
    unsafe fn resize(this: *mut Self);
}

pub trait Resize_3: Sized {
    unsafe fn resize(this: *mut Self);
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
    T: NewWithKey<Key, Value>,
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
        >::fill_empty_entry(this, entry, key, value, hash)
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
        >::fill_empty_entry(this, entry, key, value, hash)
    }
}

pub trait AllocateArray<T>: Sized {
    unsafe fn allocate_array(this: *mut Self, length: usize) -> *mut T;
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
        >::initialize(this, capacity)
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
        >::initialize(this, capacity)
    }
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
    pub unsafe fn resize(this: *mut Self)
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, u32>>,
    {
        let old_map = (*this).impl_.map;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists() {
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
    pub unsafe fn resize(this: *mut Self)
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, i32>>,
    {
        let old_map = (*this).impl_.map;
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists() {
                let mut new_entry = <Self as Probe<Key, TemplateHashMapEntry<Key, i32>>>::probe(
                    this,
                    &raw const (*entry).key,
                    (*entry).hash_2(),
                );
                new_entry =
                    Self::fill_empty_entry(this, new_entry, &raw const (*entry).key, (*entry).value, (*entry).hash_2());
                n -= 1;
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

rt::forward!(AstRawStringMap as Resize_2: resize(this: *mut Self) = Self::resize);
rt::forward!(TemplateHashMapImplIsizeIsize as Resize: resize(this: *mut Self) = Self::resize);
rt::forward!(TemplateHashMapImplHandleValueEqual as Resize: resize(this: *mut Self) = Self::resize);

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
        >::resize(this)
    }
}

rt::forward!(TemplateHashMapImplAddressMatcher as Resize: resize(this: *mut Self) = Self::resize_2);
rt::forward!(TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy as Resize: resize(this: *mut Self) = Self::resize_2);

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
        >::resize(this)
    }
}

rt::forward!(TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy as Resize: resize(this: *mut Self) = Self::resize);
rt::forward!(TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy as Resize_3: resize(this: *mut Self) = Self::resize);
rt::forward!(TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy as Resize_2: resize(this: *mut Self) = Self::resize);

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

pub type CustomMatcherHashMap = CustomMatcherTemplateHashMapImpl<DefaultAllocationPolicy>;

impl CustomMatcherHashMap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::destroy(
            this as *mut TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy,
        );
    }
}

pub type CustomMatcherTemplateHashMapImplZoneAllocationPolicy = CustomMatcherTemplateHashMapImpl<
    ZoneAllocationPolicy,
    TemplateHashMapImplImplZoneAllocationPolicy<
        *mut rt::c_void,
        *mut rt::c_void,
        HashEqualityThenKeyMatcher<*mut rt::c_void>,
    >,
>;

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

pub type HashMap = PointerTemplateHashMapImpl<
    DefaultAllocationPolicy,
    TemplateHashMapImplImplDefaultAllocationPolicy<
        *mut rt::c_void,
        *mut rt::c_void,
        KeyEqualityMatcher<*mut rt::c_void>,
    >,
>;

impl HashMap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::destroy(
            this as *mut TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy,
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
        TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::construct(
            this as *mut TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy,
            other as *const TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy,
            allocator,
        );
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::assign_move(
            &raw mut (*this).base,
            other as *mut TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy,
        );
        this
    }
}

/// A hash map for pointer keys and values with an STL-like interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMap<Value> {
    pub base: TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy,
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
    pub map: *const TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy,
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
        map: *const TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy,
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
        TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy::construct_with_initial_capacity(
            this as *mut TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy,
            DEFAULT_HASH_MAP_CAPACITY,
            HashEqualityThenKeyMatcher::<*mut rt::c_void>::new(match_),
            allocator,
        );
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, key: *mut Literal, insert: bool) -> TemplateHashMapIterator<Accessors<T>> {
        if insert {
            return TemplateHashMapIterator::new(
                this as *const TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy,
                TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy::lookup_or_insert(
                    this as *mut TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy,
                    &(key as *mut rt::c_void),
                    Literal::hash(key),
                ),
            );
        }
        TemplateHashMapIterator::new(
            this as *const TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy,
            TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy::lookup(
                this as *const TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy,
                &(key as *mut rt::c_void),
                Literal::hash(key),
            ),
        )
    }
}
