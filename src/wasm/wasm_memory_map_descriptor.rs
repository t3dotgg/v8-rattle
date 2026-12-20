// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-memory-map-descriptor.cc, src/wasm/wasm-memory-map-descriptor.h

use crate::imports::{close, ftruncate, memfd_create, mmap};
use crate::include::cppgc::allocation::MakeGarbageCollected_a4fe;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::{Object, Object_Wrappable, Object_WrapperTypeInfo};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::PageAllocator_vtable;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_wasm::WasmMemoryObject;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::sys::stat::fstat;
use crate::opaque::SharedFlagTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpGEImpl_usize_usize, CmpLEImpl_usize_usize, V8_Fatal, base_CmpNEImpl_T_T_425_a9825};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::copies::base::logging::{CmpEQImpl_usize_i32, CmpEQImpl_void_ptr_u8_ptr};
use crate::src::copies::base::macros::RoundUp_isize;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::contexts::Context;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::templates::ObjectTemplateInfo;
use crate::src::utils::allocation::GetArrayBufferPageAllocator;

impl WasmMemoryMapDescriptor {
    // `sys/mman.h defines `MAP_TYPE`, but `MAP_TYPE` also gets defined within V8.
    // Since we don't need `sys/mman.h`'s `MAP_TYPE`, we undefine it immediately
    // after the `#include`.

    pub unsafe fn ctor(this: *mut Self, fd: i32, size: usize, fd_ownership: WasmMemoryMapDescriptor_FdOwnership) {
        *(this as *mut Object_Wrappable) = Object_Wrappable::new();
        (*this).base.base.vptr = &raw const WasmMemoryMapDescriptor_VTABLE.0.0.slots as *const rt::Table;
        (*this).file_descriptor_ = fd;
        (*this).size_ = size;
        (*this).fd_ownership_ = fd_ownership;
        (*this).mapped_memory_ = Global::<WasmMemoryObject>::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase::<WasmMemoryObject>::Reset(&raw mut (*this).mapped_memory_.base);
        // TODO(crbug.com/339678654): Define a constant somewhere in the platform
        // instead of hardcoding -1 here.
        if (*this).fd_ownership_ == wasm_memory_map_descriptor_fd_ownership::kAnonymousFdOwnedByV8
            && (*this).file_descriptor_ != -1
        {
            close((*this).file_descriptor_);
        }
        Global::<WasmMemoryObject>::dtor(&raw mut (*this).mapped_memory_);
        Object_Wrappable::dtor(this as *mut Object_Wrappable);
    }

    /// Trace method for Oilpan garbage collection.
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {}

