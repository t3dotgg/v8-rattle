// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/identity-map.cc, src/utils/identity-map.h

use crate::include::v8_callbacks::GCType;
use crate::lib::__memory::uninitialized_algorithms::uninitialized_fill_n_usize_ptr_usize_usize;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::__utility::swap::swap_usize;
use crate::src::base::hashing::hash_usize;
use crate::src::base::hashmap::DefaultAllocationPolicy;
use crate::src::base::logging::{CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::copies::lib::__utility::pair::pair_i32_bool;
use crate::src::copies::lib::__vector::vector::{vector_i32, vector_pair_usize_usize};
use crate::src::copies::lib::tuple::{tie_i32_bool, tuple_i32_ref_bool_ref};
use crate::src::handles::handles::DirectHandle_Object;
use crate::src::heap::gc_callbacks::{GCRootsProvider, GCRootsProvider_TYPE_INFO};
use crate::src::heap::heap::Heap;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::snapshot::references::SerializerReference;
use crate::src::utils::allocation::FreeStoreAllocationPolicy;
use crate::src::zone::zone::ZoneAllocationPolicy;

pub const kInitialIdentityMapSize: i32 = 4;

pub const kResizeFactor: i32 = 2;

impl IdentityMapBase {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const IdentityMapBase_VTABLE.0.0.slots as *const rt::Table;
        GCRootsProvider::dtor(this as *mut GCRootsProvider);
    }

    pub unsafe fn Clear(this: *mut Self) {
        if !(*this).keys_.is_null() {
            Heap::RemoveGlobalGCRootsProvider((*this).heap_, this as *mut GCRootsProvider);
            ((**(this as *const *const IdentityMapBase_vtable)).DeletePointerArray)(
                this,
                (*this).keys_,
                (*this).capacity_ as usize,
            );
            ((**(this as *const *const IdentityMapBase_vtable)).DeletePointerArray)(
                this,
                (*this).values_,
                (*this).capacity_ as usize,
            );
            (*this).keys_ = std::ptr::null_mut::<usize>();
            (*this).values_ = std::ptr::null_mut::<usize>();
            (*this).size_ = 0;
            (*this).capacity_ = 0;
            (*this).mask_ = 0;
        }
    }

    pub unsafe fn EnableIteration(this: *mut Self) {
        rt::check!(!Self::is_iterable(this), V8_Fatal, c"!is_iterable()");
        (*this).is_iterable_ = true;
    }

    pub unsafe fn DisableIteration(this: *mut Self) {
        rt::check!(Self::is_iterable(this), V8_Fatal, c"is_iterable()");
        (*this).is_iterable_ = false;
    }

    pub unsafe fn ScanKeysFor(this: *const Self, address: usize, hash: u32) -> pair_i32_bool {
        let start = (hash & (*this).mask_ as u32) as i32;
        let not_mapped: usize = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
        let mut index = start;
        while index < (*this).capacity_ {
            if *(*this).keys_.offset(index as isize) == address {
                return pair_i32_bool::new_i32_ref_bool_0(index, true);
            }
            if *(*this).keys_.offset(index as isize) == not_mapped {
                return pair_i32_bool::new_i32_ref_bool_0(index, false);
            }
            index = index.wrapping_add(1);
        }
        let mut index: i32 = 0;
        while index < start {
            if *(*this).keys_.offset(index as isize) == address {
                return pair_i32_bool::new_i32_ref_bool_0(index, true);
            }
            if *(*this).keys_.offset(index as isize) == not_mapped {
                return pair_i32_bool::new_i32_ref_bool_0(index, false);
            }
            index = index.wrapping_add(1);
        }
        pair_i32_bool::new_i32_bool_0(-1, false)
    }

    pub unsafe fn ShouldGrow(this: *const Self) -> bool {
        // Grow the map if we reached >= 80% occupancy.
        (*this).size_.wrapping_add((*this).size_ / 4) >= (*this).capacity_
    }

    pub unsafe fn InsertKey(this: *mut Self, address: usize, hash: u32) -> pair_i32_bool {
        if Self::ShouldGrow(this) {
            Self::Resize(this, (*this).capacity_.wrapping_mul(kResizeFactor));
        }
        let not_mapped: usize = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
        let start = (hash & (*this).mask_ as u32) as i32;
        // Guaranteed to terminate since size_ < capacity_, there must be at least
        // one empty slot.
        let mut index = start;
        loop {
            if *(*this).keys_.offset(index as isize) == address {
                return pair_i32_bool::new_i32_ref_bool_0(index, true);
            }
            if *(*this).keys_.offset(index as isize) == not_mapped {
                (*this).size_ = (*this).size_.wrapping_add(1);
                *(*this).keys_.offset(index as isize) = address;
                return pair_i32_bool::new_i32_ref_bool_0(index, false);
            }
            index = index.wrapping_add(1) & (*this).mask_;
        }
    }

    pub unsafe fn DeleteIndex(this: *mut Self, mut index: i32, deleted_value: *mut usize) -> bool {
        if !deleted_value.is_null() {
            *deleted_value = *(*this).values_.offset(index as isize);
        }
        let not_mapped: usize = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
        *(*this).keys_.offset(index as isize) = not_mapped;
        *(*this).values_.offset(index as isize) = 0;
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if (*this).capacity_ > kInitialIdentityMapSize
            && (*this).size_.wrapping_mul(kResizeFactor) < (*this).capacity_ / kResizeFactor
        {
            Self::Resize(this, (*this).capacity_ / kResizeFactor);
            return true;
        }
        // Move any collisions to their new correct location.
        let mut next_index = index;
        loop {
            next_index = next_index.wrapping_add(1) & (*this).mask_;
            let key = *(*this).keys_.offset(next_index as isize);
            if key == not_mapped {
                break;
            }
            let expected_index = (Self::Hash(this, key) & (*this).mask_ as u32) as i32;
            if index < next_index {
                if index < expected_index && expected_index <= next_index {
                    continue;
                }
            } else if index < expected_index || expected_index <= next_index {
                continue;
            }
            swap_usize((*this).keys_.offset(index as isize), (*this).keys_.offset(next_index as isize));
            swap_usize((*this).values_.offset(index as isize), (*this).values_.offset(next_index as isize));
            index = next_index;
        }
        true
    }

    pub unsafe fn Lookup(this: *const Self, key: usize) -> i32 {
        let hash = Self::Hash(this, key);
        let mut index: i32 = 0;
        let mut found = false;
        let mut t_2: pair_i32_bool = Self::ScanKeysFor(this, key, hash);
        tuple_i32_ref_bool_ref::op_assign_i32_bool_0(&mut tie_i32_bool(&raw mut index, &raw mut found), &raw mut t_2);
        if !found && (*this).invalidated_ {
            // Miss; rehash if there was a GC, then lookup again.
            Self::Rehash(this as *mut Self);
            let mut t_4: pair_i32_bool = Self::ScanKeysFor(this, key, hash);
            tuple_i32_ref_bool_ref::op_assign_i32_bool_0(
                &mut tie_i32_bool(&raw mut index, &raw mut found),
                &raw mut t_4,
            );
        }
        if found { index } else { -1 }
    }

    pub unsafe fn LookupOrInsert(this: *mut Self, key: usize) -> pair_i32_bool {
        let hash = Self::Hash(this, key);
        // Perform an optimistic lookup.
        let mut index: i32 = 0;
        let mut already_exists = false;
        let mut t_2: pair_i32_bool = Self::ScanKeysFor(this, key, hash);
        tuple_i32_ref_bool_ref::op_assign_i32_bool_0(
            &mut tie_i32_bool(&raw mut index, &raw mut already_exists),
            &raw mut t_2,
        );
        if !already_exists {
            // Miss; rehash if there was a GC, then insert.
            if (*this).invalidated_ {
                Self::Rehash(this);
                index = -1;
            }
            if index < 0 || Self::ShouldGrow(this) {
                let mut t_4: pair_i32_bool = Self::InsertKey(this, key, hash);
                tuple_i32_ref_bool_ref::op_assign_i32_bool_0(
                    &mut tie_i32_bool(&raw mut index, &raw mut already_exists),
                    &raw mut t_4,
                );
            } else {
                // If rehashing is not necessary, and the table is already big enough,
                // then avoid calling InsertKey because it would search the table again
                // and we already found an adequate location to insert the new key.
                (*this).size_ = (*this).size_.wrapping_add(1);
                *(*this).keys_.offset(index as isize) = key;
            }
        }
        pair_i32_bool::new_i32_ref_bool_ref_0(index, already_exists)
    }

    pub unsafe fn Hash(this: *const Self, address: usize) -> u32 {
        let _cmp =
            CmpNEImpl_usize_usize(address, ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr());
        rt::check!(_cmp, V8_Fatal, c"address != ReadOnlyRoots(heap_).not_mapped_symbol().ptr()");
        (*this).hasher_.call(address) as u32
    }

    // Searches this map for the given key using the object's address
    // as the identity, returning:
    //    found => a pointer to the storage location for the value, true
    //    not found => a pointer to a new storage location for the value, false
    pub unsafe fn FindOrInsertEntry(this: *mut Self, key: usize) -> IdentityMapFindResult_usize {
        rt::check!(!Self::is_iterable(this), V8_Fatal, c"!is_iterable()");
        if (*this).capacity_ == 0 {
            return IdentityMapFindResult_usize { entry: Self::InsertEntry(this, key), already_exists: false };
        }
        let lookup_result = Self::LookupOrInsert(this, key);
        IdentityMapFindResult_usize {
            entry: (*this).values_.offset(lookup_result.first as isize),
            already_exists: lookup_result.second,
        }
    }

    // Searches this map for the given key using the object's address
    // as the identity, returning:
    //    found => a pointer to the storage location for the value
    //    not found => {nullptr}
    pub unsafe fn FindEntry(this: *const Self, key: usize) -> *mut usize {
        rt::check!(!Self::is_iterable(this), V8_Fatal, c"!is_iterable()");
        if (*this).size_ == 0 {
            return std::ptr::null_mut::<usize>();
        }
        let index = Self::Lookup(this, key);
        if index >= 0 { (*this).values_.offset(index as isize) } else { std::ptr::null_mut::<usize>() }
    }

    // Inserts the given key using the object's address as the identity, returning
    // a pointer to the new storage location for the value.
    pub unsafe fn InsertEntry(this: *mut Self, key: usize) -> *mut usize {
        rt::check!(!Self::is_iterable(this), V8_Fatal, c"!is_iterable()");
        if (*this).capacity_ == 0 {
            // Allocate the initial storage for keys and values.
            (*this).capacity_ = kInitialIdentityMapSize;
            (*this).mask_ = kInitialIdentityMapSize - 1;
            (*this).invalidated_ = false;
            let not_mapped: usize = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
            (*this).keys_ = ((**(this as *const *const IdentityMapBase_vtable)).NewPointerArray)(
                this,
                (*this).capacity_ as usize,
                not_mapped,
            );
            let mut i: i32 = 0;
            while i < (*this).capacity_ {
                *(*this).keys_.offset(i as isize) = not_mapped;
                i = i.wrapping_add(1);
            }
            (*this).values_ = ((**(this as *const *const IdentityMapBase_vtable)).NewPointerArray)(
                this,
                (*this).capacity_ as usize,
                0,
            );
            // Register with the GC. Appending to Heap because IdentityMap is passed
            // around between threads.
            Heap::AddGlobalGCRootsProvider((*this).heap_, this as *mut GCRootsProvider);
        } else {
            // Rehash if there was a GC, then insert.
            if (*this).invalidated_ {
                Self::Rehash(this);
            }
        }
        let mut index: i32 = 0;
        let mut already_exists = false;
        let mut t_2: pair_i32_bool = Self::InsertKey(this, key, Self::Hash(this, key));
        tuple_i32_ref_bool_ref::op_assign_i32_bool_0(
            &mut tie_i32_bool(&raw mut index, &raw mut already_exists),
            &raw mut t_2,
        );
        (*this).values_.offset(index as isize)
    }

    // Deletes the given key from the map using the object's address as the
    // identity, returning true iff the key was found (in which case, the value
    // argument will be set to the deleted entry's value).
    pub unsafe fn DeleteEntry(this: *mut Self, key: usize, deleted_value: *mut usize) -> bool {
        rt::check!(!Self::is_iterable(this), V8_Fatal, c"!is_iterable()");
        if (*this).size_ == 0 {
            return false;
        }
        let index = Self::Lookup(this, key);
        if index < 0 {
            return false;
        }
        Self::DeleteIndex(this, index, deleted_value)
    }

    pub unsafe fn KeyAtIndex(this: *const Self, index: i32) -> usize {
        rt::check!(Self::is_iterable(this), V8_Fatal, c"is_iterable()");
        *(*this).keys_.offset(index as isize)
    }

    pub unsafe fn EntryAtIndex(this: *const Self, index: i32) -> *mut usize {
        rt::check!(Self::is_iterable(this), V8_Fatal, c"is_iterable()");
        (*this).values_.offset(index as isize)
    }

    pub unsafe fn NextIndex(this: *const Self, mut index: i32) -> i32 {
        rt::check!(Self::is_iterable(this), V8_Fatal, c"is_iterable()");
        let not_mapped: usize = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
        index = index.wrapping_add(1);
        while index < (*this).capacity_ {
            if *(*this).keys_.offset(index as isize) != not_mapped {
                return index;
            }
            index = index.wrapping_add(1);
        }
        (*this).capacity_
    }

    pub unsafe fn Rehash(this: *mut Self) {
        rt::check!(!Self::is_iterable(this), V8_Fatal, c"!is_iterable()");
        // Mark as no longer invalidated.
        (*this).invalidated_ = false;
        // Assume that most objects won't be moved.
        let mut reinsert = vector_pair_usize_usize::new();
        let _reinsert = rt::guard(&raw mut reinsert);
        // Search the table looking for keys that wouldn't be found with their
        // current hashcode and evacuate them.
        let mut last_empty: i32 = -1;
        let not_mapped: usize = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
        let mut i: i32 = 0;
        while i < (*this).capacity_ {
            if *(*this).keys_.offset(i as isize) == not_mapped {
                last_empty = i;
            } else {
                let pos = (Self::Hash(this, *(*this).keys_.offset(i as isize)) & (*this).mask_ as u32) as i32;
                if pos <= last_empty || pos > i {
                    // Evacuate an entry that is in the wrong place.
                    vector_pair_usize_usize::push_back(
                        &raw mut reinsert,
                        &mut pair_usize_usize::__Cr_new_usize_ref_usize_ref_0_usize_ref_usize_ref_155_08dad(
                            *(*this).keys_.offset(i as isize),
                            *(*this).values_.offset(i as isize),
                        ),
                    );
                    *(*this).keys_.offset(i as isize) = not_mapped;
                    *(*this).values_.offset(i as isize) = 0;
                    last_empty = i;
                    (*this).size_ = (*this).size_.wrapping_sub(1);
                }
            }
            i = i.wrapping_add(1);
        }
        // Reinsert all the key/value pairs that were in the wrong place.
        for pair in rt::values(
            vector_pair_usize_usize::begin(&raw mut reinsert).__i_,
            vector_pair_usize_usize::end(&raw mut reinsert).__i_,
        ) {
            let index = Self::InsertKey(this, pair.first, Self::Hash(this, pair.first)).first;
            *(*this).values_.offset(index as isize) = pair.second;
        }
    }

    pub unsafe fn Resize(this: *mut Self, new_capacity: i32) {
        rt::check!(!Self::is_iterable(this), V8_Fatal, c"!is_iterable()");
        let old_capacity = (*this).capacity_;
        let old_keys = (*this).keys_;
        let old_values = (*this).values_;
        (*this).capacity_ = new_capacity;
        (*this).mask_ = (*this).capacity_.wrapping_sub(1);
        (*this).invalidated_ = false;
        (*this).size_ = 0;
        let not_mapped: usize = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
        (*this).keys_ = ((**(this as *const *const IdentityMapBase_vtable)).NewPointerArray)(
            this,
            (*this).capacity_ as usize,
            not_mapped,
        );
        (*this).values_ =
            ((**(this as *const *const IdentityMapBase_vtable)).NewPointerArray)(this, (*this).capacity_ as usize, 0);
        for i in 0..old_capacity {
            if *old_keys.offset(i as isize) == not_mapped {
                continue;
            }
            let index =
                Self::InsertKey(this, *old_keys.offset(i as isize), Self::Hash(this, *old_keys.offset(i as isize)))
                    .first;
            *(*this).values_.offset(index as isize) = *old_values.offset(i as isize);
        }
        // Delete old storage;
        ((**(this as *const *const IdentityMapBase_vtable)).DeletePointerArray)(this, old_keys, old_capacity as usize);
        ((**(this as *const *const IdentityMapBase_vtable)).DeletePointerArray)(
            this,
            old_values,
            old_capacity as usize,
        );
    }

    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kIdentityMap,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_usize_ptr((*this).keys_)),
            rt::same_bytes(FullObjectSlot::new_usize_ptr((*this).keys_.offset((*this).capacity_ as isize))),
        );
    }

    pub unsafe fn GCEpilogueInSafepoint(this: *mut Self, gc_type: GCType) { (*this).invalidated_ = true; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapFindResult_i32 {
    pub entry: *mut i32,
    pub already_exists: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapFindResult_vector_i32_ptr {
    pub entry: *mut *mut vector_i32,
    pub already_exists: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapFindResult_u32 {
    pub entry: *mut u32,
    pub already_exists: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapFindResult_usize_ptr {
    pub entry: *mut *mut usize,
    pub already_exists: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapFindResult_usize {
    pub entry: *mut usize,
    pub already_exists: bool,
}

pub static IdentityMapBase_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal15IdentityMapBaseE", GCRootsProvider_TYPE_INFO.p()));

// Base class of identity maps contains shared code for all template
// instantiations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapBase {
    pub base: GCRootsProvider,
    pub hasher_: hash_usize,
    pub heap_: *mut Heap,
    // Set to true on GCs. We need to Rehash() once true.
    pub invalidated_: bool,
    pub size_: i32,
    pub capacity_: i32,
    pub mask_: i32,
    pub keys_: *mut usize,
    pub values_: *mut usize,
    pub is_iterable_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapBase_vtable {
    pub destroy: unsafe fn(*mut IdentityMapBase),
    pub delete: unsafe fn(*mut IdentityMapBase),
    pub Iterate: unsafe fn(*mut IdentityMapBase, *mut RootVisitor),
    pub GCEpilogueInSafepoint: unsafe fn(*mut IdentityMapBase, GCType),
    pub NewPointerArray: unsafe fn(*mut IdentityMapBase, usize, usize) -> *mut usize,
    pub DeletePointerArray: unsafe fn(*mut IdentityMapBase, *mut usize, usize),
}

pub static IdentityMapBase_VTABLE: rt::Const<(rt::VTable<IdentityMapBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: IdentityMapBase_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: IdentityMapBase_vtable {
        destroy: IdentityMapBase::dtor,
        delete: |p0| unsafe {
            IdentityMapBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Iterate: IdentityMapBase::Iterate,
        GCEpilogueInSafepoint: IdentityMapBase::GCEpilogueInSafepoint,
        NewPointerArray: |p0, p1, p2| rt::pure_virtual(),
        DeletePointerArray: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl IdentityMapBase {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).size_ }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> i32 { (*this).capacity_ }

    #[inline]
    pub unsafe fn is_iterable(this: *const Self) -> bool { (*this).is_iterable_ }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self {
            base: GCRootsProvider::new(),
            hasher_: rt::room!(hash_usize),
            heap_: heap,
            invalidated_: false,
            size_: 0,
            capacity_: 0,
            mask_: 0,
            keys_: std::ptr::null_mut::<usize>(),
            values_: std::ptr::null_mut::<usize>(),
            is_iterable_: false,
        };
        this.base.vptr = &raw const IdentityMapBase_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

// Implements an identity map from object addresses to a given value type {V}.
// The map is robust w.r.t. garbage collection by synchronization with the
// supplied {heap}.
//
//  * Keys are treated as strong roots.
//  * The value type {V} must be reinterpret_cast'able to {uintptr_t}
//  * The value type {V} must not be a heap type.
//
// Note: IdentityMap methods must not be called during the mark-compact phase
// since rehashing there may lead to incorrect results.
// Note: When using IdentityMap in concurrent settings, be aware that reads
// (e.g. `Find`) may trigger lazy rehashing and thus must be treated as write
// operations wrt synchronization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_i32_DefaultAllocationPolicy {
    pub base: GCRootsProvider,
    pub hasher_: hash_usize,
    pub heap_: *mut Heap,
    // Set to true on GCs. We need to Rehash() once true.
    pub invalidated_: bool,
    pub size_: i32,
    pub capacity_: i32,
    pub mask_: i32,
    pub keys_: *mut usize,
    pub values_: *mut usize,
    pub is_iterable_: bool,
    pub allocator_: DefaultAllocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_i32_DefaultAllocationPolicy_vtable {
    pub destroy: unsafe fn(*mut IdentityMap_i32_DefaultAllocationPolicy),
    pub delete: unsafe fn(*mut IdentityMap_i32_DefaultAllocationPolicy),
    pub Iterate: unsafe fn(*mut IdentityMap_i32_DefaultAllocationPolicy, *mut RootVisitor),
    pub GCEpilogueInSafepoint: unsafe fn(*mut IdentityMap_i32_DefaultAllocationPolicy, GCType),
    pub NewPointerArray: unsafe fn(*mut IdentityMap_i32_DefaultAllocationPolicy, usize, usize) -> *mut usize,
    pub DeletePointerArray: unsafe fn(*mut IdentityMap_i32_DefaultAllocationPolicy, *mut usize, usize),
}

pub static IdentityMap_i32_DefaultAllocationPolicy_VTABLE: rt::Const<(
    rt::VTable<IdentityMap_i32_DefaultAllocationPolicy_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMap_i32_DefaultAllocationPolicy_vtable {
        destroy: IdentityMap_i32_DefaultAllocationPolicy::dtor,
        delete: |p0| unsafe {
            IdentityMap_i32_DefaultAllocationPolicy::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) },
        GCEpilogueInSafepoint: |p0, p1| unsafe {
            IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1)
        },
        NewPointerArray: IdentityMap_i32_DefaultAllocationPolicy::NewPointerArray,
        DeletePointerArray: IdentityMap_i32_DefaultAllocationPolicy::DeletePointerArray,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_vector_i32_ptr_8be8 {
    pub base: GCRootsProvider,
    pub hasher_: hash_usize,
    pub heap_: *mut Heap,
    // Set to true on GCs. We need to Rehash() once true.
    pub invalidated_: bool,
    pub size_: i32,
    pub capacity_: i32,
    pub mask_: i32,
    pub keys_: *mut usize,
    pub values_: *mut usize,
    pub is_iterable_: bool,
    pub allocator_: DefaultAllocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_vector_i32_ptr_8be8_vtable {
    pub destroy: unsafe fn(*mut IdentityMap_vector_i32_ptr_8be8),
    pub delete: unsafe fn(*mut IdentityMap_vector_i32_ptr_8be8),
    pub Iterate: unsafe fn(*mut IdentityMap_vector_i32_ptr_8be8, *mut RootVisitor),
    pub GCEpilogueInSafepoint: unsafe fn(*mut IdentityMap_vector_i32_ptr_8be8, GCType),
    pub NewPointerArray: unsafe fn(*mut IdentityMap_vector_i32_ptr_8be8, usize, usize) -> *mut usize,
    pub DeletePointerArray: unsafe fn(*mut IdentityMap_vector_i32_ptr_8be8, *mut usize, usize),
}

pub static IdentityMap_vector_i32_ptr_8be8_VTABLE: rt::Const<(rt::VTable<IdentityMap_vector_i32_ptr_8be8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IdentityMap_vector_i32_ptr_8be8_vtable {
            destroy: IdentityMap_vector_i32_ptr_8be8::dtor,
            delete: |p0| unsafe {
                IdentityMap_vector_i32_ptr_8be8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) },
            GCEpilogueInSafepoint: |p0, p1| unsafe {
                IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1)
            },
            NewPointerArray: IdentityMap_vector_i32_ptr_8be8::NewPointerArray,
            DeletePointerArray: IdentityMap_vector_i32_ptr_8be8::DeletePointerArray,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_u32_FreeStoreAllocationPolicy {
    pub base: GCRootsProvider,
    pub hasher_: hash_usize,
    pub heap_: *mut Heap,
    // Set to true on GCs. We need to Rehash() once true.
    pub invalidated_: bool,
    pub size_: i32,
    pub capacity_: i32,
    pub mask_: i32,
    pub keys_: *mut usize,
    pub values_: *mut usize,
    pub is_iterable_: bool,
    pub allocator_: FreeStoreAllocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_u32_FreeStoreAllocationPolicy_vtable {
    pub destroy: unsafe fn(*mut IdentityMap_u32_FreeStoreAllocationPolicy),
    pub delete: unsafe fn(*mut IdentityMap_u32_FreeStoreAllocationPolicy),
    pub Iterate: unsafe fn(*mut IdentityMap_u32_FreeStoreAllocationPolicy, *mut RootVisitor),
    pub GCEpilogueInSafepoint: unsafe fn(*mut IdentityMap_u32_FreeStoreAllocationPolicy, GCType),
    pub NewPointerArray: unsafe fn(*mut IdentityMap_u32_FreeStoreAllocationPolicy, usize, usize) -> *mut usize,
    pub DeletePointerArray: unsafe fn(*mut IdentityMap_u32_FreeStoreAllocationPolicy, *mut usize, usize),
}

pub static IdentityMap_u32_FreeStoreAllocationPolicy_VTABLE: rt::Const<(
    rt::VTable<IdentityMap_u32_FreeStoreAllocationPolicy_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMap_u32_FreeStoreAllocationPolicy_vtable {
        destroy: IdentityMap_u32_FreeStoreAllocationPolicy::dtor,
        delete: |p0| unsafe {
            IdentityMap_u32_FreeStoreAllocationPolicy::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) },
        GCEpilogueInSafepoint: |p0, p1| unsafe {
            IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1)
        },
        NewPointerArray: IdentityMap_u32_FreeStoreAllocationPolicy::NewPointerArray,
        DeletePointerArray: IdentityMap_u32_FreeStoreAllocationPolicy::DeletePointerArray,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_u32_ZoneAllocationPolicy {
    pub base: IdentityMapBase,
    pub allocator_: ZoneAllocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_u32_ZoneAllocationPolicy_vtable {
    pub destroy: unsafe fn(*mut IdentityMap_u32_ZoneAllocationPolicy),
    pub delete: unsafe fn(*mut IdentityMap_u32_ZoneAllocationPolicy),
    pub Iterate: unsafe fn(*mut IdentityMap_u32_ZoneAllocationPolicy, *mut RootVisitor),
    pub GCEpilogueInSafepoint: unsafe fn(*mut IdentityMap_u32_ZoneAllocationPolicy, GCType),
    pub NewPointerArray: unsafe fn(*mut IdentityMap_u32_ZoneAllocationPolicy, usize, usize) -> *mut usize,
    pub DeletePointerArray: unsafe fn(*mut IdentityMap_u32_ZoneAllocationPolicy, *mut usize, usize),
}

pub static IdentityMap_u32_ZoneAllocationPolicy_VTABLE: rt::Const<(
    rt::VTable<IdentityMap_u32_ZoneAllocationPolicy_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMap_u32_ZoneAllocationPolicy_vtable {
        destroy: IdentityMap_u32_ZoneAllocationPolicy::dtor,
        delete: |p0| unsafe {
            IdentityMap_u32_ZoneAllocationPolicy::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) },
        GCEpilogueInSafepoint: |p0, p1| unsafe {
            IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1)
        },
        NewPointerArray: IdentityMap_u32_ZoneAllocationPolicy::NewPointerArray,
        DeletePointerArray: IdentityMap_u32_ZoneAllocationPolicy::DeletePointerArray,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalHandlesMap {
    pub base: IdentityMapBase,
    pub allocator_: ZoneAllocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalHandlesMap_vtable {
    pub destroy: unsafe fn(*mut CanonicalHandlesMap),
    pub delete: unsafe fn(*mut CanonicalHandlesMap),
    pub Iterate: unsafe fn(*mut CanonicalHandlesMap, *mut RootVisitor),
    pub GCEpilogueInSafepoint: unsafe fn(*mut CanonicalHandlesMap, GCType),
    pub NewPointerArray: unsafe fn(*mut CanonicalHandlesMap, usize, usize) -> *mut usize,
    pub DeletePointerArray: unsafe fn(*mut CanonicalHandlesMap, *mut usize, usize),
}

pub static CanonicalHandlesMap_VTABLE: rt::Const<(rt::VTable<CanonicalHandlesMap_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CanonicalHandlesMap_vtable {
            destroy: CanonicalHandlesMap::dtor,
            delete: |p0| unsafe {
                CanonicalHandlesMap::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) },
            GCEpilogueInSafepoint: |p0, p1| unsafe {
                IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1)
            },
            NewPointerArray: CanonicalHandlesMap::NewPointerArray,
            DeletePointerArray: CanonicalHandlesMap::DeletePointerArray,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_7bba {
    pub base: GCRootsProvider,
    pub hasher_: hash_usize,
    pub heap_: *mut Heap,
    // Set to true on GCs. We need to Rehash() once true.
    pub invalidated_: bool,
    pub size_: i32,
    pub capacity_: i32,
    pub mask_: i32,
    pub keys_: *mut usize,
    pub values_: *mut usize,
    pub is_iterable_: bool,
    pub allocator_: DefaultAllocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_7bba_vtable {
    pub destroy: unsafe fn(*mut IdentityMap_7bba),
    pub delete: unsafe fn(*mut IdentityMap_7bba),
    pub Iterate: unsafe fn(*mut IdentityMap_7bba, *mut RootVisitor),
    pub GCEpilogueInSafepoint: unsafe fn(*mut IdentityMap_7bba, GCType),
    pub NewPointerArray: unsafe fn(*mut IdentityMap_7bba, usize, usize) -> *mut usize,
    pub DeletePointerArray: unsafe fn(*mut IdentityMap_7bba, *mut usize, usize),
}

pub static IdentityMap_7bba_VTABLE: rt::Const<(rt::VTable<IdentityMap_7bba_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMap_7bba_vtable {
        destroy: IdentityMap_7bba::dtor,
        delete: |p0| unsafe {
            IdentityMap_7bba::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) },
        GCEpilogueInSafepoint: |p0, p1| unsafe {
            IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1)
        },
        NewPointerArray: IdentityMap_7bba::NewPointerArray,
        DeletePointerArray: IdentityMap_7bba::DeletePointerArray,
    },
},));

impl IdentityMap_i32_DefaultAllocationPolicy {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: DefaultAllocationPolicy) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher_: rt::room!(hash_usize),
            heap_: std::ptr::null_mut::<Heap>(),
            invalidated_: false,
            size_: 0,
            capacity_: 0,
            mask_: 0,
            keys_: std::ptr::null_mut::<usize>(),
            values_: std::ptr::null_mut::<usize>(),
            is_iterable_: false,
            allocator_: rt::room!(DefaultAllocationPolicy),
        };
        *(&raw mut this as *mut IdentityMapBase) = IdentityMapBase::new(heap);
        this.base.vptr = &raw const IdentityMap_i32_DefaultAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl IdentityMap_vector_i32_ptr_8be8 {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: DefaultAllocationPolicy) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher_: rt::room!(hash_usize),
            heap_: std::ptr::null_mut::<Heap>(),
            invalidated_: false,
            size_: 0,
            capacity_: 0,
            mask_: 0,
            keys_: std::ptr::null_mut::<usize>(),
            values_: std::ptr::null_mut::<usize>(),
            is_iterable_: false,
            allocator_: rt::room!(DefaultAllocationPolicy),
        };
        *(&raw mut this as *mut IdentityMapBase) = IdentityMapBase::new(heap);
        this.base.vptr = &raw const IdentityMap_vector_i32_ptr_8be8_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: FreeStoreAllocationPolicy) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher_: rt::room!(hash_usize),
            heap_: std::ptr::null_mut::<Heap>(),
            invalidated_: false,
            size_: 0,
            capacity_: 0,
            mask_: 0,
            keys_: std::ptr::null_mut::<usize>(),
            values_: std::ptr::null_mut::<usize>(),
            is_iterable_: false,
            allocator_: rt::room!(FreeStoreAllocationPolicy),
        };
        *(&raw mut this as *mut IdentityMapBase) = IdentityMapBase::new(heap);
        this.base.vptr = &raw const IdentityMap_u32_FreeStoreAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl IdentityMap_u32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: ZoneAllocationPolicy) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator_: allocator };
        this.base.base.vptr = &raw const IdentityMap_u32_ZoneAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl CanonicalHandlesMap {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: ZoneAllocationPolicy) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator_: allocator };
        this.base.base.vptr = &raw const CanonicalHandlesMap_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl IdentityMap_7bba {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, allocator: DefaultAllocationPolicy) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher_: rt::room!(hash_usize),
            heap_: std::ptr::null_mut::<Heap>(),
            invalidated_: false,
            size_: 0,
            capacity_: 0,
            mask_: 0,
            keys_: std::ptr::null_mut::<usize>(),
            values_: std::ptr::null_mut::<usize>(),
            is_iterable_: false,
            allocator_: rt::room!(DefaultAllocationPolicy),
        };
        *(&raw mut this as *mut IdentityMapBase) = IdentityMapBase::new(heap);
        this.base.vptr = &raw const IdentityMap_7bba_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl IdentityMap_i32_DefaultAllocationPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const IdentityMap_i32_DefaultAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }
}

