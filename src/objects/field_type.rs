// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/field-type.cc, src/objects/field-type.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_map};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldType {
    pub _empty: u8,
}

impl FieldType {
    /// If the GC can clear field types we must ensure that every store updates
    /// field types.
    pub const FIELD_TYPES_CAN_BE_CLEARED_ON_GC: bool = true;

    #[inline]
    pub unsafe fn now_contains(type_: Tagged<Self, TaggedObject>, value: DirectHandle<Object, Handle<Object>>) -> bool {
        Self::now_contains_tagged(type_, value.deref_object())
    }
}

#[inline]
pub unsafe fn is_none(obj: Tagged<FieldType, TaggedObject>) -> bool { obj.base.eq(FieldType::none().base.base) }

#[inline]
pub unsafe fn is_any(obj: Tagged<FieldType, TaggedObject>) -> bool { obj.base.eq(FieldType::any().base.base) }

impl FieldType {
    pub unsafe fn none() -> Tagged<Self, TaggedObject> { Tagged::with_ptr(Smi::from_int(2).ptr()) }

    pub unsafe fn any() -> Tagged<Self, TaggedObject> { Tagged::with_ptr(Smi::from_int(1).ptr()) }

    pub unsafe fn none_with_isolate(isolate: Ptr<Isolate>) -> DirectHandle<Self> {
        direct_handle_tagged(Self::none(), isolate)
    }

    pub unsafe fn any_with_isolate(isolate: Ptr<Isolate>) -> DirectHandle<Self> {
        direct_handle_tagged(Self::any(), isolate)
    }

    pub unsafe fn class(map: Tagged<Map>) -> Tagged<Self, TaggedObject> {
        cast::<Self, Object, _, _>(TaggedObject::from_tagged_impl(map.base.base))
    }

    pub unsafe fn class_direct_handle(map: DirectHandle<Map>, isolate: Ptr<Isolate>) -> DirectHandle<Self> {
        direct_handle_tagged(Self::class(map.deref()), isolate)
    }
}

pub unsafe fn is_class(obj: Tagged<FieldType, TaggedObject>) -> bool { is_map(obj.base) }

impl FieldType {
    // DCHECK(is_class(type));
    pub unsafe fn as_class(type_: Tagged<Self, TaggedObject>) -> Tagged<Map> { cast::<Map, Self, _, _>(type_) }

    // DCHECK(is_class(*type));
    pub unsafe fn as_class_direct_handle(type_: DirectHandle<Self>) -> DirectHandle<Map> {
        cast::<Map, Self, _, _>(type_)
    }

    pub unsafe fn now_stable(type_: Tagged<Self, TaggedObject>) -> bool {
        !is_class(type_) || Self::as_class(type_).is_stable()
    }

    pub unsafe fn now_is(type_: Tagged<Self, TaggedObject>, other: Tagged<Self, TaggedObject>) -> bool {
        if is_any(other) {
            return true;
        }
        if is_none(type_) {
            return true;
        }
        if is_none(other) {
            return false;
        }
        if is_any(type_) {
            return false;
        }
        rt::dcheck!(is_class(type_));
        rt::dcheck!(is_class(other));
        type_.base.eq(other.base.base)
    }

    pub unsafe fn equals(type_: Tagged<Self, TaggedObject>, other: Tagged<Self, TaggedObject>) -> bool {
        if is_any(type_) && is_any(other) {
            return true;
        }
        if is_none(type_) && is_none(other) {
            return true;
        }
        if is_class(type_) && is_class(other) {
            return type_.base.eq(other.base.base);
        }
        false
    }

    pub unsafe fn now_is_direct_handle(type_: Tagged<Self, TaggedObject>, other: DirectHandle<Self>) -> bool {
        Self::now_is(type_, other.deref_field_type())
    }

    pub unsafe fn print_to(type_: Tagged<Self, TaggedObject>, os: Ptr<ostream>) {
        if is_any(type_) {
            print_str(os, c"Any".p());
        } else if is_none(type_) {
            print_str(os, c"None".p());
        } else {
            rt::dcheck!(is_class(type_));
            print_str(
                print_str(os, c"Class(".p())
                    .shl_void(Ptr::new(Self::as_class(type_).base.base.ptr() as *mut rt::c_void)),
                c")".p(),
            );
        }
    }

    pub unsafe fn now_contains_tagged(type_: Tagged<Self, TaggedObject>, value: TaggedObject) -> bool {
        if type_.base.eq(Self::any().base.base) {
            return true;
        }
        if type_.base.eq(Self::none().base.base) {
            return false;
        }
        if !is_heap_object(value) {
            return false;
        }
        cast::<HeapObject, Object, _, TaggedHeapObject>(value).map().base.base.eq(cast::<Map, Self, _, Tagged<Map>>(
            type_,
        )
        .base
        .base)
    }
}