    /// Creates a wrapped JSObject encapsulating the WasmMemoryMapDescriptor C++
    /// object.
    pub unsafe fn NewFromFileDescriptor(
        isolate: *mut Isolate,
        mut fd: i32,
        mut size: usize,
        mut wrapper: Local<Object>,
        mut fd_ownership: WasmMemoryMapDescriptor_FdOwnership,
    ) -> Local<Object> {
        rt::check!((*v8_flags.p()).wasm_memory_control.to_bool(), V8_Fatal, c"v8_flags.wasm_memory_control");
        let cpp_descriptor = MakeGarbageCollected_a4fe(
            CppHeap::GetAllocationHandle(Isolate::GetCppHeap(isolate)),
            &raw mut fd,
            &raw mut size,
            &raw mut fd_ownership,
        );
        if wrapper.base.base.IsEmpty() {
            let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
            let templ =
                Utils::ToLocal_DirectHandle_ObjectTemplateInfo(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
                    ObjectTemplateInfo,
                >(
                    Context::wasm_memory_map_descriptor_template(
                        crate::src::execution::isolate::Isolate::native_context(i_isolate)
                            .internal_op_arrow_const_e867b()
                            .op_arrow() as *const Context,
                    ),
                    i_isolate,
                ));
            wrapper = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
                Local::<ObjectTemplate>::op_arrow(&raw const templ),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        Object::Wrap_Local_Object_ref::<28418>(isolate, &raw const wrapper, cpp_descriptor as *mut Object_Wrappable);
        wrapper
    }

    pub unsafe fn NewFromAnonymous(isolate: *mut Isolate, length: usize, wrapper: Local<Object>) -> MaybeLocal<Object> {
        rt::check!((*v8_flags.p()).wasm_memory_control.to_bool(), V8_Fatal, c"v8_flags.wasm_memory_control");
        let fd = memfd_create(c"wasm_memory_map_descriptor".as_ptr(), 1);
        if fd == -1 {
            return MaybeLocal::<Object>::new();
        }
        if ftruncate(fd, length as isize) == -1 {
            close(fd);
            return MaybeLocal::<Object>::new();
        }
        MaybeLocal::<Object>::v8_new_T_741_65e77(Self::NewFromFileDescriptor(
            isolate,
            fd,
            length,
            wrapper,
            wasm_memory_map_descriptor_fd_ownership::kAnonymousFdOwnedByV8,
        ))
    }

    /// Returns the number of bytes that got mapped into the WebAssembly.Memory, or
    /// 0 if an error occurred.
    pub unsafe fn Map(
        this: *mut Self,
        isolate: *mut Isolate,
        memory: DirectHandle<crate::src::wasm::wasm_objects::WasmMemoryObject>,
        offset: usize,
    ) -> usize {
        rt::check!((*v8_flags.p()).wasm_memory_control.to_bool(), V8_Fatal, c"v8_flags.wasm_memory_control");
        if !(*this).mapped_memory_.base.base.IsEmpty() {
            Isolate::ThrowError_i8_array_ref::<51, 51>(
                isolate,
                c"WasmMemoryMapDescriptor::Map called more than once".as_ptr() as *const [i8; 51],
            );
            return 0;
        }
        let mut backing_store = crate::src::wasm::wasm_objects::WasmMemoryObject::backing_store(
            memory.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&BackingStore::is_shared(
            CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
        )) {
            // TODO(ahaas): Handle concurrent calls to `MapDescriptor`. To prevent
            // concurrency issues, we disable `MapDescriptor` for shared wasm memories
            // so far.
            return 0;
        }
        if crate::src::wasm::wasm_objects::WasmMemoryObject::is_memory64(
            memory.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) {
            // TODO(339678654, ahaas): Handle memory64. It may already be possible, but
            // we need to test it.
            return 0;
        }
        let target = (BackingStore::buffer_start(CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store))
            as *mut u8)
            .add(offset);
        rt::local!(stat_for_size, stat);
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
                CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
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
        PersistentBase::<WasmMemoryObject>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).mapped_memory_.base,
            isolate,
            &Utils::ToLocal_DirectHandle_WasmMemoryObject(memory),
        );
        PersistentBase::<WasmMemoryObject>::SetWeak(&raw mut (*this).mapped_memory_.base);
        (*this).size_ = size;
        (*this).offset_ = offset;
        size
    }

    /// Returns `false` if an error occurred, otherwise `true`.
    pub unsafe fn Unmap(this: *mut Self, isolate: *mut Isolate) -> bool {
        rt::check!((*v8_flags.p()).wasm_memory_control.to_bool(), V8_Fatal, c"v8_flags.wasm_memory_control");
        if (*this).mapped_memory_.base.base.IsEmpty() {
            return false;
        }
        let memory = Utils::OpenDirectHandle_WasmMemoryObject_ptr(
            Local::<WasmMemoryObject>::op_deref(&PersistentBase::<WasmMemoryObject>::Get(
                &raw const (*this).mapped_memory_.base,
                isolate,
            )),
            false,
        );
        PersistentBase::<WasmMemoryObject>::Reset(&raw mut (*this).mapped_memory_.base);
        rt::check!(!memory.is_null(), V8_Fatal, c"!memory.is_null()");
        let mut backing_store = crate::src::wasm::wasm_objects::WasmMemoryObject::backing_store(
            memory.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        // The following checks already passed during `MapDescriptor`, and they should
        // still pass.
        rt::check!(
            !crate::src::wasm::wasm_objects::WasmMemoryObject::is_memory64(
                memory.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"!memory->is_memory64()"
        );
        rt::check!(
            !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&BackingStore::is_shared(
                CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store)
            )),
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
                CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
                memory_order_relaxed,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"size_ + offset_ <= backing_store->byte_length()");
        let target = (BackingStore::buffer_start(CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store))
            as *mut u8)
            .add((*this).offset_);
        let ret_val = mmap(target as *mut rt::c_void, (*this).size_, 1 | 2, 0x10 | 1 | 0x20, -1, 0);
        let _cmp = base_CmpNEImpl_T_T_425_a9825::<rt::c_void>(ret_val, usize::MAX as *mut rt::c_void);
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
    /// After mapping the file descriptor, we store the offset and size so that we
    /// can unmap the memory at the same position.
    pub offset_: usize,
    pub size_: usize,
    /// When the MemoryMapDescriptor was created from an anonymous file descriptor,
    /// we should close the file descriptor in the destructor.
    pub fd_ownership_: WasmMemoryMapDescriptor_FdOwnership,
    /// Weak reference to the mapped WasmMemoryObject.
    pub mapped_memory_: Global<WasmMemoryObject>,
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
                GarbageCollected::<Object_Wrappable>::op_delete(p0 as *mut rt::c_void);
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
    /// Accessors.
    #[inline]
    pub unsafe fn file_descriptor(this: *const Self) -> i32 { (*this).file_descriptor_ }
}
