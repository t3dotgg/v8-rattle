// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/platform-posix-time.cc, src/base/platform/platform-posix-time.h

use crate::imports::{localtime_r, time};
use crate::lib::math::isnan_f64;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::src::base::platform::platform_posix::PosixTimezoneCache;
use crate::src::base::timezone_cache::TimezoneCacheTimeZoneDetection;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PosixDefaultTimezoneCache {
    pub base: PosixTimezoneCache,
}

impl PosixDefaultTimezoneCache {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: PosixTimezoneCache::new() };
        this.base.base.vptr = &raw const POSIX_DEFAULT_TIMEZONE_CACHE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PosixTimezoneCache::destroy(this as *mut PosixTimezoneCache); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PosixDefaultTimezoneCacheVtable {
    pub local_timezone: unsafe fn(*mut PosixDefaultTimezoneCache, f64) -> *const i8,
    pub daylight_savings_offset: unsafe fn(*mut PosixDefaultTimezoneCache, f64) -> f64,
    pub local_time_offset: unsafe fn(*mut PosixDefaultTimezoneCache, f64, bool) -> f64,
    pub clear: unsafe fn(*mut PosixDefaultTimezoneCache, i32),
    pub destroy: unsafe fn(*mut PosixDefaultTimezoneCache),
    pub delete: unsafe fn(*mut PosixDefaultTimezoneCache),
}

pub static POSIX_DEFAULT_TIMEZONE_CACHE_VTABLE: rt::Const<(rt::VTable<PosixDefaultTimezoneCacheVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PosixDefaultTimezoneCacheVtable {
            local_timezone: PosixDefaultTimezoneCache::local_timezone,
            daylight_savings_offset: |p0, p1| unsafe {
                PosixTimezoneCache::daylight_savings_offset(p0 as *mut PosixTimezoneCache, p1)
            },
            local_time_offset: PosixDefaultTimezoneCache::local_time_offset,
            clear: |p0, p1| unsafe {
                PosixTimezoneCache::clear(
                    p0 as *mut PosixTimezoneCache,
                    TimezoneCacheTimeZoneDetection::time_zone_detection(p1),
                )
            },
            destroy: PosixDefaultTimezoneCache::destroy,
            delete: |p0| unsafe {
                PosixDefaultTimezoneCache::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl PosixDefaultTimezoneCache {
    pub unsafe fn local_timezone(this: *mut Self, time: f64) -> *const i8 {
        if isnan_f64(time) {
            return rt::EMPTY.as_ptr();
        }
        let tv: isize = rt::f64_to_isize(rt::math::floor(time / PosixTimezoneCache::MS_PER_SECOND as f64));
        let mut tm = rt::room!(tm);
        let t = localtime_r(&raw const tv, &raw mut tm);
        if t.is_null() || (*t).tm_zone.is_null() {
            return rt::EMPTY.as_ptr();
        }
        (*t).tm_zone
    }

    pub unsafe fn local_time_offset(this: *mut Self, time_ms: f64, is_utc: bool) -> f64 {
        // Preserve the old behavior for non-ICU implementation by ignoring both
        // time_ms and is_utc.
        let tv = time(std::ptr::null_mut::<isize>());
        let mut tm = rt::room!(tm);
        let t = localtime_r(&raw const tv, &raw mut tm);
        // tm_gmtoff includes any daylight savings offset, so subtract it.
        (*t).tm_gmtoff.wrapping_mul(PosixTimezoneCache::MS_PER_SECOND as isize).wrapping_sub(if (*t).tm_isdst > 0 {
            3600 * PosixTimezoneCache::MS_PER_SECOND
        } else {
            0i32
        } as isize) as f64
    }
}
