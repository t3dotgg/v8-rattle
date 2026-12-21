// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/platform-posix-time.cc, src/base/platform/platform-posix-time.h

use std::ptr;
use crate::imports::{localtime_r, time};
use crate::lib::math::isnan_f64;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::src::base::platform::platform_posix::PosixTimezoneCache;
use crate::src::base::timezone_cache::TimezoneCacheTimeZoneDetection;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PosixDefaultTimezoneCache {
    pub base: PosixTimezoneCache,
}

rt::derives!(PosixDefaultTimezoneCache, base: PosixTimezoneCache);

impl PosixDefaultTimezoneCache {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: PosixTimezoneCache::new() };
        this.vptr = Ptr::new(rt::table!(POSIX_DEFAULT_TIMEZONE_CACHE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { PosixTimezoneCache::destroy(self); }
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
        type_info: ptr::null(),
        slots: PosixDefaultTimezoneCacheVtable {
            local_timezone: |p0, p1| unsafe { (*p0).local_timezone(p1).raw() as *const i8 },
            daylight_savings_offset: |p0, p1| unsafe {
                Ptr::new(p0 as *mut PosixTimezoneCache).daylight_savings_offset(p1)
            },
            local_time_offset: |p0, p1, p2| unsafe { (*p0).local_time_offset(p1, p2) },
            clear: |p0, p1| unsafe {
                Ptr::new(p0 as *mut PosixTimezoneCache).clear(TimezoneCacheTimeZoneDetection::from_raw(p1))
            },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl PosixDefaultTimezoneCache {
    pub unsafe fn local_timezone(&self, time: f64) -> Ptr<i8> {
        if isnan_f64(time) {
            return Ptr::new(rt::EMPTY.as_ptr());
        }
        let mut tv: isize = rt::f64_to_isize(rt::math::floor(time / PosixTimezoneCache::MS_PER_SECOND as f64));
        let mut tm = rt::room!(tm);
        let t = Ptr::new(localtime_r(tv.p().raw(), tm.p().raw()));
        if t.is_null() || t.tm_zone.is_null() {
            return Ptr::new(rt::EMPTY.as_ptr());
        }
        t.tm_zone
    }

    pub unsafe fn local_time_offset(&self, time_ms: f64, is_utc: bool) -> f64 {
        // Preserve the old behavior for non-ICU implementation by ignoring both
        // time_ms and is_utc.
        let mut tv = time(ptr::null_mut());
        let mut tm = rt::room!(tm);
        let t = Ptr::new(localtime_r(tv.p().raw(), tm.p().raw()));
        rt::dcheck!(!t.is_null());
        // tm_gmtoff includes any daylight savings offset, so subtract it.
        t.tm_gmtoff.wrapping_mul(PosixTimezoneCache::MS_PER_SECOND as isize).wrapping_sub(if t.tm_isdst > 0 {
            3600 * PosixTimezoneCache::MS_PER_SECOND
        } else {
            0i32
        } as isize) as f64
    }
}
