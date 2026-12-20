// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/compactor.cc, src/heap/cppgc-internal/compactor.h
// What libv8.so has in another form than src/heap/cppgc_internal/compactor.rs, or alone.

use super::*;

impl MovableReferences {
    /// Adds a slot for compaction. Filters slots in dead objects.
    pub unsafe fn add_or_filter(this: *mut Self, mut slot: *mut *const rt::c_void) {
        let slot_page = BasePage::from_inner_address_mut((*this).heap, slot as *mut rt::c_void) as *const BasePage;
        check_not_null!(slot_page, c"(slot_page) != nullptr");
        let mut value = *slot;
        if value.is_null() {
            return;
        }
        // All slots and values are part of Oilpan's heap.
        // - Slots may be contained within dead objects if e.g. the write barrier
        //   registered the slot while backing itself has not been marked live in
        //   time. Slots in dead objects are filtered below.
        // - Values may only be contained in or point to live objects.

        let slot_header = BasePage::object_header_from_inner_address_mut::<{ AccessMode::NonAtomic as u8 }>(
            slot_page,
            slot as *mut rt::c_void,
        ) as *const HeapObjectHeader;
        // Filter the slot since the object that contains the slot is dead.
        if !HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(slot_header) {
            return;
        }
        let value_page = BasePage::from_inner_address((*this).heap, value);
        check_not_null!(value_page, c"(value_page) != nullptr");
        // The following cases are not compacted and do not require recording:
        // - Compactable object on large pages.
        // - Compactable object on non-compactable spaces.
        if BasePage::is_large(value_page) || !BaseSpace::is_compactable(BasePage::space(value_page)) {
            return;
        }
        // Slots must reside in and values must point to live objects at this
        // point. |value| usually points to a separate object but can also point
        // to the an interior pointer in the same object storage which is why the
        // dynamic header lookup is required.
        let value_header =
            BasePage::object_header_from_inner_address::<{ AccessMode::NonAtomic as u8 }>(value_page, value);
        check!(
            HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(value_header),
            c"value_header.IsMarked()"
        );
        // Slots may have been recorded already but must point to the same value.
        let reference_it = UnorderedMapVoidPtr::find_mut(&raw mut (*this).movable_references, &raw const value);
        if !eq::<*const rt::c_void, *mut *const rt::c_void>(
            reference_it,
            UnorderedMapVoidPtr::end_mut(&raw mut (*this).movable_references),
        ) {
            let _cmp = cmp_eq_impl_void_2::<*const rt::c_void>(slot, (*reference_it.arrow()).second);
            rt::check!(_cmp, v8_fatal, c"slot == reference_it->second");
            return;
        }
        // Add regular movable reference.
        UnorderedMapVoidPtr::emplace::<
            *mut *const rt::c_void,
            *mut *mut *const rt::c_void,
            *mut *const rt::c_void,
            *mut *mut *const rt::c_void,
            *const rt::c_void,
            *mut *const rt::c_void,
        >(&raw mut (*this).movable_references, &raw mut value, &raw mut slot);
        // Check whether the slot itself resides on a page that is compacted.
        if !BaseSpace::is_compactable(BasePage::space(slot_page)) {
            return;
        }
        let _cmp = cmp_eq_impl_ptr_ptr___value_type___tree_iterator___map_iterator(
            MapU8Ptr::end_mut(&raw mut (*this).interior_movable_references),
            MapU8Ptr::find_mut_2(&raw mut (*this).interior_movable_references, &raw const slot),
        );
        rt::check!(_cmp, v8_fatal, c"interior_movable_references_.end() == interior_movable_references_.find(slot)");
        MapU8Ptr::emplace::<
            *mut *mut *const rt::c_void,
            *mut *mut rt::c_void,
            TreeNodeU8Ptr,
            *mut *mut *const rt::c_void,
            *mut rt::c_void,
            (),
        >(&raw mut (*this).interior_movable_references, &raw mut slot, &mut std::ptr::null_mut::<rt::c_void>());
    }
}
