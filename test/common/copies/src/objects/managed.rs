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
use crate::src::wasm::c_api::{FuncData, ManagedData};
use rt::offset_of;

// Include the non-inl header before the rest of the headers.

/// Called by either isolate shutdown or the {ManagedObjectFinalizer} in order
/// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn Destructor_FuncData(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<FuncData, *mut FuncData>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<FuncData, *mut FuncData>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_ManagedData(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<ManagedData, *mut ManagedData>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<ManagedData, *mut ManagedData>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

impl CppGCManaged<FuncData> {
    pub unsafe fn Create_shared_ptr_FuncData(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<FuncData, *mut FuncData>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<FuncData>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<FuncData, *mut FuncData>>())
                as *mut shared_ptr<FuncData, *mut FuncData>,
            shared_ptr::<FuncData, *mut FuncData>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<FuncData>(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_FuncData_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_FuncData),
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
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<FuncData>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<FuncData>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<ManagedData> {
    pub unsafe fn Create_shared_ptr_ManagedData(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<ManagedData, *mut ManagedData>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<ManagedData>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<ManagedData, *mut ManagedData>>())
                as *mut shared_ptr<ManagedData, *mut ManagedData>,
            shared_ptr::<ManagedData, *mut ManagedData>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<ManagedData>(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_ManagedData_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_ManagedData),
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
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<ManagedData>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<ManagedData>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl TypeIdForManaged<FuncData> {
    pub const internal_value_1803a: ManagedTypeId = FuncData::kTypeID;
}

pub static TypeIdForManaged_FuncData_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<FuncData>::internal_value_1803a);

impl TypeIdForManaged<ManagedData> {
    pub const internal_value_f42bd: ManagedTypeId = ManagedData::kTypeID;
}

pub static TypeIdForManaged_ManagedData_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<ManagedData>::internal_value_f42bd);
