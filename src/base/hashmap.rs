// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashmap.h

use crate::src::ast::ast::{Literal, ObjectLiteral_CalculateEmitStore_Lambda};
use crate::src::ast::ast_value_factory::{
    AstRawString, AstRawStringMapMatcher, AstValueFactory_GetString_Lambda_413, AstValueFactory_GetString_Lambda_426,
};
use crate::src::base::flags::Flags;
use crate::src::base::hashmap_entry::{
    NoHashMapValue, TemplateHashMapEntry, TemplateHashMapEntry_5d08, TemplateHashMapEntry_Handle_Name_i32,
    TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32, TemplateHashMapEntry_d008, kHashValueMask,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::memory::{Free, Malloc};
use crate::src::compiler::compilation_dependencies::PendingDependencies_HandleValueEqual;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::refs_map::AddressMatcher;
use crate::src::debug::debug_coverage::SharedToCounterMap_Add_Lambda;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::interpreter::bytecode_generator::Accessors;
use crate::src::interpreter::constant_array_builder::{
    ConstantArrayBuilder_Insert_Lambda_255, ConstantArrayBuilder_Insert_Lambda_264,
    ConstantArrayBuilder_Insert_Lambda_272, ConstantArrayBuilder_Insert_Lambda_280,
};
use crate::src::objects::keys::NameComparator;
use crate::src::objects::name::Name;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::Union_Map_PropertyCell_1f90;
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
    pub unsafe fn AllocateArray<T: Copy>(this: *mut Self, length: usize) -> *mut T {
        Malloc(length.wrapping_mul(size_of::<T>())) as *mut T
    }

    #[inline(always)]
    pub unsafe fn DeleteArray<T: Copy>(this: *mut Self, p: *mut T, length: usize) { Free(p as *mut rt::c_void); }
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
    AstRawStringMap_Impl,
>;

pub type TemplateHashMapImpl_isize_u32_a66c = TemplateHashMapImpl<
    isize,
    u32,
    KeyEqualityMatcher<isize>,
    ZoneAllocationPolicy,
    TemplateHashMapImpl_isize_u32_a66c_Impl,
>;

pub type TemplateHashMapImpl_usize_u32_07f9 = TemplateHashMapImpl<
    usize,
    u32,
    KeyEqualityMatcher<isize>,
    DefaultAllocationPolicy,
    TemplateHashMapImpl_usize_u32_07f9_Impl,
>;

pub type TemplateHashMapImpl_usize_3d41 = TemplateHashMapImpl<
    usize,
    *mut ObjectData,
    AddressMatcher,
    ZoneAllocationPolicy,
    TemplateHashMapImpl_usize_3d41_Impl,
>;

pub type TemplateHashMapImpl_Handle_Name_i32_54ca = TemplateHashMapImpl<
    Handle<Name>,
    i32,
    NameComparator,
    ZoneAllocationPolicy,
    TemplateHashMapImpl_Handle_Name_i32_54ca_Impl,
>;

pub type TemplateHashMapImpl_c966 = TemplateHashMapImpl<
    Handle<Union_Map_PropertyCell_1f90>,
    Flags<u32>,
    PendingDependencies_HandleValueEqual,
    ZoneAllocationPolicy,
    TemplateHashMapImpl_c966_Impl,
>;

pub type TemplateHashMapImpl_Literal_ptr_i32_fa46 = TemplateHashMapImpl<
    *mut Literal,
    i32,
    HashEqualityThenKeyMatcher<*mut Literal>,
    ZoneAllocationPolicy,
    TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl,
>;

pub type TemplateHashMapImpl_6320 = TemplateHashMapImpl<
    internal_Tagged_c3d49<SharedFunctionInfo>,
    u32,
    KeyEqualityMatcher<Tagged_Object>,
    DefaultAllocationPolicy,
    TemplateHashMapImpl_6320_Impl,
>;

pub type TemplateHashMapImpl_void_ptr_97a1 = TemplateHashMapImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
    DefaultAllocationPolicy,
    TemplateHashMapImpl_void_ptr_97a1_Impl,
>;

pub type TemplateHashMapImpl_void_ptr_9024 = TemplateHashMapImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
    ZoneAllocationPolicy,
    TemplateHashMapImpl_void_ptr_9024_Impl,
>;

pub type TemplateHashMapImpl_void_ptr_9936 = TemplateHashMapImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    KeyEqualityMatcher<*mut rt::c_void>,
    DefaultAllocationPolicy,
    TemplateHashMapImpl_void_ptr_9936_Impl,
>;

pub type TemplateHashMapImpl_void_ptr_3292 = TemplateHashMapImpl<
    *mut rt::c_void,
    *mut rt::c_void,
    KeyEqualityMatcher<*mut rt::c_void>,
    ZoneAllocationPolicy,
    TemplateHashMapImpl_void_ptr_3292_Impl,
>;

/// The default capacity.  This is used by the call sites which want
/// to pass in a non-default AllocationPolicy but want to use the
/// default value of capacity specified by the implementation.
pub const kDefaultHashMapCapacity: u32 = 8;

impl TemplateHashMapImpl_void_ptr_3292 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        TemplateHashMapImpl_void_ptr_3292_Impl::op_assign(&raw mut (*this).impl_, &raw mut (*other).impl_);
        this
    }

    #[inline]
    pub unsafe fn allocator(this: *const Self) -> ZoneAllocationPolicy {
        *TemplateHashMapImpl_void_ptr_3292_Impl::allocator_const(&raw const (*this).impl_)
    }

    /// If an entry with matching key is found, returns that entry.
    /// Otherwise, nullptr is returned.
    pub unsafe fn base_Lookup_void_ptr_ref_u32_const_ad8cd(
        this: *const Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        let entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_2fbc2(this, key, hash);
        if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>()
        }
    }

    /// If an entry with matching key is found, returns that entry.
    /// If no matching entry is found, a new entry is inserted with
    /// corresponding key, key hash, and default initialized value.
    pub unsafe fn base_LookupOrInsert_void_ptr_ref_u32_57caf(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        Self::base_LookupOrInsert_Lambda_void_ptr_ref_u32_Lambda_ref_234_5ebc2(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda { _empty: 0, _of: std::marker::PhantomData },
        )
    }

    /// If an entry with matching key is found, returns that entry.
    /// If no matching entry is found, a new entry is inserted with
    /// corresponding key, key hash, and value created by func.
    pub unsafe fn base_LookupOrInsert_Lambda_void_ptr_ref_u32_Lambda_ref_234_5ebc2(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
        value_func: *const TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        Self::base_LookupOrInsert_void_ptr_Lambda_Lambda_void_ptr_ref_u32_Lambda_ref_Lambda_ref_244_8bb7f(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda_Lambda { key, _of: std::marker::PhantomData },
            value_func,
        )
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
    pub unsafe fn base_LookupOrInsert_void_ptr_Lambda_Lambda_void_ptr_ref_u32_Lambda_ref_Lambda_ref_244_8bb7f(
        this: *mut Self,
        lookup_key: *const *mut rt::c_void,
        hash: u32,
        key_func: *const TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        // Find a matching entry.
        let entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_2fbc2(this, lookup_key, hash);
        if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
            return entry;
        }
        Self::base_FillEmptyEntry_TemplateHashMapEntry_void_ptr_void_ptr_ptr_void_7fe7d(
            this,
            entry,
            &TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda::base_call_const_e7b99(value_func),
            hash,
        )
    }

    /// Removes the entry with matching key.
    /// It returns the value of the deleted entry
    /// or null if there is no value for such key.
    pub unsafe fn base_Remove_void_ptr_ref_u32_7b418(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut rt::c_void {
        // Lookup the entry for the key to remove.
        let p = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_2fbc2(this, key, hash);
        if !TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(p) {
            // Key not found nothing to remove.
            return std::ptr::null_mut::<rt::c_void>();
        }
        Self::Remove(this, p)
    }

    pub unsafe fn base_Probe_void_ptr_void_ptr_ref_u32_const_372_2fbc2(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::base_capacity_const_bdf93(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(map.add(i))
            && !(*TemplateHashMapImpl_void_ptr_3292_Impl::match__const(&raw const (*this).impl_)).call_void_ptr_ref(
                hash,
                TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(map.add(i)),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::base_capacity_const_bdf93(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn base_FillEmptyEntry_TemplateHashMapEntry_void_ptr_void_ptr_ptr_void_7fe7d(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
        key: *const *mut rt::c_void,
        value: *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::base_occupancy_const_bf17b(this).wrapping_add(Self::base_occupancy_const_bf17b(this) / 4)
            >= Self::base_capacity_const_bdf93(this)
        {
            Self::base_Resize_1742b(this);
            entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_2fbc2(this, key, hash);
        }
        entry
    }

    pub unsafe fn base_Resize_1742b(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let mut n = Self::base_occupancy_const_bf17b(this);
        // Allocate larger map.
        Self::base_Initialize_u32_93823(this, Self::base_capacity_const_bdf93(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
                let mut new_entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_2fbc2(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(entry),
                );
                new_entry = Self::base_FillEmptyEntry_TemplateHashMapEntry_void_ptr_void_ptr_ptr_void_7fe7d(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(entry),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy>
    TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        ZoneAllocationPolicy,
        base_TemplateHashMapImpl_Impl_c94e1<Key, Value, MatchFun, ZoneAllocationPolicy>,
    >
{
    /// Empties the map and makes it unusable for allocation.
    #[inline]
    pub unsafe fn Invalidate(this: *mut Self) {
        <base_TemplateHashMapImpl_Impl_c94e1<Key, Value, MatchFun, ZoneAllocationPolicy>>::op_assign(
            &raw mut (*this).impl_,
            &mut <base_TemplateHashMapImpl_Impl_c94e1<Key, Value, MatchFun, ZoneAllocationPolicy>>::new(
                *<base_TemplateHashMapImpl_Impl_c94e1<Key, Value, MatchFun, ZoneAllocationPolicy>>::match_(
                    &raw mut (*this).impl_,
                ),
                ZoneAllocationPolicy::new(),
            ),
        );
    }

    /// initial_capacity is the size of the initial hash map;
    /// it must be a power of 2 (and thus must not be 0).
    pub unsafe fn ctor_u32_T_ZoneAllocationPolicy(
        this: *mut Self,
        initial_capacity: u32,
        match_: MatchFun,
        allocator: ZoneAllocationPolicy,
    ) {
        (*this).impl_ =
            <base_TemplateHashMapImpl_Impl_c94e1<Key, Value, MatchFun, ZoneAllocationPolicy>>::new(match_, allocator);
        Self::base_Initialize_u32_93823(this, initial_capacity);
    }

    pub unsafe fn base_Initialize_u32_93823(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = ZoneAllocationPolicy::AllocateArray::<TemplateHashMapEntry<Key, Value>>(
            <base_TemplateHashMapImpl_Impl_c94e1<Key, Value, MatchFun, ZoneAllocationPolicy>>::allocator(
                &raw mut (*this).impl_,
            ),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::base_Clear_d8aad(this);
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, T: Copy>
    TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        DefaultAllocationPolicy,
        base_TemplateHashMapImpl_Impl_a6a37<Key, Value, MatchFun, T>,
    >
{
    /// The number of (non-empty) entries in the table.
    #[inline]
    pub unsafe fn base_occupancy_const_809c5(this: *const Self) -> u32 { (*this).impl_.occupancy_ }

    /// The capacity of the table. The implementation
    /// makes sure that occupancy is at most 80% of
    /// the table capacity.
    #[inline]
    pub unsafe fn base_capacity_const_06d4d(this: *const Self) -> u32 { (*this).impl_.capacity_ }

    pub unsafe fn ctor_u32_T_DefaultAllocationPolicy(
        this: *mut Self,
        initial_capacity: u32,
        match_: MatchFun,
        allocator: DefaultAllocationPolicy,
    ) {
        (*this).impl_ = base_TemplateHashMapImpl_Impl_a6a37::<Key, Value, MatchFun, T>::new(match_, allocator);
        Self::base_Initialize_u32_d7c0b(this, initial_capacity);
    }

    pub unsafe fn base_dtor_f6829(this: *mut Self) {
        if !(*this).impl_.map_.is_null() {
            DefaultAllocationPolicy::DeleteArray::<T>(
                base_TemplateHashMapImpl_Impl_a6a37::<Key, Value, MatchFun, T>::allocator(&raw mut (*this).impl_),
                (*this).impl_.map_,
                Self::base_capacity_const_06d4d(this) as usize,
            );
        }
    }

    /// Empties the hash map (occupancy() == 0).
    pub unsafe fn base_Clear_a1be7(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::base_capacity_const_06d4d(this) as usize).wrapping_mul(size_of::<T>()),
        );
        (*this).impl_.occupancy_ = 0;
    }

    pub unsafe fn base_Initialize_u32_d7c0b(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = DefaultAllocationPolicy::AllocateArray::<T>(
            base_TemplateHashMapImpl_Impl_a6a37::<Key, Value, MatchFun, T>::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::base_Clear_a1be7(this);
    }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, AllocationPolicy: Copy, T: Copy>
    TemplateHashMapImpl<
        Key,
        Value,
        MatchFun,
        AllocationPolicy,
        base_TemplateHashMapImpl_Impl_c94e1<Key, Value, MatchFun, AllocationPolicy, T>,
    >
{
    #[inline]
    pub unsafe fn base_occupancy_const_bf17b(this: *const Self) -> u32 { (*this).impl_.occupancy_ }

    #[inline]
    pub unsafe fn base_capacity_const_bdf93(this: *const Self) -> u32 { (*this).impl_.capacity_ }

    #[inline]
    pub unsafe fn base_map_end_const_acc31(this: *const Self) -> *mut TemplateHashMapEntry<Key, Value> {
        (*this).impl_.map_.offset((*this).impl_.capacity_ as isize)
    }

    pub unsafe fn base_Clear_d8aad(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::base_capacity_const_bdf93(this) as usize)
                .wrapping_mul(size_of::<TemplateHashMapEntry<Key, Value>>()),
        );
        (*this).impl_.occupancy_ = 0;
    }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    #[inline]
    pub unsafe fn base_occupancy_const_a1c9d(this: *const Self) -> u32 { (*this).impl_.occupancy_ }

    #[inline]
    pub unsafe fn base_capacity_const_51745(this: *const Self) -> u32 { (*this).impl_.capacity_ }

    pub unsafe fn ctor_u32_NameComparator_ZoneAllocationPolicy(
        this: *mut Self,
        initial_capacity: u32,
        match_: NameComparator,
        allocator: ZoneAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_Handle_Name_i32_54ca_Impl::new(match_, allocator);
        Self::base_Initialize_u32_c7a6f(this, initial_capacity);
    }

    pub unsafe fn Lookup_Handle_Name_ref(
        this: *const Self,
        key: *const Handle<Name>,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_Handle_Name_i32 {
        let entry = Self::Probe_Handle_Name(this, key, hash);
        if (*entry).base_exists_const_34f51() {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry_Handle_Name_i32>()
        }
    }

    pub unsafe fn LookupOrInsert_Handle_Name_ref(
        this: *mut Self,
        key: *const Handle<Name>,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_Handle_Name_i32 {
        Self::LookupOrInsert_Lambda_Handle_Name_ref(
            this,
            key,
            hash,
            &TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        )
    }

    pub unsafe fn LookupOrInsert_Lambda_Handle_Name_ref(
        this: *mut Self,
        key: *const Handle<Name>,
        hash: u32,
        value_func: *const TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_Handle_Name_i32 {
        Self::LookupOrInsert_Handle_Name_Lambda_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda_Lambda {
                key,
                _of: std::marker::PhantomData,
            },
            value_func,
        )
    }

    pub unsafe fn LookupOrInsert_Handle_Name_Lambda_Lambda(
        this: *mut Self,
        lookup_key: *const Handle<Name>,
        hash: u32,
        key_func: *const TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_Handle_Name_i32 {
        // Find a matching entry.
        let entry = Self::Probe_Handle_Name(this, lookup_key, hash);
        if (*entry).base_exists_const_34f51() {
            return entry;
        }
        Self::FillEmptyEntry_TemplateHashMapEntry_Handle_Name_i32_ptr(
            this,
            entry,
            &TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda::base_call_const_e2dbe(value_func),
            hash,
        )
    }

    pub unsafe fn base_Clear_9ef29(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::base_capacity_const_51745(this) as usize)
                .wrapping_mul(size_of::<TemplateHashMapEntry_Handle_Name_i32>()),
        );
        (*this).impl_.occupancy_ = 0;
    }

    pub unsafe fn Probe_Handle_Name(
        this: *const Self,
        key: *const Handle<Name>,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_Handle_Name_i32 {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::base_capacity_const_51745(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).base_exists_const_34f51()
            && !(*TemplateHashMapImpl_Handle_Name_i32_54ca_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).base_hash_const_e18a9(),
                DirectHandle::<Name>::internal_new_T_674_f08ef(*key),
                DirectHandle::<Name>::internal_new_T_674_f08ef((*map.add(i)).key),
            )
        {
            i = i.wrapping_add(1) & Self::base_capacity_const_51745(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn FillEmptyEntry_TemplateHashMapEntry_Handle_Name_i32_ptr(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_Handle_Name_i32,
        key: *const Handle<Name>,
        value: i32,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_Handle_Name_i32 {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_Handle_Name_i32::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::base_occupancy_const_a1c9d(this).wrapping_add(Self::base_occupancy_const_a1c9d(this) / 4)
            >= Self::base_capacity_const_51745(this)
        {
            Self::base_Resize_e63bc(this);
            entry = Self::Probe_Handle_Name(this, key, hash);
        }
        entry
    }

    pub unsafe fn base_Initialize_u32_c7a6f(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = ZoneAllocationPolicy::AllocateArray::<TemplateHashMapEntry_Handle_Name_i32>(
            TemplateHashMapImpl_Handle_Name_i32_54ca_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::base_Clear_9ef29(this);
    }

    pub unsafe fn base_Resize_e63bc(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let mut n = Self::base_occupancy_const_a1c9d(this);
        // Allocate larger map.
        Self::base_Initialize_u32_c7a6f(this, Self::base_capacity_const_51745(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).base_exists_const_34f51() {
                let mut new_entry =
                    Self::Probe_Handle_Name(this, &raw const (*entry).key, (*entry).base_hash_const_e18a9());
                new_entry = Self::FillEmptyEntry_TemplateHashMapEntry_Handle_Name_i32_ptr(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    (*entry).base_hash_const_e18a9(),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46 {
    #[inline]
    pub unsafe fn base_occupancy_const_fc149(this: *const Self) -> u32 { (*this).impl_.occupancy_ }

    #[inline]
    pub unsafe fn base_capacity_const_1c5fd(this: *const Self) -> u32 { (*this).impl_.capacity_ }

    pub unsafe fn ctor_u32_HashEqualityThenKeyMatcher_Literal_ptr_fn_Z(
        this: *mut Self,
        initial_capacity: u32,
        match_: HashEqualityThenKeyMatcher<*mut Literal>,
        allocator: ZoneAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl::new(match_, allocator);
        Self::base_Initialize_u32_9b5ea(this, initial_capacity);
    }

    pub unsafe fn LookupOrInsert_Lambda_Literal_ptr_ref(
        this: *mut Self,
        key: *const *mut Literal,
        hash: u32,
        value_func: *const ObjectLiteral_CalculateEmitStore_Lambda,
    ) -> *mut TemplateHashMapEntry<*mut Literal, i32> {
        Self::LookupOrInsert_Literal_ptr_Lambda_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_Literal_ptr_i32_fa46_LookupOrInsert_Lambda_Lambda {
                key,
                _of: std::marker::PhantomData,
            },
            value_func,
        )
    }

    pub unsafe fn LookupOrInsert_Literal_ptr_Lambda_Lambda(
        this: *mut Self,
        lookup_key: *const *mut Literal,
        hash: u32,
        key_func: *const TemplateHashMapImpl_Literal_ptr_i32_fa46_LookupOrInsert_Lambda_Lambda,
        value_func: *const ObjectLiteral_CalculateEmitStore_Lambda,
    ) -> *mut TemplateHashMapEntry<*mut Literal, i32> {
        // Find a matching entry.
        let entry = Self::Probe_Literal_ptr(this, lookup_key, hash);
        if (*entry).base_exists_const_34f51() {
            return entry;
        }
        Self::FillEmptyEntry_TemplateHashMapEntry_Literal_ptr_i32_ptr(
            this,
            entry,
            &TemplateHashMapImpl_Literal_ptr_i32_fa46_LookupOrInsert_Lambda_Lambda::call(key_func),
            ObjectLiteral_CalculateEmitStore_Lambda::call(value_func),
            hash,
        )
    }

    pub unsafe fn base_Clear_d7676(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::base_capacity_const_1c5fd(this) as usize)
                .wrapping_mul(size_of::<TemplateHashMapEntry<*mut Literal, i32>>()),
        );
        (*this).impl_.occupancy_ = 0;
    }

    pub unsafe fn Probe_Literal_ptr(
        this: *const Self,
        key: *const *mut Literal,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut Literal, i32> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::base_capacity_const_1c5fd(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).base_exists_const_34f51()
            && !(*TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl::match_(&raw const (*this).impl_)).call_Literal_ptr_ref(
                hash,
                (*map.add(i)).base_hash_const_e18a9(),
                key,
                &raw const (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::base_capacity_const_1c5fd(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn FillEmptyEntry_TemplateHashMapEntry_Literal_ptr_i32_ptr(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry<*mut Literal, i32>,
        key: *const *mut Literal,
        value: i32,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut Literal, i32> {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry::<*mut Literal, i32>::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::base_occupancy_const_fc149(this).wrapping_add(Self::base_occupancy_const_fc149(this) / 4)
            >= Self::base_capacity_const_1c5fd(this)
        {
            Self::base_Resize_0f526(this);
            entry = Self::Probe_Literal_ptr(this, key, hash);
        }
        entry
    }

    pub unsafe fn base_Initialize_u32_9b5ea(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = ZoneAllocationPolicy::AllocateArray::<TemplateHashMapEntry<*mut Literal, i32>>(
            TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::base_Clear_d7676(this);
    }

    pub unsafe fn base_Resize_0f526(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let mut n = Self::base_occupancy_const_fc149(this);
        // Allocate larger map.
        Self::base_Initialize_u32_9b5ea(this, Self::base_capacity_const_1c5fd(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).base_exists_const_34f51() {
                let mut new_entry =
                    Self::Probe_Literal_ptr(this, &raw const (*entry).key, (*entry).base_hash_const_e18a9());
                new_entry = Self::FillEmptyEntry_TemplateHashMapEntry_Literal_ptr_i32_ptr(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    (*entry).base_hash_const_e18a9(),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl TemplateHashMapImpl_void_ptr_9024 {
    #[inline]
    pub unsafe fn base_occupancy_const_62a5b(this: *const Self) -> u32 { (*this).impl_.occupancy_ }

    #[inline]
    pub unsafe fn base_capacity_const_92606(this: *const Self) -> u32 { (*this).impl_.capacity_ }

    pub unsafe fn ctor_u32_HashEqualityThenKeyMatcher_void_ptr_fn_Zone(
        this: *mut Self,
        initial_capacity: u32,
        match_: HashEqualityThenKeyMatcher<*mut rt::c_void>,
        allocator: ZoneAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_void_ptr_9024_Impl::new(match_, allocator);
        Self::base_Initialize_u32_51c75(this, initial_capacity);
    }

    pub unsafe fn base_Lookup_void_ptr_ref_u32_const_4b0dc(
        this: *const Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        let entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_76355(this, key, hash);
        if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>()
        }
    }

    pub unsafe fn base_LookupOrInsert_void_ptr_ref_u32_a29da(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        Self::base_LookupOrInsert_Lambda_void_ptr_ref_u32_Lambda_ref_234_e3692(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda { _empty: 0, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn base_LookupOrInsert_Lambda_void_ptr_ref_u32_Lambda_ref_234_e3692(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
        value_func: *const TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        Self::base_LookupOrInsert_void_ptr_Lambda_Lambda_void_ptr_ref_u32_Lambda_ref_Lambda_ref_244_45115(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda_Lambda { key, _of: std::marker::PhantomData },
            value_func,
        )
    }

    pub unsafe fn base_LookupOrInsert_void_ptr_Lambda_Lambda_void_ptr_ref_u32_Lambda_ref_Lambda_ref_244_45115(
        this: *mut Self,
        lookup_key: *const *mut rt::c_void,
        hash: u32,
        key_func: *const TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        // Find a matching entry.
        let entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_76355(this, lookup_key, hash);
        if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
            return entry;
        }
        Self::base_FillEmptyEntry_TemplateHashMapEntry_void_ptr_void_ptr_ptr_void_0cc3d(
            this,
            entry,
            &TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda::base_call_const_e7b99(value_func),
            hash,
        )
    }

    pub unsafe fn base_Clear_08ec4(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::base_capacity_const_92606(this) as usize)
                .wrapping_mul(size_of::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>()),
        );
        (*this).impl_.occupancy_ = 0;
    }

    pub unsafe fn base_Probe_void_ptr_void_ptr_ref_u32_const_372_76355(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::base_capacity_const_92606(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(map.add(i))
            && !(*TemplateHashMapImpl_void_ptr_9024_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(map.add(i)),
                key,
                &raw const (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::base_capacity_const_92606(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn base_FillEmptyEntry_TemplateHashMapEntry_void_ptr_void_ptr_ptr_void_0cc3d(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
        key: *const *mut rt::c_void,
        value: *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::base_occupancy_const_62a5b(this).wrapping_add(Self::base_occupancy_const_62a5b(this) / 4)
            >= Self::base_capacity_const_92606(this)
        {
            Self::base_Resize_ef0c0(this);
            entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_76355(this, key, hash);
        }
        entry
    }

    pub unsafe fn base_Initialize_u32_51c75(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ =
            ZoneAllocationPolicy::AllocateArray::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>(
                TemplateHashMapImpl_void_ptr_9024_Impl::allocator(&raw mut (*this).impl_),
                capacity as usize,
            );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::base_Clear_08ec4(this);
    }

    pub unsafe fn base_Resize_ef0c0(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let mut n = Self::base_occupancy_const_62a5b(this);
        // Allocate larger map.
        Self::base_Initialize_u32_51c75(this, Self::base_capacity_const_92606(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
                let mut new_entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_76355(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(entry),
                );
                new_entry = Self::base_FillEmptyEntry_TemplateHashMapEntry_void_ptr_void_ptr_ptr_void_0cc3d(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(entry),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    #[inline]
    pub unsafe fn base_map_end_const_fa7b0(
        this: *const Self,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        (*this).impl_.map_.offset((*this).impl_.capacity_ as isize)
    }

    pub unsafe fn base_Lookup_void_ptr_ref_u32_const_acfcf(
        this: *const Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        let entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_b2f83(this, key, hash);
        if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>()
        }
    }

    pub unsafe fn base_LookupOrInsert_void_ptr_ref_u32_3edc1(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        Self::base_LookupOrInsert_Lambda_void_ptr_ref_u32_Lambda_ref_234_a8fb8(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda { _empty: 0, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn base_LookupOrInsert_Lambda_void_ptr_ref_u32_Lambda_ref_234_a8fb8(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
        value_func: *const TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        Self::base_LookupOrInsert_void_ptr_Lambda_Lambda_void_ptr_ref_u32_Lambda_ref_Lambda_ref_244_48f8f(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda_Lambda { key, _of: std::marker::PhantomData },
            value_func,
        )
    }

    pub unsafe fn base_LookupOrInsert_void_ptr_Lambda_Lambda_void_ptr_ref_u32_Lambda_ref_Lambda_ref_244_48f8f(
        this: *mut Self,
        lookup_key: *const *mut rt::c_void,
        hash: u32,
        key_func: *const TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        // Find a matching entry.
        let entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_b2f83(this, lookup_key, hash);
        if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
            return entry;
        }
        Self::base_FillEmptyEntry_TemplateHashMapEntry_void_ptr_void_ptr_ptr_void_ef61c(
            this,
            entry,
            &TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda::base_call_const_e7b99(value_func),
            hash,
        )
    }

    pub unsafe fn base_Remove_void_ptr_ref_u32_2c23e(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut rt::c_void {
        // Lookup the entry for the key to remove.
        let p = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_b2f83(this, key, hash);
        if !TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(p) {
            // Key not found nothing to remove.
            return std::ptr::null_mut::<rt::c_void>();
        }
        Self::Remove_TemplateHashMapEntry_void_ptr_void_ptr_ptr(this, p)
    }

    pub unsafe fn Remove_TemplateHashMapEntry_void_ptr_void_ptr_ptr(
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
            if q == Self::base_map_end_const_fa7b0(this) {
                q = (*this).impl_.map_;
            }
            // All entries between p and q have their initial position between p and q
            // and the entry p can be cleared without breaking the search for these
            // entries.
            if !TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(q) {
                break;
            }
            // Find the initial position for the entry at position q.
            let r = (*this).impl_.map_.offset(
                (TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(q)
                    & Self::base_capacity_const_06d4d(this).wrapping_sub(1)) as isize,
            );
            // If the entry at position q has its initial position outside the range
            // between p and q it can be moved forward to position p and will still be
            // found. There is now a new candidate entry for clearing.
            if (q > p && (r <= p || r > q)) || (q < p && (r <= p && r > q)) {
                TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::op_assign(p, q);
                p = q;
            }
        }
        // Clear the entry which is allowed to en emptied.
        TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::clear(p);
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_sub(1);
        value
    }

    /// Iteration
    ///
    /// for (Entry* p = map.Start(); p != nullptr; p = map.Next(p)) {
    ///   ...
    /// }
    ///
    /// If entries are inserted during iteration, the effect of
    /// calling Next() is undefined.
    pub unsafe fn base_Start_const_b3ace(
        this: *const Self,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        Self::base_Next_TemplateHashMapEntry_void_ptr_void_ptr_ptr_cons_90af1(this, (*this).impl_.map_.sub(1))
    }

    pub unsafe fn base_Next_TemplateHashMapEntry_void_ptr_void_ptr_ptr_cons_90af1(
        this: *const Self,
        mut entry: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        let end = Self::base_map_end_const_fa7b0(this) as *const TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>;
        entry = entry.add(1);
        while (entry as *const TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>) < end {
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
                return entry;
            }
            entry = entry.add(1);
        }
        std::ptr::null_mut::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>()
    }

    pub unsafe fn base_Probe_void_ptr_void_ptr_ref_u32_const_372_b2f83(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::base_capacity_const_06d4d(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(map.add(i))
            && !(*TemplateHashMapImpl_void_ptr_9936_Impl::match_(&raw const (*this).impl_)).call_void_ptr_ref(
                hash,
                TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(map.add(i)),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::base_capacity_const_06d4d(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn base_FillEmptyEntry_TemplateHashMapEntry_void_ptr_void_ptr_ptr_void_ef61c(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
        key: *const *mut rt::c_void,
        value: *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::base_occupancy_const_809c5(this).wrapping_add(Self::base_occupancy_const_809c5(this) / 4)
            >= Self::base_capacity_const_06d4d(this)
        {
            Self::base_Resize_46f25(this);
            entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_b2f83(this, key, hash);
        }
        entry
    }

    pub unsafe fn base_Resize_46f25(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::base_capacity_const_06d4d(this);
        let mut n = Self::base_occupancy_const_809c5(this);
        // Allocate larger map.
        Self::base_Initialize_u32_d7c0b(this, Self::base_capacity_const_06d4d(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
                let mut new_entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_b2f83(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(entry),
                );
                new_entry = Self::base_FillEmptyEntry_TemplateHashMapEntry_void_ptr_void_ptr_ptr_void_ef61c(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(entry),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::DeleteArray::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>(
            TemplateHashMapImpl_void_ptr_9936_Impl::allocator(&raw mut (*this).impl_),
            old_map,
            old_capacity as usize,
        );
    }
}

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
pub struct base_TemplateHashMapImpl_Impl_a6a37<Key, Value, MatchFun, T = TemplateHashMapEntry<Key, Key>> {
    pub map_: *mut T,
    pub capacity_: u32,
    pub occupancy_: u32,
    pub _of: std::marker::PhantomData<(Key, Value, MatchFun)>,
}

pub type AstRawStringMap_Impl = base_TemplateHashMapImpl_Impl_a6a37<
    *const AstRawString,
    NoHashMapValue,
    AstRawStringMapMatcher,
    TemplateHashMapEntry_5d08,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_TemplateHashMapImpl_Impl_c94e1<Key, Value, MatchFun, AllocationPolicy, T = AllocationPolicy> {
    pub base: T,
    pub map_: *mut TemplateHashMapEntry<Key, Value>,
    pub capacity_: u32,
    pub occupancy_: u32,
    pub _of: std::marker::PhantomData<(MatchFun, AllocationPolicy)>,
}

pub type TemplateHashMapImpl_isize_u32_a66c_Impl =
    base_TemplateHashMapImpl_Impl_c94e1<isize, u32, KeyEqualityMatcher<isize>, ZoneAllocationPolicy>;

pub type TemplateHashMapImpl_usize_u32_07f9_Impl =
    base_TemplateHashMapImpl_Impl_a6a37<usize, u32, KeyEqualityMatcher<isize>, TemplateHashMapEntry<usize, u32>>;

pub type TemplateHashMapImpl_usize_3d41_Impl =
    base_TemplateHashMapImpl_Impl_c94e1<usize, *mut ObjectData, AddressMatcher, ZoneAllocationPolicy>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_Handle_Name_i32_54ca_Impl {
    pub base_NameComparator: NameComparator,
    pub base_ZoneAllocationPolicy: ZoneAllocationPolicy,
    pub map_: *mut TemplateHashMapEntry_Handle_Name_i32,
    pub capacity_: u32,
    pub occupancy_: u32,
}

pub type TemplateHashMapImpl_c966_Impl = base_TemplateHashMapImpl_Impl_c94e1<
    Handle<Union_Map_PropertyCell_1f90>,
    Flags<u32>,
    PendingDependencies_HandleValueEqual,
    ZoneAllocationPolicy,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl {
    pub base_HashEqualityThenKeyMatcher_Literal_ptr_fn: HashEqualityThenKeyMatcher<*mut Literal>,
    pub base_ZoneAllocationPolicy: ZoneAllocationPolicy,
    pub map_: *mut TemplateHashMapEntry<*mut Literal, i32>,
    pub capacity_: u32,
    pub occupancy_: u32,
}

pub type TemplateHashMapImpl_6320_Impl = base_TemplateHashMapImpl_Impl_a6a37<
    internal_Tagged_c3d49<SharedFunctionInfo>,
    u32,
    KeyEqualityMatcher<Tagged_Object>,
    TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32,
>;

pub type TemplateHashMapImpl_void_ptr_97a1_Impl = base_TemplateHashMapImpl_Impl_c94e1<
    *mut rt::c_void,
    *mut rt::c_void,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
    DefaultAllocationPolicy,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_9024_Impl {
    pub base_HashEqualityThenKeyMatcher_void_ptr_fn: HashEqualityThenKeyMatcher<*mut rt::c_void>,
    pub base_ZoneAllocationPolicy: ZoneAllocationPolicy,
    pub map_: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
    pub capacity_: u32,
    pub occupancy_: u32,
}

pub type TemplateHashMapImpl_void_ptr_9936_Impl =
    base_TemplateHashMapImpl_Impl_a6a37<*mut rt::c_void, *mut rt::c_void, KeyEqualityMatcher<*mut rt::c_void>>;

pub type TemplateHashMapImpl_void_ptr_3292_Impl = base_TemplateHashMapImpl_Impl_c94e1<
    *mut rt::c_void,
    *mut rt::c_void,
    KeyEqualityMatcher<*mut rt::c_void>,
    ZoneAllocationPolicy,
>;

impl<Key: Copy, Value: Copy, MatchFun: Copy, T: Copy> base_TemplateHashMapImpl_Impl_a6a37<Key, Value, MatchFun, T> {
    #[inline]
    pub unsafe fn new(match_: MatchFun, allocator: DefaultAllocationPolicy) -> Self {
        Self { map_: std::ptr::null_mut::<T>(), capacity_: 0, occupancy_: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const MatchFun { this as *const MatchFun }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut DefaultAllocationPolicy { this as *mut DefaultAllocationPolicy }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy>
    base_TemplateHashMapImpl_Impl_c94e1<Key, Value, MatchFun, ZoneAllocationPolicy>
{
    #[inline]
    pub unsafe fn new(match_: MatchFun, allocator: ZoneAllocationPolicy) -> Self {
        Self {
            base: allocator,
            map_: std::ptr::null_mut::<TemplateHashMapEntry<Key, Value>>(),
            capacity_: 0,
            occupancy_: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        *(this as *mut ZoneAllocationPolicy) = (*other).base;
        (*this).map_ = (*other).map_;
        (*this).capacity_ = (*other).capacity_;
        (*this).occupancy_ = (*other).occupancy_;
        (*other).map_ = std::ptr::null_mut::<TemplateHashMapEntry<Key, Value>>();
        (*other).capacity_ = 0;
        (*other).occupancy_ = 0;
        this
    }

    #[inline]
    pub unsafe fn match_(this: *mut Self) -> *mut MatchFun { this as *mut MatchFun }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca_Impl {
    #[inline]
    pub unsafe fn new(match_: NameComparator, allocator: ZoneAllocationPolicy) -> Self {
        Self {
            base_NameComparator: match_,
            base_ZoneAllocationPolicy: allocator,
            map_: std::ptr::null_mut::<TemplateHashMapEntry_Handle_Name_i32>(),
            capacity_: 0,
            occupancy_: 0,
        }
    }

    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const NameComparator { this as *const NameComparator }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut ZoneAllocationPolicy { &raw mut (*this).base_ZoneAllocationPolicy }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl {
    #[inline]
    pub unsafe fn new(match_: HashEqualityThenKeyMatcher<*mut Literal>, allocator: ZoneAllocationPolicy) -> Self {
        Self {
            base_HashEqualityThenKeyMatcher_Literal_ptr_fn: match_,
            base_ZoneAllocationPolicy: allocator,
            map_: std::ptr::null_mut::<TemplateHashMapEntry<*mut Literal, i32>>(),
            capacity_: 0,
            occupancy_: 0,
        }
    }

    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const HashEqualityThenKeyMatcher<*mut Literal> {
        this as *const HashEqualityThenKeyMatcher<*mut Literal>
    }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut ZoneAllocationPolicy { &raw mut (*this).base_ZoneAllocationPolicy }
}

impl TemplateHashMapImpl_void_ptr_97a1_Impl {
    #[inline]
    pub unsafe fn new_HashEqualityThenKeyMatcher_void_ptr_fn(
        match_: HashEqualityThenKeyMatcher<*mut rt::c_void>,
        allocator: DefaultAllocationPolicy,
    ) -> Self {
        Self {
            base: match_,
            map_: std::ptr::null_mut::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>(),
            capacity_: 0,
            occupancy_: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl TemplateHashMapImpl_void_ptr_9024_Impl {
    #[inline]
    pub unsafe fn new(match_: HashEqualityThenKeyMatcher<*mut rt::c_void>, allocator: ZoneAllocationPolicy) -> Self {
        Self {
            base_HashEqualityThenKeyMatcher_void_ptr_fn: match_,
            base_ZoneAllocationPolicy: allocator,
            map_: std::ptr::null_mut::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>(),
            capacity_: 0,
            occupancy_: 0,
        }
    }

    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const HashEqualityThenKeyMatcher<*mut rt::c_void> {
        this as *const HashEqualityThenKeyMatcher<*mut rt::c_void>
    }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut ZoneAllocationPolicy { &raw mut (*this).base_ZoneAllocationPolicy }
}

impl<Key: Copy, Value: Copy, MatchFun: Copy, AllocationPolicy: Copy, T: Copy>
    base_TemplateHashMapImpl_Impl_c94e1<Key, Value, MatchFun, AllocationPolicy, T>
{
    #[inline]
    pub unsafe fn match__const(this: *const Self) -> *const MatchFun { this as *const MatchFun }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut AllocationPolicy { this as *mut AllocationPolicy }
}

impl TemplateHashMapImpl_void_ptr_3292_Impl {
    #[inline]
    pub unsafe fn allocator_const(this: *const Self) -> *const ZoneAllocationPolicy {
        this as *const ZoneAllocationPolicy
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn ctor_u32_HashEqualityThenKeyMatcher_void_ptr_fn_Defa(
        this: *mut Self,
        initial_capacity: u32,
        match_: HashEqualityThenKeyMatcher<*mut rt::c_void>,
        allocator: DefaultAllocationPolicy,
    ) {
        (*this).impl_ =
            TemplateHashMapImpl_void_ptr_97a1_Impl::new_HashEqualityThenKeyMatcher_void_ptr_fn(match_, allocator);
        Self::base_Initialize_u32_2fe6a(this, initial_capacity);
    }

    pub unsafe fn base_dtor_2c64e(this: *mut Self) {
        if !(*this).impl_.map_.is_null() {
            DefaultAllocationPolicy::DeleteArray::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>(
                TemplateHashMapImpl_void_ptr_97a1_Impl::allocator(&raw mut (*this).impl_),
                (*this).impl_.map_,
                Self::base_capacity_const_bdf93(this) as usize,
            );
        }
    }

    pub unsafe fn base_Lookup_void_ptr_ref_u32_const_a0613(
        this: *const Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        let entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_96d95(this, key, hash);
        if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>()
        }
    }

    pub unsafe fn base_LookupOrInsert_void_ptr_ref_u32_bde03(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        Self::base_LookupOrInsert_Lambda_void_ptr_ref_u32_Lambda_ref_234_432c5(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda { _empty: 0, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn base_LookupOrInsert_Lambda_void_ptr_ref_u32_Lambda_ref_234_432c5(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
        value_func: *const TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        Self::base_LookupOrInsert_void_ptr_Lambda_Lambda_void_ptr_ref_u32_Lambda_ref_Lambda_ref_244_3921c(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda_Lambda { key, _of: std::marker::PhantomData },
            value_func,
        )
    }

    pub unsafe fn base_LookupOrInsert_void_ptr_Lambda_Lambda_void_ptr_ref_u32_Lambda_ref_Lambda_ref_244_3921c(
        this: *mut Self,
        lookup_key: *const *mut rt::c_void,
        hash: u32,
        key_func: *const TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        // Find a matching entry.
        let entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_96d95(this, lookup_key, hash);
        if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
            return entry;
        }
        Self::base_FillEmptyEntry_TemplateHashMapEntry_void_ptr_void_ptr_ptr_void_94452(
            this,
            entry,
            &TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda::base_call_const_e7b99(value_func),
            hash,
        )
    }

    pub unsafe fn InsertNew_void_ptr_ref(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        let entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_96d95(this, key, hash);
        Self::base_FillEmptyEntry_TemplateHashMapEntry_void_ptr_void_ptr_ptr_void_94452(
            this,
            entry,
            key,
            std::ptr::null_mut::<rt::c_void>(),
            hash,
        )
    }

    pub unsafe fn base_Remove_void_ptr_ref_u32_72242(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut rt::c_void {
        // Lookup the entry for the key to remove.
        let p = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_96d95(this, key, hash);
        if !TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(p) {
            // Key not found nothing to remove.
            return std::ptr::null_mut::<rt::c_void>();
        }
        Self::Remove(this, p)
    }

    pub unsafe fn base_Probe_void_ptr_void_ptr_ref_u32_const_372_96d95(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::base_capacity_const_bdf93(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(map.add(i))
            && !(*TemplateHashMapImpl_void_ptr_97a1_Impl::match__const(&raw const (*this).impl_)).call(
                hash,
                TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(map.add(i)),
                key,
                &raw const (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::base_capacity_const_bdf93(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn base_FillEmptyEntry_TemplateHashMapEntry_void_ptr_void_ptr_ptr_void_94452(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
        key: *const *mut rt::c_void,
        value: *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::base_occupancy_const_bf17b(this).wrapping_add(Self::base_occupancy_const_bf17b(this) / 4)
            >= Self::base_capacity_const_bdf93(this)
        {
            Self::base_Resize_9eff1(this);
            entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_96d95(this, key, hash);
        }
        entry
    }

    pub unsafe fn base_Initialize_u32_2fe6a(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ =
            DefaultAllocationPolicy::AllocateArray::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>(
                TemplateHashMapImpl_void_ptr_97a1_Impl::allocator(&raw mut (*this).impl_),
                capacity as usize,
            );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::base_Clear_d8aad(this);
    }

    pub unsafe fn base_Resize_9eff1(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::base_capacity_const_bdf93(this);
        let mut n = Self::base_occupancy_const_bf17b(this);
        // Allocate larger map.
        Self::base_Initialize_u32_2fe6a(this, Self::base_capacity_const_bdf93(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
                let mut new_entry = Self::base_Probe_void_ptr_void_ptr_ref_u32_const_372_96d95(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(entry),
                );
                new_entry = Self::base_FillEmptyEntry_TemplateHashMapEntry_void_ptr_void_ptr_ptr_void_94452(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(entry),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::DeleteArray::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>(
            TemplateHashMapImpl_void_ptr_97a1_Impl::allocator(&raw mut (*this).impl_),
            old_map,
            old_capacity as usize,
        );
    }
}

impl AstRawStringMap {
    /// Clones the given hashmap and creates a copy with the same entries.
    pub unsafe fn ctor_AstRawStringMap_ptr(this: *mut Self, original: *const Self, allocator: DefaultAllocationPolicy) {
        (*this).impl_ =
            AstRawStringMap_Impl::new(*AstRawStringMap_Impl::match_(&raw const (*original).impl_), allocator);
        (*this).impl_.capacity_ = Self::base_capacity_const_06d4d(original);
        (*this).impl_.occupancy_ = Self::base_occupancy_const_809c5(original);
        (*this).impl_.map_ = DefaultAllocationPolicy::AllocateArray::<TemplateHashMapEntry_5d08>(
            AstRawStringMap_Impl::allocator(&raw mut (*this).impl_),
            Self::base_capacity_const_06d4d(this) as usize,
        );
        rt::memcpy(
            (*this).impl_.map_ as *mut rt::c_void,
            (*original).impl_.map_ as *const rt::c_void,
            (Self::base_capacity_const_06d4d(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_5d08>()),
        );
    }

    pub unsafe fn LookupOrInsert_AstRawString_ptr_Lambda_Lambda(
        this: *mut Self,
        lookup_key: *const *mut AstRawString,
        hash: u32,
        key_func: *const AstValueFactory_GetString_Lambda_413,
        value_func: *const AstValueFactory_GetString_Lambda_426,
    ) -> *mut TemplateHashMapEntry_5d08 {
        // Find a matching entry.
        let entry = Self::Probe_AstRawString_ptr(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::FillEmptyEntry_TemplateHashMapEntry_5d08_ptr(
            this,
            entry,
            &AstValueFactory_GetString_Lambda_413::call(key_func) as *const *mut AstRawString
                as *const *const AstRawString,
            AstValueFactory_GetString_Lambda_426::call(value_func),
            hash,
        )
    }

    pub unsafe fn InsertNew_AstRawString_ptr_ref(
        this: *mut Self,
        key: *const *const AstRawString,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_5d08 {
        let entry = Self::Probe_const_AstRawString_ptr(this, key, hash);
        Self::FillEmptyEntry_TemplateHashMapEntry_5d08_ptr(this, entry, key, rt::zeroed!(NoHashMapValue), hash)
    }

    pub unsafe fn Probe_const_AstRawString_ptr(
        this: *const Self,
        key: *const *const AstRawString,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_5d08 {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::base_capacity_const_06d4d(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).exists()
            && !(*AstRawStringMap_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash(),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::base_capacity_const_06d4d(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn Probe_AstRawString_ptr(
        this: *const Self,
        key: *const *mut AstRawString,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_5d08 {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::base_capacity_const_06d4d(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).exists()
            && !(*AstRawStringMap_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash(),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::base_capacity_const_06d4d(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn FillEmptyEntry_TemplateHashMapEntry_5d08_ptr(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_5d08,
        key: *const *const AstRawString,
        value: NoHashMapValue,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_5d08 {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= TemplateHashMapEntry_5d08::kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_5d08::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::base_occupancy_const_809c5(this).wrapping_add(Self::base_occupancy_const_809c5(this) / 4)
            >= Self::base_capacity_const_06d4d(this)
        {
            Self::base_Resize_43342(this);
            entry = Self::Probe_const_AstRawString_ptr(this, key, hash);
        }
        entry
    }

    pub unsafe fn base_Resize_43342(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::base_capacity_const_06d4d(this);
        let mut n = Self::base_occupancy_const_809c5(this);
        // Allocate larger map.
        Self::base_Initialize_u32_d7c0b(this, Self::base_capacity_const_06d4d(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists() {
                let mut new_entry = Self::Probe_const_AstRawString_ptr(this, &raw const (*entry).key, (*entry).hash());
                new_entry = Self::FillEmptyEntry_TemplateHashMapEntry_5d08_ptr(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    NoHashMapValue { _empty: 0 },
                    (*entry).hash(),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::DeleteArray::<TemplateHashMapEntry_5d08>(
            AstRawStringMap_Impl::allocator(&raw mut (*this).impl_),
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
        base_TemplateHashMapImpl_Impl_c94e1<Key, *mut T, MatchFun, ZoneAllocationPolicy>,
    >
{
    pub unsafe fn ctor(this: *mut Self, original: *const Self, allocator: ZoneAllocationPolicy) {
        (*this).impl_ = <base_TemplateHashMapImpl_Impl_c94e1<Key, *mut T, MatchFun, ZoneAllocationPolicy>>::new(
            *<base_TemplateHashMapImpl_Impl_c94e1<Key, *mut T, MatchFun, ZoneAllocationPolicy>>::match__const(
                &raw const (*original).impl_,
            ),
            allocator,
        );
        (*this).impl_.capacity_ = Self::base_capacity_const_bdf93(original);
        (*this).impl_.occupancy_ = Self::base_occupancy_const_bf17b(original);
        (*this).impl_.map_ = ZoneAllocationPolicy::AllocateArray::<TemplateHashMapEntry<Key, *mut T>>(
            <base_TemplateHashMapImpl_Impl_c94e1<Key, *mut T, MatchFun, ZoneAllocationPolicy>>::allocator(
                &raw mut (*this).impl_,
            ),
            Self::base_capacity_const_bdf93(this) as usize,
        );
        rt::memcpy(
            (*this).impl_.map_ as *mut rt::c_void,
            (*original).impl_.map_ as *const rt::c_void,
            (Self::base_capacity_const_bdf93(this) as usize)
                .wrapping_mul(size_of::<TemplateHashMapEntry<Key, *mut T>>()),
        );
    }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    pub unsafe fn base_Lookup_usize_ref_u32_const_a653c(
        this: *const Self,
        key: *const usize,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<usize, u32> {
        let entry = Self::base_Probe_usize_usize_ref_u32_const_372_2d0d7(this, key, hash);
        if (*entry).base_exists_const_34f51() {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry<usize, u32>>()
        }
    }

    pub unsafe fn LookupOrInsert(
        this: *mut Self,
        key: *const usize,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<usize, u32> {
        Self::LookupOrInsert_Lambda_usize_ref(
            this,
            key,
            hash,
            &TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda { _empty: 0, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn LookupOrInsert_Lambda_usize_ref(
        this: *mut Self,
        key: *const usize,
        hash: u32,
        value_func: *const TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry<usize, u32> {
        Self::LookupOrInsert_usize_Lambda_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda_Lambda { key, _of: std::marker::PhantomData },
            value_func,
        )
    }

    pub unsafe fn LookupOrInsert_usize_Lambda_Lambda(
        this: *mut Self,
        lookup_key: *const usize,
        hash: u32,
        key_func: *const TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry<usize, u32> {
        // Find a matching entry.
        let entry = Self::base_Probe_usize_usize_ref_u32_const_372_2d0d7(this, lookup_key, hash);
        if (*entry).base_exists_const_34f51() {
            return entry;
        }
        Self::FillEmptyEntry_TemplateHashMapEntry_usize_u32_ptr(
            this,
            entry,
            &TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda::base_call_const_38976(value_func),
            hash,
        )
    }

    pub unsafe fn base_Probe_usize_usize_ref_u32_const_372_2d0d7(
        this: *const Self,
        key: *const usize,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<usize, u32> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::base_capacity_const_06d4d(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).base_exists_const_34f51()
            && !(*TemplateHashMapImpl_usize_u32_07f9_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).base_hash_const_e18a9(),
                *key as isize,
                (*map.add(i)).key as isize,
            )
        {
            i = i.wrapping_add(1) & Self::base_capacity_const_06d4d(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn FillEmptyEntry_TemplateHashMapEntry_usize_u32_ptr(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry<usize, u32>,
        key: *const usize,
        value: u32,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<usize, u32> {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry::<usize, u32>::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::base_occupancy_const_809c5(this).wrapping_add(Self::base_occupancy_const_809c5(this) / 4)
            >= Self::base_capacity_const_06d4d(this)
        {
            Self::base_Resize_d9c33(this);
            entry = Self::base_Probe_usize_usize_ref_u32_const_372_2d0d7(this, key, hash);
        }
        entry
    }

    pub unsafe fn base_Resize_d9c33(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::base_capacity_const_06d4d(this);
        let mut n = Self::base_occupancy_const_809c5(this);
        // Allocate larger map.
        Self::base_Initialize_u32_d7c0b(this, Self::base_capacity_const_06d4d(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).base_exists_const_34f51() {
                let mut new_entry = Self::base_Probe_usize_usize_ref_u32_const_372_2d0d7(
                    this,
                    &raw const (*entry).key,
                    (*entry).base_hash_const_e18a9(),
                );
                new_entry = Self::FillEmptyEntry_TemplateHashMapEntry_usize_u32_ptr(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    (*entry).base_hash_const_e18a9(),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::DeleteArray::<TemplateHashMapEntry<usize, u32>>(
            TemplateHashMapImpl_usize_u32_07f9_Impl::allocator(&raw mut (*this).impl_),
            old_map,
            old_capacity as usize,
        );
    }
}

impl TemplateHashMapImpl_usize_3d41 {
    pub unsafe fn base_Lookup_usize_ref_u32_const_91f85(
        this: *const Self,
        key: *const usize,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<usize, *mut ObjectData> {
        let entry = Self::base_Probe_usize_usize_ref_u32_const_372_440d7(this, key, hash);
        if TemplateHashMapEntry::<usize, *mut ObjectData>::base_exists_const_bc8f1(entry) {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry<usize, *mut ObjectData>>()
        }
    }

    pub unsafe fn InsertNew(
        this: *mut Self,
        key: *const usize,
        hash: u32,
    ) -> *mut TemplateHashMapEntry<usize, *mut ObjectData> {
        let entry = Self::base_Probe_usize_usize_ref_u32_const_372_440d7(this, key, hash);
        Self::FillEmptyEntry_TemplateHashMapEntry_usize_ObjectData_ptr_ptr(
            this,
            entry,
            key,
            std::ptr::null_mut::<ObjectData>(),
            hash,
        )
    }

    pub unsafe fn Remove_usize_ref(this: *mut Self, key: *const usize, hash: u32) -> *mut ObjectData {
        // Lookup the entry for the key to remove.
        let p = Self::base_Probe_usize_usize_ref_u32_const_372_440d7(this, key, hash);
        if !TemplateHashMapEntry::<usize, *mut ObjectData>::base_exists_const_bc8f1(p) {
            // Key not found nothing to remove.
            return std::ptr::null_mut::<ObjectData>();
        }
        Self::Remove(this, p)
    }

    pub unsafe fn base_Probe_usize_usize_ref_u32_const_372_440d7(
        this: *const Self,
        key: *const usize,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<usize, *mut ObjectData> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::base_capacity_const_bdf93(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while TemplateHashMapEntry::<usize, *mut ObjectData>::base_exists_const_bc8f1(map.add(i))
            && !(*TemplateHashMapImpl_usize_3d41_Impl::match__const(&raw const (*this).impl_)).call(
                hash,
                TemplateHashMapEntry::<usize, *mut ObjectData>::base_hash_const_fe6b5(map.add(i)),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::base_capacity_const_bdf93(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn FillEmptyEntry_TemplateHashMapEntry_usize_ObjectData_ptr_ptr(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry<usize, *mut ObjectData>,
        key: *const usize,
        value: *mut ObjectData,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<usize, *mut ObjectData> {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry::<usize, *mut ObjectData>::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::base_occupancy_const_bf17b(this).wrapping_add(Self::base_occupancy_const_bf17b(this) / 4)
            >= Self::base_capacity_const_bdf93(this)
        {
            Self::base_Resize_72454(this);
            entry = Self::base_Probe_usize_usize_ref_u32_const_372_440d7(this, key, hash);
        }
        entry
    }

    pub unsafe fn base_Resize_72454(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let mut n = Self::base_occupancy_const_bf17b(this);
        // Allocate larger map.
        Self::base_Initialize_u32_93823(this, Self::base_capacity_const_bdf93(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry::<usize, *mut ObjectData>::base_exists_const_bc8f1(entry) {
                let mut new_entry = Self::base_Probe_usize_usize_ref_u32_const_372_440d7(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry::<usize, *mut ObjectData>::base_hash_const_fe6b5(entry),
                );
                new_entry = Self::FillEmptyEntry_TemplateHashMapEntry_usize_ObjectData_ptr_ptr(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry::<usize, *mut ObjectData>::base_hash_const_fe6b5(entry),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl TemplateHashMapImpl_6320 {
    pub unsafe fn Lookup_Tagged_SharedFunctionInfo_ref(
        this: *const Self,
        key: *const internal_Tagged_c3d49<SharedFunctionInfo>,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
        let entry = Self::Probe_Tagged_SharedFunctionInfo(this, key, hash);
        if (*entry).base_exists_const_34f51() {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32>()
        }
    }

    pub unsafe fn LookupOrInsert_Lambda_Tagged_SharedFunctionInfo_ref(
        this: *mut Self,
        key: *const internal_Tagged_c3d49<SharedFunctionInfo>,
        hash: u32,
        value_func: *const SharedToCounterMap_Add_Lambda,
    ) -> *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
        Self::LookupOrInsert_3134(
            this,
            key,
            hash,
            &TemplateHashMapImpl_6320_LookupOrInsert_Lambda_Lambda { key, _of: std::marker::PhantomData },
            value_func,
        )
    }

    pub unsafe fn LookupOrInsert_3134(
        this: *mut Self,
        lookup_key: *const internal_Tagged_c3d49<SharedFunctionInfo>,
        hash: u32,
        key_func: *const TemplateHashMapImpl_6320_LookupOrInsert_Lambda_Lambda,
        value_func: *const SharedToCounterMap_Add_Lambda,
    ) -> *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
        // Find a matching entry.
        let entry = Self::Probe_Tagged_SharedFunctionInfo(this, lookup_key, hash);
        if (*entry).base_exists_const_34f51() {
            return entry;
        }
        Self::FillEmptyEntry_TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32_ptr(
            this,
            entry,
            &TemplateHashMapImpl_6320_LookupOrInsert_Lambda_Lambda::call(key_func),
            SharedToCounterMap_Add_Lambda::call(value_func) as u32,
            hash,
        )
    }

    pub unsafe fn Probe_Tagged_SharedFunctionInfo(
        this: *const Self,
        key: *const internal_Tagged_c3d49<SharedFunctionInfo>,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::base_capacity_const_06d4d(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).base_exists_const_34f51()
            && !(*TemplateHashMapImpl_6320_Impl::match_(&raw const (*this).impl_)).call_Tagged_Object_ref(
                hash,
                (*map.add(i)).base_hash_const_e18a9(),
                Tagged_Object::new_TaggedImpl_1_usize((*key).base.base),
                Tagged_Object::new_TaggedImpl_1_usize((*map.add(i)).key.base.base),
            )
        {
            i = i.wrapping_add(1) & Self::base_capacity_const_06d4d(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn FillEmptyEntry_TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32_ptr(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32,
        key: *const internal_Tagged_c3d49<SharedFunctionInfo>,
        value: u32,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::base_occupancy_const_809c5(this).wrapping_add(Self::base_occupancy_const_809c5(this) / 4)
            >= Self::base_capacity_const_06d4d(this)
        {
            Self::base_Resize_f0a05(this);
            entry = Self::Probe_Tagged_SharedFunctionInfo(this, key, hash);
        }
        entry
    }

    pub unsafe fn base_Resize_f0a05(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::base_capacity_const_06d4d(this);
        let mut n = Self::base_occupancy_const_809c5(this);
        // Allocate larger map.
        Self::base_Initialize_u32_d7c0b(this, Self::base_capacity_const_06d4d(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).base_exists_const_34f51() {
                let mut new_entry = Self::Probe_Tagged_SharedFunctionInfo(
                    this,
                    &raw const (*entry).key,
                    (*entry).base_hash_const_e18a9(),
                );
                new_entry = Self::FillEmptyEntry_TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32_ptr(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    (*entry).base_hash_const_e18a9(),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::DeleteArray::<TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32>(
            TemplateHashMapImpl_6320_Impl::allocator(&raw mut (*this).impl_),
            old_map,
            old_capacity as usize,
        );
    }
}

impl TemplateHashMapImpl_c966 {
    pub unsafe fn LookupOrInsert_Handle_7125_ref(
        this: *mut Self,
        key: *const Handle<Union_Map_PropertyCell_1f90>,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_d008 {
        Self::LookupOrInsert_Lambda_Handle_7125_ref(
            this,
            key,
            hash,
            &TemplateHashMapImpl_c966_LookupOrInsert_Lambda { _empty: 0, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn LookupOrInsert_Lambda_Handle_7125_ref(
        this: *mut Self,
        key: *const Handle<Union_Map_PropertyCell_1f90>,
        hash: u32,
        value_func: *const TemplateHashMapImpl_c966_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_d008 {
        Self::LookupOrInsert_6bcb(
            this,
            key,
            hash,
            &TemplateHashMapImpl_c966_LookupOrInsert_Lambda_Lambda { key, _of: std::marker::PhantomData },
            value_func,
        )
    }

    pub unsafe fn LookupOrInsert_6bcb(
        this: *mut Self,
        lookup_key: *const Handle<Union_Map_PropertyCell_1f90>,
        hash: u32,
        key_func: *const TemplateHashMapImpl_c966_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_c966_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_d008 {
        // Find a matching entry.
        let entry = Self::Probe_ff90(this, lookup_key, hash);
        if (*entry).base_exists_const_34f51() {
            return entry;
        }
        Self::FillEmptyEntry_TemplateHashMapEntry_d008_ptr(
            this,
            entry,
            &TemplateHashMapImpl_c966_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_c966_LookupOrInsert_Lambda::base_call_const_74bcd(value_func),
            hash,
        )
    }

    pub unsafe fn base_Start_const_ad212(this: *const Self) -> *mut TemplateHashMapEntry_d008 {
        Self::Next(this, (*this).impl_.map_.sub(1))
    }

    pub unsafe fn Next(this: *const Self, mut entry: *mut TemplateHashMapEntry_d008) -> *mut TemplateHashMapEntry_d008 {
        let end = Self::base_map_end_const_acc31(this) as *const TemplateHashMapEntry_d008;
        entry = entry.add(1);
        while (entry as *const TemplateHashMapEntry_d008) < end {
            if (*entry).base_exists_const_34f51() {
                return entry;
            }
            entry = entry.add(1);
        }
        std::ptr::null_mut::<TemplateHashMapEntry_d008>()
    }

    pub unsafe fn Probe_ff90(
        this: *const Self,
        key: *const Handle<Union_Map_PropertyCell_1f90>,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_d008 {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::base_capacity_const_bdf93(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).base_exists_const_34f51()
            && !(*TemplateHashMapImpl_c966_Impl::match__const(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).base_hash_const_e18a9(),
                DirectHandle::<Union_Map_PropertyCell_1f90>::internal_new_T_674_f08ef(*key),
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::base_capacity_const_bdf93(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn FillEmptyEntry_TemplateHashMapEntry_d008_ptr(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_d008,
        key: *const Handle<Union_Map_PropertyCell_1f90>,
        value: Flags<u32>,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_d008 {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_d008::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::base_occupancy_const_bf17b(this).wrapping_add(Self::base_occupancy_const_bf17b(this) / 4)
            >= Self::base_capacity_const_bdf93(this)
        {
            Self::base_Resize_f9f56(this);
            entry = Self::Probe_ff90(this, key, hash);
        }
        entry
    }

    pub unsafe fn base_Resize_f9f56(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let mut n = Self::base_occupancy_const_bf17b(this);
        // Allocate larger map.
        Self::base_Initialize_u32_93823(this, Self::base_capacity_const_bdf93(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).base_exists_const_34f51() {
                let mut new_entry = Self::Probe_ff90(this, &raw const (*entry).key, (*entry).base_hash_const_e18a9());
                new_entry = Self::FillEmptyEntry_TemplateHashMapEntry_d008_ptr(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    (*entry).base_hash_const_e18a9(),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_LookupOrInsert_Lambda_227<Key, Value, MatchFun, AllocationPolicy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Key, Value, MatchFun, AllocationPolicy)>,
}

pub type TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda =
    TemplateHashMapImpl_LookupOrInsert_Lambda_227<usize, u32, KeyEqualityMatcher<isize>, DefaultAllocationPolicy>;

pub type TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda = TemplateHashMapImpl_LookupOrInsert_Lambda_227<
    *mut rt::c_void,
    *mut rt::c_void,
    KeyEqualityMatcher<*mut rt::c_void>,
    DefaultAllocationPolicy,
>;

pub type TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda = TemplateHashMapImpl_LookupOrInsert_Lambda_227<
    *mut rt::c_void,
    *mut rt::c_void,
    KeyEqualityMatcher<*mut rt::c_void>,
    ZoneAllocationPolicy,
>;

pub type TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda =
    TemplateHashMapImpl_LookupOrInsert_Lambda_227<Handle<Name>, i32, NameComparator, ZoneAllocationPolicy>;

pub type TemplateHashMapImpl_c966_LookupOrInsert_Lambda = TemplateHashMapImpl_LookupOrInsert_Lambda_227<
    Handle<Union_Map_PropertyCell_1f90>,
    Flags<u32>,
    PendingDependencies_HandleValueEqual,
    ZoneAllocationPolicy,
>;

pub type TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda = TemplateHashMapImpl_LookupOrInsert_Lambda_227<
    *mut rt::c_void,
    *mut rt::c_void,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
    ZoneAllocationPolicy,
>;

pub type TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda = TemplateHashMapImpl_LookupOrInsert_Lambda_227<
    *mut rt::c_void,
    *mut rt::c_void,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
    DefaultAllocationPolicy,
>;

impl TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda {
    #[inline]
    pub unsafe fn base_call_const_38976(this: *const Self) -> u32 { 0 }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda {
    #[inline]
    pub unsafe fn base_call_const_e2dbe(this: *const Self) -> i32 { 0 }
}

impl TemplateHashMapImpl_c966_LookupOrInsert_Lambda {
    #[inline]
    pub unsafe fn base_call_const_74bcd(this: *const Self) -> Flags<u32> { <Flags<u32>>::base_new_fa6b1() }
}

impl<MatchFun: Copy, AllocationPolicy: Copy>
    TemplateHashMapImpl_LookupOrInsert_Lambda_227<*mut rt::c_void, *mut rt::c_void, MatchFun, AllocationPolicy>
{
    #[inline]
    pub unsafe fn base_call_const_e7b99(this: *const Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl TemplateHashMapImpl_isize_u32_a66c {
    pub unsafe fn base_LookupOrInsert_Lambda_isize_ref_u32_Lambda_ref_234_e7766(
        this: *mut Self,
        key: *const isize,
        hash: u32,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_255,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        Self::base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_54d10(
            this,
            key,
            hash,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_04853 {
                key,
                _of: std::marker::PhantomData,
            },
            value_func,
        )
    }

    pub unsafe fn base_LookupOrInsert_Lambda_isize_ref_u32_Lambda_ref_234_f715a(
        this: *mut Self,
        key: *const isize,
        hash: u32,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_264,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        Self::base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_4f2da(
            this,
            key,
            hash,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_add50 {
                key,
                _of: std::marker::PhantomData,
            },
            value_func,
        )
    }

    pub unsafe fn base_LookupOrInsert_Lambda_isize_ref_u32_Lambda_ref_234_1bc2c(
        this: *mut Self,
        key: *const isize,
        hash: u32,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_272,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        Self::base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_0268e(
            this,
            key,
            hash,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_1e958 {
                key,
                _of: std::marker::PhantomData,
            },
            value_func,
        )
    }

    pub unsafe fn base_LookupOrInsert_Lambda_isize_ref_u32_Lambda_ref_234_2ab44(
        this: *mut Self,
        key: *const isize,
        hash: u32,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_280,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        Self::base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_befbe(
            this,
            key,
            hash,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_8df7b {
                key,
                _of: std::marker::PhantomData,
            },
            value_func,
        )
    }

    pub unsafe fn base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_54d10(
        this: *mut Self,
        lookup_key: *const isize,
        hash: u32,
        key_func: *const base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_04853,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_255,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        // Find a matching entry.
        let entry = Self::Probe_isize(this, lookup_key, hash);
        if (*entry).base_exists_const_34f51() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_04853::call(key_func),
            ConstantArrayBuilder_Insert_Lambda_255::call(value_func),
            hash,
        )
    }

    pub unsafe fn base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_4f2da(
        this: *mut Self,
        lookup_key: *const isize,
        hash: u32,
        key_func: *const base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_add50,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_264,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        // Find a matching entry.
        let entry = Self::Probe_isize(this, lookup_key, hash);
        if (*entry).base_exists_const_34f51() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_add50::call(key_func),
            ConstantArrayBuilder_Insert_Lambda_264::call(value_func),
            hash,
        )
    }

    pub unsafe fn base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_0268e(
        this: *mut Self,
        lookup_key: *const isize,
        hash: u32,
        key_func: *const base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_1e958,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_272,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        // Find a matching entry.
        let entry = Self::Probe_isize(this, lookup_key, hash);
        if (*entry).base_exists_const_34f51() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_1e958::call(key_func),
            ConstantArrayBuilder_Insert_Lambda_272::call(value_func),
            hash,
        )
    }

    pub unsafe fn base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_befbe(
        this: *mut Self,
        lookup_key: *const isize,
        hash: u32,
        key_func: *const base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_8df7b,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_280,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        // Find a matching entry.
        let entry = Self::Probe_isize(this, lookup_key, hash);
        if (*entry).base_exists_const_34f51() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_8df7b::call(key_func),
            ConstantArrayBuilder_Insert_Lambda_280::call(value_func),
            hash,
        )
    }

    pub unsafe fn Probe_isize(
        this: *const Self,
        key: *const isize,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::base_capacity_const_bdf93(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).base_exists_const_34f51()
            && !(*TemplateHashMapImpl_isize_u32_a66c_Impl::match__const(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).base_hash_const_e18a9(),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::base_capacity_const_bdf93(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn FillEmptyEntry(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry<isize, u32>,
        key: *const isize,
        value: u32,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry<isize, u32> {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry::<isize, u32>::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::base_occupancy_const_bf17b(this).wrapping_add(Self::base_occupancy_const_bf17b(this) / 4)
            >= Self::base_capacity_const_bdf93(this)
        {
            Self::base_Resize_a445e(this);
            entry = Self::Probe_isize(this, key, hash);
        }
        entry
    }

    pub unsafe fn base_Resize_a445e(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let mut n = Self::base_occupancy_const_bf17b(this);
        // Allocate larger map.
        Self::base_Initialize_u32_93823(this, Self::base_capacity_const_bdf93(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).base_exists_const_34f51() {
                let mut new_entry = Self::Probe_isize(this, &raw const (*entry).key, (*entry).base_hash_const_e18a9());
                new_entry = Self::FillEmptyEntry(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    (*entry).base_hash_const_e18a9(),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_LookupOrInsert_Lambda_237<Key, Value, MatchFun, AllocationPolicy, Func> {
    pub key: *const Key,
    pub _of: std::marker::PhantomData<(Value, MatchFun, AllocationPolicy, Func)>,
}

pub type TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda_Lambda =
    TemplateHashMapImpl_LookupOrInsert_Lambda_237<
        Handle<Name>,
        i32,
        NameComparator,
        ZoneAllocationPolicy,
        TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda,
    >;

pub type TemplateHashMapImpl_c966_LookupOrInsert_Lambda_Lambda = TemplateHashMapImpl_LookupOrInsert_Lambda_237<
    Handle<Union_Map_PropertyCell_1f90>,
    Flags<u32>,
    PendingDependencies_HandleValueEqual,
    ZoneAllocationPolicy,
    TemplateHashMapImpl_c966_LookupOrInsert_Lambda,
>;

pub type TemplateHashMapImpl_6320_LookupOrInsert_Lambda_Lambda = TemplateHashMapImpl_LookupOrInsert_Lambda_237<
    internal_Tagged_c3d49<SharedFunctionInfo>,
    u32,
    KeyEqualityMatcher<Tagged_Object>,
    DefaultAllocationPolicy,
    SharedToCounterMap_Add_Lambda,
>;

pub type TemplateHashMapImpl_Literal_ptr_i32_fa46_LookupOrInsert_Lambda_Lambda =
    TemplateHashMapImpl_LookupOrInsert_Lambda_237<
        *mut Literal,
        i32,
        HashEqualityThenKeyMatcher<*mut Literal>,
        ZoneAllocationPolicy,
        ObjectLiteral_CalculateEmitStore_Lambda,
    >;

pub type TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda_Lambda = TemplateHashMapImpl_LookupOrInsert_Lambda_237<
    *mut rt::c_void,
    *mut rt::c_void,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
    DefaultAllocationPolicy,
    TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda,
>;

pub type TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda_Lambda = TemplateHashMapImpl_LookupOrInsert_Lambda_237<
    *mut rt::c_void,
    *mut rt::c_void,
    KeyEqualityMatcher<*mut rt::c_void>,
    DefaultAllocationPolicy,
    TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda,
>;

pub type TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda_Lambda = TemplateHashMapImpl_LookupOrInsert_Lambda_237<
    *mut rt::c_void,
    *mut rt::c_void,
    HashEqualityThenKeyMatcher<*mut rt::c_void>,
    ZoneAllocationPolicy,
    TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda,
>;

pub type TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda_Lambda = TemplateHashMapImpl_LookupOrInsert_Lambda_237<
    *mut rt::c_void,
    *mut rt::c_void,
    KeyEqualityMatcher<*mut rt::c_void>,
    ZoneAllocationPolicy,
    TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda,
>;

pub type base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_add50 =
    TemplateHashMapImpl_LookupOrInsert_Lambda_237<
        isize,
        u32,
        KeyEqualityMatcher<isize>,
        ZoneAllocationPolicy,
        ConstantArrayBuilder_Insert_Lambda_264,
    >;

pub type base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_1e958 =
    TemplateHashMapImpl_LookupOrInsert_Lambda_237<
        isize,
        u32,
        KeyEqualityMatcher<isize>,
        ZoneAllocationPolicy,
        ConstantArrayBuilder_Insert_Lambda_272,
    >;

pub type base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_04853 =
    TemplateHashMapImpl_LookupOrInsert_Lambda_237<
        isize,
        u32,
        KeyEqualityMatcher<isize>,
        ZoneAllocationPolicy,
        ConstantArrayBuilder_Insert_Lambda_255,
    >;

pub type base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_8df7b =
    TemplateHashMapImpl_LookupOrInsert_Lambda_237<
        isize,
        u32,
        KeyEqualityMatcher<isize>,
        ZoneAllocationPolicy,
        ConstantArrayBuilder_Insert_Lambda_280,
    >;

pub type TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda_Lambda =
    TemplateHashMapImpl_LookupOrInsert_Lambda_237<
        usize,
        u32,
        KeyEqualityMatcher<isize>,
        DefaultAllocationPolicy,
        TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda,
    >;

impl<Key: Copy, Value: Copy, MatchFun: Copy, AllocationPolicy: Copy, Func: Copy>
    TemplateHashMapImpl_LookupOrInsert_Lambda_237<Key, Value, MatchFun, AllocationPolicy, Func>
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> Key { *(*this).key }
}

impl<Key: Copy, T: Copy, MatchFun: Copy, AllocationPolicy: Copy, U: Copy>
    TemplateHashMapImpl<
        Key,
        *mut T,
        MatchFun,
        AllocationPolicy,
        base_TemplateHashMapImpl_Impl_c94e1<Key, *mut T, MatchFun, AllocationPolicy, U>,
    >
{
    pub unsafe fn Remove(this: *mut Self, mut p: *mut TemplateHashMapEntry<Key, *mut T>) -> *mut T {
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
            if q == Self::base_map_end_const_acc31(this) {
                q = (*this).impl_.map_;
            }
            // All entries between p and q have their initial position between p and q
            // and the entry p can be cleared without breaking the search for these
            // entries.
            if !TemplateHashMapEntry::<Key, *mut T>::base_exists_const_bc8f1(q) {
                break;
            }
            // Find the initial position for the entry at position q.
            let r = (*this).impl_.map_.offset(
                (TemplateHashMapEntry::<Key, *mut T>::base_hash_const_fe6b5(q)
                    & Self::base_capacity_const_bdf93(this).wrapping_sub(1)) as isize,
            );
            // If the entry at position q has its initial position outside the range
            // between p and q it can be moved forward to position p and will still be
            // found. There is now a new candidate entry for clearing.
            if (q > p && (r <= p || r > q)) || (q < p && (r <= p && r > q)) {
                TemplateHashMapEntry::<Key, *mut T>::op_assign(p, q);
                p = q;
            }
        }
        // Clear the entry which is allowed to en emptied.
        TemplateHashMapEntry::<Key, *mut T>::clear(p);
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_sub(1);
        value
    }
}

impl<MatchFun: Copy, AllocationPolicy: Copy, T: Copy>
    TemplateHashMapImpl<
        *mut rt::c_void,
        *mut rt::c_void,
        MatchFun,
        AllocationPolicy,
        base_TemplateHashMapImpl_Impl_c94e1<*mut rt::c_void, *mut rt::c_void, MatchFun, AllocationPolicy, T>,
    >
{
    pub unsafe fn base_Start_const_fff4b(
        this: *const Self,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        Self::base_Next_TemplateHashMapEntry_void_ptr_void_ptr_ptr_cons_c9a6b(this, (*this).impl_.map_.sub(1))
    }

    pub unsafe fn base_Next_TemplateHashMapEntry_void_ptr_void_ptr_ptr_cons_c9a6b(
        this: *const Self,
        mut entry: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        let end = Self::base_map_end_const_acc31(this) as *const TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>;
        entry = entry.add(1);
        while (entry as *const TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>) < end {
            if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(entry) {
                return entry;
            }
            entry = entry.add(1);
        }
        std::ptr::null_mut::<TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>>()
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
    pub unsafe fn call_Literal_ptr_ref(
        self,
        hash1: u32,
        hash2: u32,
        key1: *const *mut Literal,
        key2: *const *mut Literal,
    ) -> bool {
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
    T = base_TemplateHashMapImpl_Impl_c94e1<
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
    pub unsafe fn dtor(this: *mut Self) {
        TemplateHashMapImpl_void_ptr_97a1::base_dtor_2c64e(this as *mut TemplateHashMapImpl_void_ptr_97a1);
    }

    #[inline]
    pub unsafe fn ctor_DefaultAllocationPolicy(
        this: *mut Self,
        match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
        capacity: u32,
        allocator: DefaultAllocationPolicy,
    ) {
        TemplateHashMapImpl_void_ptr_97a1::ctor_u32_HashEqualityThenKeyMatcher_void_ptr_fn_Defa(
            this as *mut TemplateHashMapImpl_void_ptr_97a1,
            capacity,
            HashEqualityThenKeyMatcher::<*mut rt::c_void>::new(match_),
            allocator,
        );
    }
}

impl CustomMatcherTemplateHashMapImpl<ZoneAllocationPolicy, TemplateHashMapImpl_void_ptr_9024_Impl> {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
        capacity: u32,
        allocator: ZoneAllocationPolicy,
    ) {
        TemplateHashMapImpl_void_ptr_9024::ctor_u32_HashEqualityThenKeyMatcher_void_ptr_fn_Zone(
            this as *mut TemplateHashMapImpl_void_ptr_9024,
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

impl KeyEqualityMatcher<Tagged_Object> {
    #[inline]
    pub unsafe fn call_Tagged_Object_ref(
        self,
        hash1: u32,
        hash2: u32,
        key1: Tagged_Object,
        key2: Tagged_Object,
    ) -> bool {
        key1.base.op_eq::<1>(key2.base)
    }
}

impl KeyEqualityMatcher<*mut rt::c_void> {
    #[inline]
    pub unsafe fn call_void_ptr_ref(
        self,
        hash1: u32,
        hash2: u32,
        key1: *mut rt::c_void,
        key2: *mut rt::c_void,
    ) -> bool {
        key1 == key2
    }
}

/// Hashmap<void*, void*> which compares the key pointers directly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTemplateHashMapImpl<
    AllocationPolicy,
    T = base_TemplateHashMapImpl_Impl_c94e1<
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

impl PointerTemplateHashMapImpl<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_9936_Impl> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TemplateHashMapImpl_void_ptr_9936::base_dtor_f6829(this as *mut TemplateHashMapImpl_void_ptr_9936);
    }

    #[inline]
    pub unsafe fn ctor_DefaultAllocationPolicy(this: *mut Self, capacity: u32, allocator: DefaultAllocationPolicy) {
        TemplateHashMapImpl_void_ptr_9936::ctor_u32_T_DefaultAllocationPolicy(
            this as *mut TemplateHashMapImpl_void_ptr_9936,
            capacity,
            rt::zeroed!(KeyEqualityMatcher<*mut rt::c_void>),
            allocator,
        );
    }
}

impl PointerTemplateHashMapImpl<ZoneAllocationPolicy> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, capacity: u32, allocator: ZoneAllocationPolicy) {
        TemplateHashMapImpl_void_ptr_3292::ctor_u32_T_ZoneAllocationPolicy(
            this as *mut TemplateHashMapImpl_void_ptr_3292,
            capacity,
            rt::zeroed!(KeyEqualityMatcher<*mut rt::c_void>),
            allocator,
        );
    }

    #[inline]
    pub unsafe fn ctor_PointerTemplateHashMapImpl_ZoneAllocationPolicy_ref(
        this: *mut Self,
        other: *const Self,
        allocator: ZoneAllocationPolicy,
    ) {
        TemplateHashMapImpl_void_ptr_3292::ctor(
            this as *mut TemplateHashMapImpl_void_ptr_3292,
            other as *const TemplateHashMapImpl_void_ptr_3292,
            allocator,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        TemplateHashMapImpl_void_ptr_3292::op_assign(
            &raw mut (*this).base,
            other as *mut TemplateHashMapImpl_void_ptr_3292,
        );
        this
    }
}

/// A hash map for pointer keys and values with an STL-like interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMap<Value> {
    pub base: TemplateHashMapImpl_void_ptr_9024,
    pub _of: std::marker::PhantomData<Value>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMap_value_type<Value> {
    pub first: *mut Literal,
    pub second: *mut Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMap_Iterator_<Value> {
    pub map_: *const TemplateHashMapImpl_void_ptr_9024,
    pub entry_: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
    pub _of: std::marker::PhantomData<Value>,
}

impl<T: Copy> TemplateHashMap_Iterator_<Accessors<T>> {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut TemplateHashMap_value_type<Accessors<T>> {
        (*this).entry_ as *mut TemplateHashMap_value_type<Accessors<T>>
    }

    #[inline]
    pub unsafe fn new(
        map: *const TemplateHashMapImpl_void_ptr_9024,
        entry: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>,
    ) -> Self {
        Self { map_: map, entry_: entry, _of: std::marker::PhantomData }
    }
}

impl<T: Copy> TemplateHashMap<Accessors<T>> {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
        allocator: ZoneAllocationPolicy,
    ) {
        TemplateHashMapImpl_void_ptr_9024::ctor_u32_HashEqualityThenKeyMatcher_void_ptr_fn_Zone(
            this as *mut TemplateHashMapImpl_void_ptr_9024,
            kDefaultHashMapCapacity,
            HashEqualityThenKeyMatcher::<*mut rt::c_void>::new(match_),
            allocator,
        );
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, key: *mut Literal, insert: bool) -> TemplateHashMap_Iterator_<Accessors<T>> {
        if insert {
            return TemplateHashMap_Iterator_::<Accessors<T>>::new(
                this as *const TemplateHashMapImpl_void_ptr_9024,
                TemplateHashMapImpl_void_ptr_9024::base_LookupOrInsert_void_ptr_ref_u32_a29da(
                    this as *mut TemplateHashMapImpl_void_ptr_9024,
                    &(key as *mut rt::c_void),
                    Literal::Hash(key),
                ),
            );
        }
        TemplateHashMap_Iterator_::<Accessors<T>>::new(
            this as *const TemplateHashMapImpl_void_ptr_9024,
            TemplateHashMapImpl_void_ptr_9024::base_Lookup_void_ptr_ref_u32_const_4b0dc(
                this as *const TemplateHashMapImpl_void_ptr_9024,
                &(key as *mut rt::c_void),
                Literal::Hash(key),
            ),
        )
    }
}
