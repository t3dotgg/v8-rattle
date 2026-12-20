// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/identity-map.cc, src/utils/identity-map.h

use crate::include::v8_callbacks::GCType;
use crate::lib::__memory::uninitialized_algorithms::uninitialized_fill_n_usize;
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{vector_i32, vector_pair_usize_usize};
use crate::lib::tuple::tuple_i32_ref_bool_ref;
use crate::src::base::hashing::hash;
use crate::src::base::hashmap::DefaultAllocationPolicy;
use crate::src::base::logging::{CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::copies::lib::tuple::tie_i32_bool;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::gc_callbacks::GCRootsProvider;
use crate::src::heap::heap::Heap;
use crate::src::objects::objects::Object;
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
        // Clear must be called by the subclass to avoid calling the virtual
        // DeleteArray function from the destructor.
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

    /// Internal implementation should not be called directly by subclasses.
    /// The result is {index, found}. The index is either:
    ///   * The index where the key was found (found=true)
    ///   * The index of the first empty space encountered (found=false)
    ///   * -1 if the table is full and the key was not found (found=false)
    pub unsafe fn ScanKeysFor(this: *const Self, address: usize, hash: u32) -> pair<i32, bool> {
        let start = hash as i32 & (*this).mask_;
        let not_mapped = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
        let mut index = start;
        while index < (*this).capacity_ {
            if *(*this).keys_.offset(index as isize) == address {
                // Found.
                return pair::<i32, bool>::__Cr_new_T_T_155_a811d(index, true);
            }
            if *(*this).keys_.offset(index as isize) == not_mapped {
                // Not found.
                return pair::<i32, bool>::__Cr_new_T_T_155_a811d(index, false);
            }
            index = index.wrapping_add(1);
        }
        let mut index: i32 = 0;
        while index < start {
            if *(*this).keys_.offset(index as isize) == address {
                // Found.
                return pair::<i32, bool>::__Cr_new_T_T_155_a811d(index, true);
            }
            if *(*this).keys_.offset(index as isize) == not_mapped {
                // Not found.
                return pair::<i32, bool>::__Cr_new_T_T_155_a811d(index, false);
            }
            index = index.wrapping_add(1);
        }
        pair::<i32, bool>::__Cr_new_T_T_155_a811d(-1, false)
    }

    pub unsafe fn ShouldGrow(this: *const Self) -> bool {
        // Grow the map if we reached >= 80% occupancy.
        (*this).size_.wrapping_add((*this).size_ / 4) >= (*this).capacity_
    }

    pub unsafe fn InsertKey(this: *mut Self, address: usize, hash: u32) -> pair<i32, bool> {
        if Self::ShouldGrow(this) {
            Self::Resize(this, (*this).capacity_.wrapping_mul(kResizeFactor));
        }
        let not_mapped = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
        let start = hash as i32 & (*this).mask_;
        // Guaranteed to terminate since size_ < capacity_, there must be at least
        // one empty slot.
        let mut index = start;
        loop {
            if *(*this).keys_.offset(index as isize) == address {
                // Found.
                return pair::<i32, bool>::__Cr_new_T_T_155_a811d(index, true);
            }
            if *(*this).keys_.offset(index as isize) == not_mapped {
                // Free entry.
                (*this).size_ = (*this).size_.wrapping_add(1);
                *(*this).keys_.offset(index as isize) = address;
                return pair::<i32, bool>::__Cr_new_T_T_155_a811d(index, false);
            }
            index = index.wrapping_add(1) & (*this).mask_;
            // We should never loop back to the start.
        }
    }

    pub unsafe fn DeleteIndex(this: *mut Self, mut index: i32, deleted_value: *mut usize) -> bool {
        if !deleted_value.is_null() {
            *deleted_value = *(*this).values_.offset(index as isize);
        }
        let not_mapped = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
        *(*this).keys_.offset(index as isize) = not_mapped;
        *(*this).values_.offset(index as isize) = 0;
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if (*this).capacity_ > kInitialIdentityMapSize
            && (*this).size_.wrapping_mul(kResizeFactor) < (*this).capacity_ / kResizeFactor
        {
            Self::Resize(this, (*this).capacity_ / kResizeFactor);
            // No need to fix collisions as resize reinserts keys.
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
            let expected_index = Self::Hash(this, key) as i32 & (*this).mask_;
            if index < next_index {
                if index < expected_index && expected_index <= next_index {
                    continue;
                }
            } else if index < expected_index || expected_index <= next_index {
                continue;
            }
            __Cr_swap_T_T_41_4e003::<usize>(
                (*this).keys_.offset(index as isize),
                (*this).keys_.offset(next_index as isize),
            );
            __Cr_swap_T_T_41_4e003::<usize>(
                (*this).values_.offset(index as isize),
                (*this).values_.offset(next_index as isize),
            );
            index = next_index;
        }
        true
    }

    pub unsafe fn Lookup(this: *const Self, key: usize) -> i32 {
        let hash = Self::Hash(this, key);
        let mut index: i32 = 0;
        let mut found = false;
        let mut t_2 = Self::ScanKeysFor(this, key, hash);
        tuple_i32_ref_bool_ref::op_assign_i32_bool_0(&mut tie_i32_bool(&raw mut index, &raw mut found), &raw mut t_2);
        if !found && (*this).invalidated_ {
            // Miss; rehash if there was a GC, then lookup again.
            Self::Rehash(this as *mut Self);
            let mut t_4 = Self::ScanKeysFor(this, key, hash);
            tuple_i32_ref_bool_ref::op_assign_i32_bool_0(
                &mut tie_i32_bool(&raw mut index, &raw mut found),
                &raw mut t_4,
            );
        }
        if found { index } else { -1 }
    }

    pub unsafe fn LookupOrInsert(this: *mut Self, key: usize) -> pair<i32, bool> {
        let hash = Self::Hash(this, key);
        // Perform an optimistic lookup.
        let mut index: i32 = 0;
        let mut already_exists = false;
        let mut t_2 = Self::ScanKeysFor(this, key, hash);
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
                let mut t_4 = Self::InsertKey(this, key, hash);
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
        pair::<i32, bool>::__Cr_new_T_T_155_a811d(index, already_exists)
    }

    pub unsafe fn Hash(this: *const Self, address: usize) -> u32 {
        let _cmp =
            CmpNEImpl_usize_usize(address, ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr());
        rt::check!(_cmp, V8_Fatal, c"address != ReadOnlyRoots(heap_).not_mapped_symbol().ptr()");
        (*this).hasher_.call_usize_ref(address) as u32
    }

    /// Searches this map for the given key using the object's address
    /// as the identity, returning:
    ///    found => a pointer to the storage location for the value, true
    ///    not found => a pointer to a new storage location for the value, false
    pub unsafe fn FindOrInsertEntry(this: *mut Self, key: usize) -> IdentityMapFindResult<usize> {
        // Don't allow insertion while iterable.
        rt::check!(!Self::is_iterable(this), V8_Fatal, c"!is_iterable()");
        if (*this).capacity_ == 0 {
            return IdentityMapFindResult::<usize> { entry: Self::InsertEntry(this, key), already_exists: false };
        }
        let lookup_result = Self::LookupOrInsert(this, key);
        IdentityMapFindResult::<usize> {
            entry: (*this).values_.offset(lookup_result.first as isize),
            already_exists: lookup_result.second,
        }
    }

    /// Searches this map for the given key using the object's address
    /// as the identity, returning:
    ///    found => a pointer to the storage location for the value
    ///    not found => {nullptr}
    pub unsafe fn FindEntry(this: *const Self, key: usize) -> *mut usize {
        // Don't allow find by key while iterable (might rehash).
        rt::check!(!Self::is_iterable(this), V8_Fatal, c"!is_iterable()");
        if (*this).size_ == 0 {
            return std::ptr::null_mut::<usize>();
        }
        let index = Self::Lookup(this, key);
        if index >= 0 { (*this).values_.offset(index as isize) } else { std::ptr::null_mut::<usize>() }
    }

    /// Inserts the given key using the object's address as the identity, returning
    /// a pointer to the new storage location for the value.
    pub unsafe fn InsertEntry(this: *mut Self, key: usize) -> *mut usize {
        // Don't allow find by key while iterable (might rehash).
        rt::check!(!Self::is_iterable(this), V8_Fatal, c"!is_iterable()");
        if (*this).capacity_ == 0 {
            // Allocate the initial storage for keys and values.
            (*this).capacity_ = kInitialIdentityMapSize;
            (*this).mask_ = kInitialIdentityMapSize - 1;
            (*this).invalidated_ = false;
            let not_mapped = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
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
        let mut t_2 = Self::InsertKey(this, key, Self::Hash(this, key));
        tuple_i32_ref_bool_ref::op_assign_i32_bool_0(
            &mut tie_i32_bool(&raw mut index, &raw mut already_exists),
            &raw mut t_2,
        );
        (*this).values_.offset(index as isize)
    }

    /// Deletes the given key from the map using the object's address as the
    /// identity, returning true iff the key was found (in which case, the value
    /// argument will be set to the deleted entry's value).
    pub unsafe fn DeleteEntry(this: *mut Self, key: usize, deleted_value: *mut usize) -> bool {
        // Don't allow deletion by key while iterable.
        rt::check!(!Self::is_iterable(this), V8_Fatal, c"!is_iterable()");
        if (*this).size_ == 0 {
            return false;
        }
        let index = Self::Lookup(this, key);
        if index < 0 {
            // No entry found.
            return false;
        }
        Self::DeleteIndex(this, index, deleted_value)
    }

    pub unsafe fn KeyAtIndex(this: *const Self, index: i32) -> usize {
        // Must be iterable to access by index;
        rt::check!(Self::is_iterable(this), V8_Fatal, c"is_iterable()");
        *(*this).keys_.offset(index as isize)
    }

    pub unsafe fn EntryAtIndex(this: *const Self, index: i32) -> *mut usize {
        // Must be iterable to access by index;
        rt::check!(Self::is_iterable(this), V8_Fatal, c"is_iterable()");
        (*this).values_.offset(index as isize)
    }

    pub unsafe fn NextIndex(this: *const Self, mut index: i32) -> i32 {
        // Must be iterable to access by index;
        rt::check!(Self::is_iterable(this), V8_Fatal, c"is_iterable()");
        let not_mapped = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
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
        // Can't rehash while iterating.
        rt::check!(!Self::is_iterable(this), V8_Fatal, c"!is_iterable()");
        // Mark as no longer invalidated.
        (*this).invalidated_ = false;
        // Assume that most objects won't be moved.
        let mut reinsert = vector_pair_usize_usize::new();
        let _reinsert = rt::guard(&raw mut reinsert);
        // Search the table looking for keys that wouldn't be found with their
        // current hashcode and evacuate them.
        let mut last_empty: i32 = -1;
        let not_mapped = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
        let mut i: i32 = 0;
        while i < (*this).capacity_ {
            if *(*this).keys_.offset(i as isize) == not_mapped {
                last_empty = i;
            } else {
                let pos = Self::Hash(this, *(*this).keys_.offset(i as isize)) as i32 & (*this).mask_;
                if pos <= last_empty || pos > i {
                    // Evacuate an entry that is in the wrong place.
                    vector_pair_usize_usize::__Cr_push_back_T_780bf(
                        &raw mut reinsert,
                        pair::<usize, usize>::__Cr_new_T_T_155_a811d(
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
        // Can't resize while iterating.
        rt::check!(!Self::is_iterable(this), V8_Fatal, c"!is_iterable()");
        // Resize the internal storage and reinsert all the key/value pairs.
        let old_capacity = (*this).capacity_;
        let old_keys = (*this).keys_;
        let old_values = (*this).values_;
        (*this).capacity_ = new_capacity;
        (*this).mask_ = (*this).capacity_.wrapping_sub(1);
        (*this).invalidated_ = false;
        (*this).size_ = 0;
        let not_mapped = ReadOnlyRoots::new((*this).heap_).not_mapped_symbol().base.base.base.ptr();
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

    /// GCRootsProvider implementation.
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
pub struct IdentityMapFindResult<T> {
    pub entry: *mut T,
    pub already_exists: bool,
}

/// Base class of identity maps contains shared code for all template
/// instantiations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapBase {
    pub base: GCRootsProvider,
    pub hasher_: hash<usize>,
    pub heap_: *mut Heap,
    /// Set to true on GCs. We need to Rehash() once true.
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
    type_info: std::ptr::null(),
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
            hasher_: rt::room!(hash<usize>),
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

/// Implements an identity map from object addresses to a given value type {V}.
/// The map is robust w.r.t. garbage collection by synchronization with the
/// supplied {heap}.
///
///  * Keys are treated as strong roots.
///  * The value type {V} must be reinterpret_cast'able to {uintptr_t}
///  * The value type {V} must not be a heap type.
///
/// Note: IdentityMap methods must not be called during the mark-compact phase
/// since rehashing there may lead to incorrect results.
/// Note: When using IdentityMap in concurrent settings, be aware that reads
/// (e.g. `Find`) may trigger lazy rehashing and thus must be treated as write
/// operations wrt synchronization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IdentityMap_03147<V, AllocationPolicy> {
    pub base: GCRootsProvider,
    pub hasher_: hash<usize>,
    pub heap_: *mut Heap,
    /// Set to true on GCs. We need to Rehash() once true.
    pub invalidated_: bool,
    pub size_: i32,
    pub capacity_: i32,
    pub mask_: i32,
    pub keys_: *mut usize,
    pub values_: *mut usize,
    pub is_iterable_: bool,
    pub allocator_: AllocationPolicy,
    pub _of: std::marker::PhantomData<V>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_vtable<V, AllocationPolicy, T> {
    pub destroy: unsafe fn(*mut T),
    pub delete: unsafe fn(*mut T),
    pub Iterate: unsafe fn(*mut T, *mut RootVisitor),
    pub GCEpilogueInSafepoint: unsafe fn(*mut T, GCType),
    pub NewPointerArray: unsafe fn(*mut T, usize, usize) -> *mut usize,
    pub DeletePointerArray: unsafe fn(*mut T, *mut usize, usize),
    pub _of: std::marker::PhantomData<(V, AllocationPolicy)>,
}

pub type IdentityMap_i32_DefaultAllocationPolicy_vtable =
    IdentityMap_vtable<i32, DefaultAllocationPolicy, internal_IdentityMap_03147<i32, DefaultAllocationPolicy>>;

pub static IdentityMap_i32_DefaultAllocationPolicy_VTABLE: rt::Const<(rt::VTable<IdentityMap_i32_DefaultAllocationPolicy_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: IdentityMap_i32_DefaultAllocationPolicy_vtable { destroy: internal_IdentityMap_03147::<i32, DefaultAllocationPolicy>::internal_dtor_bdd96, delete: |p0| unsafe {
        internal_IdentityMap_03147::<i32, DefaultAllocationPolicy>::internal_dtor_bdd96(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) }, GCEpilogueInSafepoint: |p0, p1| unsafe { IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1) }, NewPointerArray: internal_IdentityMap_03147::<i32, DefaultAllocationPolicy>::internal_NewPointerArray_usize_usize_eacf7, DeletePointerArray: internal_IdentityMap_03147::<i32, DefaultAllocationPolicy>::internal_DeletePointerArray_usize_ptr_usize_a258e, _of: std::marker::PhantomData } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IdentityMap_77165<V> {
    pub base: IdentityMapBase,
    pub allocator_: ZoneAllocationPolicy,
    pub _of: std::marker::PhantomData<V>,
}

pub type IdentityMap_i32_ZoneAllocationPolicy_vtable =
    IdentityMap_vtable<i32, ZoneAllocationPolicy, internal_IdentityMap_77165<i32>>;

pub type IdentityMap_vector_i32_ptr_8be8_vtable = IdentityMap_vtable<
    *mut vector_i32,
    DefaultAllocationPolicy,
    internal_IdentityMap_03147<*mut vector_i32, DefaultAllocationPolicy>,
>;

pub static IdentityMap_vector_i32_ptr_8be8_VTABLE: rt::Const<(rt::VTable<IdentityMap_vector_i32_ptr_8be8_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: IdentityMap_vector_i32_ptr_8be8_vtable { destroy: internal_IdentityMap_03147::<*mut vector_i32, DefaultAllocationPolicy>::internal_dtor_fed32, delete: |p0| unsafe {
        internal_IdentityMap_03147::<*mut vector_i32, DefaultAllocationPolicy>::internal_dtor_fed32(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) }, GCEpilogueInSafepoint: |p0, p1| unsafe { IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1) }, NewPointerArray: internal_IdentityMap_03147::<*mut vector_i32, DefaultAllocationPolicy>::internal_NewPointerArray_usize_usize_b0e57, DeletePointerArray: internal_IdentityMap_03147::<*mut vector_i32, DefaultAllocationPolicy>::internal_DeletePointerArray_usize_ptr_usize_0a3bd, _of: std::marker::PhantomData } },
));

pub type IdentityMap_u32_FreeStoreAllocationPolicy_vtable =
    IdentityMap_vtable<u32, FreeStoreAllocationPolicy, internal_IdentityMap_03147<u32, FreeStoreAllocationPolicy>>;

pub static IdentityMap_u32_FreeStoreAllocationPolicy_VTABLE: rt::Const<(rt::VTable<IdentityMap_u32_FreeStoreAllocationPolicy_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: IdentityMap_u32_FreeStoreAllocationPolicy_vtable { destroy: internal_IdentityMap_03147::<u32, FreeStoreAllocationPolicy>::internal_dtor_9f51f, delete: |p0| unsafe {
        internal_IdentityMap_03147::<u32, FreeStoreAllocationPolicy>::internal_dtor_9f51f(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) }, GCEpilogueInSafepoint: |p0, p1| unsafe { IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1) }, NewPointerArray: internal_IdentityMap_03147::<u32, FreeStoreAllocationPolicy>::internal_NewPointerArray_usize_usize_4b3c0, DeletePointerArray: internal_IdentityMap_03147::<u32, FreeStoreAllocationPolicy>::internal_DeletePointerArray_usize_ptr_usize_f8d10, _of: std::marker::PhantomData } },
));

pub type IdentityMap_u32_ZoneAllocationPolicy_vtable =
    IdentityMap_vtable<u32, ZoneAllocationPolicy, internal_IdentityMap_77165<u32>>;

pub static IdentityMap_u32_ZoneAllocationPolicy_VTABLE: rt::Const<(
    rt::VTable<IdentityMap_u32_ZoneAllocationPolicy_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMap_u32_ZoneAllocationPolicy_vtable {
        destroy: internal_IdentityMap_77165::<u32>::internal_dtor_62c80,
        delete: |p0| unsafe {
            internal_IdentityMap_77165::<u32>::internal_dtor_62c80(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) },
        GCEpilogueInSafepoint: |p0, p1| unsafe {
            IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1)
        },
        NewPointerArray: internal_IdentityMap_77165::<u32>::internal_NewPointerArray_usize_usize_6ef7f,
        DeletePointerArray: internal_IdentityMap_77165::<u32>::internal_DeletePointerArray_usize_ptr_usize_5671d,
        _of: std::marker::PhantomData,
    },
},));

