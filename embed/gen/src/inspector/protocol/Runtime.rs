// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Runtime.cpp, gen/src/inspector/protocol/Runtime.h
// What libv8.so has in another form than gen/src/inspector/protocol/Runtime.rs, or alone.

use super::*;

unsafe extern "C" fn remote_object_vtable_append_serialized(
    p0: *const Runtime::RemoteObject,
    p1: *mut vector<u8, allocator<u8>>,
) {
    RemoteObject::append_serialized(
        (p0 as *const u8).sub(offset_of!(RemoteObject, base_remote_object)) as *const RemoteObject,
        p1,
    )
}

unsafe extern "C" fn remote_object_vtable_destroy(p0: *mut Runtime::RemoteObject) {
    RemoteObject::destroy((p0 as *mut u8).sub(offset_of!(RemoteObject, base_remote_object)) as *mut RemoteObject)
}

unsafe extern "C" fn remote_object_vtable_delete(p0: *mut Runtime::RemoteObject) {
    RemoteObject::destroy((p0 as *mut u8).sub(offset_of!(RemoteObject, base_remote_object)) as *mut RemoteObject);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(RemoteObject, base_remote_object)) as *mut rt::c_void);
}

pub static REMOTE_OBJECT_VTABLE: rt::Const<(rt::VTable<RemoteObjectVtable>, rt::VTable<Runtime::RemoteObjectVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: RemoteObjectVtable {
                append_serialized: RemoteObject::append_serialized,
                destroy: RemoteObject::destroy,
                delete: |p0| unsafe {
                    RemoteObject::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(RemoteObject, base_remote_object) as isize),
            type_info: std::ptr::null(),
            slots: Runtime::RemoteObjectVtable {
                append_serialized: remote_object_vtable_append_serialized,
                destroy: remote_object_vtable_destroy,
                delete: remote_object_vtable_delete,
            },
        },
    ));

unsafe extern "C" fn stack_trace_vtable_append_serialized(
    p0: *const Runtime::StackTrace,
    p1: *mut vector<u8, allocator<u8>>,
) {
    StackTrace::append_serialized(
        (p0 as *const u8).sub(offset_of!(StackTrace, base_stack_trace)) as *const StackTrace,
        p1,
    )
}

unsafe extern "C" fn stack_trace_vtable_destroy(p0: *mut Runtime::StackTrace) {
    StackTrace::destroy((p0 as *mut u8).sub(offset_of!(StackTrace, base_stack_trace)) as *mut StackTrace)
}

unsafe extern "C" fn stack_trace_vtable_delete(p0: *mut Runtime::StackTrace) {
    StackTrace::destroy((p0 as *mut u8).sub(offset_of!(StackTrace, base_stack_trace)) as *mut StackTrace);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(StackTrace, base_stack_trace)) as *mut rt::c_void);
}

pub static STACK_TRACE_VTABLE: rt::Const<(rt::VTable<StackTraceVtable>, rt::VTable<Runtime::StackTraceVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: StackTraceVtable {
                append_serialized: StackTrace::append_serialized,
                destroy: StackTrace::destroy,
                delete: |p0| unsafe {
                    StackTrace::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(StackTrace, base_stack_trace) as isize),
            type_info: std::ptr::null(),
            slots: Runtime::StackTraceVtable {
                append_serialized: stack_trace_vtable_append_serialized,
                destroy: stack_trace_vtable_destroy,
                delete: stack_trace_vtable_delete,
            },
        },
    ));

unsafe extern "C" fn stack_trace_id_vtable_append_serialized(
    p0: *const Runtime::StackTraceId,
    p1: *mut vector<u8, allocator<u8>>,
) {
    StackTraceId::append_serialized(
        (p0 as *const u8).sub(offset_of!(StackTraceId, base_stack_trace_id)) as *const StackTraceId,
        p1,
    )
}

unsafe extern "C" fn stack_trace_id_vtable_destroy(p0: *mut Runtime::StackTraceId) {
    StackTraceId::destroy((p0 as *mut u8).sub(offset_of!(StackTraceId, base_stack_trace_id)) as *mut StackTraceId)
}

unsafe extern "C" fn stack_trace_id_vtable_delete(p0: *mut Runtime::StackTraceId) {
    StackTraceId::destroy((p0 as *mut u8).sub(offset_of!(StackTraceId, base_stack_trace_id)) as *mut StackTraceId);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(StackTraceId, base_stack_trace_id)) as *mut rt::c_void);
}

pub static STACK_TRACE_ID_VTABLE: rt::Const<(rt::VTable<StackTraceIdVtable>, rt::VTable<Runtime::StackTraceIdVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: StackTraceIdVtable {
                append_serialized: StackTraceId::append_serialized,
                destroy: StackTraceId::destroy,
                delete: |p0| unsafe {
                    StackTraceId::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(StackTraceId, base_stack_trace_id) as isize),
            type_info: std::ptr::null(),
            slots: Runtime::StackTraceIdVtable {
                append_serialized: stack_trace_id_vtable_append_serialized,
                destroy: stack_trace_id_vtable_destroy,
                delete: stack_trace_id_vtable_delete,
            },
        },
    ));

pub unsafe fn remote_object_from_binary_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Runtime::RemoteObject::from_binary(i0 as *const u8, i1 as usize);
    let w_r = rt::c_words::<unique_ptr<Runtime::RemoteObject, default_delete<Runtime::RemoteObject>>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_trace_from_binary_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Runtime::StackTrace::from_binary(i0 as *const u8, i1 as usize);
    let w_r = rt::c_words::<unique_ptr<Runtime::StackTrace, default_delete<Runtime::StackTrace>>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_trace_id_from_binary_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Runtime::StackTraceId::from_binary(i0 as *const u8, i1 as usize);
    let w_r = rt::c_words::<unique_ptr<Runtime::StackTraceId, default_delete<Runtime::StackTraceId>>, 1>(r);
    w_r[0]
}
