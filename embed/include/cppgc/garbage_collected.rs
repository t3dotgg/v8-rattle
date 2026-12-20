// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/garbage-collected.h
// What libv8.so has in another form than include/cppgc/garbage_collected.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedMixinVtable {
    pub trace: unsafe extern "C" fn(*const GarbageCollectedMixin, *mut Visitor),
}

unsafe extern "C" fn garbage_collected_mixin_vtable_trace(p0: *const GarbageCollectedMixin, p1: *mut Visitor) {
    GarbageCollectedMixin::trace(p0, p1)
}

pub static GARBAGE_COLLECTED_MIXIN_VTABLE: rt::Const<(rt::VTable<GarbageCollectedMixinVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GarbageCollectedMixinVtable { trace: garbage_collected_mixin_vtable_trace },
    },));
