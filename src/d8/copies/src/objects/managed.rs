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
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
use crate::src::d8::d8::{ModuleEmbedderData, Worker};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, TypeIdForManaged};
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::objects::union::UnionCppHeapExternalObject;
use crate::src::sandbox::cppheap_pointer_tag::CPP_GC_MANAGED_TAG;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use rt::offset_of;

impl TypeIdForManaged<ModuleEmbedderData> {
    pub const VALUE: ManagedTypeId = ModuleEmbedderData::TYPE_ID;
}

pub static VALUE_MODULE_EMBEDDER_DATA_STATIC: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<ModuleEmbedderData>::VALUE);

impl TypeIdForManaged<AsyncHooksWrap> {
    pub const VALUE: ManagedTypeId = AsyncHooksWrap::TYPE_ID;
}

pub static VALUE_ASYNC_HOOKS_WRAP_STATIC: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<AsyncHooksWrap>::VALUE);

impl TypeIdForManaged<Worker> {
    pub const VALUE: ManagedTypeId = Worker::TYPE_ID;
}

pub static VALUE_WORKER_STATIC: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManaged::<Worker>::VALUE);

// Include the non-inl header before the rest of the headers.

/// Called by either isolate shutdown or the {managed_object_finalizer} in order
/// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn destructor_module_embedder_data(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<ModuleEmbedderData>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<ModuleEmbedderData>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn destructor_async_hooks_wrap(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<AsyncHooksWrap>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<AsyncHooksWrap>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn destructor_worker(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<Worker>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<Worker>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

impl CppGCManaged<ModuleEmbedderData> {
    pub unsafe fn create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<ModuleEmbedderData>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<ModuleEmbedderData>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<ModuleEmbedderData>>()) as *mut shared_ptr<ModuleEmbedderData>,
            <shared_ptr<ModuleEmbedderData>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<ModuleEmbedderData>(
            CppHeap::get_allocation_handle(v8_isolate::Isolate::get_cpp_heap(isolate as *const v8_isolate::Isolate)),
            VALUE_MODULE_EMBEDDER_DATA_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_module_embedder_data),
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
            <TaggedUnion<UnionCppHeapExternalObject>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<ModuleEmbedderData>>, CppGCManaged<ModuleEmbedderData>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<ModuleEmbedderData>>,
                CppGCManaged<ModuleEmbedderData>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

impl CppGCManaged<AsyncHooksWrap> {
    pub unsafe fn create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<AsyncHooksWrap>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<AsyncHooksWrap>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<AsyncHooksWrap>>()) as *mut shared_ptr<AsyncHooksWrap>,
            <shared_ptr<AsyncHooksWrap>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<AsyncHooksWrap>(
            CppHeap::get_allocation_handle(v8_isolate::Isolate::get_cpp_heap(isolate as *const v8_isolate::Isolate)),
            VALUE_ASYNC_HOOKS_WRAP_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_async_hooks_wrap),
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
            <TaggedUnion<UnionCppHeapExternalObject>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<AsyncHooksWrap>>, CppGCManaged<AsyncHooksWrap>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<AsyncHooksWrap>>,
                CppGCManaged<AsyncHooksWrap>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

impl CppGCManaged<Worker> {
    pub unsafe fn create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<Worker>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<Worker>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<Worker>>()) as *mut shared_ptr<Worker>,
            <shared_ptr<Worker>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<Worker>(
            CppHeap::get_allocation_handle(v8_isolate::Isolate::get_cpp_heap(isolate as *const v8_isolate::Isolate)),
            VALUE_WORKER_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_worker),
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
            <TaggedUnion<UnionCppHeapExternalObject>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<Worker>>, CppGCManaged<Worker>>(
            cast::<Tagged<CppGCManagedBase>, Tagged<CppGCManaged<Worker>>, CppGCManaged<Worker>, CppGCManagedBase>(raw),
            isolate,
        )
    }
}
