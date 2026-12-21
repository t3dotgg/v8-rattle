// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashmap.h

use std::marker::PhantomData;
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
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::interpreter::bytecode_generator::Accessors;
use crate::src::objects::keys::NameComparator;
use crate::src::objects::name::Name;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::UnionContextCell;
use crate::src::zone::zone::ZoneAllocationPolicy;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn allocate_array<T: Copy>(&self, length: usize) -> Ptr<T> {
        malloc(length.wrapping_mul(size_of::<T>())).cast()
    }

    #[inline(always)]
    pub unsafe fn delete_array<T: Copy>(&self, p: Ptr<T>, length: usize) { free(p.cast()); }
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
    pub _of: PhantomData<(Key, Value, MatchFun, AllocationPolicy)>,
}

pub type AstRawStringMap = TemplateHashMapImpl<
    Ptr<AstRawString>,
    NoHashMapValue,
    AstRawStringMapMatcher,
    DefaultAllocationPolicy,
    TemplateHashMapImplImplDefaultAllocationPolicy<
        Ptr<AstRawString>,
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
    Ptr<ObjectData>,
    AddressMatcher,
    ZoneAllocationPolicy,
    TemplateHashMapImplImpl<usize, Ptr<ObjectData>, AddressMatcher, ZoneAllocationPolicy>,
>;

pub type TemplateHashMapImplNameComparator = TemplateHashMapImpl<
    Handle_2<Name>,
    i32,
    NameComparator,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplZoneAllocationPolicy<Handle_2<Name>, i32, NameComparator>,
>;

pub type TemplateHashMapImplHandleValueEqual = TemplateHashMapImpl<
    Handle<UnionContextCell>,
    Flags<u32, u32, u32>,
    HandleValueEqual,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplMap,
>;

pub type TemplateHashMapImplLiteral = TemplateHashMapImpl<
    Ptr<Literal>,
    i32,
    HashEqualityThenKeyMatcher<Ptr<Literal>>,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplZoneAllocationPolicy<Ptr<Literal>, i32, HashEqualityThenKeyMatcher<Ptr<Literal>>>,
>;

pub type TemplateHashMapImplObject = TemplateHashMapImpl<
    Tagged<SharedFunctionInfo>,
    u32,
    KeyEqualityMatcher<TaggedObject>,
    DefaultAllocationPolicy,
    TemplateHashMapImplImplSharedFunctionInfo,
>;

pub type TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy = TemplateHashMapImpl<
    Ptr<rt::c_void>,
    Ptr<rt::c_void>,
    HashEqualityThenKeyMatcher<Ptr<rt::c_void>>,
    DefaultAllocationPolicy,
    TemplateHashMapImplImplVoidHashEqualityThenKeyMatcher,
>;

pub type TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy = TemplateHashMapImpl<
    Ptr<rt::c_void>,
    Ptr<rt::c_void>,
    HashEqualityThenKeyMatcher<Ptr<rt::c_void>>,
    ZoneAllocationPolicy,
    TemplateHashMapImplImplZoneAllocationPolicy<
        Ptr<rt::c_void>,
        Ptr<rt::c_void>,
        HashEqualityThenKeyMatcher<Ptr<rt::c_void>>,
    >,
>;

pub type TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy = TemplateHashMapImpl<
    Ptr<rt::c_void>,
    Ptr<rt::c_void>,
    KeyEqualityMatcher<Ptr<rt::c_void>>,
    DefaultAllocationPolicy,
    TemplateHashMapImplImplDefaultAllocationPolicy<
        Ptr<rt::c_void>,
        Ptr<rt::c_void>,
        KeyEqualityMatcher<Ptr<rt::c_void>>,
    >,
>;

pub type TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy = TemplateHashMapImpl<
    Ptr<rt::c_void>,
    Ptr<rt::c_void>,
    KeyEqualityMatcher<Ptr<rt::c_void>>,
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
    pub map: Ptr<T>,
    pub capacity: u32,
    pub occupancy: u32,
    pub _of: PhantomData<(Key, Value, MatchFun)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T = AllocationPolicy> {
    pub base: T,
    pub map: Ptr<TemplateHashMapEntry<Key, Value>>,
    pub capacity: u32,
    pub occupancy: u32,
    pub _of: PhantomData<(MatchFun, AllocationPolicy)>,
}

rt::derives!([Key: Copy, Value: Copy, MatchFun: Copy, AllocationPolicy: Copy, T: Copy] TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T>, base: T);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImplImplZoneAllocationPolicy<Key, Value, MatchFun> {
    pub base_match_fun: MatchFun,
    pub base_allocation_policy: ZoneAllocationPolicy,
    pub map: Ptr<TemplateHashMapEntry<Key, Value>>,
    pub capacity: u32,
    pub occupancy: u32,
}

rt::derives!([Key: Copy, Value: Copy, MatchFun: Copy] TemplateHashMapImplImplZoneAllocationPolicy<Key, Value, MatchFun>, base_match_fun: MatchFun);