pub type CanonicalHandlesMap_vtable =
    IdentityMap_vtable<*mut usize, ZoneAllocationPolicy, internal_IdentityMap_77165<*mut usize>>;

pub static CanonicalHandlesMap_VTABLE: rt::Const<(rt::VTable<CanonicalHandlesMap_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CanonicalHandlesMap_vtable {
            destroy: internal_IdentityMap_77165::<*mut usize>::internal_dtor_af992,
            delete: |p0| unsafe {
                internal_IdentityMap_77165::<*mut usize>::internal_dtor_af992(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) },
            GCEpilogueInSafepoint: |p0, p1| unsafe {
                IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1)
            },
            NewPointerArray: internal_IdentityMap_77165::<*mut usize>::internal_NewPointerArray_usize_usize_1bc4b,
            DeletePointerArray:
                internal_IdentityMap_77165::<*mut usize>::internal_DeletePointerArray_usize_ptr_usize_83298,
            _of: std::marker::PhantomData,
        },
    },));

pub type IdentityMap_7bba_vtable = IdentityMap_vtable<
    SerializerReference,
    DefaultAllocationPolicy,
    internal_IdentityMap_03147<SerializerReference, DefaultAllocationPolicy>,
>;

pub static IdentityMap_7bba_VTABLE: rt::Const<(rt::VTable<IdentityMap_7bba_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: IdentityMap_7bba_vtable { destroy: internal_IdentityMap_03147::<SerializerReference, DefaultAllocationPolicy>::internal_dtor_d39d3, delete: |p0| unsafe {
        internal_IdentityMap_03147::<SerializerReference, DefaultAllocationPolicy>::internal_dtor_d39d3(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, Iterate: |p0, p1| unsafe { IdentityMapBase::Iterate(p0 as *mut IdentityMapBase, p1) }, GCEpilogueInSafepoint: |p0, p1| unsafe { IdentityMapBase::GCEpilogueInSafepoint(p0 as *mut IdentityMapBase, p1) }, NewPointerArray: internal_IdentityMap_03147::<SerializerReference, DefaultAllocationPolicy>::internal_NewPointerArray_usize_usize_544a7, DeletePointerArray: internal_IdentityMap_03147::<SerializerReference, DefaultAllocationPolicy>::internal_DeletePointerArray_usize_ptr_usize_726ba, _of: std::marker::PhantomData } },
));

