// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-instantiate.cc, src/wasm/module-instantiate.h
// What libv8.so has in another form than src/wasm/module_instantiate.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteOutPGOTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut WriteOutPGOTask),
    pub delete: unsafe extern "C" fn(*mut WriteOutPGOTask),
    pub run: unsafe extern "C" fn(*mut WriteOutPGOTask),
}

unsafe extern "C" fn write_out_pgo_task_vtable_destroy(p0: *mut WriteOutPGOTask) { WriteOutPGOTask::destroy(p0) }

unsafe extern "C" fn write_out_pgo_task_vtable_delete(p0: *mut WriteOutPGOTask) {
    WriteOutPGOTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn write_out_pgo_task_vtable_run(p0: *mut WriteOutPGOTask) { WriteOutPGOTask::run(p0) }

pub static WRITE_OUT_PGO_TASK_VTABLE: rt::Const<(rt::VTable<WriteOutPGOTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteOutPGOTaskVtable {
        destroy: write_out_pgo_task_vtable_destroy,
        delete: write_out_pgo_task_vtable_delete,
        run: write_out_pgo_task_vtable_run,
    },
},));
