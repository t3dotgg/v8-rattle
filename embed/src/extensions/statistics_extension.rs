// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/statistics-extension.cc, src/extensions/statistics-extension.h
// What libv8.so has in another form than src/extensions/statistics_extension.rs, or alone.

use super::*;

impl StatisticsExtension {
    pub unsafe extern "C" fn get_counters_c(p0: *const FunctionCallbackInfo<Value>) { Self::get_counters(p0) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsExtensionVtable {
    pub destroy: unsafe extern "C" fn(*mut StatisticsExtension),
    pub delete: unsafe extern "C" fn(*mut StatisticsExtension),
    pub get_native_function_template: unsafe extern "C" fn(*mut StatisticsExtension, *mut Isolate, usize) -> usize,
}

unsafe extern "C" fn statistics_extension_vtable_destroy(p0: *mut StatisticsExtension) {
    StatisticsExtension::destroy(p0)
}

unsafe extern "C" fn statistics_extension_vtable_delete(p0: *mut StatisticsExtension) {
    StatisticsExtension::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn statistics_extension_vtable_get_native_function_template(
    p0: *mut StatisticsExtension,
    p1: *mut Isolate,
    p2: usize,
) -> usize {
    rt::same_bytes(StatisticsExtension::get_native_function_template(p0, p1, rt::same_bytes(p2)))
}

pub static STATISTICS_EXTENSION_VTABLE: rt::Const<(rt::VTable<StatisticsExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StatisticsExtensionVtable {
            destroy: statistics_extension_vtable_destroy,
            delete: statistics_extension_vtable_delete,
            get_native_function_template: statistics_extension_vtable_get_native_function_template,
        },
    },));

impl StatisticsExtension {
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::make(
            isolate,
            Some(Self::get_counters_c),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )
    }
}
