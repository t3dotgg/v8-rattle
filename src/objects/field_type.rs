// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/field-type.cc, src/objects/field-type.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, direct_handle_FieldType};
use crate::src::objects::casting::{
    Cast_FieldType_Object_Tagged, Cast_HeapObject_Object_Tagged, Cast_Map_FieldType_Tagged,
    internal_Cast_T_SourceLocation_520_cef79,
};
use crate::src::objects::heap_object::{HeapObject, IsMap};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};

impl FieldType {
    // static
    pub unsafe fn None_() -> internal_Tagged_c3d49<Self, Tagged_Object> {
        internal_Tagged_c3d49::<Self, Tagged_Object>::internal_new_usize_4fbfc(Smi::FromInt(2).base.ptr())
    }

    // static
    pub unsafe fn Any() -> internal_Tagged_c3d49<Self, Tagged_Object> {
        internal_Tagged_c3d49::<Self, Tagged_Object>::internal_new_usize_4fbfc(Smi::FromInt(1).base.ptr())
    }

    // static
    pub unsafe fn None__Isolate_ptr(isolate: *mut Isolate) -> DirectHandle<Self> {
        direct_handle_FieldType(Self::None_(), isolate)
    }

    // static
    pub unsafe fn Any_Isolate_ptr(isolate: *mut Isolate) -> DirectHandle<Self> {
        direct_handle_FieldType(Self::Any(), isolate)
    }

    // static
    pub unsafe fn Class(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<Self, Tagged_Object> {
        Cast_FieldType_Object_Tagged(
            Tagged_Object::new_TaggedImpl_1_usize(map.base.base),
            SourceLocation::CurrentIfDebug(),
        )
    }

    // static
    pub unsafe fn Class_DirectHandle_Map(map: DirectHandle<Map>, isolate: *mut Isolate) -> DirectHandle<Self> {
        direct_handle_FieldType(Self::Class(map.internal_op_deref_const_6bcd5()), isolate)
    }
}

// static
pub unsafe fn IsClass(obj: internal_Tagged_c3d49<FieldType, Tagged_Object>) -> bool { IsMap(obj.base) }

impl FieldType {
    // static
    pub unsafe fn AsClass(
        type_: internal_Tagged_c3d49<Self, Tagged_Object>,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        Cast_Map_FieldType_Tagged(type_, SourceLocation::CurrentIfDebug())
    }

    // static
    pub unsafe fn AsClass_DirectHandle_FieldType(type_: DirectHandle<Self>) -> DirectHandle<Map> {
        internal_Cast_T_SourceLocation_520_cef79::<Self, Map>(type_, SourceLocation::CurrentIfDebug())
    }

    // static
    pub unsafe fn NowStable(type_: internal_Tagged_c3d49<Self, Tagged_Object>) -> bool {
        !IsClass(type_) || Map::is_stable(Self::AsClass(type_).op_arrow())
    }

    // static
    pub unsafe fn NowIs(
        type_: internal_Tagged_c3d49<Self, Tagged_Object>,
        other: internal_Tagged_c3d49<Self, Tagged_Object>,
    ) -> bool {
        if IsAny(other) {
            return true;
        }
        if IsNone(type_) {
            return true;
        }
        if IsNone(other) {
            return false;
        }
        if IsAny(type_) {
            return false;
        }
        type_.base.base.op_eq::<1>(other.base.base)
    }

    // static
    pub unsafe fn Equals(
        type_: internal_Tagged_c3d49<Self, Tagged_Object>,
        other: internal_Tagged_c3d49<Self, Tagged_Object>,
    ) -> bool {
        if IsAny(type_) && IsAny(other) {
            return true;
        }
        if IsNone(type_) && IsNone(other) {
            return true;
        }
        if IsClass(type_) && IsClass(other) {
            return type_.base.base.op_eq::<1>(other.base.base);
        }
        false
    }

    // static
    pub unsafe fn NowIs_DirectHandle_FieldType(
        type_: internal_Tagged_c3d49<Self, Tagged_Object>,
        other: DirectHandle<Self>,
    ) -> bool {
        Self::NowIs(type_, other.internal_op_deref_const_1055b())
    }

    // static
    pub unsafe fn PrintTo(type_: internal_Tagged_c3d49<Self, Tagged_Object>, os: *mut ostream) {
        if IsAny(type_) {
            op_shl_char_traits_i8_i8_ptr(os, c"Any".as_ptr());
        } else if IsNone(type_) {
            op_shl_char_traits_i8_i8_ptr(os, c"None".as_ptr());
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_void_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"Class(".as_ptr()),
                    Self::AsClass(type_).base.base.ptr() as *mut rt::c_void,
                ),
                c")".as_ptr(),
            );
        }
    }

    // static
    pub unsafe fn NowContains(type_: internal_Tagged_c3d49<Self, Tagged_Object>, value: Tagged_Object) -> bool {
        if type_.base.base.op_eq::<1>(Self::Any().base.base) {
            return true;
        }
        if type_.base.base.op_eq::<1>(Self::None_().base.base) {
            return false;
        }
        if !IsHeapObject(value) {
            return false;
        }
        HeapObject::map(Cast_HeapObject_Object_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow())
            .base
            .base
            .op_eq::<1>(Cast_Map_FieldType_Tagged(type_, SourceLocation::CurrentIfDebug()).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldType {
    pub _empty: u8,
}

impl FieldType {
    // If the GC can clear field types we must ensure that every store updates
    // field types.
    pub const kFieldTypesCanBeClearedOnGC: bool = true;

    #[inline]
    pub unsafe fn NowContains_DirectHandle_Object(
        type_: internal_Tagged_c3d49<Self, Tagged_Object>,
        value: DirectHandle<Object>,
    ) -> bool {
        Self::NowContains(type_, value.internal_op_deref_const_1a7e3())
    }
}

#[inline]
pub unsafe fn IsNone(obj: internal_Tagged_c3d49<FieldType, Tagged_Object>) -> bool {
    obj.base.base.op_eq::<1>(FieldType::None_().base.base)
}

#[inline]
pub unsafe fn IsAny(obj: internal_Tagged_c3d49<FieldType, Tagged_Object>) -> bool {
    obj.base.base.op_eq::<1>(FieldType::Any().base.base)
}
