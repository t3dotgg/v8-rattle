// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/embedded-data-inl.h, src/snapshot/embedded/embedded-data.cc, src/snapshot/embedded/embedded-data.h
// What libv8.so has in another form than src/snapshot/embedded/embedded_data.rs, or alone.

use super::*;
use crate::include::v8_platform::PageAllocatorVtable;

impl EmbeddedData {
    /// Padded with CODE_ALIGNMENT.
    #[inline]
    pub unsafe fn padded_instruction_size_of(this: *const Self, builtin: Builtin) -> u32 {
        let size = Self::instruction_size_of(this, builtin);
        let _cmp = cmp_ne_impl_u32::<u32>(size, 0);
        rt::check!(_cmp, v8_fatal, c"size != 0");
        Self::pad_and_align_code(size as i32) as u32
    }
}

impl OffHeapInstructionStream {
    /// During snapshot creation, we first create an executable off-heap area
    /// containing all off-heap code. The area is guaranteed to be contiguous.
    /// Note that this only applies when building the snapshot, e.g. for
    /// mksnapshot. Otherwise, off-heap code is embedded directly into the binary.
    pub unsafe fn create_off_heap_off_heap_instruction_stream(
        isolate: *mut Isolate,
        code: *mut *mut u8,
        code_size: *mut u32,
        data: *mut *mut u8,
        data_size: *mut u32,
    ) {
        // Create the embedded blob from scratch using the current Isolate's heap.
        let mut d = EmbeddedData::new_from_isolate(isolate);
        // Allocate the backing store that will contain the embedded blob in this
        // Isolate. The backing store is on the native heap, *not* on V8's garbage-
        // collected heap.
        let page_allocator = get_platform_page_allocator();
        let alignment =
            ((**(page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(page_allocator) as u32;
        let requested_allocation_code_address =
            aligned_address(Heap::get_random_mmap_addr(Isolate::heap_mut(isolate)), alignment as usize);
        let allocation_code_size = round_up_x_u32(EmbeddedData::code_size(&raw const d), alignment as isize);
        let allocated_code_bytes = allocate_pages(
            page_allocator,
            allocation_code_size as usize,
            alignment as usize,
            PageAllocatorPermission::ReadWrite,
            PageAllocatorAllocationHint::new().with_address(requested_allocation_code_address),
        ) as *mut u8;
        check_not_null!(allocated_code_bytes, c"(allocated_code_bytes) != nullptr");
        let requested_allocation_data_address =
            aligned_address(Heap::get_random_mmap_addr(Isolate::heap_mut(isolate)), alignment as usize);
        let allocation_data_size = round_up_x_u32(EmbeddedData::data_size(&raw const d), alignment as isize);
        let allocated_data_bytes = allocate_pages(
            page_allocator,
            allocation_data_size as usize,
            alignment as usize,
            PageAllocatorPermission::ReadWrite,
            PageAllocatorAllocationHint::new().with_address(requested_allocation_data_address),
        ) as *mut u8;
        check_not_null!(allocated_data_bytes, c"(allocated_data_bytes) != nullptr");
        // Copy the embedded blob into the newly allocated backing store. Switch
        // permissions to read-execute since builtin code is immutable from now on
        // and must be executable in case any JS execution is triggered.
        //
        // Once this backing store is set as the current_embedded_blob, V8 cannot tell
        // the difference between a 'real' embedded build (where the blob is embedded
        // in the binary) and what we are currently setting up here (where the blob is
        // on the native heap).
        rt::memcpy(
            allocated_code_bytes as *mut rt::c_void,
            EmbeddedData::code(&raw const d) as *const rt::c_void,
            EmbeddedData::code_size(&raw const d) as usize,
        );
        if V8_FLAGS.experimental_flush_embedded_blob_icache.to_bool() {
            flush_instruction_cache_void(
                allocated_code_bytes as *mut rt::c_void,
                EmbeddedData::code_size(&raw const d) as usize,
            );
        }
        check!(
            set_permissions_void(
                page_allocator,
                allocated_code_bytes as *mut rt::c_void,
                allocation_code_size as usize,
                PageAllocatorPermission::ReadExecute
            ),
            c"SetPermissions(page_allocator, allocated_code_bytes, allocation_code_size, PageAllocator::kReadExecute)"
        );
        rt::memcpy(
            allocated_data_bytes as *mut rt::c_void,
            EmbeddedData::data(&raw const d) as *const rt::c_void,
            EmbeddedData::data_size(&raw const d) as usize,
        );
        check!(
            set_permissions_void(
                page_allocator,
                allocated_data_bytes as *mut rt::c_void,
                allocation_data_size as usize,
                PageAllocatorPermission::Read
            ),
            c"SetPermissions(page_allocator, allocated_data_bytes, allocation_data_size, PageAllocator::kRead)"
        );
        *code = allocated_code_bytes;
        *code_size = EmbeddedData::code_size(&raw const d);
        *data = allocated_data_bytes;
        *data_size = EmbeddedData::data_size(&raw const d);
        EmbeddedData::dispose(&raw mut d);
    }

    pub unsafe fn free_off_heap_off_heap_instruction_stream(
        code: *mut u8,
        code_size: u32,
        data: *mut u8,
        data_size: u32,
    ) {
        let page_allocator = get_platform_page_allocator();
        let page_size =
            ((**(page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(page_allocator) as u32;
        free_pages(page_allocator, code as *mut rt::c_void, round_up_x_u32(code_size, page_size as isize) as usize);
        free_pages(page_allocator, data as *mut rt::c_void, round_up_x_u32(data_size, page_size as isize) as usize);
    }
}
