// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.h

use crate::include::v8_isolate;
use crate::include::cppgc::allocation::make_garbage_collected_shared_ptr;
use crate::include::v8_internal::ManagedTypeId;
use crate::lib::memory::shared_ptr;
use crate::src::common::globals::AllocationType;
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
use crate::src::d8::d8::{ModuleEmbedderData, Worker};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle_2, handle};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::cast;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, TypeIdForManaged, destructor};
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::sandbox::cppheap_pointer_tag::CPP_GC_MANAGED_TAG;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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

pub unsafe fn destructor_plain_module_embedder_data(p0: *mut rt::c_void) {
    destructor::<ModuleEmbedderData>(Ptr::new(p0))
}

pub unsafe fn destructor_plain_async_hooks_wrap(p0: *mut rt::c_void) { destructor::<AsyncHooksWrap>(Ptr::new(p0)) }

pub unsafe fn destructor_plain_worker(p0: *mut rt::c_void) { destructor::<Worker>(Ptr::new(p0)) }

impl CppGCManaged<ModuleEmbedderData> {
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<ModuleEmbedderData>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<ModuleEmbedderData>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<ModuleEmbedderData>>()).cast::<shared_ptr<ModuleEmbedderData>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<v8_isolate::Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_MODULE_EMBEDDER_DATA_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_module_embedder_data),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<ModuleEmbedderData>, CppGCManagedBase, _, Tagged<CppGCManaged<ModuleEmbedderData>>>(
                raw,
            ),
            isolate,
        )
    }
}

impl CppGCManaged<AsyncHooksWrap> {
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<AsyncHooksWrap>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<AsyncHooksWrap>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<AsyncHooksWrap>>()).cast::<shared_ptr<AsyncHooksWrap>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<v8_isolate::Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_ASYNC_HOOKS_WRAP_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_async_hooks_wrap),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<AsyncHooksWrap>, CppGCManagedBase, _, Tagged<CppGCManaged<AsyncHooksWrap>>>(raw),
            isolate,
        )
    }
}

impl CppGCManaged<Worker> {
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<Worker>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<Worker>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<Worker>>()).cast::<shared_ptr<Worker>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<v8_isolate::Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_WORKER_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_worker),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(cast::<CppGCManaged<Worker>, CppGCManagedBase, _, Tagged<CppGCManaged<Worker>>>(raw), isolate)
    }
}
