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

unsafe extern "C" fn wasm_memory_map_descriptor_vtable_destroy(p0: *mut WasmMemoryMapDescriptor) {
    WasmMemoryMapDescriptor::destroy(p0)
}

unsafe extern "C" fn wasm_memory_map_descriptor_vtable_delete(p0: *mut WasmMemoryMapDescriptor) {
    WasmMemoryMapDescriptor::destroy(p0);
    GarbageCollected::<ObjectWrappable>::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn wasm_memory_map_descriptor_vtable_get_human_readable_name(
    p0: *const WasmMemoryMapDescriptor,
) -> *const i8 {
    ObjectWrappable::get_human_readable_name(p0 as *const ObjectWrappable)
}

unsafe extern "C" fn wasm_memory_map_descriptor_vtable_get_wrapper_type_info(
    p0: *const WasmMemoryMapDescriptor,
) -> *const ObjectWrapperTypeInfo {
    ObjectWrappable::get_wrapper_type_info(p0 as *const ObjectWrappable)
}

unsafe extern "C" fn wasm_memory_map_descriptor_vtable_trace(p0: *const WasmMemoryMapDescriptor, p1: *mut Visitor) {
    WasmMemoryMapDescriptor::trace(p0, p1)
}

pub static WASM_MEMORY_MAP_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<WasmMemoryMapDescriptorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMemoryMapDescriptorVtable {
            destroy: wasm_memory_map_descriptor_vtable_destroy,
            delete: wasm_memory_map_descriptor_vtable_delete,
            get_human_readable_name: wasm_memory_map_descriptor_vtable_get_human_readable_name,
            get_wrapper_type_info: wasm_memory_map_descriptor_vtable_get_wrapper_type_info,
            trace: wasm_memory_map_descriptor_vtable_trace,
        },
    },));

rt::forward!(WasmMemoryMapDescriptor as Trace: trace(this: *const Self, visitor: *mut Visitor) = Self::trace);

