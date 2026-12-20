// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/setup-isolate-for-tests.h

use crate::src::execution::isolate::Isolate;
use crate::src::init::setup_isolate::SetupIsolateDelegate;

/// Almost identical to setup-isolate-full.cc. The difference is that while
/// testing the embedded snapshot blob can be missing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetupIsolateDelegateForTests {
    pub base: SetupIsolateDelegate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetupIsolateDelegateForTests_vtable {
    pub destroy: unsafe fn(*mut SetupIsolateDelegateForTests),
    pub delete: unsafe fn(*mut SetupIsolateDelegateForTests),
    pub SetupHeap: unsafe fn(*mut SetupIsolateDelegateForTests, *mut Isolate, bool) -> bool,
    pub SetupBuiltins: unsafe fn(*mut SetupIsolateDelegateForTests, *mut Isolate, bool),
}

pub static SetupIsolateDelegateForTests_VTABLE: rt::Const<(rt::VTable<SetupIsolateDelegateForTests_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetupIsolateDelegateForTests_vtable {
            destroy: SetupIsolateDelegateForTests::dtor,
            delete: |p0| unsafe {
                SetupIsolateDelegateForTests::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetupHeap: SetupIsolateDelegateForTests::SetupHeap,
            SetupBuiltins: SetupIsolateDelegateForTests::SetupBuiltins,
        },
    },));

impl SetupIsolateDelegateForTests {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SetupIsolateDelegate::dtor(this as *mut SetupIsolateDelegate); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: SetupIsolateDelegate::new() };
        this.base.vptr = &raw const SetupIsolateDelegateForTests_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn SetupHeap(this: *mut Self, isolate: *mut Isolate, create_heap_objects: bool) -> bool {
        if !create_heap_objects {
            return true;
        }
        SetupIsolateDelegate::SetupHeapInternal(isolate)
    }

    #[inline]
    pub unsafe fn SetupBuiltins(this: *mut Self, isolate: *mut Isolate, compile_builtins: bool) {
        if !compile_builtins {
            return;
        }
        SetupIsolateDelegate::SetupBuiltinsInternal(isolate, /* compute_builtins_effects */ false);
    }
}
