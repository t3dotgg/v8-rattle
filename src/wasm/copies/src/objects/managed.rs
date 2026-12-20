// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.h

use crate::include::v8_isolate;
use crate::include::cppgc::allocation::make_garbage_collected_fn;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_internal::ManagedTypeId;
use crate::lib::memory::shared_ptr;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, TypeIdForManaged};
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::objects::union::UnionCppGCManagedBase;
use crate::src::sandbox::cppheap_pointer_tag::CPP_GC_MANAGED_TAG;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::wasm::c_api::{FuncData, ManagedData};
use rt::offset_of;

impl TypeIdForManaged<FuncData> {
    pub const VALUE: ManagedTypeId = FuncData::TYPE_ID;
}

pub static VALUE_FUNC_DATA_STATIC: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManaged::<FuncData>::VALUE);

impl TypeIdForManaged<ManagedData> {
    pub const VALUE: ManagedTypeId = ManagedData::TYPE_ID;
}

pub static VALUE_MANAGED_DATA_STATIC: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManaged::<ManagedData>::VALUE);

// Include the non-inl header before the rest of the headers.

#[cfg(not(feature = "libv8.so"))]
/// Called by either isolate shutdown or the {managed_object_finalizer} in order
/// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn destructor_func_data(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<FuncData>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<FuncData>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_managed_data(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<ManagedData>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<ManagedData>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<FuncData> {
    pub unsafe fn create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<FuncData>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<FuncData>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<FuncData>>()) as *mut shared_ptr<FuncData>,
            <shared_ptr<FuncData>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<FuncData>(
            CppHeap::get_allocation_handle(v8_isolate::Isolate::get_cpp_heap(isolate as *const v8_isolate::Isolate)),
            VALUE_FUNC_DATA_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_func_data),
            &mut (isolate as *mut v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<FuncData>>, CppGCManaged<FuncData>>(
            cast::<Tagged<CppGCManagedBase>, Tagged<CppGCManaged<FuncData>>, CppGCManaged<FuncData>, CppGCManagedBase>(
                raw,
            ),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<ManagedData> {
    pub unsafe fn create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<ManagedData>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<ManagedData>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<ManagedData>>()) as *mut shared_ptr<ManagedData>,
            <shared_ptr<ManagedData>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<ManagedData>(
            CppHeap::get_allocation_handle(v8_isolate::Isolate::get_cpp_heap(isolate as *const v8_isolate::Isolate)),
            VALUE_MANAGED_DATA_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_managed_data),
            &mut (isolate as *mut v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<ManagedData>>, CppGCManaged<ManagedData>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<ManagedData>>,
                CppGCManaged<ManagedData>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../../embed/src/wasm/copies/src/objects/managed.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
