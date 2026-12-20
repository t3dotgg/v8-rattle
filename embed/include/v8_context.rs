// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-context.h
// What libv8.so has in another form than include/v8_context.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepFreezeDelegateVtable {
    pub freeze_embedder_object_and_get_children:
        unsafe extern "C" fn(*mut DeepFreezeDelegate, usize, *mut LocalVector<Object>) -> bool,
}

unsafe extern "C" fn deep_freeze_delegate_vtable_freeze_embedder_object_and_get_children(
    p0: *mut DeepFreezeDelegate,
    p1: usize,
    p2: *mut LocalVector<Object>,
) -> bool {
    rt::pure_virtual()
}

pub static DEEP_FREEZE_DELEGATE_VTABLE: rt::Const<(rt::VTable<DeepFreezeDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeepFreezeDelegateVtable {
            freeze_embedder_object_and_get_children:
                deep_freeze_delegate_vtable_freeze_embedder_object_and_get_children,
        },
    },));
