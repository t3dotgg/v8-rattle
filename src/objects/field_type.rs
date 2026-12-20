// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/field-type.cc, src/objects/field-type.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_FieldType, DirectHandle_Map, DirectHandle_Object, direct_handle_FieldType};
use crate::src::objects::casting::{
    Cast_FieldType_Object_Tagged, Cast_HeapObject_Object_Tagged, Cast_Map_FieldType_DirectHandle,
    Cast_Map_FieldType_Tagged,
};
use crate::src::objects::heap_object::{HeapObject, IsMap};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_FieldType, Tagged_Map, Tagged_Object};

impl FieldType {
    // static
    pub unsafe fn None_() -> Tagged_FieldType { Tagged_FieldType::new(Smi::FromInt(2).base.ptr()) }

    // static
    pub unsafe fn Any() -> Tagged_FieldType { Tagged_FieldType::new(Smi::FromInt(1).base.ptr()) }

    // static
    pub unsafe fn None__Isolate_ptr(isolate: *mut Isolate) -> DirectHandle_FieldType {
        direct_handle_FieldType(Self::None_(), isolate)
    }

    // static
    pub unsafe fn Any_Isolate_ptr(isolate: *mut Isolate) -> DirectHandle_FieldType {
        direct_handle_FieldType(Self::Any(), isolate)
    }

    // static
    pub unsafe fn Class(map: Tagged_Map) -> Tagged_FieldType {
        Cast_FieldType_Object_Tagged(
            Tagged_Object::new_TaggedImpl_1_usize(map.base.base),
            SourceLocation::CurrentIfDebug(),
        )
    }

    // static
    pub unsafe fn Class_DirectHandle_Map(map: DirectHandle_Map, isolate: *mut Isolate) -> DirectHandle_FieldType {
        direct_handle_FieldType(Self::Class(map.op_deref()), isolate)
    }
}

// static
pub unsafe fn IsClass(obj: Tagged_FieldType) -> bool { IsMap(obj.base) }

impl FieldType {
    // static
    pub unsafe fn AsClass(type_: Tagged_FieldType) -> Tagged_Map {
        Cast_Map_FieldType_Tagged(type_, SourceLocation::CurrentIfDebug())
    }

    // static
    pub unsafe fn AsClass_DirectHandle_FieldType(type_: DirectHandle_FieldType) -> DirectHandle_Map {
        Cast_Map_FieldType_DirectHandle(type_, SourceLocation::CurrentIfDebug())
    }

    // static
    pub unsafe fn NowStable(type_: Tagged_FieldType) -> bool {
        !IsClass(type_) || Map::is_stable(Self::AsClass(type_).op_arrow())
    }

    // static
    pub unsafe fn NowIs(type_: Tagged_FieldType, other: Tagged_FieldType) -> bool {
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
        type_.base.base.op_eq_1_usize(other.base.base)
    }

    // static
    pub unsafe fn Equals(type_: Tagged_FieldType, other: Tagged_FieldType) -> bool {
        if IsAny(type_) && IsAny(other) {
            return true;
        }
        if IsNone(type_) && IsNone(other) {
            return true;
        }
        if IsClass(type_) && IsClass(other) {
            return type_.base.base.op_eq_1_usize(other.base.base);
        }
        false
    }

    // static
    pub unsafe fn NowIs_DirectHandle_FieldType(type_: Tagged_FieldType, other: DirectHandle_FieldType) -> bool {
        Self::NowIs(type_, other.op_deref())
    }

    // static
    pub unsafe fn PrintTo(type_: Tagged_FieldType, os: *mut ostream) {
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
    pub unsafe fn NowContains(type_: Tagged_FieldType, value: Tagged_Object) -> bool {
        if type_.base.base.op_eq_1_usize(Self::Any().base.base) {
            return true;
        }
        if type_.base.base.op_eq_1_usize(Self::None_().base.base) {
            return false;
        }
        if !IsHeapObject(value) {
            return false;
        }
        HeapObject::map(Cast_HeapObject_Object_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow())
            .base
            .base
            .op_eq_1_usize(Cast_Map_FieldType_Tagged(type_, SourceLocation::CurrentIfDebug()).base.base)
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
    pub unsafe fn NowContains_DirectHandle_Object(type_: Tagged_FieldType, value: DirectHandle_Object) -> bool {
        Self::NowContains(type_, value.op_deref())
    }
}

#[inline]
pub unsafe fn IsNone(obj: Tagged_FieldType) -> bool { obj.base.base.op_eq_1_usize(FieldType::None_().base.base) }

#[inline]
pub unsafe fn IsAny(obj: Tagged_FieldType) -> bool { obj.base.base.op_eq_1_usize(FieldType::Any().base.base) }
