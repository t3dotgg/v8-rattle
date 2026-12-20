// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/fuzztests/modules-fuzztest.cc

use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};

/// Enable required harmony flags before TestWithIsolate initializes the Isolate
/// so Genesis registers the corresponding intrinsics on the context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithModuleFeatureFlagsMixin {
    pub base: Test,
    pub save_flags: SaveFlags,
}

impl WithModuleFeatureFlagsMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::destroy(&raw mut (*this).save_flags);
        Test::destroy(this as *mut Test);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::construct(&raw mut (*this).save_flags);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).js_defer_import_eval, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).js_source_phase_imports, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithModuleFeatureFlagsMixinVtable {
    pub destroy: unsafe fn(*mut WithModuleFeatureFlagsMixin),
    pub delete: unsafe fn(*mut WithModuleFeatureFlagsMixin),
    pub set_up: unsafe fn(*mut WithModuleFeatureFlagsMixin),
    pub tear_down: unsafe fn(*mut WithModuleFeatureFlagsMixin),
    pub test_body: unsafe fn(*mut WithModuleFeatureFlagsMixin),
    pub setup: unsafe fn(*mut WithModuleFeatureFlagsMixin) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(rt::VTable<WithModuleFeatureFlagsMixinVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithModuleFeatureFlagsMixinVtable {
            destroy: WithModuleFeatureFlagsMixin::destroy,
            delete: |p0| unsafe {
                WithModuleFeatureFlagsMixin::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
