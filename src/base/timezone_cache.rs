// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/timezone-cache.h

pub static TimezoneCache_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v84base13TimezoneCacheE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimezoneCache_vtable {
    pub LocalTimezone: unsafe fn(*mut TimezoneCache, f64) -> *const i8,
    pub DaylightSavingsOffset: unsafe fn(*mut TimezoneCache, f64) -> f64,
    pub LocalTimeOffset: unsafe fn(*mut TimezoneCache, f64, bool) -> f64,
    pub Clear: unsafe fn(*mut TimezoneCache, TimezoneCache_TimeZoneDetection),
    pub destroy: unsafe fn(*mut TimezoneCache),
    pub delete: unsafe fn(*mut TimezoneCache),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimezoneCache {
    pub vptr: *const rt::Table,
}

pub static TimezoneCache_VTABLE: rt::Const<(rt::VTable<TimezoneCache_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TimezoneCache_TYPE_INFO.p(),
    slots: TimezoneCache_vtable {
        LocalTimezone: |p0, p1| rt::pure_virtual(),
        DaylightSavingsOffset: |p0, p1| rt::pure_virtual(),
        LocalTimeOffset: |p0, p1, p2| rt::pure_virtual(),
        Clear: |p0, p1| rt::pure_virtual(),
        destroy: TimezoneCache::dtor,
        delete: |p0| unsafe {
            TimezoneCache::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TimezoneCache {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const TimezoneCache_VTABLE.0.0.slots as *const rt::Table } }
}

// *
// Time zone redetection indicator for Clear function.
//
// kSkip indicates host time zone doesn't have to be redetected.
// kRedetect indicates host time zone should be redetected, and used to set
// the default time zone.
//
// The host time zone detection may require file system access or similar
// operations unlikely to be available inside a sandbox. If v8 is run inside a
// sandbox, the host time zone has to be detected outside the sandbox
// separately.
pub type TimezoneCache_TimeZoneDetection = i32;
pub mod timezone_cache_time_zone_detection {
    pub const kSkip: i32 = 0;
    pub const kRedetect: i32 = 1;
}

impl TimezoneCache {
    // Called when tearing down the isolate
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}
