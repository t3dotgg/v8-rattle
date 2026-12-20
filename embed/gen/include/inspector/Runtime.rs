// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/include/inspector/Runtime.h
// What libv8.so has in another form than gen/include/inspector/Runtime.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportedVtable {
    pub append_serialized: unsafe extern "C" fn(*const Exported, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe extern "C" fn(*mut Exported),
    pub delete: unsafe extern "C" fn(*mut Exported),
}

unsafe extern "C" fn exported_vtable_append_serialized(p0: *const Exported, p1: *mut vector<u8, allocator<u8>>) {
    rt::pure_virtual()
}

unsafe extern "C" fn exported_vtable_destroy(p0: *mut Exported) { Exported::destroy(p0) }

unsafe extern "C" fn exported_vtable_delete(p0: *mut Exported) {
    Exported::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static EXPORTED_VTABLE: rt::Const<(rt::VTable<ExportedVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExportedVtable {
        append_serialized: exported_vtable_append_serialized,
        destroy: exported_vtable_destroy,
        delete: exported_vtable_delete,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectVtable {
    pub append_serialized: unsafe extern "C" fn(*const RemoteObject, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe extern "C" fn(*mut RemoteObject),
    pub delete: unsafe extern "C" fn(*mut RemoteObject),
}

unsafe extern "C" fn remote_object_vtable_append_serialized(
    p0: *const RemoteObject,
    p1: *mut vector<u8, allocator<u8>>,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn remote_object_vtable_destroy(p0: *mut RemoteObject) { RemoteObject::destroy(p0) }

unsafe extern "C" fn remote_object_vtable_delete(p0: *mut RemoteObject) {
    RemoteObject::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static REMOTE_OBJECT_VTABLE: rt::Const<(rt::VTable<RemoteObjectVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObjectVtable {
        append_serialized: remote_object_vtable_append_serialized,
        destroy: remote_object_vtable_destroy,
        delete: remote_object_vtable_delete,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceVtable {
    pub append_serialized: unsafe extern "C" fn(*const StackTrace, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe extern "C" fn(*mut StackTrace),
    pub delete: unsafe extern "C" fn(*mut StackTrace),
}

unsafe extern "C" fn stack_trace_vtable_append_serialized(p0: *const StackTrace, p1: *mut vector<u8, allocator<u8>>) {
    rt::pure_virtual()
}

unsafe extern "C" fn stack_trace_vtable_destroy(p0: *mut StackTrace) { StackTrace::destroy(p0) }

unsafe extern "C" fn stack_trace_vtable_delete(p0: *mut StackTrace) {
    StackTrace::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static STACK_TRACE_VTABLE: rt::Const<(rt::VTable<StackTraceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackTraceVtable {
        append_serialized: stack_trace_vtable_append_serialized,
        destroy: stack_trace_vtable_destroy,
        delete: stack_trace_vtable_delete,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIdVtable {
    pub append_serialized: unsafe extern "C" fn(*const StackTraceId, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe extern "C" fn(*mut StackTraceId),
    pub delete: unsafe extern "C" fn(*mut StackTraceId),
}

unsafe extern "C" fn stack_trace_id_vtable_append_serialized(
    p0: *const StackTraceId,
    p1: *mut vector<u8, allocator<u8>>,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn stack_trace_id_vtable_destroy(p0: *mut StackTraceId) { StackTraceId::destroy(p0) }

unsafe extern "C" fn stack_trace_id_vtable_delete(p0: *mut StackTraceId) {
    StackTraceId::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static STACK_TRACE_ID_VTABLE: rt::Const<(rt::VTable<StackTraceIdVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackTraceIdVtable {
        append_serialized: stack_trace_id_vtable_append_serialized,
        destroy: stack_trace_id_vtable_destroy,
        delete: stack_trace_id_vtable_delete,
    },
},));
