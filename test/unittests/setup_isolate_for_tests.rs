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

impl SetupIsolateDelegateForTests {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SetupIsolateDelegate::destroy(this as *mut SetupIsolateDelegate); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: SetupIsolateDelegate::new() };
        this.base.vptr = &raw const SETUP_ISOLATE_DELEGATE_FOR_TESTS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn setup_heap(this: *mut Self, isolate: *mut Isolate, create_heap_objects: bool) -> bool {
        if !create_heap_objects {
            return true;
        }
        SetupIsolateDelegate::setup_heap_internal(isolate)
    }

    #[inline]
    pub unsafe fn setup_builtins(this: *mut Self, isolate: *mut Isolate, compile_builtins: bool) {
        if !compile_builtins {
            return;
        }
        SetupIsolateDelegate::setup_builtins_internal(isolate, /* compute_builtins_effects */ false);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetupIsolateDelegateForTestsVtable {
    pub destroy: unsafe fn(*mut SetupIsolateDelegateForTests),
    pub delete: unsafe fn(*mut SetupIsolateDelegateForTests),
    pub setup_heap: unsafe fn(*mut SetupIsolateDelegateForTests, *mut Isolate, bool) -> bool,
    pub setup_builtins: unsafe fn(*mut SetupIsolateDelegateForTests, *mut Isolate, bool),
}

pub static SETUP_ISOLATE_DELEGATE_FOR_TESTS_VTABLE: rt::Const<(rt::VTable<SetupIsolateDelegateForTestsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetupIsolateDelegateForTestsVtable {
            destroy: SetupIsolateDelegateForTests::destroy,
            delete: |p0| unsafe {
                SetupIsolateDelegateForTests::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            setup_heap: SetupIsolateDelegateForTests::setup_heap,
            setup_builtins: SetupIsolateDelegateForTests::setup_builtins,
        },
    },));
