// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-statistics.h
// What libv8.so has in another form than include/v8_statistics.rs, or alone.

use super::*;

impl MeasureMemoryMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Summary as i32 || number > Self::Detailed as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MeasureMemoryMode {
    Summary,
    Detailed,
}

impl MeasureMemoryExecution {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Default as i32 || number > Self::Lazy as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MeasureMemoryExecution {
    Default,
    Eager,
    Lazy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegateVtable {
    pub destroy: unsafe extern "C" fn(*mut MeasureMemoryDelegate),
    pub delete: unsafe extern "C" fn(*mut MeasureMemoryDelegate),
    pub should_measure: unsafe extern "C" fn(*mut MeasureMemoryDelegate, usize) -> bool,
    pub measurement_complete: unsafe extern "C" fn(*mut MeasureMemoryDelegate, MeasureMemoryDelegateResult),
}

unsafe extern "C" fn measure_memory_delegate_vtable_destroy(p0: *mut MeasureMemoryDelegate) {
    MeasureMemoryDelegate::destroy(p0)
}

unsafe extern "C" fn measure_memory_delegate_vtable_delete(p0: *mut MeasureMemoryDelegate) {
    MeasureMemoryDelegate::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn measure_memory_delegate_vtable_should_measure(p0: *mut MeasureMemoryDelegate, p1: usize) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn measure_memory_delegate_vtable_measurement_complete(
    p0: *mut MeasureMemoryDelegate,
    p1: MeasureMemoryDelegateResult,
) {
    MeasureMemoryDelegate::measurement_complete(p0, p1)
}

pub static MEASURE_MEMORY_DELEGATE_VTABLE: rt::Const<(rt::VTable<MeasureMemoryDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MeasureMemoryDelegateVtable {
            destroy: measure_memory_delegate_vtable_destroy,
            delete: measure_memory_delegate_vtable_delete,
            should_measure: measure_memory_delegate_vtable_should_measure,
            measurement_complete: measure_memory_delegate_vtable_measurement_complete,
        },
    },));
