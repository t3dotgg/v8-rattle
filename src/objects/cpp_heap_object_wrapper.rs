// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/cpp-heap-object-wrapper-inl.h, src/objects/cpp-heap-object-wrapper.h

use crate::include::v8_internal::TagRange;
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::include::v8_source_location::SourceLocation;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_31341;
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::heap_object::{
    HeapObject, IsCppGCManagedBase_Tagged_HeapObject, IsCppHeapExternalObject_Tagged_HeapObject,
    IsExternalString_Tagged_HeapObject,
};
use crate::src::objects::js_objects::{JSAPIObjectWithEmbedderSlots, JSObject};
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::string::ExternalString;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::union::Union_JSObject_bc8a;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use rt::offset_of;

impl CppHeapObjectWrapper {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn From(object: internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>) -> Self {
        if IsCppHeapExternalObject_Tagged_HeapObject(object.base) {
            return Self::new_Tagged_CppHeapExternalObject(internal_Cast_T_SourceLocation_520_31341::<
                Union_JSObject_bc8a,
                CppHeapExternalObject,
            >(object, SourceLocation::CurrentIfDebug()));
        }
        if IsCppGCManagedBase_Tagged_HeapObject(object.base) {
            return Self::new_Tagged_CppGCManagedBase(internal_Cast_T_SourceLocation_520_31341::<
                Union_JSObject_bc8a,
                CppGCManagedBase,
            >(object, SourceLocation::CurrentIfDebug()));
        }
        if IsExternalString_Tagged_HeapObject(object.base) {
            return Self::new_Tagged_ExternalString(internal_Cast_T_SourceLocation_520_31341::<
                Union_JSObject_bc8a,
                ExternalString,
            >(object, SourceLocation::CurrentIfDebug()));
        }
        Self::new(internal_Cast_T_SourceLocation_520_31341::<Union_JSObject_bc8a, JSObject>(
            object,
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_CppHeapExternalObject(
        object: internal_Tagged_c3d49<CppHeapExternalObject, Tagged_HeapObject>,
    ) -> Self {
        Self {
            object_: internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<
                CppHeapExternalObject,
            >(object),
            offset_: offset_of!(CppHeapExternalObject, cpp_heap_wrappable_) as i32,
        }
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_CppGCManagedBase(
        object: internal_Tagged_c3d49<CppGCManagedBase, Tagged_HeapObject>,
    ) -> Self {
        Self {
            object_: internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<
                CppGCManagedBase,
            >(object),
            offset_: offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
        }
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_ExternalString(object: internal_Tagged_c3d49<ExternalString, Tagged_HeapObject>) -> Self {
        Self {
            object_: internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<
                ExternalString,
            >(object),
            offset_: offset_of!(ExternalString, base.resource_) as i32,
        }
    }

    #[inline(always)]
    pub unsafe fn new(object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>) -> Self {
        Self {
            object_: internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<
                JSObject,
            >(object),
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
        tag_range: TagRange,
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

/// Helper union that doesn't actually exist as type. Used to get and set the cpp
/// heap pointer for objects that are associated with one. Use by value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapObjectWrapper {
    pub object_: internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
    pub offset_: i32,
}
