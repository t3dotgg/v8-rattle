// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-memory-map-descriptor.cc, src/wasm/wasm-memory-map-descriptor.h

use crate::imports::{close, ftruncate, memfd_create, mmap};
use crate::include::cppgc::allocation::make_garbage_collected_allocation_handle_7;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::{Object, ObjectWrappable, ObjectWrapperTypeInfo};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::PageAllocatorVtable;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_wasm::WasmMemoryObject;
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::sys::stat::fstat;
use crate::opaque::SharedFlagTag;
use crate::samples::cppgc::hello_world::Destroy;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_3, check_ge_2, check_le, cmp_eq_impl_13, cmp_ne_impl_ptr_2, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::copies::base::logging::cmp_eq_impl_u8;
use crate::src::copies::base::macros::round_up_x_isize;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::contexts::Context;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::templates::ObjectTemplateInfo;
use crate::src::utils::allocation::get_array_buffer_page_allocator;
use crate::src::wasm::wasm_objects;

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

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FdOwnership {
    AnonymousFdOwnedByV8,
    FdOwnedByEmbedder,
}

impl WasmMemoryMapDescriptor {
    /// Accessors.
    #[inline]
    pub unsafe fn file_descriptor(this: *const Self) -> i32 { (*this).file_descriptor }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryMapDescriptorVtable {
    pub destroy: unsafe fn(*mut WasmMemoryMapDescriptor),
    pub delete: unsafe fn(*mut WasmMemoryMapDescriptor),
    pub get_human_readable_name: unsafe fn(*const WasmMemoryMapDescriptor) -> *const i8,
    pub get_wrapper_type_info: unsafe fn(*const WasmMemoryMapDescriptor) -> *const ObjectWrapperTypeInfo,
    pub trace: unsafe fn(*const WasmMemoryMapDescriptor, *mut Visitor),
}

pub static WASM_MEMORY_MAP_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<WasmMemoryMapDescriptorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMemoryMapDescriptorVtable {
            destroy: WasmMemoryMapDescriptor::destroy,
            delete: |p0| unsafe {
                WasmMemoryMapDescriptor::destroy(p0);
                GarbageCollected::<ObjectWrappable>::operator_delete(p0 as *mut rt::c_void);
            },
            get_human_readable_name: |p0| unsafe {
                ObjectWrappable::get_human_readable_name(p0 as *const ObjectWrappable)
            },
            get_wrapper_type_info: |p0| unsafe { ObjectWrappable::get_wrapper_type_info(p0 as *const ObjectWrappable) },
            trace: WasmMemoryMapDescriptor::trace,
        },
    },));

pub trait Construct<T, U, V>: Sized {
    unsafe fn construct(this: *mut Self, fd: T, size: U, fd_ownership: V);
}

impl WasmMemoryMapDescriptor {
    // `sys/mman.h defines `MAP_TYPE`, but `MAP_TYPE` also gets defined within V8.
    // Since we don't need `sys/mman.h`'s `MAP_TYPE`, we undefine it immediately
    // after the `#include`.

    pub unsafe fn construct(this: *mut Self, fd: i32, size: usize, fd_ownership: FdOwnership) {
        *(this as *mut ObjectWrappable) = ObjectWrappable::new();
        (*this).base.base.vptr = &raw const WASM_MEMORY_MAP_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).file_descriptor = fd;
        (*this).size = size;
        (*this).fd_ownership = fd_ownership;
        (*this).mapped_memory = Global::<WasmMemoryObject>::new();
    }
}

impl Construct<i32, usize, FdOwnership> for WasmMemoryMapDescriptor {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, fd: i32, size: usize, fd_ownership: FdOwnership) {
        WasmMemoryMapDescriptor::construct(this, fd, size, fd_ownership)
    }
}

impl WasmMemoryMapDescriptor {
    pub unsafe fn destroy(this: *mut Self) {
        PersistentBase::<WasmMemoryObject>::reset(&raw mut (*this).mapped_memory.base);
        // TODO(crbug.com/339678654): Define a constant somewhere in the platform
        // instead of hardcoding -1 here.
        if matches!((*this).fd_ownership, FdOwnership::AnonymousFdOwnedByV8) && (*this).file_descriptor != -1 {
            close((*this).file_descriptor);
        }
        Global::<WasmMemoryObject>::destroy(&raw mut (*this).mapped_memory);
        ObjectWrappable::destroy(this as *mut ObjectWrappable);
    }
}

