// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-memory-map-descriptor.cc, src/wasm/wasm-memory-map-descriptor.h

use crate::imports::{close, ftruncate, memfd_create, mmap};
use crate::include::cppgc::allocation::MakeGarbageCollected_a4fe;
use crate::include::cppgc::garbage_collected::GarbageCollected_Wrappable;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Object, Local_ObjectTemplate, Local_WasmMemoryObject, MaybeLocal_Object};
use crate::include::v8_object::{Object, Object_Wrappable, Object_WrapperTypeInfo};
use crate::include::v8_persistent_handle::{Global_WasmMemoryObject, PersistentBase_WasmMemoryObject};
use crate::include::v8_platform::PageAllocator_vtable;
use crate::include::v8_template::ObjectTemplate;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::sys::stat::fstat;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpGEImpl_usize_usize, CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::copies::base::logging::{CmpEQImpl_usize_i32, CmpEQImpl_void_ptr_u8_ptr, CmpNEImpl_void_ptr_void_ptr};
use crate::src::copies::base::macros::RoundUp_isize;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle_WasmMemoryObject, direct_handle_ObjectTemplateInfo};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::contexts::Context;
use crate::src::objects::managed::CppGCManaged_BackingStore_Ptr;
use crate::src::utils::allocation::GetArrayBufferPageAllocator;
use crate::src::wasm::wasm_objects::WasmMemoryObject;

impl WasmMemoryMapDescriptor {
    pub unsafe fn ctor(this: *mut Self, fd: i32, size: usize, fd_ownership: WasmMemoryMapDescriptor_FdOwnership) {
        *(this as *mut Object_Wrappable) = Object_Wrappable::new();
        (*this).base.base.vptr = &raw const WasmMemoryMapDescriptor_VTABLE.0.0.slots as *const rt::Table;
        (*this).file_descriptor_ = fd;
        (*this).size_ = size;
        (*this).fd_ownership_ = fd_ownership;
        (*this).mapped_memory_ = Global_WasmMemoryObject::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase_WasmMemoryObject::Reset(&raw mut (*this).mapped_memory_.base);
        // TODO(crbug.com/339678654): Define a constant somewhere in the platform
        // instead of hardcoding -1 here.
        if (*this).fd_ownership_ == wasm_memory_map_descriptor_fd_ownership::kAnonymousFdOwnedByV8
            && (*this).file_descriptor_ != -1
        {
            close((*this).file_descriptor_);
        }
        Global_WasmMemoryObject::dtor(&raw mut (*this).mapped_memory_);
        Object_Wrappable::dtor(this as *mut Object_Wrappable);
    }

    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {}

