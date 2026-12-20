// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/platform-posix-time.cc, src/base/platform/platform-posix-time.h

use crate::imports::{localtime_r, time};
use crate::lib::__math::traits::isnan_f64;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::src::base::platform::platform_posix::PosixTimezoneCache;
use crate::src::base::timezone_cache::TimezoneCache_TimeZoneDetection;

impl PosixDefaultTimezoneCache {
    pub unsafe fn LocalTimezone(this: *mut Self, time: f64) -> *const i8 {
        if isnan_f64(time) {
            return rt::EMPTY.as_ptr();
        }
        let tv: isize = rt::f64_to_isize(rt::math::floor(time / PosixTimezoneCache::msPerSecond as f64));
        let mut tm = rt::room!(tm);
        let t = localtime_r(&raw const tv, &raw mut tm);
        if t.is_null() || (*t).tm_zone.is_null() {
            return rt::EMPTY.as_ptr();
        }
        (*t).tm_zone
    }

    pub unsafe fn LocalTimeOffset(this: *mut Self, time_ms: f64, is_utc: bool) -> f64 {
        // Preserve the old behavior for non-ICU implementation by ignoring both
        // time_ms and is_utc.
        let tv = time(std::ptr::null_mut::<isize>());
        let mut tm = rt::room!(tm);
        let t = localtime_r(&raw const tv, &raw mut tm);
        // tm_gmtoff includes any daylight savings offset, so subtract it.
        (*t).tm_gmtoff.wrapping_mul(PosixTimezoneCache::msPerSecond as isize).wrapping_sub(if (*t).tm_isdst > 0 {
            3600 * PosixTimezoneCache::msPerSecond
        } else {
            0i32
        } as isize) as f64
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PosixDefaultTimezoneCache_vtable {
    pub LocalTimezone: unsafe fn(*mut PosixDefaultTimezoneCache, f64) -> *const i8,
    pub DaylightSavingsOffset: unsafe fn(*mut PosixDefaultTimezoneCache, f64) -> f64,
    pub LocalTimeOffset: unsafe fn(*mut PosixDefaultTimezoneCache, f64, bool) -> f64,
    pub Clear: unsafe fn(*mut PosixDefaultTimezoneCache, TimezoneCache_TimeZoneDetection),
    pub destroy: unsafe fn(*mut PosixDefaultTimezoneCache),
    pub delete: unsafe fn(*mut PosixDefaultTimezoneCache),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PosixDefaultTimezoneCache {
    pub base: PosixTimezoneCache,
}

pub static PosixDefaultTimezoneCache_VTABLE: rt::Const<(rt::VTable<PosixDefaultTimezoneCache_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PosixDefaultTimezoneCache_vtable {
            LocalTimezone: PosixDefaultTimezoneCache::LocalTimezone,
            DaylightSavingsOffset: |p0, p1| unsafe {
                PosixTimezoneCache::DaylightSavingsOffset(p0 as *mut PosixTimezoneCache, p1)
            },
            LocalTimeOffset: PosixDefaultTimezoneCache::LocalTimeOffset,
            Clear: |p0, p1| unsafe { PosixTimezoneCache::Clear(p0 as *mut PosixTimezoneCache, p1) },
            destroy: PosixDefaultTimezoneCache::dtor,
            delete: |p0| unsafe {
                PosixDefaultTimezoneCache::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl PosixDefaultTimezoneCache {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: PosixTimezoneCache::new() };
        this.base.base.vptr = &raw const PosixDefaultTimezoneCache_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PosixTimezoneCache::dtor(this as *mut PosixTimezoneCache); }
}
