// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/read-only-spaces.cc, src/heap/read-only-spaces.h
// What libv8.so has in another form than src/heap/read_only_spaces.rs, or alone.

use super::*;
use crate::include::v8_platform::PageAllocatorVtable;

impl ReadOnlyArtifacts {
    pub unsafe fn destroy(&self) {
        // SharedReadOnlySpace is aware that it doesn't actually own the pages.
        self.shared_read_only_space.tear_down(Ptr::null());
        for metadata in rt::values(self.pages.begin_mut().__i, self.pages.end_mut().__i) {
            let chunk_address = Ptr::new(metadata.chunk_address() as *mut rt::c_void);
            let size = round_up_usize(
                metadata.size(),
                ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(
                    self.page_allocator.raw(),
                ) as isize,
            );
            check!(
                ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).free_pages)(
                    self.page_allocator.raw(),
                    chunk_address.raw(),
                    size
                ),
                c"page_allocator_->FreePages(chunk_address, size)"
            );
            if !metadata.is_null() {
                metadata.destroy();
                rt::operator_delete(metadata.cast::<rt::c_void>());
            }
        }
        self.trusted_pointer_registry.destroy();
        self.external_pointer_registry.destroy();
        self.read_only_heap.destroy::<(), (), (), ()>();
        self.shared_read_only_space.destroy::<(), (), (), ()>();
        self.pages.destroy();
    }
}
