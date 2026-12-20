// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.h
// What libv8.so has in another form than src/wasm/copies/src/objects/managed.rs, or alone.

use super::*;
use crate::src::objects::managed::destructor_localized_number_formatter;

pub unsafe extern "C" fn destructor_c_func_data(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<FuncData>(p0)
}

pub unsafe extern "C" fn destructor_c_managed_data(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<ManagedData>(p0)
}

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
            Some(destructor_c_func_data),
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
            Some(destructor_c_managed_data),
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
