// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-object.h
// What libv8.so has in another form than include/v8_object.rs, or alone.

use super::*;

impl KeyCollectionMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::OwnOnly as i32 || number > Self::IncludePrototypes as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyCollectionMode {
    OwnOnly,
    IncludePrototypes,
}

impl IndexFilter {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::IncludeIndices as i32 || number > Self::SkipIndices as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IndexFilter {
    IncludeIndices,
    SkipIndices,
}

impl KeyConversionMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::ConvertToString as i32 || number > Self::NoNumbers as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyConversionMode {
    ConvertToString,
    KeepNumbers,
    NoNumbers,
}

impl IntegrityLevel {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Frozen as i32 || number > Self::Sealed as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IntegrityLevel {
    Frozen,
    Sealed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectWrappableVtable {
    pub destroy: unsafe extern "C" fn(*mut ObjectWrappable),
    pub delete: unsafe extern "C" fn(*mut ObjectWrappable),
    pub get_human_readable_name: unsafe extern "C" fn(*const ObjectWrappable) -> *const i8,
    pub get_wrapper_type_info: unsafe extern "C" fn(*const ObjectWrappable) -> *const ObjectWrapperTypeInfo,
    pub trace: unsafe extern "C" fn(*const ObjectWrappable, *mut Visitor),
}

unsafe extern "C" fn object_wrappable_vtable_destroy(p0: *mut ObjectWrappable) { ObjectWrappable::destroy(p0) }

unsafe extern "C" fn object_wrappable_vtable_delete(p0: *mut ObjectWrappable) {
    ObjectWrappable::destroy(p0);
    GarbageCollected::<ObjectWrappable>::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn object_wrappable_vtable_get_human_readable_name(p0: *const ObjectWrappable) -> *const i8 {
    ObjectWrappable::get_human_readable_name(p0)
}

unsafe extern "C" fn object_wrappable_vtable_get_wrapper_type_info(
    p0: *const ObjectWrappable,
) -> *const ObjectWrapperTypeInfo {
    ObjectWrappable::get_wrapper_type_info(p0)
}

unsafe extern "C" fn object_wrappable_vtable_trace(p0: *const ObjectWrappable, p1: *mut Visitor) {
    ObjectWrappable::trace(p0, p1)
}

pub static OBJECT_WRAPPABLE_VTABLE: rt::Const<(rt::VTable<ObjectWrappableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectWrappableVtable {
        destroy: object_wrappable_vtable_destroy,
        delete: object_wrappable_vtable_delete,
        get_human_readable_name: object_wrappable_vtable_get_human_readable_name,
        get_wrapper_type_info: object_wrappable_vtable_get_wrapper_type_info,
        trace: object_wrappable_vtable_trace,
    },
},));