    // static
    pub unsafe fn NewFromFileDescriptor(
        isolate: *mut Isolate,
        mut fd: i32,
        mut size: usize,
        mut wrapper: Local_Object,
        mut fd_ownership: WasmMemoryMapDescriptor_FdOwnership,
    ) -> Local_Object {
        rt::check!((*v8_flags.p()).wasm_memory_control.to_bool(), V8_Fatal, c"v8_flags.wasm_memory_control");
        let cpp_descriptor = MakeGarbageCollected_a4fe(
            CppHeap::GetAllocationHandle(Isolate::GetCppHeap(isolate)),
            &raw mut fd,
            &raw mut size,
            &raw mut fd_ownership,
        );
        if wrapper.base.base.IsEmpty() {
            let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
            let templ = Utils::ToLocal_DirectHandle_ObjectTemplateInfo(direct_handle_ObjectTemplateInfo(
                Context::wasm_memory_map_descriptor_template(
                    crate::src::execution::isolate::Isolate::native_context(i_isolate).op_arrow().op_arrow()
                        as *const Context,
                ),
                i_isolate,
            ));
            wrapper = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
                Local_ObjectTemplate::op_arrow(&raw const templ),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        Object::Wrap_28418(isolate, &raw const wrapper, cpp_descriptor as *mut Object_Wrappable);
        wrapper
    }

    // static
    pub unsafe fn NewFromAnonymous(isolate: *mut Isolate, length: usize, wrapper: Local_Object) -> MaybeLocal_Object {
        rt::check!((*v8_flags.p()).wasm_memory_control.to_bool(), V8_Fatal, c"v8_flags.wasm_memory_control");
        let fd = memfd_create(c"wasm_memory_map_descriptor".as_ptr(), 1);
        if fd == -1 {
            return MaybeLocal_Object::new();
        }
        if ftruncate(fd, length as isize) == -1 {
            close(fd);
            return MaybeLocal_Object::new();
        }
        MaybeLocal_Object::new_Object(Self::NewFromFileDescriptor(
            isolate,
            fd,
            length,
            wrapper,
            wasm_memory_map_descriptor_fd_ownership::kAnonymousFdOwnedByV8,
        ))
    }

    pub unsafe fn Map(
        this: *mut Self,
        isolate: *mut Isolate,
        memory: DirectHandle_WasmMemoryObject,
        offset: usize,
    ) -> usize {
        rt::check!((*v8_flags.p()).wasm_memory_control.to_bool(), V8_Fatal, c"v8_flags.wasm_memory_control");
        if !(*this).mapped_memory_.base.base.IsEmpty() {
            Isolate::ThrowError_51(
                isolate,
                c"WasmMemoryMapDescriptor::Map called more than once".as_ptr() as *const [i8; 51],
            );
            return 0;
        }
        let mut backing_store = WasmMemoryObject::backing_store(memory.op_arrow().op_arrow().op_arrow());
        let _backing_store = rt::guard(&raw mut backing_store);
        if *SharedFlag::to_bool_ref(&BackingStore::is_shared(CppGCManaged_BackingStore_Ptr::op_arrow(
            &raw mut backing_store,
        ))) {
            // TODO(ahaas): Handle concurrent calls to `MapDescriptor`. To prevent
            // concurrency issues, we disable `MapDescriptor` for shared wasm memories
            // so far.
            return 0;
        }
        if WasmMemoryObject::is_memory64(memory.op_arrow().op_arrow().op_arrow()) {
            // TODO(339678654, ahaas): Handle memory64. It may already be possible, but
            // we need to test it.
            return 0;
        }
        let target: *mut u8 =
            (BackingStore::buffer_start(CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store)) as *mut u8)
                .add(offset);
        rt::large!(stat_for_size, stat);
        if fstat(Self::file_descriptor(this), stat_for_size) == -1 {
            // Could not determine file size.
            return 0;
        }
        let size = RoundUp_isize((*stat_for_size).st_size, {
            let this_1 = GetArrayBufferPageAllocator();
            ((**(this_1 as *const *const PageAllocator_vtable)).AllocatePageSize)(this_1)
        } as isize) as usize;
        if size.wrapping_add(offset) < size {
            // Overflow
            return 0;
        }
        if size.wrapping_add(offset)
            > BackingStore::byte_length(
                CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store),
                memory_order_relaxed,
            )
        {
            return 0;
        }
        let ret_val = mmap(target as *mut rt::c_void, size, 1 | 2, 0x10 | 1, Self::file_descriptor(this), 0);
        if ret_val == usize::MAX as *mut rt::c_void {
            return 0;
        }
        let _cmp = CmpEQImpl_void_ptr_u8_ptr(ret_val, target);
        rt::check!(_cmp, V8_Fatal, c"ret_val == target");
        PersistentBase_WasmMemoryObject::Reset_WasmMemoryObject(
            &raw mut (*this).mapped_memory_.base,
            isolate,
            &Utils::ToLocal_DirectHandle_WasmMemoryObject(memory),
        );
        PersistentBase_WasmMemoryObject::SetWeak(&raw mut (*this).mapped_memory_.base);
        (*this).size_ = size;
        (*this).offset_ = offset;
        size
    }

    pub unsafe fn Unmap(this: *mut Self, isolate: *mut Isolate) -> bool {
        rt::check!((*v8_flags.p()).wasm_memory_control.to_bool(), V8_Fatal, c"v8_flags.wasm_memory_control");
        if (*this).mapped_memory_.base.base.IsEmpty() {
            return false;
        }
        let memory = Utils::OpenDirectHandle_WasmMemoryObject_ptr(
            Local_WasmMemoryObject::op_deref(&PersistentBase_WasmMemoryObject::Get(
                &raw const (*this).mapped_memory_.base,
                isolate,
            )),
            false,
        );
        PersistentBase_WasmMemoryObject::Reset(&raw mut (*this).mapped_memory_.base);
        rt::check!(!memory.is_null(), V8_Fatal, c"!memory.is_null()");
        let mut backing_store = WasmMemoryObject::backing_store(memory.op_arrow().op_arrow().op_arrow());
        let _backing_store = rt::guard(&raw mut backing_store);
        rt::check!(
            !WasmMemoryObject::is_memory64(memory.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!memory->is_memory64()"
        );
        rt::check!(
            !*SharedFlag::to_bool_ref(&BackingStore::is_shared(CppGCManaged_BackingStore_Ptr::op_arrow(
                &raw mut backing_store
            ))),
            V8_Fatal,
            c"!backing_store->is_shared()"
        );
        let _cmp = CmpEQImpl_usize_i32(
            rt::rem((*this).size_, {
                let this_1 = GetArrayBufferPageAllocator();
                ((**(this_1 as *const *const PageAllocator_vtable)).AllocatePageSize)(this_1)
            }),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"size_ % GetArrayBufferPageAllocator()->AllocatePageSize() == 0");
        let _cmp = CmpGEImpl_usize_usize((*this).size_.wrapping_add((*this).offset_), (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"size_ + offset_ >= size_");
        let _cmp = CmpLEImpl_usize_usize(
            (*this).size_.wrapping_add((*this).offset_),
            BackingStore::byte_length(
                CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store),
                memory_order_relaxed,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"size_ + offset_ <= backing_store->byte_length()");
        let target: *mut u8 =
            (BackingStore::buffer_start(CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store)) as *mut u8)
                .add((*this).offset_);
        let ret_val = mmap(target as *mut rt::c_void, (*this).size_, 1 | 2, 0x10 | 1 | 0x20, -1, 0);
        let _cmp = CmpNEImpl_void_ptr_void_ptr(ret_val, usize::MAX as *mut rt::c_void);
        rt::check!(_cmp, V8_Fatal, c"ret_val != ((void *) -1)");
        let _cmp = CmpEQImpl_void_ptr_u8_ptr(ret_val, target);
        rt::check!(_cmp, V8_Fatal, c"ret_val == target");
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryMapDescriptor {
    pub base: Object_Wrappable,
    pub file_descriptor_: i32,
    // After mapping the file descriptor, we store the offset and size so that we
    // can unmap the memory at the same position.
    pub offset_: usize,
    pub size_: usize,
    // When the MemoryMapDescriptor was created from an anonymous file descriptor,
    // we should close the file descriptor in the destructor.
    pub fd_ownership_: WasmMemoryMapDescriptor_FdOwnership,
    // Weak reference to the mapped WasmMemoryObject.
    pub mapped_memory_: Global_WasmMemoryObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryMapDescriptor_vtable {
    pub destroy: unsafe fn(*mut WasmMemoryMapDescriptor),
    pub delete: unsafe fn(*mut WasmMemoryMapDescriptor),
    pub GetHumanReadableName: unsafe fn(*const WasmMemoryMapDescriptor) -> *const i8,
    pub GetWrapperTypeInfo: unsafe fn(*const WasmMemoryMapDescriptor) -> *const Object_WrapperTypeInfo,
    pub Trace: unsafe fn(*const WasmMemoryMapDescriptor, *mut Visitor),
}

pub static WasmMemoryMapDescriptor_VTABLE: rt::Const<(rt::VTable<WasmMemoryMapDescriptor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMemoryMapDescriptor_vtable {
            destroy: WasmMemoryMapDescriptor::dtor,
            delete: |p0| unsafe {
                WasmMemoryMapDescriptor::dtor(p0);
                GarbageCollected_Wrappable::op_delete(p0 as *mut rt::c_void);
            },
            GetHumanReadableName: |p0| unsafe { Object_Wrappable::GetHumanReadableName(p0 as *const Object_Wrappable) },
            GetWrapperTypeInfo: |p0| unsafe { Object_Wrappable::GetWrapperTypeInfo(p0 as *const Object_Wrappable) },
            Trace: WasmMemoryMapDescriptor::Trace,
        },
    },));

pub type WasmMemoryMapDescriptor_FdOwnership = i32;
pub mod wasm_memory_map_descriptor_fd_ownership {
    pub const kAnonymousFdOwnedByV8: i32 = 0;
    pub const kFdOwnedByEmbedder: i32 = 1;
}

impl WasmMemoryMapDescriptor {
    // Accessors.
    #[inline]
    pub unsafe fn file_descriptor(this: *const Self) -> i32 { (*this).file_descriptor_ }
}
