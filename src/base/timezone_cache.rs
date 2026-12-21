// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/timezone-cache.h

use std::ptr;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimezoneCache {
    pub vptr: Ptr<rt::Table>,
}

impl TimezoneCache {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TIMEZONE_CACHE_VTABLE)) } }
}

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

impl TimezoneCache {
    /// Short name of the local timezone (e.g., EST)
    #[inline(always)]
    pub unsafe fn local_timezone(&self, time_ms: f64) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<TimezoneCacheVtable>>()).local_timezone)(self.p().raw(), time_ms))
    }

    /// https://tc39.es/ecma262/#sec-daylight-saving-time-adjustment
    /// Daylight Saving Time Adjustment
    #[inline(always)]
    pub unsafe fn daylight_savings_offset(&self, time_ms: f64) -> f64 {
        ((*self.p().cast::<Ptr<TimezoneCacheVtable>>()).daylight_savings_offset)(self.p().raw(), time_ms)
    }

    /// https://tc39.es/ecma262/#sec-local-time-zone-adjustment
    /// Local Time Zone Adjustment
    ///
    /// https://github.com/tc39/ecma262/pull/778
    #[inline(always)]
    pub unsafe fn local_time_offset(&self, time_ms: f64, is_utc: bool) -> f64 {
        ((*self.p().cast::<Ptr<TimezoneCacheVtable>>()).local_time_offset)(self.p().raw(), time_ms, is_utc)
    }
}

impl TimezoneCacheTimeZoneDetection {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Skip as i32 || number > Self::Redetect as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl TimezoneCache {
    /// Called when the local timezone changes
    #[inline(always)]
    pub unsafe fn clear(&self, time_zone_detection: TimezoneCacheTimeZoneDetection) {
        ((*self.p().cast::<Ptr<TimezoneCacheVtable>>()).clear)(self.p().raw(), time_zone_detection as i32)
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TimezoneCacheVtable>>()).delete)(self.p().raw()) }

    /// Called when tearing down the isolate
    #[inline]
    pub unsafe fn destroy(&self) {}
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
    type_info: ptr::null(),
    slots: TimezoneCacheVtable {
        local_timezone: |p0, p1| rt::pure_virtual(),
        daylight_savings_offset: |p0, p1| rt::pure_virtual(),
        local_time_offset: |p0, p1, p2| rt::pure_virtual(),
        clear: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));