impl WasmMemoryMapDescriptor {
    /// Returns the number of bytes that got mapped into the WebAssembly.Memory, or
    /// 0 if an error occurred.
    pub unsafe fn map(
        this: *mut Self,
        isolate: *mut Isolate,
        memory: DirectHandle<wasm_objects::WasmMemoryObject>,
        offset: usize,
    ) -> usize {
        check_3!(V8_FLAGS.wasm_memory_control, c"v8_flags.wasm_memory_control");
        if !(*this).mapped_memory.base.base.is_empty() {
            Isolate::throw_error::<51, 51>(
                isolate,
                rt::literal(b"WasmMemoryMapDescriptor::Map called more than once\0"),
            );
            return 0;
        }
        rt::scoped!(
            CppGCManagedPtr<BackingStore>,
            backing_store = wasm_objects::WasmMemoryObject::backing_store(memory.arrow().arrow().arrow())
        );
        if *SharedFlag::to_bool(&BackingStore::is_shared(CppGCManagedPtr::<BackingStore>::arrow_mut(
            &raw mut backing_store,
        ))) {
            // TODO(ahaas): Handle concurrent calls to `MapDescriptor`. To prevent
            // concurrency issues, we disable `MapDescriptor` for shared wasm memories
            // so far.
            return 0;
        }
        if wasm_objects::WasmMemoryObject::is_memory64(memory.arrow().arrow().arrow()) {
            // TODO(339678654, ahaas): Handle memory64. It may already be possible, but
            // we need to test it.
            return 0;
        }
        let target = (BackingStore::buffer_start(CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store))
            as *mut u8)
            .add(offset);
        rt::local!(stat_for_size, stat);
        if fstat(Self::file_descriptor(this), stat_for_size) == -1 {
            // Could not determine file size.
            return 0;
        }
        let size = round_up_x_isize((*stat_for_size).st_size, {
            let object = get_array_buffer_page_allocator();
            ((**(object as *const *const PageAllocatorVtable)).allocate_page_size)(object)
        } as isize) as usize;
        if size.wrapping_add(offset) < size {
            // Overflow
            return 0;
        }
        if size.wrapping_add(offset)
            > BackingStore::byte_length(
                CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store),
                MEMORY_ORDER_RELAXED,
            )
        {
            return 0;
        }
        let ret_val = mmap(target as *mut rt::c_void, size, 1 | 2, 0x10 | 1, Self::file_descriptor(this), 0);
        if ret_val == usize::MAX as *mut rt::c_void {
            return 0;
        }
        let _cmp = cmp_eq_impl_ptr_7::<rt::c_void, u8>(ret_val, target);
        rt::check!(_cmp, v8_fatal, c"ret_val == target");
        PersistentBase::<WasmMemoryObject>::reset_with_isolate(
            &raw mut (*this).mapped_memory.base,
            isolate,
            &Utils::to_local_wasm_memory_object(memory),
        );
        PersistentBase::<WasmMemoryObject>::set_weak(&raw mut (*this).mapped_memory.base);
        (*this).size = size;
        (*this).offset = offset;
        size
    }

    /// Returns `false` if an error occurred, otherwise `true`.
    pub unsafe fn unmap(this: *mut Self, isolate: *mut Isolate) -> bool {
        check_3!(V8_FLAGS.wasm_memory_control, c"v8_flags.wasm_memory_control");
        if (*this).mapped_memory.base.base.is_empty() {
            return false;
        }
        let memory = Utils::open_direct_handle_wasm_memory_object(Local::<WasmMemoryObject>::deref(&PersistentBase::<
            WasmMemoryObject,
        >::get(
            &raw const (*this).mapped_memory.base,
            isolate,
        )));
        PersistentBase::<WasmMemoryObject>::reset(&raw mut (*this).mapped_memory.base);
        check!(!memory.is_null(), c"!memory.is_null()");
        rt::scoped!(
            CppGCManagedPtr<BackingStore>,
            backing_store = wasm_objects::WasmMemoryObject::backing_store(memory.arrow().arrow().arrow())
        );
        // The following checks already passed during `MapDescriptor`, and they should
        // still pass.
        check!(!wasm_objects::WasmMemoryObject::is_memory64(memory.arrow().arrow().arrow()), c"!memory->is_memory64()");
        check!(
            !*SharedFlag::to_bool(&BackingStore::is_shared(CppGCManagedPtr::<BackingStore>::arrow_mut(
                &raw mut backing_store
            ))),
            c"!backing_store->is_shared()"
        );
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(
            rt::rem((*this).size, {
                let object = get_array_buffer_page_allocator();
                ((**(object as *const *const PageAllocatorVtable)).allocate_page_size)(object)
            }),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"size_ % GetArrayBufferPageAllocator()->AllocatePageSize() == 0");
        check_ge_2!((*this).size.wrapping_add((*this).offset), (*this).size, c"size_ + offset_ >= size_");
        check_le!(
            (*this).size.wrapping_add((*this).offset),
            BackingStore::byte_length(
                CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store),
                MEMORY_ORDER_RELAXED
            ),
            c"size_ + offset_ <= backing_store->byte_length()"
        );
        let target = (BackingStore::buffer_start(CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store))
            as *mut u8)
            .add((*this).offset);
        let ret_val = mmap(target as *mut rt::c_void, (*this).size, 1 | 2, 0x10 | 1 | 0x20, -1, 0);
        let _cmp = cmp_ne_impl_ptr_2::<rt::c_void>(ret_val, usize::MAX as *mut rt::c_void);
        rt::check!(_cmp, v8_fatal, c"ret_val != ((void *) -1)");
        let _cmp = cmp_eq_impl_ptr_7::<rt::c_void, u8>(ret_val, target);
        rt::check!(_cmp, v8_fatal, c"ret_val == target");
        true
    }
}
