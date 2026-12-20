// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/setup-isolate.h

use crate::src::execution::isolate::Isolate;

/// This class is an abstraction layer around initialization of components
/// that are either deserialized from the snapshot or generated from scratch.
/// Currently this includes builtins and interpreter bytecode handlers.
/// There are two implementations to choose from at link time:
/// - setup-isolate-deserialize.cc: always loads things from snapshot.
/// - setup-isolate-full.cc: loads from snapshot or bootstraps from scratch,
///                          controlled by the |create_heap_objects| flag.
/// For testing, the implementation in test/unittests/setup-isolate-for-tests.h
/// can be chosen to force the behavior of setup-isolate-full.cc at runtime.
///
/// The actual implementations of generation of builtins and handlers is in
/// setup-builtins-internal.cc and setup-interpreter-internal.cc, and is
/// linked in by the latter two Delegate implementations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetupIsolateDelegate_vtable {
    pub destroy: unsafe fn(*mut SetupIsolateDelegate),
    pub delete: unsafe fn(*mut SetupIsolateDelegate),
    pub SetupHeap: unsafe fn(*mut SetupIsolateDelegate, *mut Isolate, bool) -> bool,
    pub SetupBuiltins: unsafe fn(*mut SetupIsolateDelegate, *mut Isolate, bool),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetupIsolateDelegate {
    pub vptr: *const rt::Table,
}

pub static SetupIsolateDelegate_VTABLE: rt::Const<(rt::VTable<SetupIsolateDelegate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetupIsolateDelegate_vtable {
            destroy: SetupIsolateDelegate::dtor,
            delete: |p0| unsafe {
                SetupIsolateDelegate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetupHeap: SetupIsolateDelegate::SetupHeap,
            SetupBuiltins: SetupIsolateDelegate::SetupBuiltins,
        },
    },));

impl SetupIsolateDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const SetupIsolateDelegate_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[cfg(any(
        feature = "v8_heap_base_unittests",
        feature = "bigint_shell",
        feature = "dtoa_benchmark",
        feature = "empty_benchmark",
        feature = "libv8_debug_helper.so",
        feature = "metagen"
    ))]
    pub unsafe fn SetupHeap(p0: *mut Self, p1: *mut Isolate, p2: bool) -> bool {
        rt::gap("never defined: v8::internal::SetupIsolateDelegate::SetupHeap, src/init/setup-isolate.h:39")
    }

    #[cfg(any(
        feature = "v8_heap_base_unittests",
        feature = "bigint_shell",
        feature = "dtoa_benchmark",
        feature = "empty_benchmark",
        feature = "libv8_debug_helper.so",
        feature = "metagen"
    ))]
    pub unsafe fn SetupBuiltins(p0: *mut Self, p1: *mut Isolate, p2: bool) {
        rt::gap("never defined: v8::internal::SetupIsolateDelegate::SetupBuiltins, src/init/setup-isolate.h:40")
    }
}