pub type IdentityMap_void_ptr_ZoneAllocationPolicy_vtable =
    IdentityMap_vtable<*mut rt::c_void, ZoneAllocationPolicy, internal_IdentityMap_77165<*mut rt::c_void>>;

impl internal_IdentityMap_03147<i32, DefaultAllocationPolicy> {
    #[inline]
    pub unsafe fn internal_new_Heap_ptr_DefaultAllocationPolicy_7fdc8(
        heap: *mut Heap,
        allocator: DefaultAllocationPolicy,
    ) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher_: rt::room!(hash<usize>),
            heap_: std::ptr::null_mut::<Heap>(),
            invalidated_: false,
            size_: 0,
            capacity_: 0,
            mask_: 0,
            keys_: std::ptr::null_mut::<usize>(),
            values_: std::ptr::null_mut::<usize>(),
            is_iterable_: false,
            allocator_: rt::room!(DefaultAllocationPolicy),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut IdentityMapBase) = IdentityMapBase::new(heap);
        this.base.vptr = &raw const IdentityMap_i32_DefaultAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_bdd96(this: *mut Self) {
        (*this).base.vptr = &raw const IdentityMap_i32_DefaultAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }

    /// TODO(ishell): consider removing virtual methods in favor of combining
    /// IdentityMapBase and IdentityMap into one class. This would also save
    /// space when sizeof(V) is less than sizeof(uintptr_t).
    #[inline]
    pub unsafe fn internal_NewPointerArray_usize_usize_eacf7(
        this: *mut Self,
        length: usize,
        value: usize,
    ) -> *mut usize {
        let result = DefaultAllocationPolicy::AllocateArray::<usize>(&raw mut (*this).allocator_, length);
        uninitialized_fill_n_usize::<usize>(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn internal_DeletePointerArray_usize_ptr_usize_a258e(this: *mut Self, array: *mut usize, length: usize) {
        DefaultAllocationPolicy::DeleteArray::<usize>(&raw mut (*this).allocator_, array, length);
    }
}

impl internal_IdentityMap_03147<*mut vector_i32, DefaultAllocationPolicy> {
    #[inline]
    pub unsafe fn internal_new_Heap_ptr_DefaultAllocationPolicy_925b7(
        heap: *mut Heap,
        allocator: DefaultAllocationPolicy,
    ) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher_: rt::room!(hash<usize>),
            heap_: std::ptr::null_mut::<Heap>(),
            invalidated_: false,
            size_: 0,
            capacity_: 0,
            mask_: 0,
            keys_: std::ptr::null_mut::<usize>(),
            values_: std::ptr::null_mut::<usize>(),
            is_iterable_: false,
            allocator_: rt::room!(DefaultAllocationPolicy),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut IdentityMapBase) = IdentityMapBase::new(heap);
        this.base.vptr = &raw const IdentityMap_vector_i32_ptr_8be8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_fed32(this: *mut Self) {
        (*this).base.vptr = &raw const IdentityMap_vector_i32_ptr_8be8_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }

    #[inline]
    pub unsafe fn internal_NewPointerArray_usize_usize_b0e57(
        this: *mut Self,
        length: usize,
        value: usize,
    ) -> *mut usize {
        let result = DefaultAllocationPolicy::AllocateArray::<usize>(&raw mut (*this).allocator_, length);
        uninitialized_fill_n_usize::<usize>(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn internal_DeletePointerArray_usize_ptr_usize_0a3bd(this: *mut Self, array: *mut usize, length: usize) {
        DefaultAllocationPolicy::DeleteArray::<usize>(&raw mut (*this).allocator_, array, length);
    }
}

impl internal_IdentityMap_03147<u32, FreeStoreAllocationPolicy> {
    #[inline]
    pub unsafe fn new_FreeStoreAllocationPolicy(heap: *mut Heap, allocator: FreeStoreAllocationPolicy) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher_: rt::room!(hash<usize>),
            heap_: std::ptr::null_mut::<Heap>(),
            invalidated_: false,
            size_: 0,
            capacity_: 0,
            mask_: 0,
            keys_: std::ptr::null_mut::<usize>(),
            values_: std::ptr::null_mut::<usize>(),
            is_iterable_: false,
            allocator_: rt::room!(FreeStoreAllocationPolicy),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut IdentityMapBase) = IdentityMapBase::new(heap);
        this.base.vptr = &raw const IdentityMap_u32_FreeStoreAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_9f51f(this: *mut Self) {
        (*this).base.vptr = &raw const IdentityMap_u32_FreeStoreAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }

    /// Insert the value for the given key. The key must not have previously
    /// existed.
    #[inline]
    pub unsafe fn Insert_DirectHandle_Object(this: *mut Self, key: DirectHandle<Object>, v: u32) {
        Self::Insert(this, key.internal_op_deref_const_1a7e3(), v);
    }

    #[inline]
    pub unsafe fn Delete_DirectHandle_Object(
        this: *mut Self,
        key: DirectHandle<Object>,
        deleted_value: *mut u32,
    ) -> bool {
        Self::Delete(this, key.internal_op_deref_const_1a7e3(), deleted_value)
    }

    #[inline]
    pub unsafe fn internal_NewPointerArray_usize_usize_4b3c0(
        this: *mut Self,
        length: usize,
        value: usize,
    ) -> *mut usize {
        let result = FreeStoreAllocationPolicy::AllocateArray_usize_Buffer(&raw mut (*this).allocator_, length);
        uninitialized_fill_n_usize::<usize>(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn internal_DeletePointerArray_usize_ptr_usize_f8d10(this: *mut Self, array: *mut usize, length: usize) {
        FreeStoreAllocationPolicy::DeleteArray_usize_Buffer(&raw mut (*this).allocator_, array, length);
    }
}

impl internal_IdentityMap_77165<u32> {
    #[inline]
    pub unsafe fn internal_new_Heap_ptr_ZoneAllocationPolicy_a331c(
        heap: *mut Heap,
        allocator: ZoneAllocationPolicy,
    ) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator_: allocator, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const IdentityMap_u32_ZoneAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_62c80(this: *mut Self) {
        (*this).base.base.vptr = &raw const IdentityMap_u32_ZoneAllocationPolicy_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }

    #[inline]
    pub unsafe fn internal_NewPointerArray_usize_usize_6ef7f(
        this: *mut Self,
        length: usize,
        value: usize,
    ) -> *mut usize {
        let result = ZoneAllocationPolicy::AllocateArray::<usize>(&raw mut (*this).allocator_, length);
        uninitialized_fill_n_usize::<usize>(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn internal_DeletePointerArray_usize_ptr_usize_5671d(this: *mut Self, array: *mut usize, length: usize) {
    }
}

impl internal_IdentityMap_77165<*mut usize> {
    #[inline]
    pub unsafe fn internal_new_Heap_ptr_ZoneAllocationPolicy_f0d16(
        heap: *mut Heap,
        allocator: ZoneAllocationPolicy,
    ) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator_: allocator, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const CanonicalHandlesMap_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_af992(this: *mut Self) {
        (*this).base.base.vptr = &raw const CanonicalHandlesMap_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }

    #[inline]
    pub unsafe fn internal_NewPointerArray_usize_usize_1bc4b(
        this: *mut Self,
        length: usize,
        value: usize,
    ) -> *mut usize {
        let result = ZoneAllocationPolicy::AllocateArray::<usize>(&raw mut (*this).allocator_, length);
        uninitialized_fill_n_usize::<usize>(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn internal_DeletePointerArray_usize_ptr_usize_83298(this: *mut Self, array: *mut usize, length: usize) {
    }
}

impl internal_IdentityMap_03147<SerializerReference, DefaultAllocationPolicy> {
    #[inline]
    pub unsafe fn internal_new_Heap_ptr_DefaultAllocationPolicy_a9304(
        heap: *mut Heap,
        allocator: DefaultAllocationPolicy,
    ) -> Self {
        let mut this = Self {
            base: rt::room!(GCRootsProvider),
            hasher_: rt::room!(hash<usize>),
            heap_: std::ptr::null_mut::<Heap>(),
            invalidated_: false,
            size_: 0,
            capacity_: 0,
            mask_: 0,
            keys_: std::ptr::null_mut::<usize>(),
            values_: std::ptr::null_mut::<usize>(),
            is_iterable_: false,
            allocator_: rt::room!(DefaultAllocationPolicy),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut IdentityMapBase) = IdentityMapBase::new(heap);
        this.base.vptr = &raw const IdentityMap_7bba_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_d39d3(this: *mut Self) {
        (*this).base.vptr = &raw const IdentityMap_7bba_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this);
        IdentityMapBase::dtor(this as *mut IdentityMapBase);
    }

    #[inline]
    pub unsafe fn internal_NewPointerArray_usize_usize_544a7(
        this: *mut Self,
        length: usize,
        value: usize,
    ) -> *mut usize {
        let result = DefaultAllocationPolicy::AllocateArray::<usize>(&raw mut (*this).allocator_, length);
        uninitialized_fill_n_usize::<usize>(result, length, &raw const value);
        result
    }

    #[inline]
    pub unsafe fn internal_DeletePointerArray_usize_ptr_usize_726ba(this: *mut Self, array: *mut usize, length: usize) {
        DefaultAllocationPolicy::DeleteArray::<usize>(&raw mut (*this).allocator_, array, length);
    }
}

impl<V: Copy, AllocationPolicy: Copy> internal_IdentityMap_03147<V, AllocationPolicy> {
    /// Searches this map for the given key using the object's address
    /// as the identity, returning:
    ///    found => a pointer to the storage location for the value, true
    ///    not found => a pointer to a new storage location for the value, false
    #[inline]
    pub unsafe fn FindOrInsert_DirectHandle_Object(
        this: *mut Self,
        key: DirectHandle<Object>,
    ) -> IdentityMapFindResult<V> {
        Self::FindOrInsert(this, key.internal_op_deref_const_1a7e3())
    }

    #[inline]
    pub unsafe fn FindOrInsert(this: *mut Self, key: Tagged_Object) -> IdentityMapFindResult<V> {
        let raw = IdentityMapBase::FindOrInsertEntry(this as *mut IdentityMapBase, key.base.ptr());
        IdentityMapFindResult::<V> { entry: raw.entry as *mut V, already_exists: raw.already_exists }
    }

    /// Searches this map for the given key using the object's address
    /// as the identity, returning:
    ///    found => a pointer to the storage location for the value
    ///    not found => {nullptr}
    #[inline]
    pub unsafe fn Find_DirectHandle_Object(this: *const Self, key: DirectHandle<Object>) -> *mut V {
        Self::Find(this, key.internal_op_deref_const_1a7e3())
    }

    #[inline]
    pub unsafe fn Find(this: *const Self, key: Tagged_Object) -> *mut V {
        IdentityMapBase::FindEntry(this as *const IdentityMapBase, key.base.ptr()) as *mut V
    }

    #[inline]
    pub unsafe fn Insert(this: *mut Self, key: Tagged_Object, v: V) {
        *(IdentityMapBase::InsertEntry(this as *mut IdentityMapBase, key.base.ptr()) as *mut V) = v;
    }

    #[inline]
    pub unsafe fn Delete(this: *mut Self, key: Tagged_Object, deleted_value: *mut V) -> bool {
        let mut v: usize = 0;
        let deleted_something = IdentityMapBase::DeleteEntry(this as *mut IdentityMapBase, key.base.ptr(), &raw mut v);
        if !deleted_value.is_null() && deleted_something {
            *deleted_value = *(&raw mut v as *mut V);
        }
        deleted_something
    }

    /// Removes all elements from the map.
    #[inline]
    pub unsafe fn Clear(this: *mut Self) { IdentityMapBase::Clear(this as *mut IdentityMapBase); }
}

impl<V: Copy> internal_IdentityMap_77165<V> {
    #[inline]
    pub unsafe fn FindOrInsert_DirectHandle_Object(
        this: *mut Self,
        key: DirectHandle<Object>,
    ) -> IdentityMapFindResult<V> {
        Self::FindOrInsert(this, key.internal_op_deref_const_1a7e3())
    }

    #[inline]
    pub unsafe fn FindOrInsert(this: *mut Self, key: Tagged_Object) -> IdentityMapFindResult<V> {
        let raw = IdentityMapBase::FindOrInsertEntry(this as *mut IdentityMapBase, key.base.ptr());
        IdentityMapFindResult::<V> { entry: raw.entry as *mut V, already_exists: raw.already_exists }
    }

    #[inline]
    pub unsafe fn Find_DirectHandle_Object(this: *const Self, key: DirectHandle<Object>) -> *mut V {
        Self::Find(this, key.internal_op_deref_const_1a7e3())
    }

    #[inline]
    pub unsafe fn Find(this: *const Self, key: Tagged_Object) -> *mut V {
        IdentityMapBase::FindEntry(this as *const IdentityMapBase, key.base.ptr()) as *mut V
    }

    #[inline]
    pub unsafe fn Insert_DirectHandle_Object(this: *mut Self, key: DirectHandle<Object>, v: V) {
        Self::Insert(this, key.internal_op_deref_const_1a7e3(), v);
    }

    #[inline]
    pub unsafe fn Insert(this: *mut Self, key: Tagged_Object, v: V) {
        *(IdentityMapBase::InsertEntry(this as *mut IdentityMapBase, key.base.ptr()) as *mut V) = v;
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) { IdentityMapBase::Clear(this as *mut IdentityMapBase); }
}

/// Iterator over IdentityMap. The IteratableScope used to create this Iterator
/// must be live for the duration of the iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_Iterator_<V, AllocationPolicy, T> {
    pub map_: *mut T,
    pub index_: i32,
    pub _of: std::marker::PhantomData<(V, AllocationPolicy)>,
}

pub type IdentityMap_i32_DefaultAllocationPolicy_Iterator_ =
    IdentityMap_Iterator_<i32, DefaultAllocationPolicy, internal_IdentityMap_03147<i32, DefaultAllocationPolicy>>;

pub type IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_ =
    IdentityMap_Iterator_<u32, FreeStoreAllocationPolicy, internal_IdentityMap_03147<u32, FreeStoreAllocationPolicy>>;

pub type IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_ =
    IdentityMap_Iterator_<*mut rt::c_void, ZoneAllocationPolicy, internal_IdentityMap_77165<*mut rt::c_void>>;

impl<V: Copy, AllocationPolicy: Copy, T: Copy> IdentityMap_Iterator_<V, AllocationPolicy, T> {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = IdentityMapBase::NextIndex((*this).map_ as *const IdentityMapBase, (*this).index_);
        this
    }

    #[inline]
    pub unsafe fn entry(self) -> *mut V {
        IdentityMapBase::EntryAtIndex(self.map_ as *const IdentityMapBase, self.index_) as *mut V
    }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_ != other.index_ }

    #[inline]
    pub unsafe fn new(map: *mut T, index: i32) -> Self {
        Self { map_: map, index_: index, _of: std::marker::PhantomData }
    }
}

impl<V: Copy, AllocationPolicy: Copy>
    IdentityMap_Iterator_<V, AllocationPolicy, internal_IdentityMap_03147<V, AllocationPolicy>>
{
    #[inline]
    pub unsafe fn key(self) -> Tagged_Object {
        Tagged_Object::new_usize(IdentityMapBase::KeyAtIndex(self.map_ as *const IdentityMapBase, self.index_))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMap_IteratableScope<V, AllocationPolicy, T> {
    pub map_: *mut T,
    pub _of: std::marker::PhantomData<(V, AllocationPolicy)>,
}

pub type IdentityMap_i32_DefaultAllocationPolicy_IteratableScope =
    IdentityMap_IteratableScope<i32, DefaultAllocationPolicy, internal_IdentityMap_03147<i32, DefaultAllocationPolicy>>;

impl<V: Copy, AllocationPolicy: Copy, T: Copy> rt::Destroy for IdentityMap_IteratableScope<V, AllocationPolicy, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut IdentityMap_IteratableScope<V, AllocationPolicy, T>) {
        IdentityMap_IteratableScope::<V, AllocationPolicy, T>::dtor(this)
    }
}

pub type IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope = IdentityMap_IteratableScope<
    u32,
    FreeStoreAllocationPolicy,
    internal_IdentityMap_03147<u32, FreeStoreAllocationPolicy>,
>;

pub type IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope =
    IdentityMap_IteratableScope<*mut rt::c_void, ZoneAllocationPolicy, internal_IdentityMap_77165<*mut rt::c_void>>;

impl<V: Copy, AllocationPolicy: Copy, T: Copy> IdentityMap_IteratableScope<V, AllocationPolicy, T> {
    #[inline]
    pub unsafe fn new(map: *mut T) -> Self {
        let this = Self { map_: map, _of: std::marker::PhantomData };
        rt::check!(
            !IdentityMapBase::is_iterable(this.map_ as *const IdentityMapBase),
            V8_Fatal,
            c"!map_->is_iterable()"
        );
        IdentityMapBase::EnableIteration(this.map_ as *mut IdentityMapBase);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(
            IdentityMapBase::is_iterable((*this).map_ as *const IdentityMapBase),
            V8_Fatal,
            c"map_->is_iterable()"
        );
        IdentityMapBase::DisableIteration((*this).map_ as *mut IdentityMapBase);
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> IdentityMap_Iterator_<V, AllocationPolicy, T> {
        IdentityMap_Iterator_::<V, AllocationPolicy, T>::new(
            (*this).map_,
            IdentityMapBase::NextIndex((*this).map_ as *const IdentityMapBase, -1),
        )
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> IdentityMap_Iterator_<V, AllocationPolicy, T> {
        IdentityMap_Iterator_::<V, AllocationPolicy, T>::new(
            (*this).map_,
            IdentityMapBase::capacity((*this).map_ as *const IdentityMapBase),
        )
    }
}
