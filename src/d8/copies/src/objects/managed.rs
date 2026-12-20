// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.h

use crate::include::cppgc::allocation::MakeGarbageCollected_ManagedTypeId_ref;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::src::common::globals::AllocationType;
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
use crate::src::d8::d8::{ModuleEmbedderData, Worker};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d1ea1;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, TypeIdForManaged};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_351e1};
use crate::src::objects::union::Union_JSObject_bc8a;
use crate::src::sandbox::cppheap_pointer_tag::kCppGCManagedTag;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use rt::offset_of;

// Include the non-inl header before the rest of the headers.

/// Called by either isolate shutdown or the {ManagedObjectFinalizer} in order
/// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn Destructor_ModuleEmbedderData(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<ModuleEmbedderData, *mut ModuleEmbedderData>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<ModuleEmbedderData, *mut ModuleEmbedderData>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_AsyncHooksWrap(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<AsyncHooksWrap, *mut AsyncHooksWrap>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<AsyncHooksWrap, *mut AsyncHooksWrap>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_Worker(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<Worker, *mut Worker>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<Worker, *mut Worker>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

impl CppGCManaged<ModuleEmbedderData> {
    pub unsafe fn Create_shared_ptr_ModuleEmbedderData(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<ModuleEmbedderData, *mut ModuleEmbedderData>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<ModuleEmbedderData>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<ModuleEmbedderData, *mut ModuleEmbedderData>>())
                as *mut shared_ptr<ModuleEmbedderData, *mut ModuleEmbedderData>,
            shared_ptr::<ModuleEmbedderData, *mut ModuleEmbedderData>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<ModuleEmbedderData>(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_ModuleEmbedderData_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_ModuleEmbedderData),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<ModuleEmbedderData>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<ModuleEmbedderData>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<AsyncHooksWrap> {
    pub unsafe fn Create_shared_ptr_AsyncHooksWrap(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<AsyncHooksWrap, *mut AsyncHooksWrap>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<AsyncHooksWrap>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<AsyncHooksWrap, *mut AsyncHooksWrap>>())
                as *mut shared_ptr<AsyncHooksWrap, *mut AsyncHooksWrap>,
            shared_ptr::<AsyncHooksWrap, *mut AsyncHooksWrap>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<AsyncHooksWrap>(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_AsyncHooksWrap_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_AsyncHooksWrap),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<AsyncHooksWrap>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<AsyncHooksWrap>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<Worker> {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<Worker, *mut Worker>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<Worker>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<Worker, *mut Worker>>()) as *mut shared_ptr<Worker, *mut Worker>,
            shared_ptr::<Worker, *mut Worker>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<Worker>(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_Worker_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_Worker),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<Worker>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<Worker>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl TypeIdForManaged<ModuleEmbedderData> {
    pub const internal_value_3731c: ManagedTypeId = ModuleEmbedderData::kTypeID;
}

pub static TypeIdForManaged_ModuleEmbedderData_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<ModuleEmbedderData>::internal_value_3731c);

impl TypeIdForManaged<AsyncHooksWrap> {
    pub const internal_value_4023e: ManagedTypeId = AsyncHooksWrap::kTypeID;
}

pub static TypeIdForManaged_AsyncHooksWrap_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<AsyncHooksWrap>::internal_value_4023e);

impl TypeIdForManaged<Worker> {
    pub const internal_value_cb733: ManagedTypeId = Worker::kTypeID;
}

pub static TypeIdForManaged_Worker_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<Worker>::internal_value_cb733);
