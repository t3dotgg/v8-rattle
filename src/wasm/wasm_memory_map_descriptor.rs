// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-memory-map-descriptor.cc, src/wasm/wasm-memory-map-descriptor.h

use std::ptr;
use crate::imports::{close, ftruncate, memfd_create, mmap};
use crate::include::cppgc::allocation::make_garbage_collected_3;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::{Object, ObjectWrappable, ObjectWrapperTypeInfo};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_wasm::WasmMemoryObject;
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::sys::stat::fstat;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_3, check_ge, check_le, check_ne, cmp_eq_impl_i32_lhs, v8_fatal};
use crate::src::copies::base::macros::round_up_value_isize;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::utils::allocation::get_array_buffer_page_allocator;
use crate::src::wasm::wasm_objects;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryMapDescriptor {
    pub base: ObjectWrappable,
    pub file_descriptor: i32,
    /// After mapping the file descriptor, we store the offset and size so that we
    /// can unmap the memory at the same position.
    pub offset: usize,
    pub size: usize,
    /// When the MemoryMapDescriptor was created from an anonymous file descriptor,
    /// we should close the file descriptor in the destructor.
    pub fd_ownership: FdOwnership,
    /// Weak reference to the mapped WasmMemoryObject.
    pub mapped_memory: Global<WasmMemoryObject>,
}

rt::derives!(WasmMemoryMapDescriptor, base: ObjectWrappable);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FdOwnership {
    AnonymousFdOwnedByV8,
    FdOwnedByEmbedder,
}

impl WasmMemoryMapDescriptor {
    /// Accessors.
    #[inline]
    pub unsafe fn file_descriptor(&self) -> i32 { self.file_descriptor }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryMapDescriptorVtable {
    pub destroy: unsafe fn(*mut WasmMemoryMapDescriptor),
    pub delete: unsafe fn(*mut WasmMemoryMapDescriptor),
    pub get_human_readable_name: unsafe fn(*const WasmMemoryMapDescriptor) -> *const i8,
    pub get_wrapper_type_info: unsafe fn(*const WasmMemoryMapDescriptor) -> *const ObjectWrapperTypeInfo,
    pub trace: unsafe fn(*const WasmMemoryMapDescriptor, *mut Visitor),
}

#[cfg(not(feature = "libv8.so"))]
pub static WASM_MEMORY_MAP_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<WasmMemoryMapDescriptorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmMemoryMapDescriptorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                GarbageCollected::<ObjectWrappable>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_human_readable_name: |p0| unsafe {
                Ptr::new(p0 as *mut ObjectWrappable).get_human_readable_name().raw() as *const i8
            },
            get_wrapper_type_info: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut ObjectWrappable).get_wrapper_type_info();
                p_.raw() as *const ObjectWrapperTypeInfo
            },
            trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
        },
    },));

impl WasmMemoryMapDescriptor {
    // `sys/mman.h defines `MAP_TYPE`, but `MAP_TYPE` also gets defined within V8.
    // Since we don't need `sys/mman.h`'s `MAP_TYPE`, we undefine it immediately
    // after the `#include`.

    pub unsafe fn construct(&self, fd: i32, size: usize, fd_ownership: FdOwnership) {
        *self.p().cast::<ObjectWrappable>().m() = ObjectWrappable::new();
        self.m().vptr = Ptr::new(rt::table!(WASM_MEMORY_MAP_DESCRIPTOR_VTABLE));
        self.m().file_descriptor = fd;
        self.m().size = size;
        self.m().fd_ownership = fd_ownership;
        self.m().mapped_memory = Global::<WasmMemoryObject>::new();
    }

    pub unsafe fn destroy(&self) {
        self.mapped_memory.reset();
        // TODO(crbug.com/339678654): Define a constant somewhere in the platform
        // instead of hardcoding -1 here.
        if matches!(self.fd_ownership, FdOwnership::AnonymousFdOwnedByV8) && self.file_descriptor != -1 {
            close(self.file_descriptor);
        }
        self.mapped_memory.destroy();
        ObjectWrappable::destroy(self);
    }

    /// Trace method for Oilpan garbage collection.
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {}

    /// Creates a wrapped JSObject encapsulating the WasmMemoryMapDescriptor C++
    /// object.
    pub unsafe fn new_from_file_descriptor(
        isolate: Ptr<Isolate>,
        mut fd: i32,
        mut size: usize,
        mut wrapper: Local<Object>,
        mut fd_ownership: FdOwnership,
    ) -> Local<Object> {
        check_3!(V8_FLAGS.wasm_memory_control, c"v8_flags.wasm_memory_control");
        let cpp_descriptor = make_garbage_collected_3::<Self, _, _, _, _, _>(
            isolate.get_cpp_heap().get_allocation_handle(),
            fd.p(),
            size.p(),
            fd_ownership.p(),
        );
        if wrapper.base.is_empty() {
            let i_isolate = isolate.cast::<isolate::Isolate>();
            let templ = Utils::to_local_object_template_info(direct_handle_tagged(
                i_isolate.native_context().wasm_memory_map_descriptor_template(),
                i_isolate,
            ));
            wrapper = Ptr::to(&mut templ.new_instance(isolate.get_current_context())).to_local_checked();
        }
        Object::wrap::<28418>(isolate, wrapper.p(), cpp_descriptor.cast());
        wrapper
    }

    pub unsafe fn new_from_anonymous(
        isolate: Ptr<Isolate>,
        length: usize,
        wrapper: Local<Object>,
    ) -> MaybeLocal<Object> {
        check_3!(V8_FLAGS.wasm_memory_control, c"v8_flags.wasm_memory_control");
        let fd = memfd_create(c"wasm_memory_map_descriptor".as_ptr(), 1);
        if fd == -1 {
            return MaybeLocal::new();
        }
        if ftruncate(fd, length as isize) == -1 {
            close(fd);
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Self::new_from_file_descriptor(
            isolate,
            fd,
            length,
            wrapper,
            FdOwnership::AnonymousFdOwnedByV8,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let size = round_up_value_isize(
            stat_for_size.st_size,
            get_array_buffer_page_allocator().allocate_page_size() as isize,
        ) as usize;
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

    #[cfg(not(feature = "libv8.so"))]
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
        let _cmp =
            cmp_eq_impl_i32_lhs::<usize>(rt::rem(self.size, get_array_buffer_page_allocator().allocate_page_size()), 0);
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

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/wasm_memory_map_descriptor.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
