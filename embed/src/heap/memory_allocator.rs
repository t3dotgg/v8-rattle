// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-allocator.cc, src/heap/memory-allocator.h
// What libv8.so has in another form than src/heap/memory_allocator.rs, or alone.

use super::*;
use crate::include::v8_platform::{PageAllocatorSharedMemoryVtable, PageAllocatorVtable};

impl MemoryAllocator {
    pub unsafe fn free_read_only_page(&self, chunk: Ptr<ReadOnlyPage>) {
        log!(self.isolate, delete_event(c"MemoryChunk".p(), chunk.cast()));
        self.unregister_shared_memory_chunk(chunk.cast());
        let allocator = self.page_allocator(AllocationSpace::RO_SPACE);
        let reservation = chunk.reserved_memory();
        if reservation.is_reserved() {
            reservation.free();
        } else {
            // Only read-only pages can have a non-initialized reservation object. This
            // happens when the pages are remapped to multiple locations and where the
            // reservation would therefore be invalid.
            self.free_memory_region(
                allocator,
                chunk.chunk_address(),
                round_up_usize(
                    chunk.size(),
                    ((*allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(allocator.raw()) as isize,
                ),
            );
        }
        if !chunk.is_null() {
            chunk.destroy();
            rt::operator_delete(chunk.cast::<rt::c_void>());
        }
    }
}

impl MemoryAllocator {
    pub unsafe fn remap_shared_page(
        &self,
        shared_memory: Ptr<PageAllocatorSharedMemory>,
        new_address: usize,
    ) -> unique_ptr<PageAllocatorSharedMemoryMapping, default_delete<PageAllocatorSharedMemoryMapping>> {
        rt::same_bytes(((*shared_memory.cast::<Ptr<PageAllocatorSharedMemoryVtable>>()).remap_to)(
            shared_memory.raw(),
            Ptr::new(new_address as *mut rt::c_void).raw(),
        ))
    }
}
