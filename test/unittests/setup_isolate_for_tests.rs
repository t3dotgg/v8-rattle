// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/setup-isolate-for-tests.h

use std::ptr;
use crate::src::execution::isolate::Isolate;
use crate::src::init::setup_isolate::SetupIsolateDelegate;
use rt::{Place as _, Ptr, Text as _};

/// Almost identical to setup-isolate-full.cc. The difference is that while
/// testing the embedded snapshot blob can be missing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetupIsolateDelegateForTests {
    pub base: SetupIsolateDelegate,
}

rt::derives!(SetupIsolateDelegateForTests, base: SetupIsolateDelegate);

impl SetupIsolateDelegateForTests {
    #[inline]
    pub unsafe fn destroy(&self) { SetupIsolateDelegate::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: SetupIsolateDelegate::new() };
        this.vptr = Ptr::new(rt::table!(SETUP_ISOLATE_DELEGATE_FOR_TESTS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn setup_heap(&self, isolate: Ptr<Isolate>, create_heap_objects: bool) -> bool {
        if !create_heap_objects {
            return true;
        }
        SetupIsolateDelegate::setup_heap_internal(isolate)
    }

    #[inline]
    pub unsafe fn setup_builtins(&self, isolate: Ptr<Isolate>, compile_builtins: bool) {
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
        type_info: ptr::null(),
        slots: SetupIsolateDelegateForTestsVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            setup_heap: |p0, p1, p2| unsafe { (*p0).setup_heap(Ptr::new(p1), p2) },
            setup_builtins: |p0, p1, p2| unsafe { (*p0).setup_builtins(Ptr::new(p1), p2) },
        },
    },));
