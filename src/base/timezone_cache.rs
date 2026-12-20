// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/timezone-cache.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimezoneCache {
    pub vptr: *const rt::Table,
}

impl TimezoneCache {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const TIMEZONE_CACHE_VTABLE.0.0.slots as *const rt::Table } }
}

/// *
/// Time zone redetection indicator for Clear function.
///
/// Skip indicates host time zone doesn't have to be redetected.
/// Redetect indicates host time zone should be redetected, and used to set
/// the default time zone.
///
/// The host time zone detection may require file system access or similar
/// operations unlikely to be available inside a sandbox. If v8 is run inside a
/// sandbox, the host time zone has to be detected outside the sandbox
/// separately.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TimezoneCacheTimeZoneDetection {
    Skip,
    Redetect,
}

impl TimezoneCacheTimeZoneDetection {
    #[inline(always)]
    pub const fn time_zone_detection(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl TimezoneCache {
    /// Called when tearing down the isolate
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimezoneCacheVtable {
    pub local_timezone: unsafe fn(*mut TimezoneCache, f64) -> *const i8,
    pub daylight_savings_offset: unsafe fn(*mut TimezoneCache, f64) -> f64,
    pub local_time_offset: unsafe fn(*mut TimezoneCache, f64, bool) -> f64,
    pub clear: unsafe fn(*mut TimezoneCache, i32),
    pub destroy: unsafe fn(*mut TimezoneCache),
    pub delete: unsafe fn(*mut TimezoneCache),
}

pub static TIMEZONE_CACHE_VTABLE: rt::Const<(rt::VTable<TimezoneCacheVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TimezoneCacheVtable {
        local_timezone: |p0, p1| rt::pure_virtual(),
        daylight_savings_offset: |p0, p1| rt::pure_virtual(),
        local_time_offset: |p0, p1, p2| rt::pure_virtual(),
        clear: |p0, p1| rt::pure_virtual(),
        destroy: TimezoneCache::destroy,
        delete: |p0| unsafe {
            TimezoneCache::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));
