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
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle_2, handle};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::cast;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, TypeIdForManaged, destructor};
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::sandbox::cppheap_pointer_tag::CPP_GC_MANAGED_TAG;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::wasm::c_api::{FuncData, ManagedData};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl TypeIdForManaged<FuncData> {
    pub const VALUE: ManagedTypeId = FuncData::TYPE_ID;
}

pub static VALUE_FUNC_DATA_STATIC: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManaged::<FuncData>::VALUE);

impl TypeIdForManaged<ManagedData> {
    pub const VALUE: ManagedTypeId = ManagedData::TYPE_ID;
}

pub static VALUE_MANAGED_DATA_STATIC: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManaged::<ManagedData>::VALUE);

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_func_data(p0: *mut rt::c_void) { destructor::<FuncData>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_managed_data(p0: *mut rt::c_void) { destructor::<ManagedData>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<FuncData> {
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<FuncData>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<FuncData>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<FuncData>>()).cast::<shared_ptr<FuncData>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<v8_isolate::Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_FUNC_DATA_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_func_data),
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
        handle(cast::<CppGCManaged<FuncData>, CppGCManagedBase, _, Tagged<CppGCManaged<FuncData>>>(raw), isolate)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<ManagedData> {
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<ManagedData>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<ManagedData>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<ManagedData>>()).cast::<shared_ptr<ManagedData>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<v8_isolate::Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_MANAGED_DATA_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_managed_data),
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
        handle(cast::<CppGCManaged<ManagedData>, CppGCManagedBase, _, Tagged<CppGCManaged<ManagedData>>>(raw), isolate)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../../embed/src/wasm/copies/src/objects/managed.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