impl<Key: Copy, Value: Copy, MatchFun: Copy, T: Copy>
    TemplateHashMapImplImplDefaultAllocationPolicy<Key, Value, MatchFun, T>
{
    #[inline]
    pub unsafe fn new(match_: MatchFun, allocator: DefaultAllocationPolicy) -> Self {
        Self { map: Ptr::null(), capacity: 0, occupancy: 0, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn match_(&self) -> Ptr<MatchFun> { self.p().cast() }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<DefaultAllocationPolicy> { self.p().cast() }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy> TemplateHashMapImplImpl<Key, Value, MatchFun, ZoneAllocationPolicy> {
    #[inline]
    pub unsafe fn new(match_: MatchFun, allocator: ZoneAllocationPolicy) -> Self {
        Self { base: allocator, map: Ptr::null(), capacity: 0, occupancy: 0, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        *self.p().cast::<ZoneAllocationPolicy>().m() = other.base;
        self.m().map = other.map;
        self.m().capacity = other.capacity;
        self.m().occupancy = other.occupancy;
        other.m().map = Ptr::null();
        other.m().capacity = 0;
        other.m().occupancy = 0;
        self.p()
    }

    #[inline]
    pub unsafe fn match_mut(&self) -> Ptr<MatchFun> { self.p().cast() }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy> TemplateHashMapImplImplZoneAllocationPolicy<Key, Value, MatchFun> {
    #[inline]
    pub unsafe fn new(match_: MatchFun, allocator: ZoneAllocationPolicy) -> Self {
        Self { base_match_fun: match_, base_allocation_policy: allocator, map: Ptr::null(), capacity: 0, occupancy: 0 }
    }

    #[inline]
    pub unsafe fn match_(&self) -> Ptr<MatchFun> { self.p().cast() }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<ZoneAllocationPolicy> { self.base_allocation_policy.p() }
}

impl TemplateHashMapImplImplVoidHashEqualityThenKeyMatcher {
    #[inline]
    pub unsafe fn new(match_: HashEqualityThenKeyMatcher<Ptr<rt::c_void>>, allocator: DefaultAllocationPolicy) -> Self {
        Self { base: match_, map: Ptr::null(), capacity: 0, occupancy: 0, _of: PhantomData }
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, AllocationPolicy: Copy, T: Copy>
    TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T>
{
    #[inline]
    pub unsafe fn match_(&self) -> Ptr<MatchFun> { self.p().cast() }

    #[inline]
    pub unsafe fn allocator_mut(&self) -> Ptr<AllocationPolicy> { self.p().cast() }
}

impl TemplateHashMapImplImplVoidKeyEqualityMatcher {
    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<ZoneAllocationPolicy> { self.p().cast() }
}

/// The default capacity.  This is used by the call sites which want
/// to pass in a non-default AllocationPolicy but want to use the
/// default value of capacity specified by the implementation.
pub const DEFAULT_HASH_MAP_CAPACITY: u32 = 8;

impl TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.impl_.assign_move(other.impl_.p());
        self.p()
    }

    #[inline]
    pub unsafe fn allocator(&self) -> ZoneAllocationPolicy { *self.impl_.allocator() }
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
    pub unsafe fn invalidate(&self) {
        // DCHECK_NOT_NULL(impl_.map);
        self.impl_.assign_move(Ptr::to(
            &mut <TemplateHashMapImplImpl<Key, Value, MatchFun, ZoneAllocationPolicy>>::new(
                *self.impl_.match_mut(),
                ZoneAllocationPolicy::new(),
            ),
        ));
    }

    pub unsafe fn initialize(&self, capacity: u32) {
        // DCHECK(base::bits::is_power_of_two(capacity));
        self.m().impl_.map =
            self.impl_.allocator_mut().allocate_array::<TemplateHashMapEntry<Key, Value>>(capacity as usize);
        if self.impl_.map.is_null() {
            fatal!(c"Out of memory: HashMap::Initialize");
        }
        self.m().impl_.capacity = capacity;
        self.clear();
    }

    pub unsafe fn resize(&self)
    where
        TemplateHashMapEntry<Key, Value>: Exists + Hash,
        Self: Probe<Key, TemplateHashMapEntry<Key, Value>>,
    {
        let old_map = self.impl_.map;
        let mut n = self.occupancy();
        // Allocate larger map.
        self.initialize(self.capacity().wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if <TemplateHashMapEntry<Key, Value> as Exists>::exists(&entry) {
                let mut new_entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Value>>>::probe(
                    self,
                    entry.key.p(),
                    <TemplateHashMapEntry<Key, Value> as Hash>::hash(&entry),
                );
                new_entry = self.fill_empty_entry(
                    new_entry,
                    entry.key.p(),
                    entry.value,
                    <TemplateHashMapEntry<Key, Value> as Hash>::hash(&entry),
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
    pub unsafe fn occupancy(&self) -> u32 { self.impl_.occupancy }

    /// The capacity of the table. The implementation
    /// makes sure that occupancy is at most 80% of
    /// the table capacity.
    #[inline]
    pub unsafe fn capacity(&self) -> u32 { self.impl_.capacity }

    pub unsafe fn destroy(&self) {
        if !self.impl_.map.is_null() {
            self.impl_.allocator().delete_array(self.impl_.map, self.capacity() as usize);
        }
    }

    /// Empties the hash map (occupancy() == 0).
    pub unsafe fn clear(&self) {
        // Mark all entries as empty.
        rt::memset(self.impl_.map.cast::<rt::c_void>(), 0i32, (self.capacity() as usize).wrapping_mul(size_of::<T>()));
        self.m().impl_.occupancy = 0;
    }

    pub unsafe fn fill_empty_entry<const N: u32>(
        &self,
        mut entry: Ptr<T>,
        key: Ptr<Key>,
        value: Value,
        mut hash: u32,
    ) -> Ptr<T>
    where
        T: NewWithKey<Key, Value>,
        Self: Resize_2 + Probe<Key, T>,
    {
        // DCHECK(!entry->exists());
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= N;
        rt::new_at(entry, <T as NewWithKey<Key, Value>>::new(*key, value, hash));
        self.m().impl_.occupancy = self.impl_.occupancy.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if self.occupancy().wrapping_add(self.occupancy() / 4) >= self.capacity() {
            <Self as Resize_2>::resize(self);
            entry = <Self as Probe<Key, T>>::probe(self, key, hash);
        }
        entry
    }

    pub unsafe fn initialize(&self, capacity: u32) {
        // DCHECK(base::bits::is_power_of_two(capacity));
        self.m().impl_.map = self.impl_.allocator().allocate_array::<T>(capacity as usize);
        if self.impl_.map.is_null() {
            fatal!(c"Out of memory: HashMap::Initialize");
        }
        self.m().impl_.capacity = capacity;
        self.clear();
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
    pub unsafe fn occupancy(&self) -> u32 { self.impl_.occupancy }

    #[inline]
    pub unsafe fn capacity(&self) -> u32 { self.impl_.capacity }

    #[inline]
    pub unsafe fn map_end(&self) -> Ptr<TemplateHashMapEntry<Key, Value>> {
        self.impl_.map.offset(self.impl_.capacity as isize)
    }

    pub unsafe fn clear(&self) {
        // Mark all entries as empty.
        rt::memset(
            self.impl_.map.cast::<rt::c_void>(),
            0i32,
            (self.capacity() as usize).wrapping_mul(size_of::<TemplateHashMapEntry<Key, Value>>()),
        );
        self.m().impl_.occupancy = 0;
    }

    /// Iteration
    ///
    /// for (Entry* p = map.Start(); p != nullptr; p = map.Next(p)) {
    ///   ...
    /// }
    ///
    /// If entries are inserted during iteration, the effect of
    /// calling Next() is undefined.
    pub unsafe fn start(&self) -> Ptr<TemplateHashMapEntry<Key, Value>>
    where
        TemplateHashMapEntry<Key, Value>: Exists,
    {
        self.next(self.impl_.map.sub(1))
    }

    pub unsafe fn fill_empty_entry(
        &self,
        mut entry: Ptr<TemplateHashMapEntry<Key, Value>>,
        key: Ptr<Key>,
        value: Value,
        mut hash: u32,
    ) -> Ptr<TemplateHashMapEntry<Key, Value>>
    where
        Self: Resize + Probe<Key, TemplateHashMapEntry<Key, Value>>,
    {
        // DCHECK(!entry->exists());
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= HASH_VALUE_MASK;
        rt::new_at(entry, TemplateHashMapEntry::new(*key, value, hash));
        self.m().impl_.occupancy = self.impl_.occupancy.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if self.occupancy().wrapping_add(self.occupancy() / 4) >= self.capacity() {
            <Self as Resize>::resize(self);
            entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Value>>>::probe(self, key, hash);
        }
        entry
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
    pub unsafe fn occupancy(&self) -> u32 { self.impl_.occupancy }

    #[inline]
    pub unsafe fn capacity(&self) -> u32 { self.impl_.capacity }

    pub unsafe fn clear(&self) {
        // Mark all entries as empty.
        rt::memset(
            self.impl_.map.cast::<rt::c_void>(),
            0i32,
            (self.capacity() as usize).wrapping_mul(size_of::<TemplateHashMapEntry<Key, Value>>()),
        );
        self.m().impl_.occupancy = 0;
    }

    pub unsafe fn fill_empty_entry(
        &self,
        mut entry: Ptr<TemplateHashMapEntry<Key, Value>>,
        key: Ptr<Key>,
        value: Value,
        mut hash: u32,
    ) -> Ptr<TemplateHashMapEntry<Key, Value>>
    where
        TemplateHashMapEntry<Key, Value>: Exists + Hash,
        Self: Probe<Key, TemplateHashMapEntry<Key, Value>>,
    {
        // DCHECK(!entry->exists());
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= HASH_VALUE_MASK;
        rt::new_at(entry, TemplateHashMapEntry::new(*key, value, hash));
        self.m().impl_.occupancy = self.impl_.occupancy.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if self.occupancy().wrapping_add(self.occupancy() / 4) >= self.capacity() {
            self.resize();
            entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Value>>>::probe(self, key, hash);
        }
        entry
    }

    pub unsafe fn initialize(&self, capacity: u32) {
        // DCHECK(base::bits::is_power_of_two(capacity));
        self.m().impl_.map =
            self.impl_.allocator().allocate_array::<TemplateHashMapEntry<Key, Value>>(capacity as usize);
        if self.impl_.map.is_null() {
            fatal!(c"Out of memory: HashMap::Initialize");
        }
        self.m().impl_.capacity = capacity;
        self.clear();
    }

    pub unsafe fn resize(&self)
    where
        TemplateHashMapEntry<Key, Value>: Exists + Hash,
        Self: Probe<Key, TemplateHashMapEntry<Key, Value>>,
    {
        let old_map = self.impl_.map;
        let mut n = self.occupancy();
        // Allocate larger map.
        self.initialize(self.capacity().wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if <TemplateHashMapEntry<Key, Value> as Exists>::exists(&entry) {
                let mut new_entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Value>>>::probe(
                    self,
                    entry.key.p(),
                    <TemplateHashMapEntry<Key, Value> as Hash>::hash(&entry),
                );
                new_entry = self.fill_empty_entry(
                    new_entry,
                    entry.key.p(),
                    entry.value,
                    <TemplateHashMapEntry<Key, Value> as Hash>::hash(&entry),
                );
                n -= 1;
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy {
    #[inline]
    pub unsafe fn map_end(&self) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>> {
        self.impl_.map.offset(self.impl_.capacity as isize)
    }

    /// If an entry with matching key is found, returns that entry.
    /// If no matching entry is found, a new entry is inserted with
    /// corresponding key, key hash, and default initialized value.
    pub unsafe fn lookup_or_insert_void(
        &self,
        key: Ptr<Ptr<rt::c_void>>,
        hash: u32,
    ) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>> {
        self.lookup_or_insert_with_value_func::<Ptr<rt::c_void>, { HASH_VALUE_MASK }>(
            key,
            hash,
            || -> Ptr<rt::c_void> { Ptr::null() },
        )
    }

    pub unsafe fn remove(&self, mut p: Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>) -> Ptr<rt::c_void> {
        // DCHECK_LE(impl_.map - 1, p);
        // DCHECK_LT(p, map_end());
        let value = p.value;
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
        // DCHECK(occupancy() < capacity());
        // p is the candidate entry to clear. q is used to scan forwards.
        let mut q = p; // Start at the entry to remove.
        loop {
            // Move q to the next entry.
            q = q.add(1);
            if q == self.map_end() {
                q = self.impl_.map;
            }
            // All entries between p and q have their initial position between p and q
            // and the entry p can be cleared without breaking the search for these
            // entries.
            if !q.exists_2() {
                break;
            }
            // Find the initial position for the entry at position q.
            let r = self.impl_.map.offset((q.hash() & self.capacity().wrapping_sub(1)) as isize);
            // If the entry at position q has its initial position outside the range
            // between p and q it can be moved forward to position p and will still be
            // found. There is now a new candidate entry for clearing.
            if (q > p && (r <= p || r > q)) || (q < p && (r <= p && r > q)) {
                p.assign(q);
                p = q;
            }
        }
        // Clear the entry which is allowed to en emptied.
        p.clear();
        self.m().impl_.occupancy = self.impl_.occupancy.wrapping_sub(1);
        value
    }

    pub unsafe fn start(&self) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>> {
        self.next(self.impl_.map.sub(1))
    }

    pub unsafe fn probe(
        &self,
        key: Ptr<Ptr<rt::c_void>>,
        mut hash: u32,
    ) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>> {
        hash &= 0x7FFFFFFF;
        // DCHECK(base::bits::is_power_of_two(capacity()));
        let mut i = (hash & self.capacity().wrapping_sub(1)) as usize;
        // DCHECK(i < capacity());
        // DCHECK(occupancy() < capacity());  // Guarantees loop termination.
        let map = self.impl_.map;
        while map.add(i).exists_2() && !self.impl_.match_().call(hash, map.add(i).hash(), *key, map.add(i).key) {
            i = i.wrapping_add(1) & self.capacity().wrapping_sub(1) as usize;
        }
        map.add(i)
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
    unsafe fn map_end(&self) -> Ptr<TemplateHashMapEntry<Key, Value>> {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            AllocationPolicy,
            TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T>,
        >::map_end(self)
    }
}

rt::forward!(TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy as MapEnd<Ptr<rt::c_void>, Ptr<rt::c_void>>: map_end(&self) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>> = Self::map_end);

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
    Ptr<rt::c_void>,
    Ptr<rt::c_void>,
    HashEqualityThenKeyMatcher<Ptr<rt::c_void>>,
    DefaultAllocationPolicy,
    HashEqualityThenKeyMatcher<Ptr<rt::c_void>>,
>;

pub type TemplateHashMapImplImplVoidKeyEqualityMatcher = TemplateHashMapImplImpl<
    Ptr<rt::c_void>,
    Ptr<rt::c_void>,
    KeyEqualityMatcher<Ptr<rt::c_void>>,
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

rt::forward!(TemplateHashMapImplImplVoidHashEqualityThenKeyMatcher as New<HashEqualityThenKeyMatcher<Ptr<rt::c_void>>, DefaultAllocationPolicy>: new(match_: HashEqualityThenKeyMatcher<Ptr<rt::c_void>>, allocator: DefaultAllocationPolicy) -> Self = Self::new);

pub trait New<MatchFun, AllocationPolicy>: Sized {
    unsafe fn new(match_: MatchFun, allocator: AllocationPolicy) -> Self;
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, AllocationPolicy: Copy, T: Copy>
    TemplateHashMapImpl<Key, Value, MatchFun, AllocationPolicy, T>
{
    /// initial_capacity is the size of the initial hash map;
    /// it must be a power of 2 (and thus must not be 0).
    pub unsafe fn construct_with_initial_capacity(
        &self,
        initial_capacity: u32,
        match_: MatchFun,
        allocator: AllocationPolicy,
    ) where
        T: New<MatchFun, AllocationPolicy>,
        Self: Initialize,
    {
        self.m().impl_ = <T as New<MatchFun, AllocationPolicy>>::new(match_, allocator);
        <Self as Initialize>::initialize(self, initial_capacity);
    }

    /// If an entry with matching key is found, returns that entry.
    /// Otherwise, nullptr is returned.
    pub unsafe fn lookup(&self, key: Ptr<Key>, hash: u32) -> Ptr<TemplateHashMapEntry<Key, Value>>
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, Value>>,
        TemplateHashMapEntry<Key, Value>: Exists,
    {
        let entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Value>>>::probe(self, key, hash);
        if <TemplateHashMapEntry<Key, Value> as Exists>::exists(&entry) { entry } else { Ptr::null() }
    }

    /// If an entry with matching key is found, returns that entry.
    /// If no matching entry is found, a new entry is inserted with
    /// corresponding key, key hash, and value created by func.
    pub unsafe fn lookup_or_insert_with_value_func<U: Copy, const N: u32>(
        &self,
        key: Ptr<Key>,
        hash: u32,
        value_func: impl Fn() -> U + Copy,
    ) -> Ptr<TemplateHashMapEntry<Key, Value>>
    where
        Self: LookupOrInsert<Key, U, Value, N>,
    {
        <Self as LookupOrInsert<Key, U, Value, N>>::lookup_or_insert(self, key, hash, move || *key, value_func)
    }

    pub unsafe fn next(&self, mut entry: Ptr<TemplateHashMapEntry<Key, Value>>) -> Ptr<TemplateHashMapEntry<Key, Value>>
    where
        Self: MapEnd<Key, Value>,
        TemplateHashMapEntry<Key, Value>: Exists,
    {
        let end = <Self as MapEnd<Key, Value>>::map_end(self);
        // DCHECK_LE(impl_.map - 1, entry);
        // DCHECK_LT(entry, map_end());
        entry = entry.add(1);
        while entry < end {
            if <TemplateHashMapEntry<Key, Value> as Exists>::exists(&entry) {
                return entry;
            }
            entry = entry.add(1);
        }
        Ptr::null()
    }
}

pub trait Initialize: Sized {
    unsafe fn initialize(&self, capacity: u32);
}

impl AstRawStringMap {
    /// Clones the given hashmap and creates a copy with the same entries.
    pub unsafe fn construct(&self, original: Ptr<Self>, allocator: DefaultAllocationPolicy) {
        self.m().impl_ = TemplateHashMapImplImplDefaultAllocationPolicy::<
            Ptr<AstRawString>,
            NoHashMapValue,
            AstRawStringMapMatcher,
            TemplateHashMapEntryAstRawString,
        >::new(*original.impl_.match_(), allocator);
        self.m().impl_.capacity = original.capacity();
        self.m().impl_.occupancy = original.occupancy();
        self.m().impl_.map =
            self.impl_.allocator().allocate_array::<TemplateHashMapEntryAstRawString>(self.capacity() as usize);
        rt::memcpy(
            self.impl_.map.cast::<rt::c_void>(),
            original.impl_.map.cast::<rt::c_void>(),
            (self.capacity() as usize).wrapping_mul(size_of::<TemplateHashMapEntryAstRawString>()),
        );
    }

    /// Heterogeneous version of LookupOrInsert, which allows a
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
        &self,
        lookup_key: Ptr<Ptr<AstRawString>>,
        hash: u32,
        key_func: impl Fn() -> Ptr<AstRawString> + Copy,
        value_func: impl Fn() -> NoHashMapValue + Copy,
    ) -> Ptr<TemplateHashMapEntryAstRawString> {
        // Find a matching entry.
        let entry = self.probe(lookup_key, hash);
        if entry.exists() {
            return entry;
        }
        self.fill_empty_entry::<{ TemplateHashMapEntryAstRawString::HASH_VALUE_MASK }>(
            entry,
            Ptr::to(&mut key_func()),
            value_func(),
            hash,
        )
    }

    pub unsafe fn insert_new(&self, key: Ptr<Ptr<AstRawString>>, hash: u32) -> Ptr<TemplateHashMapEntryAstRawString> {
        let entry = self.probe(key, hash);
        self.fill_empty_entry::<{ TemplateHashMapEntryAstRawString::HASH_VALUE_MASK }>(
            entry,
            key,
            rt::zeroed!(NoHashMapValue),
            hash,
        )
    }

    pub unsafe fn resize(&self) {
        let old_map = self.impl_.map;
        let old_capacity = self.capacity();
        let mut n = self.occupancy();
        // Allocate larger map.
        self.initialize(self.capacity().wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if entry.exists() {
                let mut new_entry = self.probe(entry.key.p(), entry.hash());
                new_entry = self.fill_empty_entry::<{ TemplateHashMapEntryAstRawString::HASH_VALUE_MASK }>(
                    new_entry,
                    entry.key.p(),
                    NoHashMapValue { _empty: 0 },
                    entry.hash(),
                );
                n -= 1;
            }
            entry = entry.add(1);
        }
        // Delete old map.
        self.impl_.allocator().delete_array(old_map, old_capacity as usize);
    }
}

impl<Key: Copy, T: Copy, MatchFun: Copy>
    TemplateHashMapImpl<
        Key,
        Ptr<T>,
        MatchFun,
        ZoneAllocationPolicy,
        TemplateHashMapImplImpl<Key, Ptr<T>, MatchFun, ZoneAllocationPolicy>,
    >
{
    pub unsafe fn construct(&self, original: Ptr<Self>, allocator: ZoneAllocationPolicy) {
        self.m().impl_ = <TemplateHashMapImplImpl<Key, Ptr<T>, MatchFun, ZoneAllocationPolicy>>::new(
            *original.impl_.match_(),
            allocator,
        );
        self.m().impl_.capacity = original.capacity();
        self.m().impl_.occupancy = original.occupancy();
        self.m().impl_.map =
            self.impl_.allocator_mut().allocate_array::<TemplateHashMapEntry<Key, Ptr<T>>>(self.capacity() as usize);
        rt::memcpy(
            self.impl_.map.cast::<rt::c_void>(),
            original.impl_.map.cast::<rt::c_void>(),
            (self.capacity() as usize).wrapping_mul(size_of::<TemplateHashMapEntry<Key, Ptr<T>>>()),
        );
    }
}

impl TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy {
    pub unsafe fn destroy(&self) {
        if !self.impl_.map.is_null() {
            self.impl_.allocator_mut().delete_array(self.impl_.map, self.capacity() as usize);
        }
    }

    pub unsafe fn probe(
        &self,
        key: Ptr<Ptr<rt::c_void>>,
        mut hash: u32,
    ) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>> {
        hash &= 0x7FFFFFFF;
        // DCHECK(base::bits::is_power_of_two(capacity()));
        let mut i = (hash & self.capacity().wrapping_sub(1)) as usize;
        // DCHECK(i < capacity());
        // DCHECK(occupancy() < capacity());  // Guarantees loop termination.
        let map = self.impl_.map;
        while map.add(i).exists_2() && !self.impl_.match_().call(hash, map.add(i).hash(), key, map.add(i).key.p()) {
            i = i.wrapping_add(1) & self.capacity().wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn initialize(&self, capacity: u32) {
        // DCHECK(base::bits::is_power_of_two(capacity));
        self.m().impl_.map = self
            .impl_
            .allocator_mut()
            .allocate_array::<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>(capacity as usize);
        if self.impl_.map.is_null() {
            fatal!(c"Out of memory: HashMap::Initialize");
        }
        self.m().impl_.capacity = capacity;
        self.clear();
    }

    pub unsafe fn resize(&self) {
        let old_map = self.impl_.map;
        let old_capacity = self.capacity();
        let mut n = self.occupancy();
        // Allocate larger map.
        self.initialize(self.capacity().wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if entry.exists_2() {
                let mut new_entry = self.probe(entry.key.p(), entry.hash());
                new_entry = self.fill_empty_entry(new_entry, entry.key.p(), entry.value, entry.hash());
                n -= 1;
            }
            entry = entry.add(1);
        }
        // Delete old map.
        self.impl_.allocator_mut().delete_array(old_map, old_capacity as usize);
    }
}

pub trait Exists: Sized {
    unsafe fn exists(&self) -> bool;
}

pub trait Probe<Key, T>: Sized {
    unsafe fn probe(&self, key: Ptr<Key>, hash: u32) -> Ptr<T>;
}

impl TemplateHashMapImplIsizeUsize {
    pub unsafe fn lookup_or_insert(&self, key: Ptr<usize>, hash: u32) -> Ptr<TemplateHashMapEntry<usize, u32>> {
        self.lookup_or_insert_with_value_func::<u32, 0>(key, hash, || -> u32 { 0 })
    }

    pub unsafe fn lookup_or_insert_with_key_func(
        &self,
        lookup_key: Ptr<usize>,
        hash: u32,
        key_func: impl Fn() -> usize + Copy,
        value_func: impl Fn() -> u32 + Copy,
    ) -> Ptr<TemplateHashMapEntry<usize, u32>> {
        // Find a matching entry.
        let entry = self.probe(lookup_key, hash);
        if entry.exists() {
            return entry;
        }
        self.fill_empty_entry::<{ HASH_VALUE_MASK }>(entry, Ptr::to(&mut key_func()), value_func(), hash)
    }

    pub unsafe fn probe(&self, key: Ptr<usize>, mut hash: u32) -> Ptr<TemplateHashMapEntry<usize, u32>> {
        hash &= 0x7FFFFFFF;
        // DCHECK(base::bits::is_power_of_two(capacity()));
        let mut i = (hash & self.capacity().wrapping_sub(1)) as usize;
        // DCHECK(i < capacity());
        // DCHECK(occupancy() < capacity());  // Guarantees loop termination.
        let map = self.impl_.map;
        while map.add(i).exists()
            && !self.impl_.match_().call(hash, map.add(i).hash_2(), *key as isize, map.add(i).key as isize)
        {
            i = i.wrapping_add(1) & self.capacity().wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImplNameComparator {
    pub unsafe fn lookup_or_insert(
        &self,
        key: Ptr<Handle_2<Name>>,
        hash: u32,
    ) -> Ptr<TemplateHashMapEntry<Handle_2<Name>, i32>> {
        self.lookup_or_insert_with_value_func::<i32, 0>(key, hash, || -> i32 { 0 })
    }

    pub unsafe fn lookup_or_insert_with_key_func(
        &self,
        lookup_key: Ptr<Handle_2<Name>>,
        hash: u32,
        key_func: impl Fn() -> Handle_2<Name> + Copy,
        value_func: impl Fn() -> i32 + Copy,
    ) -> Ptr<TemplateHashMapEntry<Handle_2<Name>, i32>> {
        // Find a matching entry.
        let entry = self.probe(lookup_key, hash);
        if entry.exists() {
            return entry;
        }
        self.fill_empty_entry(entry, Ptr::to(&mut key_func()), value_func(), hash)
    }

    pub unsafe fn probe(
        &self,
        key: Ptr<Handle_2<Name>>,
        mut hash: u32,
    ) -> Ptr<TemplateHashMapEntry<Handle_2<Name>, i32>> {
        hash &= 0x7FFFFFFF;
        // DCHECK(base::bits::is_power_of_two(capacity()));
        let mut i = (hash & self.capacity().wrapping_sub(1)) as usize;
        // DCHECK(i < capacity());
        // DCHECK(occupancy() < capacity());  // Guarantees loop termination.
        let map = self.impl_.map;
        while map.add(i).exists()
            && !self.impl_.match_().call(
                hash,
                map.add(i).hash_2(),
                DirectHandle::from_handle(*key),
                DirectHandle::from_handle(map.add(i).key),
            )
        {
            i = i.wrapping_add(1) & self.capacity().wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImplHandleValueEqual {
    pub unsafe fn lookup_or_insert(
        &self,
        key: Ptr<Handle<UnionContextCell>>,
        hash: u32,
    ) -> Ptr<TemplateHashMapEntryMap> {
        self.lookup_or_insert_with_value_func::<Flags<u32, u32, u32>, 0>(key, hash, || Flags::<u32, u32, u32>::new())
    }

    pub unsafe fn lookup_or_insert_with_key_func(
        &self,
        lookup_key: Ptr<Handle<UnionContextCell>>,
        hash: u32,
        key_func: impl Fn() -> Handle<UnionContextCell> + Copy,
        value_func: impl Fn() -> Flags<u32, u32, u32> + Copy,
    ) -> Ptr<TemplateHashMapEntryMap> {
        // Find a matching entry.
        let entry = self.probe(lookup_key, hash);
        if entry.exists() {
            return entry;
        }
        self.fill_empty_entry(entry, Ptr::to(&mut key_func()), value_func(), hash)
    }

    pub unsafe fn probe(&self, key: Ptr<Handle<UnionContextCell>>, mut hash: u32) -> Ptr<TemplateHashMapEntryMap> {
        hash &= 0x7FFFFFFF;
        // DCHECK(base::bits::is_power_of_two(capacity()));
        let mut i = (hash & self.capacity().wrapping_sub(1)) as usize;
        // DCHECK(i < capacity());
        // DCHECK(occupancy() < capacity());  // Guarantees loop termination.
        let map = self.impl_.map;
        while map.add(i).exists()
            && !self.impl_.match_().call(hash, map.add(i).hash_2(), DirectHandle::from_handle(*key), map.add(i).key)
        {
            i = i.wrapping_add(1) & self.capacity().wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl<MatchFun: Copy, AllocationPolicy: Copy, T: Copy>
    TemplateHashMapImpl<Ptr<rt::c_void>, Ptr<rt::c_void>, MatchFun, AllocationPolicy, T>
{
    pub unsafe fn lookup_or_insert(
        &self,
        key: Ptr<Ptr<rt::c_void>>,
        hash: u32,
    ) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>
    where
        Self: Probe<Ptr<rt::c_void>, TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>
            + FillEmptyEntry<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>, Ptr<rt::c_void>, Ptr<rt::c_void>, 0>,
    {
        self.lookup_or_insert_with_value_func::<Ptr<rt::c_void>, 0>(key, hash, || -> Ptr<rt::c_void> { Ptr::null() })
    }

    pub unsafe fn lookup_or_insert_with_key_func<const N: u32>(
        &self,
        lookup_key: Ptr<Ptr<rt::c_void>>,
        hash: u32,
        key_func: impl Fn() -> Ptr<rt::c_void> + Copy,
        value_func: impl Fn() -> Ptr<rt::c_void> + Copy,
    ) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>
    where
        Self: Probe<Ptr<rt::c_void>, TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>
            + FillEmptyEntry<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>, Ptr<rt::c_void>, Ptr<rt::c_void>, N>,
    {
        // Find a matching entry.
        let entry = <Self as Probe<Ptr<rt::c_void>, TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>>::probe(
            self, lookup_key, hash,
        );
        if entry.exists_2() {
            return entry;
        }
        <Self as FillEmptyEntry<
            TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>,
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            N,
        >>::fill_empty_entry(self, entry, Ptr::to(&mut key_func()), value_func(), hash)
    }
}

pub trait LookupOrInsert<Key, T, Value, const N: u32>: Sized {
    unsafe fn lookup_or_insert(
        &self,
        lookup_key: Ptr<Key>,
        hash: u32,
        key_func: impl Fn() -> Key + Copy,
        value_func: impl Fn() -> T + Copy,
    ) -> Ptr<TemplateHashMapEntry<Key, Value>>;
}

impl TemplateHashMapImplIsizeIsize {
    pub unsafe fn lookup_or_insert_with_key_func(
        &self,
        lookup_key: Ptr<isize>,
        hash: u32,
        key_func: impl Fn() -> isize + Copy,
        value_func: impl Fn() -> u32 + Copy,
    ) -> Ptr<TemplateHashMapEntry<isize, u32>> {
        // Find a matching entry.
        let entry = self.probe(lookup_key, hash);
        if entry.exists() {
            return entry;
        }
        self.fill_empty_entry(entry, Ptr::to(&mut key_func()), value_func(), hash)
    }
}

impl TemplateHashMapImplLiteral {
    pub unsafe fn lookup_or_insert_with_key_func(
        &self,
        lookup_key: Ptr<Ptr<Literal>>,
        hash: u32,
        key_func: impl Fn() -> Ptr<Literal> + Copy,
        value_func: impl Fn() -> i32 + Copy,
    ) -> Ptr<TemplateHashMapEntry<Ptr<Literal>, i32>> {
        // Find a matching entry.
        let entry = self.probe(lookup_key, hash);
        if entry.exists() {
            return entry;
        }
        self.fill_empty_entry(entry, Ptr::to(&mut key_func()), value_func(), hash)
    }
}

impl TemplateHashMapImplObject {
    pub unsafe fn lookup_or_insert_with_key_func(
        &self,
        lookup_key: Ptr<Tagged<SharedFunctionInfo>>,
        hash: u32,
        key_func: impl Fn() -> Tagged<SharedFunctionInfo> + Copy,
        value_func: impl Fn() -> i32 + Copy,
    ) -> Ptr<TemplateHashMapEntry<Tagged<SharedFunctionInfo>, u32>> {
        // Find a matching entry.
        let entry = self.probe(lookup_key, hash);
        if entry.exists() {
            return entry;
        }
        self.fill_empty_entry::<{ HASH_VALUE_MASK }>(entry, Ptr::to(&mut key_func()), value_func() as u32, hash)
    }

    pub unsafe fn probe(
        &self,
        key: Ptr<Tagged<SharedFunctionInfo>>,
        mut hash: u32,
    ) -> Ptr<TemplateHashMapEntry<Tagged<SharedFunctionInfo>, u32>> {
        hash &= 0x7FFFFFFF;
        // DCHECK(base::bits::is_power_of_two(capacity()));
        let mut i = (hash & self.capacity().wrapping_sub(1)) as usize;
        // DCHECK(i < capacity());
        // DCHECK(occupancy() < capacity());  // Guarantees loop termination.
        let map = self.impl_.map;
        while map.add(i).exists()
            && !self.impl_.match_().call(
                hash,
                map.add(i).hash_2(),
                TaggedObject::from_tagged_impl(key.base.base),
                TaggedObject::from_tagged_impl(map.add(i).key.base.base),
            )
        {
            i = i.wrapping_add(1) & self.capacity().wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

pub trait FillEmptyEntry<T, Key, Value, const N: u32>: Sized {
    unsafe fn fill_empty_entry(&self, entry: Ptr<T>, key: Ptr<Key>, value: Value, hash: u32) -> Ptr<T>;
}

impl LookupOrInsert<isize, u32, u32, 0> for TemplateHashMapImplIsizeIsize {
    #[inline(always)]
    unsafe fn lookup_or_insert(
        &self,
        lookup_key: Ptr<isize>,
        hash: u32,
        key_func: impl Fn() -> isize + Copy,
        value_func: impl Fn() -> u32 + Copy,
    ) -> Ptr<TemplateHashMapEntry<isize, u32>> {
        TemplateHashMapImplIsizeIsize::lookup_or_insert_with_key_func(self, lookup_key, hash, key_func, value_func)
    }
}

rt::forward!(TemplateHashMapImplIsizeUsize as LookupOrInsert<usize, u32, u32, 0>: lookup_or_insert(&self, lookup_key: Ptr<usize>, hash: u32, key_func: impl Fn() -> usize + Copy, value_func: impl Fn() -> u32 + Copy) -> Ptr<TemplateHashMapEntry<usize, u32>> = Self::lookup_or_insert_with_key_func);
rt::forward!(TemplateHashMapImplNameComparator as LookupOrInsert<Handle_2<Name>, i32, i32, 0>: lookup_or_insert(&self, lookup_key: Ptr<Handle_2<Name>>, hash: u32, key_func: impl Fn() -> Handle_2<Name> + Copy, value_func: impl Fn() -> i32 + Copy) -> Ptr<TemplateHashMapEntry<Handle_2<Name>, i32>> = Self::lookup_or_insert_with_key_func);
rt::forward!(TemplateHashMapImplHandleValueEqual as LookupOrInsert<Handle<UnionContextCell>, Flags<u32, u32, u32>, Flags<u32, u32, u32>, 0>: lookup_or_insert(&self, lookup_key: Ptr<Handle<UnionContextCell>>, hash: u32, key_func: impl Fn() -> Handle<UnionContextCell> + Copy, value_func: impl Fn() -> Flags<u32, u32, u32> + Copy) -> Ptr<TemplateHashMapEntryMap> = Self::lookup_or_insert_with_key_func);
rt::forward!(TemplateHashMapImplLiteral as LookupOrInsert<Ptr<Literal>, i32, i32, 0>: lookup_or_insert(&self, lookup_key: Ptr<Ptr<Literal>>, hash: u32, key_func: impl Fn() -> Ptr<Literal> + Copy, value_func: impl Fn() -> i32 + Copy) -> Ptr<TemplateHashMapEntry<Ptr<Literal>, i32>> = Self::lookup_or_insert_with_key_func);
rt::forward!(TemplateHashMapImplObject as LookupOrInsert<Tagged<SharedFunctionInfo>, i32, u32, 0>: lookup_or_insert(&self, lookup_key: Ptr<Tagged<SharedFunctionInfo>>, hash: u32, key_func: impl Fn() -> Tagged<SharedFunctionInfo> + Copy, value_func: impl Fn() -> i32 + Copy) -> Ptr<TemplateHashMapEntry<Tagged<SharedFunctionInfo>, u32>> = Self::lookup_or_insert_with_key_func);

impl<MatchFun: Copy, AllocationPolicy: Copy, T: Copy, const N: u32>
    LookupOrInsert<Ptr<rt::c_void>, Ptr<rt::c_void>, Ptr<rt::c_void>, N>
    for TemplateHashMapImpl<Ptr<rt::c_void>, Ptr<rt::c_void>, MatchFun, AllocationPolicy, T>
where
    Self: Probe<Ptr<rt::c_void>, TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>
        + FillEmptyEntry<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>, Ptr<rt::c_void>, Ptr<rt::c_void>, N>,
{
    #[inline(always)]
    unsafe fn lookup_or_insert(
        &self,
        lookup_key: Ptr<Ptr<rt::c_void>>,
        hash: u32,
        key_func: impl Fn() -> Ptr<rt::c_void> + Copy,
        value_func: impl Fn() -> Ptr<rt::c_void> + Copy,
    ) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>> {
        TemplateHashMapImpl::<Ptr<rt::c_void>, Ptr<rt::c_void>, MatchFun, AllocationPolicy, T>::lookup_or_insert_with_key_func::<N>(self, lookup_key, hash, key_func, value_func)
    }
}

impl<Key: Copy, T: Copy, MatchFun: Copy, AllocationPolicy: Copy, U: Copy>
    TemplateHashMapImpl<
        Key,
        Ptr<T>,
        MatchFun,
        AllocationPolicy,
        TemplateHashMapImplImpl<Key, Ptr<T>, MatchFun, AllocationPolicy, U>,
    >
{
    pub unsafe fn insert_new(&self, key: Ptr<Key>, hash: u32) -> Ptr<TemplateHashMapEntry<Key, Ptr<T>>>
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, Ptr<T>>> + Resize,
    {
        let entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Ptr<T>>>>::probe(self, key, hash);
        self.fill_empty_entry(entry, key, Ptr::null(), hash)
    }

    pub unsafe fn remove(&self, mut p: Ptr<TemplateHashMapEntry<Key, Ptr<T>>>) -> Ptr<T> {
        // DCHECK_LE(impl_.map - 1, p);
        // DCHECK_LT(p, map_end());
        let value = p.value;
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
        // DCHECK(occupancy() < capacity());
        // p is the candidate entry to clear. q is used to scan forwards.
        let mut q = p; // Start at the entry to remove.
        loop {
            // Move q to the next entry.
            q = q.add(1);
            if q == self.map_end() {
                q = self.impl_.map;
            }
            // All entries between p and q have their initial position between p and q
            // and the entry p can be cleared without breaking the search for these
            // entries.
            if !q.exists_2() {
                break;
            }
            // Find the initial position for the entry at position q.
            let r = self.impl_.map.offset((q.hash() & self.capacity().wrapping_sub(1)) as isize);
            // If the entry at position q has its initial position outside the range
            // between p and q it can be moved forward to position p and will still be
            // found. There is now a new candidate entry for clearing.
            if (q > p && (r <= p || r > q)) || (q < p && (r <= p && r > q)) {
                p.assign(q);
                p = q;
            }
        }
        // Clear the entry which is allowed to en emptied.
        p.clear();
        self.m().impl_.occupancy = self.impl_.occupancy.wrapping_sub(1);
        value
    }
}

impl<Key: Copy, T: Copy, MatchFun: Copy, AllocationPolicy: Copy, U: Copy>
    TemplateHashMapImpl<Key, Ptr<T>, MatchFun, AllocationPolicy, U>
{
    /// Removes the entry with matching key.
    /// It returns the value of the deleted entry
    /// or null if there is no value for such key.
    pub unsafe fn remove_key(&self, key: Ptr<Key>, hash: u32) -> Ptr<T>
    where
        Self: Probe<Key, TemplateHashMapEntry<Key, Ptr<T>>> + Remove<Key, T>,
    {
        // Lookup the entry for the key to remove.
        let p = <Self as Probe<Key, TemplateHashMapEntry<Key, Ptr<T>>>>::probe(self, key, hash);
        if !p.exists_2() {
            // Key not found nothing to remove.
            return Ptr::null();
        }
        <Self as Remove<Key, T>>::remove(self, p)
    }
}

pub trait Remove<Key, T>: Sized {
    unsafe fn remove(&self, p: Ptr<TemplateHashMapEntry<Key, Ptr<T>>>) -> Ptr<T>;
}

impl<Key: Copy, T: Copy, MatchFun: Copy, AllocationPolicy: Copy, U: Copy> Remove<Key, T>
    for TemplateHashMapImpl<
        Key,
        Ptr<T>,
        MatchFun,
        AllocationPolicy,
        TemplateHashMapImplImpl<Key, Ptr<T>, MatchFun, AllocationPolicy, U>,
    >
{
    #[inline(always)]
    unsafe fn remove(&self, p: Ptr<TemplateHashMapEntry<Key, Ptr<T>>>) -> Ptr<T> {
        TemplateHashMapImpl::<
            Key,
            Ptr<T>,
            MatchFun,
            AllocationPolicy,
            TemplateHashMapImplImpl<Key, Ptr<T>, MatchFun, AllocationPolicy, U>,
        >::remove(self, p)
    }
}

rt::forward!(TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy as Remove<Ptr<rt::c_void>, rt::c_void>: remove(&self, p: Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>) -> Ptr<rt::c_void> = Self::remove);

pub trait MapEnd<Key, Value>: Sized {
    unsafe fn map_end(&self) -> Ptr<TemplateHashMapEntry<Key, Value>>;
}

pub trait Hash: Sized {
    unsafe fn hash(&self) -> u32;
}

impl AstRawStringMap {
    pub unsafe fn probe(&self, key: Ptr<Ptr<AstRawString>>, mut hash: u32) -> Ptr<TemplateHashMapEntryAstRawString> {
        hash &= 0x7FFFFFFF;
        // DCHECK(base::bits::is_power_of_two(capacity()));
        let mut i = (hash & self.capacity().wrapping_sub(1)) as usize;
        // DCHECK(i < capacity());
        // DCHECK(occupancy() < capacity());  // Guarantees loop termination.
        let map = self.impl_.map;
        while map.add(i).exists() && !self.impl_.match_().call(hash, map.add(i).hash(), *key, map.add(i).key) {
            i = i.wrapping_add(1) & self.capacity().wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl<Key: Copy, Value: Copy>
    TemplateHashMapImpl<
        Key,
        Value,
        KeyEqualityMatcher<Key>,
        ZoneAllocationPolicy,
        TemplateHashMapImplImpl<Key, Value, KeyEqualityMatcher<Key>, ZoneAllocationPolicy>,
    >
{
    pub unsafe fn probe(&self, key: Ptr<Key>, mut hash: u32) -> Ptr<TemplateHashMapEntry<Key, Value>>
    where
        TemplateHashMapEntry<Key, Value>: Exists + Hash,
        KeyEqualityMatcher<Key>: CallIsize<Key>,
    {
        hash &= 0x7FFFFFFF;
        // DCHECK(base::bits::is_power_of_two(capacity()));
        let mut i = (hash & self.capacity().wrapping_sub(1)) as usize;
        // DCHECK(i < capacity());
        // DCHECK(occupancy() < capacity());  // Guarantees loop termination.
        let map = self.impl_.map;
        while <TemplateHashMapEntry<Key, Value> as Exists>::exists(&map.add(i))
            && !<KeyEqualityMatcher<Key> as CallIsize<Key>>::call(
                &self.impl_.match_(),
                hash,
                <TemplateHashMapEntry<Key, Value> as Hash>::hash(&map.add(i)),
                *key,
                map.add(i).key,
            )
        {
            i = i.wrapping_add(1) & self.capacity().wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImplAddressMatcher {
    pub unsafe fn probe(&self, key: Ptr<usize>, mut hash: u32) -> Ptr<TemplateHashMapEntry<usize, Ptr<ObjectData>>> {
        hash &= 0x7FFFFFFF;
        // DCHECK(base::bits::is_power_of_two(capacity()));
        let mut i = (hash & self.capacity().wrapping_sub(1)) as usize;
        // DCHECK(i < capacity());
        // DCHECK(occupancy() < capacity());  // Guarantees loop termination.
        let map = self.impl_.map;
        while map.add(i).exists_2() && !self.impl_.match_().call(hash, map.add(i).hash(), *key, map.add(i).key) {
            i = i.wrapping_add(1) & self.capacity().wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl<T: Copy, Value: Copy>
    TemplateHashMapImpl<
        Ptr<T>,
        Value,
        HashEqualityThenKeyMatcher<Ptr<T>>,
        ZoneAllocationPolicy,
        TemplateHashMapImplImplZoneAllocationPolicy<Ptr<T>, Value, HashEqualityThenKeyMatcher<Ptr<T>>>,
    >
{
    pub unsafe fn probe(&self, key: Ptr<Ptr<T>>, mut hash: u32) -> Ptr<TemplateHashMapEntry<Ptr<T>, Value>>
    where
        TemplateHashMapEntry<Ptr<T>, Value>: Exists + Hash,
        HashEqualityThenKeyMatcher<Ptr<T>>: Call<T>,
    {
        hash &= 0x7FFFFFFF;
        // DCHECK(base::bits::is_power_of_two(capacity()));
        let mut i = (hash & self.capacity().wrapping_sub(1)) as usize;
        // DCHECK(i < capacity());
        // DCHECK(occupancy() < capacity());  // Guarantees loop termination.
        let map = self.impl_.map;
        while <TemplateHashMapEntry<Ptr<T>, Value> as Exists>::exists(&map.add(i))
            && !<HashEqualityThenKeyMatcher<Ptr<T>> as Call<T>>::call(
                &self.impl_.match_(),
                hash,
                <TemplateHashMapEntry<Ptr<T>, Value> as Hash>::hash(&map.add(i)),
                key,
                map.add(i).key.p(),
            )
        {
            i = i.wrapping_add(1) & self.capacity().wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

pub trait Call<T>: Sized {
    unsafe fn call(&self, hash1: u32, hash2: u32, key1: Ptr<Ptr<T>>, key2: Ptr<Ptr<T>>) -> bool;
}

pub trait CallIsize<Key>: Sized {
    unsafe fn call(&self, hash1: u32, hash2: u32, key1: Key, key2: Key) -> bool;
}

impl Probe<Ptr<AstRawString>, TemplateHashMapEntryAstRawString> for AstRawStringMap {
    #[inline(always)]
    unsafe fn probe(&self, key: Ptr<Ptr<AstRawString>>, hash: u32) -> Ptr<TemplateHashMapEntryAstRawString> {
        AstRawStringMap::probe(self, key, hash)
    }
}

impl<Key: Copy, Value: Copy> Probe<Key, TemplateHashMapEntry<Key, Value>>
    for TemplateHashMapImpl<
        Key,
        Value,
        KeyEqualityMatcher<Key>,
        ZoneAllocationPolicy,
        TemplateHashMapImplImpl<Key, Value, KeyEqualityMatcher<Key>, ZoneAllocationPolicy>,
    >
where
    TemplateHashMapEntry<Key, Value>: Exists + Hash,
    KeyEqualityMatcher<Key>: CallIsize<Key>,
{
    #[inline(always)]
    unsafe fn probe(&self, key: Ptr<Key>, hash: u32) -> Ptr<TemplateHashMapEntry<Key, Value>> {
        TemplateHashMapImpl::<
            Key,
            Value,
            KeyEqualityMatcher<Key>,
            ZoneAllocationPolicy,
            TemplateHashMapImplImpl<Key, Value, KeyEqualityMatcher<Key>, ZoneAllocationPolicy>,
        >::probe(self, key, hash)
    }
}

rt::forward!(TemplateHashMapImplIsizeUsize as Probe<usize, TemplateHashMapEntry<usize, u32>>: probe(&self, key: Ptr<usize>, hash: u32) -> Ptr<TemplateHashMapEntry<usize, u32>> = Self::probe);
rt::forward!(TemplateHashMapImplAddressMatcher as Probe<usize, TemplateHashMapEntry<usize, Ptr<ObjectData>>>: probe(&self, key: Ptr<usize>, hash: u32) -> Ptr<TemplateHashMapEntry<usize, Ptr<ObjectData>>> = Self::probe);
rt::forward!(TemplateHashMapImplNameComparator as Probe<Handle_2<Name>, TemplateHashMapEntry<Handle_2<Name>, i32>>: probe(&self, key: Ptr<Handle_2<Name>>, hash: u32) -> Ptr<TemplateHashMapEntry<Handle_2<Name>, i32>> = Self::probe);
rt::forward!(TemplateHashMapImplHandleValueEqual as Probe<Handle<UnionContextCell>, TemplateHashMapEntryMap>: probe(&self, key: Ptr<Handle<UnionContextCell>>, hash: u32) -> Ptr<TemplateHashMapEntryMap> = Self::probe);

impl<T: Copy, Value: Copy> Probe<Ptr<T>, TemplateHashMapEntry<Ptr<T>, Value>>
    for TemplateHashMapImpl<
        Ptr<T>,
        Value,
        HashEqualityThenKeyMatcher<Ptr<T>>,
        ZoneAllocationPolicy,
        TemplateHashMapImplImplZoneAllocationPolicy<Ptr<T>, Value, HashEqualityThenKeyMatcher<Ptr<T>>>,
    >
where
    TemplateHashMapEntry<Ptr<T>, Value>: Exists + Hash,
    HashEqualityThenKeyMatcher<Ptr<T>>: Call<T>,
{
    #[inline(always)]
    unsafe fn probe(&self, key: Ptr<Ptr<T>>, hash: u32) -> Ptr<TemplateHashMapEntry<Ptr<T>, Value>> {
        TemplateHashMapImpl::<
            Ptr<T>,
            Value,
            HashEqualityThenKeyMatcher<Ptr<T>>,
            ZoneAllocationPolicy,
            TemplateHashMapImplImplZoneAllocationPolicy<Ptr<T>, Value, HashEqualityThenKeyMatcher<Ptr<T>>>,
        >::probe(self, key, hash)
    }
}

rt::forward!(TemplateHashMapImplObject as Probe<Tagged<SharedFunctionInfo>, TemplateHashMapEntry<Tagged<SharedFunctionInfo>, u32>>: probe(&self, key: Ptr<Tagged<SharedFunctionInfo>>, hash: u32) -> Ptr<TemplateHashMapEntry<Tagged<SharedFunctionInfo>, u32>> = Self::probe);
rt::forward!(TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy as Probe<Ptr<rt::c_void>, TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>: probe(&self, key: Ptr<Ptr<rt::c_void>>, hash: u32) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>> = Self::probe);
rt::forward!(TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy as Probe<Ptr<rt::c_void>, TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>: probe(&self, key: Ptr<Ptr<rt::c_void>>, hash: u32) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>> = Self::probe);

pub trait NewWithKey<Key, Value>: Sized {
    unsafe fn new(key: Key, value: Value, hash: u32) -> Self;
}

pub trait Resize_2: Sized {
    unsafe fn resize(&self);
}

pub trait Resize: Sized {
    unsafe fn resize(&self);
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
    unsafe fn fill_empty_entry(&self, entry: Ptr<T>, key: Ptr<Key>, value: Value, hash: u32) -> Ptr<T> {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            DefaultAllocationPolicy,
            TemplateHashMapImplImplDefaultAllocationPolicy<Key, Value, MatchFun, T>,
        >::fill_empty_entry::<N>(self, entry, key, value, hash)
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
        &self,
        entry: Ptr<TemplateHashMapEntry<Key, Value>>,
        key: Ptr<Key>,
        value: Value,
        hash: u32,
    ) -> Ptr<TemplateHashMapEntry<Key, Value>> {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            AllocationPolicy,
            TemplateHashMapImplImpl<Key, Value, MatchFun, AllocationPolicy, T>,
        >::fill_empty_entry(self, entry, key, value, hash)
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
    TemplateHashMapEntry<Key, Value>: Exists + Hash,
    Self: Probe<Key, TemplateHashMapEntry<Key, Value>>,
{
    #[inline(always)]
    unsafe fn fill_empty_entry(
        &self,
        entry: Ptr<TemplateHashMapEntry<Key, Value>>,
        key: Ptr<Key>,
        value: Value,
        hash: u32,
    ) -> Ptr<TemplateHashMapEntry<Key, Value>> {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            ZoneAllocationPolicy,
            TemplateHashMapImplImplZoneAllocationPolicy<Key, Value, MatchFun>,
        >::fill_empty_entry(self, entry, key, value, hash)
    }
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
    unsafe fn initialize(&self, capacity: u32) {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            DefaultAllocationPolicy,
            TemplateHashMapImplImplDefaultAllocationPolicy<Key, Value, MatchFun, T>,
        >::initialize(self, capacity)
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy> Initialize
    for TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        ZoneAllocationPolicy,
        TemplateHashMapImplImpl<Key, Value, MatchFun, ZoneAllocationPolicy>,
    >
{
    #[inline(always)]
    unsafe fn initialize(&self, capacity: u32) {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            ZoneAllocationPolicy,
            TemplateHashMapImplImpl<Key, Value, MatchFun, ZoneAllocationPolicy>,
        >::initialize(self, capacity)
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
    unsafe fn initialize(&self, capacity: u32) {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            ZoneAllocationPolicy,
            TemplateHashMapImplImplZoneAllocationPolicy<Key, Value, MatchFun>,
        >::initialize(self, capacity)
    }
}

rt::forward!(TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy as Initialize: initialize(&self, capacity: u32) = Self::initialize);

impl<Key: Copy, Value: Copy, T: Copy>
    TemplateHashMapImpl<
        Key,
        Value,
        KeyEqualityMatcher<T>,
        DefaultAllocationPolicy,
        TemplateHashMapImplImplDefaultAllocationPolicy<
            Key,
            Value,
            KeyEqualityMatcher<T>,
            TemplateHashMapEntry<Key, Value>,
        >,
    >
{
    pub unsafe fn resize(&self)
    where
        TemplateHashMapEntry<Key, Value>: Exists + Hash,
        Self: Probe<Key, TemplateHashMapEntry<Key, Value>>,
    {
        let old_map = self.impl_.map;
        let old_capacity = self.capacity();
        let mut n = self.occupancy();
        // Allocate larger map.
        self.initialize(self.capacity().wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if <TemplateHashMapEntry<Key, Value> as Exists>::exists(&entry) {
                let mut new_entry = <Self as Probe<Key, TemplateHashMapEntry<Key, Value>>>::probe(
                    self,
                    entry.key.p(),
                    <TemplateHashMapEntry<Key, Value> as Hash>::hash(&entry),
                );
                new_entry = self.fill_empty_entry::<{ HASH_VALUE_MASK }>(
                    new_entry,
                    entry.key.p(),
                    entry.value,
                    <TemplateHashMapEntry<Key, Value> as Hash>::hash(&entry),
                );
                n -= 1;
            }
            entry = entry.add(1);
        }
        // Delete old map.
        self.impl_.allocator().delete_array(old_map, old_capacity as usize);
    }
}

rt::forward!(AstRawStringMap as Resize_2: resize(&self) = Self::resize);

impl<Key: Copy, Value: Copy, MatchFun: Copy> Resize
    for TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        ZoneAllocationPolicy,
        TemplateHashMapImplImpl<Key, Value, MatchFun, ZoneAllocationPolicy>,
    >
where
    TemplateHashMapEntry<Key, Value>: Exists + Hash,
    Self: Probe<Key, TemplateHashMapEntry<Key, Value>>,
{
    #[inline(always)]
    unsafe fn resize(&self) {
        TemplateHashMapImpl::<
            Key,
            Value,
            MatchFun,
            ZoneAllocationPolicy,
            TemplateHashMapImplImpl<Key, Value, MatchFun, ZoneAllocationPolicy>,
        >::resize(self)
    }
}

impl<Key: Copy, Value: Copy, T: Copy> Resize_2
    for TemplateHashMapImpl<
        Key,
        Value,
        KeyEqualityMatcher<T>,
        DefaultAllocationPolicy,
        TemplateHashMapImplImplDefaultAllocationPolicy<
            Key,
            Value,
            KeyEqualityMatcher<T>,
            TemplateHashMapEntry<Key, Value>,
        >,
    >
where
    TemplateHashMapEntry<Key, Value>: Exists + Hash,
    Self: Probe<Key, TemplateHashMapEntry<Key, Value>>,
{
    #[inline(always)]
    unsafe fn resize(&self) {
        TemplateHashMapImpl::<
            Key,
            Value,
            KeyEqualityMatcher<T>,
            DefaultAllocationPolicy,
            TemplateHashMapImplImplDefaultAllocationPolicy<
                Key,
                Value,
                KeyEqualityMatcher<T>,
                TemplateHashMapEntry<Key, Value>,
            >,
        >::resize(self)
    }
}

rt::forward!(TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy as Resize: resize(&self) = Self::resize);

/// Match function which compares hashes before executing a (potentially
/// expensive) key comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEqualityThenKeyMatcher<Key> {
    pub match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
    pub _of: PhantomData<Key>,
}

impl<T: Copy> HashEqualityThenKeyMatcher<Ptr<T>> {
    #[inline]
    pub unsafe fn new(match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>) -> Self {
        Self { match_, _of: PhantomData }
    }
}

impl HashEqualityThenKeyMatcher<Ptr<Literal>> {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: Ptr<Ptr<Literal>>, key2: Ptr<Ptr<Literal>>) -> bool {
        hash1 == hash2 && rt::known(self.match_)((*key1).raw() as *mut rt::c_void, (*key2).raw() as *mut rt::c_void)
    }
}

impl HashEqualityThenKeyMatcher<Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: Ptr<Ptr<rt::c_void>>, key2: Ptr<Ptr<rt::c_void>>) -> bool {
        hash1 == hash2 && rt::known(self.match_)((*key1).raw(), (*key2).raw())
    }
}

rt::forward!(HashEqualityThenKeyMatcher<Ptr<Literal>> as Call<Literal>: call(self, hash1: u32, hash2: u32, key1: Ptr<Ptr<Literal>>, key2: Ptr<Ptr<Literal>>) -> bool = Self::call);
rt::forward!(HashEqualityThenKeyMatcher<Ptr<rt::c_void>> as Call<rt::c_void>: call(self, hash1: u32, hash2: u32, key1: Ptr<Ptr<rt::c_void>>, key2: Ptr<Ptr<rt::c_void>>) -> bool = Self::call);

/// Hashmap<void*, void*> which takes a custom key comparison function pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomMatcherTemplateHashMapImpl<
    AllocationPolicy,
    T = TemplateHashMapImplImpl<
        Ptr<rt::c_void>,
        Ptr<rt::c_void>,
        HashEqualityThenKeyMatcher<Ptr<rt::c_void>>,
        AllocationPolicy,
        HashEqualityThenKeyMatcher<Ptr<rt::c_void>>,
    >,
> {
    pub base: TemplateHashMapImpl<
        Ptr<rt::c_void>,
        Ptr<rt::c_void>,
        HashEqualityThenKeyMatcher<Ptr<rt::c_void>>,
        AllocationPolicy,
        T,
    >,
    pub _of: PhantomData<AllocationPolicy>,
}

rt::derives!([AllocationPolicy: Copy, T: Copy] CustomMatcherTemplateHashMapImpl<AllocationPolicy, T>, base: TemplateHashMapImpl<Ptr<rt::c_void>, Ptr<rt::c_void>, HashEqualityThenKeyMatcher<Ptr<rt::c_void>>, AllocationPolicy, T>);

pub type CustomMatcherHashMap = CustomMatcherTemplateHashMapImpl<DefaultAllocationPolicy>;

impl CustomMatcherHashMap {
    #[inline]
    pub unsafe fn destroy(&self) {
        TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::destroy(self);
    }
}

pub type CustomMatcherTemplateHashMapImplZoneAllocationPolicy = CustomMatcherTemplateHashMapImpl<
    ZoneAllocationPolicy,
    TemplateHashMapImplImplZoneAllocationPolicy<
        Ptr<rt::c_void>,
        Ptr<rt::c_void>,
        HashEqualityThenKeyMatcher<Ptr<rt::c_void>>,
    >,
>;

impl<AllocationPolicy: Copy, T: Copy> CustomMatcherTemplateHashMapImpl<AllocationPolicy, T> {
    #[inline]
    pub unsafe fn construct(
        &self,
        match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
        capacity: u32,
        allocator: AllocationPolicy,
    ) where
        T: New<HashEqualityThenKeyMatcher<Ptr<rt::c_void>>, AllocationPolicy>,
        TemplateHashMapImpl<
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            HashEqualityThenKeyMatcher<Ptr<rt::c_void>>,
            AllocationPolicy,
            T,
        >: Initialize,
    {
        TemplateHashMapImpl::<
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            HashEqualityThenKeyMatcher<Ptr<rt::c_void>>,
            AllocationPolicy,
            T,
        >::construct_with_initial_capacity(
            self,
            capacity,
            HashEqualityThenKeyMatcher::<Ptr<rt::c_void>>::new(match_),
            allocator,
        );
    }
}

/// Match function which compares keys directly by equality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyEqualityMatcher<Key> {
    pub _empty: u8,
    pub _of: PhantomData<Key>,
}

impl KeyEqualityMatcher<isize> {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: isize, key2: isize) -> bool { key1 == key2 }
}

impl KeyEqualityMatcher<TaggedObject> {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: TaggedObject, key2: TaggedObject) -> bool {
        key1.eq(key2.base)
    }
}

impl KeyEqualityMatcher<Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: Ptr<rt::c_void>, key2: Ptr<rt::c_void>) -> bool {
        key1 == key2
    }
}

rt::forward!(KeyEqualityMatcher<isize> as CallIsize<isize>: call(self, hash1: u32, hash2: u32, key1: isize, key2: isize) -> bool = Self::call);
rt::forward!(KeyEqualityMatcher<Ptr<rt::c_void>> as CallIsize<Ptr<rt::c_void>>: call(self, hash1: u32, hash2: u32, key1: Ptr<rt::c_void>, key2: Ptr<rt::c_void>) -> bool = Self::call);

/// Hashmap<void*, void*> which compares the key pointers directly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTemplateHashMapImpl<
    AllocationPolicy,
    T = TemplateHashMapImplImpl<
        Ptr<rt::c_void>,
        Ptr<rt::c_void>,
        KeyEqualityMatcher<Ptr<rt::c_void>>,
        AllocationPolicy,
        AllocationPolicy,
    >,
> {
    pub base:
        TemplateHashMapImpl<Ptr<rt::c_void>, Ptr<rt::c_void>, KeyEqualityMatcher<Ptr<rt::c_void>>, AllocationPolicy, T>,
    pub _of: PhantomData<AllocationPolicy>,
}

rt::derives!([AllocationPolicy: Copy, T: Copy] PointerTemplateHashMapImpl<AllocationPolicy, T>, base: TemplateHashMapImpl<Ptr<rt::c_void>, Ptr<rt::c_void>, KeyEqualityMatcher<Ptr<rt::c_void>>, AllocationPolicy, T>);

pub type HashMap = PointerTemplateHashMapImpl<
    DefaultAllocationPolicy,
    TemplateHashMapImplImplDefaultAllocationPolicy<
        Ptr<rt::c_void>,
        Ptr<rt::c_void>,
        KeyEqualityMatcher<Ptr<rt::c_void>>,
    >,
>;

impl HashMap {
    #[inline]
    pub unsafe fn destroy(&self) { TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::destroy(self); }
}

impl<AllocationPolicy: Copy, T: Copy> PointerTemplateHashMapImpl<AllocationPolicy, T> {
    #[inline]
    pub unsafe fn construct(&self, capacity: u32, allocator: AllocationPolicy)
    where
        T: New<KeyEqualityMatcher<Ptr<rt::c_void>>, AllocationPolicy>,
        TemplateHashMapImpl<Ptr<rt::c_void>, Ptr<rt::c_void>, KeyEqualityMatcher<Ptr<rt::c_void>>, AllocationPolicy, T>:
            Initialize,
    {
        TemplateHashMapImpl::<Ptr<rt::c_void>, Ptr<rt::c_void>, KeyEqualityMatcher<Ptr<rt::c_void>>, AllocationPolicy, T>::construct_with_initial_capacity(self, capacity, rt::zeroed!(KeyEqualityMatcher<Ptr<rt::c_void>>), allocator);
    }
}

impl PointerTemplateHashMapImpl<ZoneAllocationPolicy> {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>, allocator: ZoneAllocationPolicy) {
        TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::construct(self, other.cast(), allocator);
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::assign_move(self, other.cast());
        self.p()
    }
}

/// A hash map for pointer keys and values with an STL-like interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMap<Value> {
    pub base: TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy,
    pub _of: PhantomData<Value>,
}

rt::derives!([Value: Copy] TemplateHashMap<Value>, base: TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct value_type<Value> {
    pub first: Ptr<Literal>,
    pub second: Ptr<Value>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapIterator<Value> {
    pub map: Ptr<TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy>,
    pub entry: Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    pub _of: PhantomData<Value>,
}

impl<T: Copy> TemplateHashMapIterator<Accessors<T>> {
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<value_type<Accessors<T>>> { self.entry.cast() }

    #[inline]
    pub unsafe fn new(
        map: Ptr<TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy>,
        entry: Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    ) -> Self {
        Self { map, entry, _of: PhantomData }
    }
}

impl<T: Copy> TemplateHashMap<Accessors<T>> {
    #[inline]
    pub unsafe fn construct(
        &self,
        match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
        allocator: ZoneAllocationPolicy,
    ) {
        TemplateHashMapImplVoidHashEqualityThenKeyMatcherZoneAllocationPolicy::construct_with_initial_capacity(
            self,
            DEFAULT_HASH_MAP_CAPACITY,
            HashEqualityThenKeyMatcher::<Ptr<rt::c_void>>::new(match_),
            allocator,
        );
    }

    #[inline]
    pub unsafe fn find(&self, key: Ptr<Literal>, insert: bool) -> TemplateHashMapIterator<Accessors<T>> {
        if insert {
            return TemplateHashMapIterator::new(
                self.p().cast(),
                self.lookup_or_insert(Ptr::to(&mut key.cast()), key.hash()),
            );
        }
        TemplateHashMapIterator::new(self.p().cast(), self.lookup(Ptr::to(&mut key.cast()), key.hash()))
    }
}
