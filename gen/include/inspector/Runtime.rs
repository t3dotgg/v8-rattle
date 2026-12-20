// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/include/inspector/Runtime.h

use crate::lib::__vector::vector::vector_JsType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Exported_vtable {
    pub AppendSerialized: unsafe fn(*const Exported, *mut vector_JsType),
    pub destroy: unsafe fn(*mut Exported),
    pub delete: unsafe fn(*mut Exported),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Exported {
    pub vptr: *const rt::Table,
}

pub static Exported_VTABLE: rt::Const<(rt::VTable<Exported_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Exported_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: Exported::dtor,
        delete: |p0| unsafe {
            Exported::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Exported {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Exported_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject_vtable {
    pub AppendSerialized: unsafe fn(*const RemoteObject, *mut vector_JsType),
    pub destroy: unsafe fn(*mut RemoteObject),
    pub delete: unsafe fn(*mut RemoteObject),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject {
    pub base: Exported,
}

pub static RemoteObject_VTABLE: rt::Const<(rt::VTable<RemoteObject_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObject_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: RemoteObject::dtor,
        delete: |p0| unsafe {
            RemoteObject::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl RemoteObject {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Exported::new() };
        this.base.vptr = &raw const RemoteObject_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Exported::dtor(this as *mut Exported); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace_vtable {
    pub AppendSerialized: unsafe fn(*const StackTrace, *mut vector_JsType),
    pub destroy: unsafe fn(*mut StackTrace),
    pub delete: unsafe fn(*mut StackTrace),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace {
    pub base: Exported,
}

pub static StackTrace_VTABLE: rt::Const<(rt::VTable<StackTrace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackTrace_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: StackTrace::dtor,
        delete: |p0| unsafe {
            StackTrace::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl StackTrace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Exported::new() };
        this.base.vptr = &raw const StackTrace_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Exported::dtor(this as *mut Exported); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceId_vtable {
    pub AppendSerialized: unsafe fn(*const StackTraceId, *mut vector_JsType),
    pub destroy: unsafe fn(*mut StackTraceId),
    pub delete: unsafe fn(*mut StackTraceId),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceId {
    pub base: Exported,
}

pub static StackTraceId_VTABLE: rt::Const<(rt::VTable<StackTraceId_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackTraceId_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: StackTraceId::dtor,
        delete: |p0| unsafe {
            StackTraceId::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl StackTraceId {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Exported::new() };
        this.base.vptr = &raw const StackTraceId_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Exported::dtor(this as *mut Exported); }
}
