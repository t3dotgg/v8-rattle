// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-allocator.cc, src/heap/memory-allocator.h
// What libv8.so has in another form than src/heap/memory_allocator.rs, or alone.

use super::*;
use crate::include::v8_platform::{PageAllocatorSharedMemoryVtable, PageAllocatorVtable};

impl MemoryAllocator {
    pub unsafe fn free_read_only_page(this: *mut Self, chunk: *mut ReadOnlyPage) {
        if V8_FLAGS.log.to_bool() {
            V8FileLogger::delete_event(
                Isolate::v8_file_logger((*this).isolate),
                c"MemoryChunk".as_ptr(),
                chunk as *mut rt::c_void,
            );
        }
        Self::unregister_shared_memory_chunk(this, chunk as *mut BasePage);
        let allocator = Self::page_allocator(this, AllocationSpace::RO_SPACE);
        let reservation = BasePage::reserved_memory(chunk as *mut BasePage);
        if VirtualMemory::is_reserved(reservation) {
            VirtualMemory::free(reservation);
        } else {
            // Only read-only pages can have a non-initialized reservation object. This
            // happens when the pages are remapped to multiple locations and where the
            // reservation would therefore be invalid.
            Self::free_memory_region(
                this,
                allocator,
                BasePage::chunk_address(chunk as *const BasePage),
                round_up_usize(
                    BasePage::size(chunk as *const BasePage),
                    ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator) as isize,
                ),
            );
        }
        if !chunk.is_null() {
            ReadOnlyPage::destroy(chunk);
            rt::operator_delete(chunk as *mut rt::c_void);
        }
    }

    pub unsafe fn remap_shared_page(
        this: *mut Self,
        shared_memory: *mut PageAllocatorSharedMemory,
        new_address: usize,
    ) -> unique_ptr<PageAllocatorSharedMemoryMapping, default_delete<PageAllocatorSharedMemoryMapping>> {
        rt::same_bytes(((**(shared_memory as *const *const PageAllocatorSharedMemoryVtable)).remap_to)(
            shared_memory,
            new_address as *mut rt::c_void,
        ))
    }
}
