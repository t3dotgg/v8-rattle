// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/read-only-spaces.cc, src/heap/read-only-spaces.h
// What libv8.so has in another form than src/heap/read_only_spaces.rs, or alone.

use super::*;
use crate::include::v8_platform::PageAllocatorVtable;

impl ReadOnlyArtifacts {
    pub unsafe fn destroy(this: *mut Self) {
        // SharedReadOnlySpace is aware that it doesn't actually own the pages.
        SharedReadOnlySpace::tear_down((*this).shared_read_only_space.arrow(), std::ptr::null_mut::<MemoryAllocator>());
        for metadata in rt::values(
            vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::begin_mut(&raw mut (*this).pages).__i,
            vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::end_mut(&raw mut (*this).pages).__i,
        ) {
            let chunk_address = BasePage::chunk_address(metadata as *const BasePage) as *mut rt::c_void;
            let size = round_up_usize(
                BasePage::size(metadata as *const BasePage),
                ((**((*this).page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(
                    (*this).page_allocator,
                ) as isize,
            );
            check!(
                ((**((*this).page_allocator as *const *const PageAllocatorVtable)).free_pages)(
                    (*this).page_allocator,
                    chunk_address,
                    size
                ),
                c"page_allocator_->FreePages(chunk_address, size)"
            );
            if !metadata.is_null() {
                ReadOnlyPage::destroy(metadata);
                rt::operator_delete(metadata as *mut rt::c_void);
            }
        }
        vector::<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>::destroy(
            &raw mut (*this).trusted_pointer_registry,
        );
        vector::<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>::destroy(
            &raw mut (*this).external_pointer_registry,
        );
        unique_ptr::<ReadOnlyHeap, default_delete<ReadOnlyHeap>>::destroy_2::<()>(&raw mut (*this).read_only_heap);
        unique_ptr::<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>>::destroy::<(), (), ()>(
            &raw mut (*this).shared_read_only_space,
        );
        vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::destroy(&raw mut (*this).pages);
    }
}

impl ReadOnlyPage {
    /// Clears any pointers in the header that point out of the page that would
    /// otherwise make the header non-relocatable.
    pub unsafe fn make_header_relocatable_and_mark_as_sealed(this: *mut Self) {
        (*this).base.heap = std::ptr::null_mut::<Heap>();
        AtomicPtr::<*mut BaseSpace, __cxx_atomic_base_impl<*mut BaseSpace>>::assign(
            &raw mut (*this).base.owner,
            std::ptr::null_mut::<BaseSpace>(),
        );
        VirtualMemory::reset(&raw mut (*this).base.reservation);
        BasePage::set_is_sealed_ro_space(this as *mut BasePage);
    }
}