impl Destroy for WasmMemoryMapDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmMemoryMapDescriptor::destroy(this) }
}

impl WasmMemoryMapDescriptor {
    /// Trace method for Oilpan garbage collection.
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {}

    /// Creates a wrapped JSObject encapsulating the WasmMemoryMapDescriptor C++
    /// object.
    pub unsafe fn new_from_file_descriptor(
        isolate: *mut Isolate,
        mut fd: i32,
        mut size: usize,
        mut wrapper: Local<Object>,
        mut fd_ownership: FdOwnership,
    ) -> Local<Object> {
        check_3!((*V8_FLAGS.p()).wasm_memory_control, c"v8_flags.wasm_memory_control");
        let cpp_descriptor =
            make_garbage_collected_allocation_handle_7::<i32, usize, FdOwnership, Self, *mut usize, *mut FdOwnership>(
                CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate)),
                &raw mut fd,
                &raw mut size,
                &raw mut fd_ownership,
            );
        if wrapper.base.base.is_empty() {
            let i_isolate = isolate as *mut isolate::Isolate;
            let templ = Utils::to_local_object_template_info(direct_handle_tagged::<
                Tagged<ObjectTemplateInfo>,
                ObjectTemplateInfo,
            >(
                Context::wasm_memory_map_descriptor_template(
                    isolate::Isolate::native_context(i_isolate).arrow().arrow() as *const Context,
                ),
                i_isolate,
            ));
            wrapper = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
                Local::<ObjectTemplate>::arrow(&raw const templ),
                Isolate::get_current_context(isolate),
            ));
        }
        Object::wrap::<28418>(isolate, &raw const wrapper, cpp_descriptor as *mut ObjectWrappable);
        wrapper
    }

    pub unsafe fn new_from_anonymous(
        isolate: *mut Isolate,
        length: usize,
        wrapper: Local<Object>,
    ) -> MaybeLocal<Object> {
        check_3!((*V8_FLAGS.p()).wasm_memory_control, c"v8_flags.wasm_memory_control");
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

    /// Returns the number of bytes that got mapped into the WebAssembly.Memory, or
    /// 0 if an error occurred.
    pub unsafe fn map(
        this: *mut Self,
        isolate: *mut Isolate,
        memory: DirectHandle<wasm_objects::WasmMemoryObject>,
        offset: usize,
    ) -> usize {
        check_3!((*V8_FLAGS.p()).wasm_memory_control, c"v8_flags.wasm_memory_control");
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
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&BackingStore::is_shared(
            CppGCManagedPtr::<BackingStore>::arrow(&raw mut backing_store),
        )) {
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
        let target = (BackingStore::buffer_start(CppGCManagedPtr::<BackingStore>::arrow(&raw mut backing_store))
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
                CppGCManagedPtr::<BackingStore>::arrow(&raw mut backing_store),
                MEMORY_ORDER_RELAXED,
            )
        {
            return 0;
        }
        let ret_val = mmap(target as *mut rt::c_void, size, 1 | 2, 0x10 | 1, Self::file_descriptor(this), 0);
        if ret_val == usize::MAX as *mut rt::c_void {
            return 0;
        }
        let _cmp = cmp_eq_impl_u8(ret_val, target);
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
        check_3!((*V8_FLAGS.p()).wasm_memory_control, c"v8_flags.wasm_memory_control");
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
            !*StrongAlias::<SharedFlagTag, bool>::to_bool(&BackingStore::is_shared(
                CppGCManagedPtr::<BackingStore>::arrow(&raw mut backing_store)
            )),
            c"!backing_store->is_shared()"
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>(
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
                CppGCManagedPtr::<BackingStore>::arrow(&raw mut backing_store),
                MEMORY_ORDER_RELAXED
            ),
            c"size_ + offset_ <= backing_store->byte_length()"
        );
        let target = (BackingStore::buffer_start(CppGCManagedPtr::<BackingStore>::arrow(&raw mut backing_store))
            as *mut u8)
            .add((*this).offset);
        let ret_val = mmap(target as *mut rt::c_void, (*this).size, 1 | 2, 0x10 | 1 | 0x20, -1, 0);
        let _cmp = cmp_ne_impl_ptr_2::<rt::c_void>(ret_val, usize::MAX as *mut rt::c_void);
        rt::check!(_cmp, v8_fatal, c"ret_val != ((void *) -1)");
        let _cmp = cmp_eq_impl_u8(ret_val, target);
        rt::check!(_cmp, v8_fatal, c"ret_val == target");
        true
    }
}
