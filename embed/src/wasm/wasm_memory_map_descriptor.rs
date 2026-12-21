// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-memory-map-descriptor.cc, src/wasm/wasm-memory-map-descriptor.h
// What libv8.so has in another form than src/wasm/wasm_memory_map_descriptor.rs, or alone.

use super::*;
use crate::include::v8_platform::PageAllocatorVtable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryMapDescriptorVtable {
    pub destroy: unsafe extern "C" fn(*mut WasmMemoryMapDescriptor),
    pub delete: unsafe extern "C" fn(*mut WasmMemoryMapDescriptor),
    pub get_human_readable_name: unsafe extern "C" fn(*const WasmMemoryMapDescriptor) -> *const i8,
    pub get_wrapper_type_info: unsafe extern "C" fn(*const WasmMemoryMapDescriptor) -> *const ObjectWrapperTypeInfo,
    pub trace: unsafe extern "C" fn(*const WasmMemoryMapDescriptor, *mut Visitor),
}

unsafe extern "C" fn wasm_memory_map_descriptor_vtable_destroy(p0: *mut WasmMemoryMapDescriptor) { (*p0).destroy() }

unsafe extern "C" fn wasm_memory_map_descriptor_vtable_delete(p0: *mut WasmMemoryMapDescriptor) {
    (*p0).destroy();
    GarbageCollected::<ObjectWrappable>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn wasm_memory_map_descriptor_vtable_get_human_readable_name(
    p0: *const WasmMemoryMapDescriptor,
) -> *const i8 {
    Ptr::new(p0 as *mut ObjectWrappable).get_human_readable_name().raw()
}

unsafe extern "C" fn wasm_memory_map_descriptor_vtable_get_wrapper_type_info(
    p0: *const WasmMemoryMapDescriptor,
) -> *const ObjectWrapperTypeInfo {
    let p_ = Ptr::new(p0 as *mut ObjectWrappable).get_wrapper_type_info();
    p_.raw()
}

unsafe extern "C" fn wasm_memory_map_descriptor_vtable_trace(p0: *const WasmMemoryMapDescriptor, p1: *mut Visitor) {
    (*p0).trace(Ptr::new(p1))
}

pub static WASM_MEMORY_MAP_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<WasmMemoryMapDescriptorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmMemoryMapDescriptorVtable {
            destroy: wasm_memory_map_descriptor_vtable_destroy,
            delete: wasm_memory_map_descriptor_vtable_delete,
            get_human_readable_name: wasm_memory_map_descriptor_vtable_get_human_readable_name,
            get_wrapper_type_info: wasm_memory_map_descriptor_vtable_get_wrapper_type_info,
            trace: wasm_memory_map_descriptor_vtable_trace,
        },
    },));

impl WasmMemoryMapDescriptor {
    /// Returns the number of bytes that got mapped into the WebAssembly.Memory, or
    /// 0 if an error occurred.
    pub unsafe fn map(
        &self,
        isolate: Ptr<Isolate>,
        memory: DirectHandle<wasm_objects::WasmMemoryObject>,
        offset: usize,
    ) -> usize {
        check_3!(V8_FLAGS.wasm_memory_control, c"v8_flags.wasm_memory_control");
        if !self.mapped_memory.is_empty() {
            isolate
                .throw_error::<51, 51>(Ptr::new(rt::literal(b"WasmMemoryMapDescriptor::Map called more than once\0")));
            return 0;
        }
        rt::scoped!(CppGCManagedPtr<BackingStore>, backing_store = memory.backing_store());
        if *backing_store.arrow_mut().is_shared().to_ref() {
            // TODO(ahaas): Handle concurrent calls to `MapDescriptor`. To prevent
            // concurrency issues, we disable `MapDescriptor` for shared wasm memories
            // so far.
            return 0;
        }
        if memory.is_memory64() {
            // TODO(339678654, ahaas): Handle memory64. It may already be possible, but
            // we need to test it.
            return 0;
        }
        let target = backing_store.arrow_mut().buffer_start().cast::<u8>().add(offset);
        rt::local!(stat_for_size, stat);
        if fstat(self.file_descriptor(), stat_for_size.raw()) == -1 {
            // Could not determine file size.
            return 0;
        }
        let size = round_up_value_isize(stat_for_size.st_size, {
            let object = get_array_buffer_page_allocator();
            ((*object.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(object.raw())
        } as isize) as usize;
        if size.wrapping_add(offset) < size {
            // Overflow
            return 0;
        }
        if size.wrapping_add(offset) > backing_store.arrow_mut().byte_length(MEMORY_ORDER_RELAXED) {
            return 0;
        }
        let ret_val = Ptr::new(mmap(target.raw() as *mut rt::c_void, size, 1 | 2, 0x10 | 1, self.file_descriptor(), 0));
        if ret_val == Ptr::new(usize::MAX as *mut rt::c_void) {
            return 0;
        }
        let _cmp = ret_val == target.cast();
        rt::check!(_cmp, v8_fatal, c"ret_val == target");
        self.mapped_memory.reset_with_isolate(isolate, Ptr::to(&mut Utils::to_local_wasm_memory_object(memory)));
        self.mapped_memory.set_weak();
        self.m().size = size;
        self.m().offset = offset;
        size
    }

    /// Returns `false` if an error occurred, otherwise `true`.
    pub unsafe fn unmap(&self, isolate: Ptr<Isolate>) -> bool {
        check_3!(V8_FLAGS.wasm_memory_control, c"v8_flags.wasm_memory_control");
        if self.mapped_memory.is_empty() {
            return false;
        }
        let memory = Utils::open_direct_handle_wasm_memory_object(self.mapped_memory.get(isolate).deref());
        self.mapped_memory.reset();
        check!(!memory.is_null(), c"!memory.is_null()");
        rt::scoped!(CppGCManagedPtr<BackingStore>, backing_store = memory.backing_store());
        // The following checks already passed during `MapDescriptor`, and they should
        // still pass.
        check!(!memory.is_memory64(), c"!memory->is_memory64()");
        check!(!*backing_store.arrow_mut().is_shared().to_ref(), c"!backing_store->is_shared()");
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(
            rt::rem(self.size, {
                let object = get_array_buffer_page_allocator();
                ((*object.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(object.raw())
            }),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"size_ % GetArrayBufferPageAllocator()->AllocatePageSize() == 0");
        check_ge!(self.size.wrapping_add(self.offset), self.size, c"size_ + offset_ >= size_");
        check_le!(
            self.size.wrapping_add(self.offset),
            backing_store.arrow_mut().byte_length(MEMORY_ORDER_RELAXED),
            c"size_ + offset_ <= backing_store->byte_length()"
        );
        let target = backing_store.arrow_mut().buffer_start().cast::<u8>().add(self.offset);
        let ret_val = Ptr::new(mmap(target.raw() as *mut rt::c_void, self.size, 1 | 2, 0x10 | 1 | 0x20, -1, 0));
        check_ne!(ret_val, Ptr::new(usize::MAX as *mut rt::c_void), c"ret_val != ((void *) -1)");
        let _cmp = ret_val == target.cast();
        rt::check!(_cmp, v8_fatal, c"ret_val == target");
        true
    }
}
