// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-wasm.h
// What libv8.so has in another form than include/v8_wasm.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleCachingInterfaceVtable {
    pub get_wire_bytes: unsafe extern "C" fn(*const ModuleCachingInterface) -> span<u8, *const u8>,
    pub set_cached_compiled_module_bytes:
        unsafe extern "C" fn(*mut ModuleCachingInterface, span<u8, *const u8>) -> bool,
}

unsafe extern "C" fn module_caching_interface_vtable_get_wire_bytes(
    p0: *const ModuleCachingInterface,
) -> span<u8, *const u8> {
    rt::pure_virtual()
}

unsafe extern "C" fn module_caching_interface_vtable_set_cached_compiled_module_bytes(
    p0: *mut ModuleCachingInterface,
    p1: span<u8, *const u8>,
) -> bool {
    rt::pure_virtual()
}

pub static MODULE_CACHING_INTERFACE_VTABLE: rt::Const<(rt::VTable<ModuleCachingInterfaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleCachingInterfaceVtable {
            get_wire_bytes: module_caching_interface_vtable_get_wire_bytes,
            set_cached_compiled_module_bytes: module_caching_interface_vtable_set_cached_compiled_module_bytes,
        },
    },));
