// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/setup-isolate.h

use std::ptr;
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
pub struct SetupIsolateDelegate {
    pub vptr: *const rt::Table,
}

impl SetupIsolateDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(SETUP_ISOLATE_DELEGATE_VTABLE) } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SetupIsolateDelegateVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn dyn_setup_heap(this: *mut Self, isolate: *mut Isolate, create_heap_objects: bool) -> bool {
        ((**(this as *const *const SetupIsolateDelegateVtable)).setup_heap)(this, isolate, create_heap_objects)
    }

    #[cfg(any(
        feature = "v8_heap_base_unittests",
        feature = "bigint_shell",
        feature = "dtoa_benchmark",
        feature = "empty_benchmark",
        feature = "libv8_debug_helper.so",
        feature = "metagen"
    ))]
    pub unsafe fn setup_heap(p0: *mut Self, p1: *mut Isolate, p2: bool) -> bool {
        rt::gap("never defined: v8::internal::SetupIsolateDelegate::SetupHeap, src/init/setup-isolate.h:39")
    }

    #[inline(always)]
    pub unsafe fn dyn_setup_builtins(this: *mut Self, isolate: *mut Isolate, compile_builtins: bool) {
        ((**(this as *const *const SetupIsolateDelegateVtable)).setup_builtins)(this, isolate, compile_builtins)
    }

    #[cfg(any(
        feature = "v8_heap_base_unittests",
        feature = "bigint_shell",
        feature = "dtoa_benchmark",
        feature = "empty_benchmark",
        feature = "libv8_debug_helper.so",
        feature = "metagen"
    ))]
    pub unsafe fn setup_builtins(p0: *mut Self, p1: *mut Isolate, p2: bool) {
        rt::gap("never defined: v8::internal::SetupIsolateDelegate::SetupBuiltins, src/init/setup-isolate.h:40")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetupIsolateDelegateVtable {
    pub destroy: unsafe fn(*mut SetupIsolateDelegate),
    pub delete: unsafe fn(*mut SetupIsolateDelegate),
    pub setup_heap: unsafe fn(*mut SetupIsolateDelegate, *mut Isolate, bool) -> bool,
    pub setup_builtins: unsafe fn(*mut SetupIsolateDelegate, *mut Isolate, bool),
}

pub static SETUP_ISOLATE_DELEGATE_VTABLE: rt::Const<(rt::VTable<SetupIsolateDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SetupIsolateDelegateVtable {
            destroy: SetupIsolateDelegate::destroy,
            delete: |p0| unsafe {
                SetupIsolateDelegate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            setup_heap: SetupIsolateDelegate::setup_heap,
            setup_builtins: SetupIsolateDelegate::setup_builtins,
        },
    },));
