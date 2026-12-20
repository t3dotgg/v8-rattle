// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/cpp-heap-object-wrapper-inl.h, src/objects/cpp-heap-object-wrapper.h

use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::include::v8_source_location::SourceLocation;
use crate::src::copies::include::v8_internal::CppHeapPointerTagRange;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{Cast_6cdc, Cast_CppGCManagedBase_3d38, Cast_ExternalString_d26d, Cast_JSObject_8523};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::heap_object::{
    HeapObject, IsCppGCManagedBase_Tagged_HeapObject, IsCppHeapExternalObject_Tagged_HeapObject,
    IsExternalString_Tagged_HeapObject,
};
use crate::src::objects::js_objects::JSAPIObjectWithEmbedderSlots;
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::string::ExternalString;
use crate::src::objects::tagged::{
    Tagged_CppGCManagedBase, Tagged_CppHeapExternalObject, Tagged_ExternalString, Tagged_JSObject, Tagged_ea67,
};
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use std::mem::offset_of;

impl CppHeapObjectWrapper {
    // static
    #[inline(always)]
    pub unsafe fn From(object: Tagged_ea67) -> Self {
        if IsCppHeapExternalObject_Tagged_HeapObject(object.base) {
            return Self::new_Tagged_CppHeapExternalObject(Cast_6cdc(object, SourceLocation::CurrentIfDebug()));
        }
        if IsCppGCManagedBase_Tagged_HeapObject(object.base) {
            return Self::new_Tagged_CppGCManagedBase(Cast_CppGCManagedBase_3d38(
                object,
                SourceLocation::CurrentIfDebug(),
            ));
        }
        if IsExternalString_Tagged_HeapObject(object.base) {
            return Self::new_Tagged_ExternalString(Cast_ExternalString_d26d(object, SourceLocation::CurrentIfDebug()));
        }
        Self::new(Cast_JSObject_8523(object, SourceLocation::CurrentIfDebug()))
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_CppHeapExternalObject(object: Tagged_CppHeapExternalObject) -> Self {
        Self {
            object_: Tagged_ea67::new_CppHeapExternalObject(object),
            offset_: offset_of!(CppHeapExternalObject, cpp_heap_wrappable_) as i32,
        }
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_CppGCManagedBase(object: Tagged_CppGCManagedBase) -> Self {
        Self {
            object_: Tagged_ea67::new_CppGCManagedBase(object),
            offset_: offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
        }
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_ExternalString(object: Tagged_ExternalString) -> Self {
        Self {
            object_: Tagged_ea67::new_ExternalString(object),
            offset_: offset_of!(ExternalString, base.resource_) as i32,
        }
    }

    #[inline(always)]
    pub unsafe fn new(object: Tagged_JSObject) -> Self {
        Self {
            object_: Tagged_ea67::new_JSObject(object),
            offset_: offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable_) as i32,
        }
    }

    #[inline(always)]
    pub unsafe fn InitializeCppHeapWrapper(this: *mut Self) {
        HeapObject::SetupLazilyInitializedCppHeapPointerField(
            (*this).object_.base.op_arrow(),
            (*this).offset_ as usize,
        );
    }

    #[inline(always)]
    pub unsafe fn GetCppHeapWrappable(
        self,
        isolate: IsolateForPointerCompression,
        tag_range: CppHeapPointerTagRange,
    ) -> *mut rt::c_void {
        HeapObject::ReadCppHeapPointerField(self.object_.base.op_arrow(), self.offset_ as usize, isolate, tag_range)
            as *mut rt::c_void
    }

    #[inline(always)]
    pub unsafe fn SetCppHeapWrappable(
        this: *mut Self,
        isolate: IsolateForPointerCompression,
        instance: *mut rt::c_void,
        tag: CppHeapPointerTag,
    ) {
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            (*this).object_.base.op_arrow(),
            (*this).offset_ as usize,
            isolate,
            instance as usize,
            tag,
        );
        WriteBarrier::ForCppHeapPointer(
            (*this).object_,
            HeapObject::RawCppHeapPointerField((*this).object_.base.op_arrow(), (*this).offset_),
            instance,
        );
    }
}

// Helper union that doesn't actually exist as type. Used to get and set the cpp
// heap pointer for objects that are associated with one. Use by value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapObjectWrapper {
    pub object_: Tagged_ea67,
    pub offset_: i32,
}