impl IdentityMap_vector_i32_ptr_8be8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const IdentityMap_vector_i32_ptr_8be8_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const IdentityMap_u32_FreeStoreAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }
}

impl IdentityMap_u32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const IdentityMap_u32_ZoneAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }
}

impl CanonicalHandlesMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const CanonicalHandlesMap_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }
}

impl IdentityMap_7bba {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const IdentityMap_7bba_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }
}

impl IdentityMap_i32_DefaultAllocationPolicy {
    // Searches this map for the given key using the object's address
    // as the identity, returning:
    //    found => a pointer to the storage location for the value, true
    //    not found => a pointer to a new storage location for the value, false
    #[inline]
    pub unsafe fn FindOrInsert_DirectHandle_Object(
        this: *mut Self,
        key: DirectHandle_Object,
    ) -> IdentityMapFindResult_i32 {
        Self::FindOrInsert(this, key.op_deref())
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy {
    #[inline]
    pub unsafe fn FindOrInsert_DirectHandle_Object(
        this: *mut Self,
        key: DirectHandle_Object,
    ) -> IdentityMapFindResult_u32 {
        Self::FindOrInsert(this, key.op_deref())
    }
}

impl IdentityMap_u32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn FindOrInsert_DirectHandle_Object(
        this: *mut Self,
        key: DirectHandle_Object,
    ) -> IdentityMapFindResult_u32 {
        Self::FindOrInsert(this, key.op_deref())
    }
}

impl IdentityMap_i32_DefaultAllocationPolicy {
    #[inline]
    pub unsafe fn FindOrInsert(this: *mut Self, key: Tagged_Object) -> IdentityMapFindResult_i32 {
        let raw = IdentityMapBase::FindOrInsertEntry(this as *mut IdentityMapBase, key.base.ptr());
        IdentityMapFindResult_i32 { entry: raw.entry as *mut i32, already_exists: raw.already_exists }
    }
}

impl IdentityMap_vector_i32_ptr_8be8 {
    #[inline]
    pub unsafe fn FindOrInsert(this: *mut Self, key: Tagged_Object) -> IdentityMapFindResult_vector_i32_ptr {
        let raw = IdentityMapBase::FindOrInsertEntry(this as *mut IdentityMapBase, key.base.ptr());
        IdentityMapFindResult_vector_i32_ptr {
            entry: raw.entry as *mut *mut vector_i32,
            already_exists: raw.already_exists,
        }
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy {
    #[inline]
    pub unsafe fn FindOrInsert(this: *mut Self, key: Tagged_Object) -> IdentityMapFindResult_u32 {
        let raw = IdentityMapBase::FindOrInsertEntry(this as *mut IdentityMapBase, key.base.ptr());
        IdentityMapFindResult_u32 { entry: raw.entry as *mut u32, already_exists: raw.already_exists }
    }
}

impl IdentityMap_u32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn FindOrInsert(this: *mut Self, key: Tagged_Object) -> IdentityMapFindResult_u32 {
        let raw = IdentityMapBase::FindOrInsertEntry(this as *mut IdentityMapBase, key.base.ptr());
        IdentityMapFindResult_u32 { entry: raw.entry as *mut u32, already_exists: raw.already_exists }
    }
}

impl CanonicalHandlesMap {
    #[inline]
    pub unsafe fn FindOrInsert(this: *mut Self, key: Tagged_Object) -> IdentityMapFindResult_usize_ptr {
        let raw = IdentityMapBase::FindOrInsertEntry(this as *mut IdentityMapBase, key.base.ptr());
        IdentityMapFindResult_usize_ptr { entry: raw.entry as *mut *mut usize, already_exists: raw.already_exists }
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy {
    // Searches this map for the given key using the object's address
    // as the identity, returning:
    //    found => a pointer to the storage location for the value
    //    not found => {nullptr}
    #[inline]
    pub unsafe fn Find_DirectHandle_Object(this: *const Self, key: DirectHandle_Object) -> *mut u32 {
        Self::Find(this, key.op_deref())
    }
}

impl IdentityMap_u32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn Find_DirectHandle_Object(this: *const Self, key: DirectHandle_Object) -> *mut u32 {
        Self::Find(this, key.op_deref())
    }
}

impl IdentityMap_7bba {
    #[inline]
    pub unsafe fn Find_DirectHandle_Object(this: *const Self, key: DirectHandle_Object) -> *mut SerializerReference {
        Self::Find(this, key.op_deref())
    }
}

impl IdentityMap_vector_i32_ptr_8be8 {
    #[inline]
    pub unsafe fn Find(this: *const Self, key: Tagged_Object) -> *mut *mut vector_i32 {
        IdentityMapBase::FindEntry(this as *const IdentityMapBase, key.base.ptr()) as *mut *mut vector_i32
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy {
    #[inline]
    pub unsafe fn Find(this: *const Self, key: Tagged_Object) -> *mut u32 {
        IdentityMapBase::FindEntry(this as *const IdentityMapBase, key.base.ptr()) as *mut u32
    }
}

impl IdentityMap_u32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn Find(this: *const Self, key: Tagged_Object) -> *mut u32 {
        IdentityMapBase::FindEntry(this as *const IdentityMapBase, key.base.ptr()) as *mut u32
    }
}

impl CanonicalHandlesMap {
    #[inline]
    pub unsafe fn Find(this: *const Self, key: Tagged_Object) -> *mut *mut usize {
        IdentityMapBase::FindEntry(this as *const IdentityMapBase, key.base.ptr()) as *mut *mut usize
    }
}

impl IdentityMap_7bba {
    #[inline]
    pub unsafe fn Find(this: *const Self, key: Tagged_Object) -> *mut SerializerReference {
        IdentityMapBase::FindEntry(this as *const IdentityMapBase, key.base.ptr()) as *mut SerializerReference
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy {
    // Insert the value for the given key. The key must not have previously
    // existed.
    #[inline]
    pub unsafe fn Insert_DirectHandle_Object(this: *mut Self, key: DirectHandle_Object, v: u32) {
        Self::Insert(this, key.op_deref(), v);
    }
}

impl IdentityMap_u32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn Insert_DirectHandle_Object(this: *mut Self, key: DirectHandle_Object, v: u32) {
        Self::Insert(this, key.op_deref(), v);
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy {
    #[inline]
    pub unsafe fn Insert(this: *mut Self, key: Tagged_Object, v: u32) {
        *(IdentityMapBase::InsertEntry(this as *mut IdentityMapBase, key.base.ptr()) as *mut u32) = v;
    }
}

impl IdentityMap_u32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn Insert(this: *mut Self, key: Tagged_Object, v: u32) {
        *(IdentityMapBase::InsertEntry(this as *mut IdentityMapBase, key.base.ptr()) as *mut u32) = v;
    }
}

impl IdentityMap_7bba {
    #[inline]
    pub unsafe fn Insert(this: *mut Self, key: Tagged_Object, v: SerializerReference) {
        *(IdentityMapBase::InsertEntry(this as *mut IdentityMapBase, key.base.ptr()) as *mut SerializerReference) = v;
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy {
    #[inline]
    pub unsafe fn Delete_DirectHandle_Object(
        this: *mut Self,
        key: DirectHandle_Object,
        deleted_value: *mut u32,
    ) -> bool {
        Self::Delete(this, key.op_deref(), deleted_value)
    }
}

impl IdentityMap_vector_i32_ptr_8be8 {
    #[inline]
    pub unsafe fn Delete(this: *mut Self, key: Tagged_Object, deleted_value: *mut *mut vector_i32) -> bool {
        let mut v: usize = 0;
        let deleted_something = IdentityMapBase::DeleteEntry(this as *mut IdentityMapBase, key.base.ptr(), &raw mut v);
        if !deleted_value.is_null() && deleted_something {
            *deleted_value = *(&raw mut v as *mut *mut vector_i32);
        }
        deleted_something
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy {
    #[inline]
    pub unsafe fn Delete(this: *mut Self, key: Tagged_Object, deleted_value: *mut u32) -> bool {
        let mut v: usize = 0;
        let deleted_something = IdentityMapBase::DeleteEntry(this as *mut IdentityMapBase, key.base.ptr(), &raw mut v);
        if !deleted_value.is_null() && deleted_something {
            *deleted_value = *(&raw mut v as *mut u32);
        }
        deleted_something
    }
}

impl IdentityMap_i32_DefaultAllocationPolicy {
    // Removes all elements from the map.
    #[inline]
    pub unsafe fn Clear(this: *mut Self) { IdentityMapBase::Clear(this as *mut IdentityMapBase); }
}

impl IdentityMap_vector_i32_ptr_8be8 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) { IdentityMapBase::Clear(this as *mut IdentityMapBase); }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) { IdentityMapBase::Clear(this as *mut IdentityMapBase); }
}

impl IdentityMap_u32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) { IdentityMapBase::Clear(this as *mut IdentityMapBase); }
}

impl CanonicalHandlesMap {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) { IdentityMapBase::Clear(this as *mut IdentityMapBase); }
}

impl IdentityMap_7bba {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) { IdentityMapBase::Clear(this as *mut IdentityMapBase); }
}

// Iterator over IdentityMap. The IteratableScope used to create this Iterator
// must be live for the duration of the iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_i32_DefaultAllocationPolicy_Iterator_ {
    pub map_: *mut IdentityMap_i32_DefaultAllocationPolicy,
    pub index_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_ {
    pub map_: *mut IdentityMap_u32_FreeStoreAllocationPolicy,
    pub index_: i32,
}

impl IdentityMap_i32_DefaultAllocationPolicy_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = IdentityMapBase::NextIndex((*this).map_ as *const IdentityMapBase, (*this).index_);
        this
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = IdentityMapBase::NextIndex((*this).map_ as *const IdentityMapBase, (*this).index_);
        this
    }
}

impl IdentityMap_i32_DefaultAllocationPolicy_Iterator_ {
    #[inline]
    pub unsafe fn key(self) -> Tagged_Object {
        Tagged_Object::new_usize(IdentityMapBase::KeyAtIndex(self.map_ as *const IdentityMapBase, self.index_))
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_ {
    #[inline]
    pub unsafe fn key(self) -> Tagged_Object {
        Tagged_Object::new_usize(IdentityMapBase::KeyAtIndex(self.map_ as *const IdentityMapBase, self.index_))
    }
}

impl IdentityMap_i32_DefaultAllocationPolicy_Iterator_ {
    #[inline]
    pub unsafe fn entry(self) -> *mut i32 {
        IdentityMapBase::EntryAtIndex(self.map_ as *const IdentityMapBase, self.index_) as *mut i32
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_ {
    #[inline]
    pub unsafe fn entry(self) -> *mut u32 {
        IdentityMapBase::EntryAtIndex(self.map_ as *const IdentityMapBase, self.index_) as *mut u32
    }
}

impl IdentityMap_i32_DefaultAllocationPolicy_Iterator_ {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_ != other.index_ }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_ {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_ != other.index_ }
}

impl IdentityMap_i32_DefaultAllocationPolicy_Iterator_ {
    #[inline]
    pub unsafe fn new(map: *mut IdentityMap_i32_DefaultAllocationPolicy, index: i32) -> Self {
        Self { map_: map, index_: index }
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_ {
    #[inline]
    pub unsafe fn new(map: *mut IdentityMap_u32_FreeStoreAllocationPolicy, index: i32) -> Self {
        Self { map_: map, index_: index }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_i32_DefaultAllocationPolicy_IteratableScope {
    pub map_: *mut IdentityMap_i32_DefaultAllocationPolicy,
}

impl rt::Destroy for IdentityMap_i32_DefaultAllocationPolicy_IteratableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IdentityMap_i32_DefaultAllocationPolicy_IteratableScope) {
        IdentityMap_i32_DefaultAllocationPolicy_IteratableScope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope {
    pub map_: *mut IdentityMap_u32_FreeStoreAllocationPolicy,
}

impl rt::Destroy for IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope) {
        IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope::dtor(this)
    }
}

impl IdentityMap_i32_DefaultAllocationPolicy_IteratableScope {
    #[inline]
    pub unsafe fn new(map: *mut IdentityMap_i32_DefaultAllocationPolicy) -> Self {
        let this = Self { map_: map };
        rt::check!(
            !IdentityMapBase::is_iterable(this.map_ as *const IdentityMapBase),
            V8_Fatal,
            c"!map_->is_iterable()"
        );
        IdentityMapBase::EnableIteration(this.map_ as *mut IdentityMapBase);
        this
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope {
    #[inline]
    pub unsafe fn new(map: *mut IdentityMap_u32_FreeStoreAllocationPolicy) -> Self {
        let this = Self { map_: map };
        rt::check!(
            !IdentityMapBase::is_iterable(this.map_ as *const IdentityMapBase),
            V8_Fatal,
            c"!map_->is_iterable()"
        );
        IdentityMapBase::EnableIteration(this.map_ as *mut IdentityMapBase);
        this
    }
}

impl IdentityMap_i32_DefaultAllocationPolicy_IteratableScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(
            IdentityMapBase::is_iterable((*this).map_ as *const IdentityMapBase),
            V8_Fatal,
            c"map_->is_iterable()"
        );
        IdentityMapBase::DisableIteration((*this).map_ as *mut IdentityMapBase);
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(
            IdentityMapBase::is_iterable((*this).map_ as *const IdentityMapBase),
            V8_Fatal,
            c"map_->is_iterable()"
        );
        IdentityMapBase::DisableIteration((*this).map_ as *mut IdentityMapBase);
    }
}

impl IdentityMap_i32_DefaultAllocationPolicy_IteratableScope {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> IdentityMap_i32_DefaultAllocationPolicy_Iterator_ {
        IdentityMap_i32_DefaultAllocationPolicy_Iterator_::new(
            (*this).map_,
            IdentityMapBase::NextIndex((*this).map_ as *const IdentityMapBase, -1),
        )
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_ {
        IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_::new(
            (*this).map_,
            IdentityMapBase::NextIndex((*this).map_ as *const IdentityMapBase, -1),
        )
    }
}

impl IdentityMap_i32_DefaultAllocationPolicy_IteratableScope {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> IdentityMap_i32_DefaultAllocationPolicy_Iterator_ {
        IdentityMap_i32_DefaultAllocationPolicy_Iterator_::new(
            (*this).map_,
            IdentityMapBase::capacity((*this).map_ as *const IdentityMapBase),
        )
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_ {
        IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_::new(
            (*this).map_,
            IdentityMapBase::capacity((*this).map_ as *const IdentityMapBase),
        )
    }
}

impl IdentityMap_i32_DefaultAllocationPolicy {
    // TODO(ishell): consider removing virtual methods in favor of combining
    // IdentityMapBase and IdentityMap into one class. This would also save
    // space when sizeof(V) is less than sizeof(uintptr_t).
    #[inline]
    pub unsafe fn NewPointerArray(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = DefaultAllocationPolicy::base_AllocateArray_usize_Buffer_usize_26_6f4e4(
            &raw mut (*this).allocator_,
            length,
        );
        uninitialized_fill_n_usize_ptr_usize_usize(result, length, &raw const value);
        result
    }
}

impl IdentityMap_vector_i32_ptr_8be8 {
    #[inline]
    pub unsafe fn NewPointerArray(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = DefaultAllocationPolicy::base_AllocateArray_usize_Buffer_usize_26_43bc9(
            &raw mut (*this).allocator_,
            length,
        );
        uninitialized_fill_n_usize_ptr_usize_usize(result, length, &raw const value);
        result
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy {
    #[inline]
    pub unsafe fn NewPointerArray(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = FreeStoreAllocationPolicy::AllocateArray_usize_Buffer(&raw mut (*this).allocator_, length);
        uninitialized_fill_n_usize_ptr_usize_usize(result, length, &raw const value);
        result
    }
}

impl IdentityMap_u32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn NewPointerArray(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = ZoneAllocationPolicy::internal_AllocateArray_usize_Buffer_usize_359_253c8(
            &raw mut (*this).allocator_,
            length,
        );
        uninitialized_fill_n_usize_ptr_usize_usize(result, length, &raw const value);
        result
    }
}

impl CanonicalHandlesMap {
    #[inline]
    pub unsafe fn NewPointerArray(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = ZoneAllocationPolicy::internal_AllocateArray_usize_Buffer_usize_359_319ea(
            &raw mut (*this).allocator_,
            length,
        );
        uninitialized_fill_n_usize_ptr_usize_usize(result, length, &raw const value);
        result
    }
}

impl IdentityMap_7bba {
    #[inline]
    pub unsafe fn NewPointerArray(this: *mut Self, length: usize, value: usize) -> *mut usize {
        let result = DefaultAllocationPolicy::base_AllocateArray_usize_Buffer_usize_26_ba709(
            &raw mut (*this).allocator_,
            length,
        );
        uninitialized_fill_n_usize_ptr_usize_usize(result, length, &raw const value);
        result
    }
}

impl IdentityMap_i32_DefaultAllocationPolicy {
    #[inline]
    pub unsafe fn DeletePointerArray(this: *mut Self, array: *mut usize, length: usize) {
        DefaultAllocationPolicy::base_DeleteArray_usize_Buffer_usize_ptr_usize_30_8d874(
            &raw mut (*this).allocator_,
            array,
            length,
        );
    }
}

impl IdentityMap_vector_i32_ptr_8be8 {
    #[inline]
    pub unsafe fn DeletePointerArray(this: *mut Self, array: *mut usize, length: usize) {
        DefaultAllocationPolicy::base_DeleteArray_usize_Buffer_usize_ptr_usize_30_59a33(
            &raw mut (*this).allocator_,
            array,
            length,
        );
    }
}

impl IdentityMap_u32_FreeStoreAllocationPolicy {
    #[inline]
    pub unsafe fn DeletePointerArray(this: *mut Self, array: *mut usize, length: usize) {
        FreeStoreAllocationPolicy::DeleteArray_usize_Buffer(&raw mut (*this).allocator_, array, length);
    }
}

impl IdentityMap_u32_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn DeletePointerArray(this: *mut Self, array: *mut usize, length: usize) {}
}

impl CanonicalHandlesMap {
    #[inline]
    pub unsafe fn DeletePointerArray(this: *mut Self, array: *mut usize, length: usize) {}
}

impl IdentityMap_7bba {
    #[inline]
    pub unsafe fn DeletePointerArray(this: *mut Self, array: *mut usize, length: usize) {
        DefaultAllocationPolicy::base_DeleteArray_usize_Buffer_usize_ptr_usize_30_a3fd3(
            &raw mut (*this).allocator_,
            array,
            length,
        );
    }
}
