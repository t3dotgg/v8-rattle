// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/cpp-heap-object-wrapper-inl.h, src/objects/cpp-heap-object-wrapper.h

use crate::include::v8_internal::TagRange;
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::cast;
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::heap_object::{
    HeapObject, is_cpp_gc_managed_base_heap_object, is_cpp_heap_external_object_heap_object,
    is_external_string_heap_object,
};
use crate::src::objects::js_objects::{JSAPIObjectWithEmbedderSlots, JSObject, JSSpecialObject};
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::string::ExternalString;
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::objects::union::UnionCppHeapExternalObject;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use rt::offset_of;

/// Helper union that doesn't actually exist as type. Used to get and set the cpp
/// heap pointer for objects that are associated with one. Use by value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapObjectWrapper {
    pub object: TaggedUnion<UnionCppHeapExternalObject>,
    pub offset: i32,
}
const _: () = assert!(
    offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable) == offset_of!(JSSpecialObject, cpp_heap_wrappable)
);

impl CppHeapObjectWrapper {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn from(object: TaggedUnion<UnionCppHeapExternalObject>) -> Self {
        if is_cpp_heap_external_object_heap_object(object.base) {
            return Self::new(cast::<
                TaggedUnion<UnionCppHeapExternalObject>,
                Tagged<CppHeapExternalObject>,
                CppHeapExternalObject,
                UnionCppHeapExternalObject,
            >(object));
        }
        if is_cpp_gc_managed_base_heap_object(object.base) {
            return Self::from_cpp_gc_managed_base(cast::<
                TaggedUnion<UnionCppHeapExternalObject>,
                Tagged<CppGCManagedBase>,
                CppGCManagedBase,
                UnionCppHeapExternalObject,
            >(object));
        }
        if is_external_string_heap_object(object.base) {
            return Self::from_external_string(cast::<
                TaggedUnion<UnionCppHeapExternalObject>,
                Tagged<ExternalString>,
                ExternalString,
                UnionCppHeapExternalObject,
            >(object));
        }
        Self::from_js_object(cast::<
            TaggedUnion<UnionCppHeapExternalObject>,
            Tagged<JSObject>,
            JSObject,
            UnionCppHeapExternalObject,
        >(object))
    }

    #[inline(always)]
    pub unsafe fn new(object: Tagged<CppHeapExternalObject>) -> Self {
        Self {
            object: <TaggedUnion<UnionCppHeapExternalObject>>::from_tagged::<CppHeapExternalObject>(object),
            offset: offset_of!(CppHeapExternalObject, cpp_heap_wrappable) as i32,
        }
    }

    #[inline(always)]
    pub unsafe fn from_cpp_gc_managed_base(object: Tagged<CppGCManagedBase>) -> Self {
        Self {
            object: <TaggedUnion<UnionCppHeapExternalObject>>::from_tagged::<CppGCManagedBase>(object),
            offset: offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
        }
    }

    #[inline(always)]
    pub unsafe fn from_external_string(object: Tagged<ExternalString>) -> Self {
        Self {
            object: <TaggedUnion<UnionCppHeapExternalObject>>::from_tagged::<ExternalString>(object),
            offset: offset_of!(ExternalString, base.resource) as i32,
        }
    }

    #[inline(always)]
    pub unsafe fn from_js_object(object: Tagged<JSObject>) -> Self {
        Self {
            object: <TaggedUnion<UnionCppHeapExternalObject>>::from_tagged::<JSObject>(object),
            offset: offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable) as i32,
        }
    }

    #[inline(always)]
    pub unsafe fn initialize_cpp_heap_wrapper(this: *mut Self) {
        HeapObject::setup_lazily_initialized_cpp_heap_pointer_field(
            (*this).object.base.arrow(),
            (*this).offset as usize,
        );
    }

    #[inline(always)]
    pub unsafe fn get_cpp_heap_wrappable(
        self,
        isolate: IsolateForPointerCompression,
        tag_range: TagRange,
    ) -> *mut rt::c_void {
        HeapObject::read_cpp_heap_pointer_field_with_tag_range(
            self.object.base.arrow(),
            self.offset as usize,
            isolate,
            tag_range,
        ) as *mut rt::c_void
    }

    #[inline(always)]
    pub unsafe fn set_cpp_heap_wrappable(
        this: *mut Self,
        isolate: IsolateForPointerCompression,
        instance: *mut rt::c_void,
        tag: CppHeapPointerTag,
    ) {
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            (*this).object.base.arrow(),
            (*this).offset as usize,
            isolate,
            instance as usize,
            tag,
        );
        WriteBarrier::for_cpp_heap_pointer(
            (*this).object,
            HeapObject::raw_cpp_heap_pointer_field((*this).object.base.arrow(), (*this).offset),
            instance,
        );
    }
}
