// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/date/date.cc, src/date/date.h

use std::ptr;
use crate::lib::math::{isfinite_f64, isnan_f64};
use crate::lib::string_view::string_view;
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::timezone_cache::{TimezoneCache, TimezoneCacheTimeZoneDetection};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, MAX_INT};
use crate::src::copies::base::small_vector::INLINE_SIZE_128;
use crate::src::date::dateparser::DateParser;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::numbers::conversions::{double_to_integer, fast_d2_i};
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::string::{ConsString, FlatContent, String};
use crate::src::strings::string_stream::{ObjectPrintMode, SmallStringOptimizedAllocator, StringAllocator, StringStream};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCache {
    pub vptr: *const rt::Table,
    /// Daylight Saving Time cache.
    pub cache: [CacheItem; DateCache::CACHE_SIZE as usize],
    pub cache_usage_counter: i32,
    pub before: *mut CacheItem,
    pub after: *mut CacheItem,
    pub local_offset_ms: i32,
    /// Year/Month/Day cache.
    pub ymd_valid: bool,
    pub ymd_days: i32,
    pub ymd_year: i32,
    pub ymd_month: i32,
    pub ymd_day: i32,
    /// Timezone name cache
    pub tz_name: *const i8,
    pub dst_tz_name: *const i8,
    pub tz_cache: *mut TimezoneCache,
}

/// Stores a segment of time where time zone offset does not change.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CacheItem {
    pub start_ms: isize,
    pub end_ms: isize,
    pub offset_ms: i32,
    pub last_used: i32,
}

impl DateCache {
    pub const MS_PER_MIN: i32 = 60 * 1000;

    pub const SEC_PER_DAY: i32 = 24 * 60 * 60;

    pub const MS_PER_DAY: isize = (Self::SEC_PER_DAY * 1000) as isize;

    pub const MS_PER_MONTH: isize = Self::MS_PER_DAY * 30;

    pub const MAX_EPOCH_TIME_IN_MS: isize = MAX_INT as isize * 1000;

    /// The largest time that can be stored in JSDate.
    pub const MAX_TIME_IN_MS: isize = 864000000 * 10000000;

    /// Conservative upper bound on time that can be stored in JSDate
    /// before UTC conversion.
    pub const MAX_TIME_BEFORE_UTC_IN_MS: isize = Self::MAX_TIME_IN_MS + Self::MS_PER_MONTH;

    /// Sentinel that denotes an invalid local offset.
    pub const INVALID_LOCAL_OFFSET_IN_MS: i32 = MAX_INT;

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DateCacheVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(DATE_CACHE_VTABLE);
        if !(*this).tz_cache.is_null() {
            TimezoneCache::delete((*this).tz_cache);
        }
        (*this).tz_cache = ptr::null_mut();
    }

    /// Computes floor(time_ms / MS_PER_DAY).
    #[inline]
    pub unsafe fn days_from_time(mut time_ms: isize) -> i32 {
        if time_ms < 0 {
            time_ms = time_ms.wrapping_sub(Self::MS_PER_DAY - 1);
        }
        (time_ms / Self::MS_PER_DAY) as i32
    }

    /// Computes modulo(time_ms, MS_PER_DAY) given that
    /// days = floor(time_ms / MS_PER_DAY).
    #[inline]
    pub unsafe fn time_in_day(time_ms: isize, days: i32) -> i32 {
        time_ms.wrapping_sub(days as isize * Self::MS_PER_DAY) as i32
    }

    /// Performs the success path of the ECMA 262 TimeClip operation (when the
    /// value is within the range, truncates it to an integer). Returns false if
    /// the value is outside the range, and should be clipped to NaN.
    /// ECMA 262 - https://tc39.es/ecma262/#sec-timeclip TimeClip (time)
    #[inline]
    pub unsafe fn try_time_clip(time: *mut f64) -> bool {
        if -Self::MAX_TIME_IN_MS as f64 <= *time && *time <= Self::MAX_TIME_IN_MS as f64 {
            // Inline the finite part of double_to_integer here, since the range check
            // already covers the non-finite checks.
            *time = if *time > 0.0 { rt::math::floor(*time) } else { rt::math::ceil(*time) } + 0.0;
            return true;
        }
        false
    }

    /// Given the number of days since the epoch, computes the weekday.
    /// ECMA 262 - 15.9.1.6.
    #[inline]
    pub unsafe fn weekday(this: *mut Self, days: i32) -> i32 {
        let result = days.wrapping_add(4) % 7;
        if result >= 0 { result } else { result + 7 }
    }

    #[inline]
    pub unsafe fn is_leap(this: *mut Self, year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }

    #[inline]
    pub unsafe fn local_timezone(this: *mut Self, mut time_ms: isize) -> *const i8 {
        if time_ms < 0 || time_ms > Self::MAX_EPOCH_TIME_IN_MS {
            time_ms = Self::equivalent_time(this, time_ms);
        }
        let is_dst = Self::daylight_savings_offset_in_ms(this, time_ms) != 0;
        let name: *mut *const i8 = if is_dst { &raw mut (*this).dst_tz_name } else { &raw mut (*this).tz_name };
        if (*name).is_null() {
            *name = TimezoneCache::local_timezone((*this).tz_cache, time_ms as f64);
        }
        *name
    }

    /// The offset of UTC from local time. Not always a whole number of minutes:
    /// local mean time offsets have second precision.
    #[inline]
    pub unsafe fn timezone_offset_ms(this: *mut Self, time_ms: isize) -> i32 {
        time_ms.wrapping_sub(Self::to_local(this, time_ms)) as i32
    }

    /// ECMA 262 - https://tc39.es/ecma262/#sec-timezoneestring
    #[inline]
    pub unsafe fn timezone_offset(this: *mut Self, time_ms: isize) -> i32 {
        Self::timezone_offset_ms(this, time_ms) / Self::MS_PER_MIN
    }

    /// ECMA 262 - https://tc39.es/ecma262/#sec-localtime-t
    /// LocalTime(t) = t + LocalTZA(t, true)
    #[inline]
    pub unsafe fn to_local(this: *mut Self, time_ms: isize) -> isize {
        time_ms.wrapping_add(Self::local_offset_in_ms(this, time_ms, true) as isize)
    }

    /// ECMA 262 - https://tc39.es/ecma262/#sec-utc-t
    /// UTC(t) = t - LocalTZA(t, false)
    #[inline]
    pub unsafe fn to_utc(this: *mut Self, time_ms: isize) -> isize {
        time_ms.wrapping_sub(Self::local_offset_in_ms(this, time_ms, false) as isize)
    }

    /// Computes a time equivalent to the given time according
    /// to ECMA 262 - 15.9.1.9.
    /// The issue here is that some library calls don't work right for dates
    /// that cannot be represented using a non-negative signed 32 bit integer
    /// (measured in whole seconds based on the 1970 epoch).
    /// We solve this by mapping the time to a year with same leap-year-ness
    /// and same starting day for the year. The ECMAscript specification says
    /// we must do this, but for compatibility with other browsers, we use
    /// the actual year if it is in the range 1970..2037
    #[inline]
    pub unsafe fn equivalent_time(this: *mut Self, time_ms: isize) -> isize {
        let days = Self::days_from_time(time_ms);
        let time_within_day_ms = time_ms.wrapping_sub(days as isize * Self::MS_PER_DAY) as i32;
        let mut year: i32 = 0;
        let mut month: i32 = 0;
        let mut day: i32 = 0;
        Self::year_month_day_from_days(this, days, &raw mut year, &raw mut month, &raw mut day);
        let new_days = Self::days_from_year_month(this, Self::equivalent_year(this, year), month)
            .wrapping_add(day)
            .wrapping_sub(1);
        new_days as isize * Self::MS_PER_DAY + time_within_day_ms as isize
    }

    /// Returns an equivalent year in the range [2008-2035] matching
    /// - leap year,
    /// - week day of first day.
    /// ECMA 262 - 15.9.1.9.
    #[inline]
    pub unsafe fn equivalent_year(this: *mut Self, year: i32) -> i32 {
        let week_day = Self::weekday(this, Self::days_from_year_month(this, year, 0));
        let recent_year: i32 = if Self::is_leap(this, year) { 1956 } else { 1967 } + week_day.wrapping_mul(12) % 28;
        // Find the year in the range 2008..2037 that is equivalent mod 28.
        // Add 3*28 to give a positive argument to the modulus operator.
        2008 + (recent_year + 3 * 28 - 2008) % 28
    }

    #[inline(always)]
    pub unsafe fn dyn_get_daylight_savings_offset_from_os(this: *mut Self, time_sec: isize) -> i32 {
        ((**(this as *const *const DateCacheVtable)).get_daylight_savings_offset_from_os)(this, time_sec)
    }

    /// These functions are virtual so that we can override them when testing.
    #[inline]
    pub unsafe fn get_daylight_savings_offset_from_os(this: *mut Self, time_sec: isize) -> i32 {
        let time_ms = time_sec.wrapping_mul(1000) as f64;
        rt::f64_to_i32(TimezoneCache::daylight_savings_offset((*this).tz_cache, time_ms))
    }

    /// The implementation relies on the fact that no time zones have more than one
    /// time zone offset change (including DST offset changes) per 19 days. In
    /// Egypt in 2010 they decided to suspend DST during Ramadan. This led to a
    /// short interval where DST is in effect from September 10 to September 30.
    pub const DEFAULT_TIME_ZONE_OFFSET_DELTA_IN_MS: i32 = 19 * Self::SEC_PER_DAY * 1000;

    pub const CACHE_SIZE: i32 = 32;

    /// Computes the daylight savings offset for the given time.
    /// ECMA 262 - 15.9.1.8
    #[inline]
    pub unsafe fn daylight_savings_offset_in_ms(this: *mut Self, time_ms: isize) -> i32 {
        let time_sec: i32 = if time_ms >= 0 && time_ms <= Self::MAX_EPOCH_TIME_IN_MS {
            (time_ms / 1000) as i32
        } else {
            (Self::equivalent_time(this, time_ms) / 1000) as i32
        };
        Self::dyn_get_daylight_savings_offset_from_os(this, time_sec as isize)
    }

    #[inline]
    pub unsafe fn invalid_segment(this: *mut Self, segment: *mut CacheItem) -> bool {
        (*segment).start_ms > (*segment).end_ms
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCacheVtable {
    pub destroy: unsafe fn(*mut DateCache),
    pub delete: unsafe fn(*mut DateCache),
    pub get_daylight_savings_offset_from_os: unsafe fn(*mut DateCache, isize) -> i32,
    pub get_local_offset_from_os: unsafe fn(*mut DateCache, isize, bool) -> i32,
}

impl rt::Destroy for DateCache {
    #[inline(always)]
    unsafe fn destroy(this: *mut DateCache) { DateCache::destroy(this) }
}

pub static DATE_CACHE_VTABLE: rt::Const<(rt::VTable<DateCacheVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DateCacheVtable {
        destroy: DateCache::destroy,
        delete: |p0| unsafe {
            DateCache::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_daylight_savings_offset_from_os: DateCache::get_daylight_savings_offset_from_os,
        get_local_offset_from_os: DateCache::get_local_offset_from_os,
    },
},));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToDateStringMode {
    LocalDate,
    LocalTime,
    LocalDateAndTime,
    UTCDateAndTime,
    ISODateAndTime,
}

pub const DAYS_IN4_YEARS: i32 = 4 * 365 + 1;

pub const DAYS_IN100_YEARS: i32 = 25 * DAYS_IN4_YEARS - 1;

pub const DAYS_IN400_YEARS: i32 = 4 * DAYS_IN100_YEARS + 1;

pub const DAYS1970TO2000: i32 = 30 * 365 + 7;

pub const DAYS_OFFSET: i32 = 1000 * DAYS_IN400_YEARS + 5 * DAYS_IN400_YEARS - DAYS1970TO2000;

pub const YEARS_OFFSET: i32 = 400000;

pub static DAYS_IN_MONTHS: rt::Const<[i8; 12]> = rt::Const::new([31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]);

impl DateCache {
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = rt::table!(DATE_CACHE_VTABLE);
        (*this).tz_cache = Intl::create_time_zone_cache();
        Self::reset_date_cache(this, TimezoneCacheTimeZoneDetection::Skip);
    }

    /// Clears cached timezone information and increments the cache stamp.
    pub unsafe fn reset_date_cache(this: *mut Self, time_zone_detection: TimezoneCacheTimeZoneDetection) {
        for i in 0..Self::CACHE_SIZE {
            Self::clear_segment(this, (&raw mut (*this).cache as *mut CacheItem).offset(i as isize));
        }
        (*this).cache_usage_counter = 0;
        (*this).before = &raw mut (*this).cache[0];
        (*this).after = &raw mut (*this).cache[1];
        (*this).ymd_valid = false;
        if !V8_FLAGS.icu_timezone_data.to_value() {
            (*this).local_offset_ms = Self::INVALID_LOCAL_OFFSET_IN_MS;
        }
        TimezoneCache::clear((*this).tz_cache, time_zone_detection);
        (*this).tz_name = ptr::null();
        (*this).dst_tz_name = ptr::null();
    }

    /// Makes the given segment invalid.
    #[inline]
    pub unsafe fn clear_segment(this: *mut Self, segment: *mut CacheItem) {
        (*segment).start_ms = 0;
        (*segment).end_ms = -1;
        (*segment).offset_ms = 0;
        (*segment).last_used = 0;
    }

    /// Given the number of days since the epoch, computes
    /// the corresponding year, month, and day.
    pub unsafe fn year_month_day_from_days(
        this: *mut Self,
        mut days: i32,
        year: *mut i32,
        month: *mut i32,
        day: *mut i32,
    ) {
        if (*this).ymd_valid {
            // Check conservatively if the given 'days' has
            // the same year and month as the cached 'days'.
            let new_day = (*this).ymd_day.wrapping_add(days.wrapping_sub((*this).ymd_days));
            if new_day >= 1 && new_day <= 28 {
                (*this).ymd_day = new_day;
                (*this).ymd_days = days;
                *year = (*this).ymd_year;
                *month = (*this).ymd_month;
                *day = new_day;
                return;
            }
        }
        let save_days = days;
        days = days.wrapping_add(DAYS_OFFSET);
        *year = 400 * (days / DAYS_IN400_YEARS) - YEARS_OFFSET;
        days %= DAYS_IN400_YEARS;
        rt::dcheck!(save_days == Self::days_from_year_month(this, *year, 0).wrapping_add(days));
        days = days.wrapping_sub(1);
        let yd1 = days / DAYS_IN100_YEARS;
        days %= DAYS_IN100_YEARS;
        *year = (*year).wrapping_add(100 * yd1);
        days = days.wrapping_add(1);
        let yd2 = days / DAYS_IN4_YEARS;
        days %= DAYS_IN4_YEARS;
        *year = (*year).wrapping_add(4 * yd2);
        days = days.wrapping_sub(1);
        let yd3 = days / 365;
        days %= 365;
        *year = (*year).wrapping_add(yd3);
        let is_leap = (yd1 == 0 || yd2 != 0) && yd3 == 0;
        rt::dcheck!(days >= -1);
        rt::dcheck!(is_leap || days >= 0);
        rt::dcheck!(days < 365 || (is_leap && days < 366));
        rt::dcheck!(is_leap == (*year % 4 == 0 && (*year % 100 != 0 || *year % 400 == 0)));
        rt::dcheck!(is_leap || Self::days_from_year_month(this, *year, 0).wrapping_add(days) == save_days);
        rt::dcheck!(
            !is_leap || Self::days_from_year_month(this, *year, 0).wrapping_add(days).wrapping_add(1) == save_days
        );
        days = days.wrapping_add(is_leap as i32);
        // Check if the date is after February.
        if days >= 31 + 28 + if is_leap { 1 } else { 0 } {
            days -= 31 + 28 + if is_leap { 1 } else { 0 };
            // Find the date starting from March.
            for i in 2..12i32 {
                if days < *(DAYS_IN_MONTHS.p() as *const i8).offset(i as isize) as i32 {
                    *month = i;
                    *day = days + 1;
                    break;
                }
                days = days.wrapping_sub(*(DAYS_IN_MONTHS.p() as *const i8).offset(i as isize) as i32);
            }
        } else {
            // Check January and February.
            if days < 31 {
                *month = 0;
                *day = days + 1;
            } else {
                *month = 1;
                *day = days - 31 + 1;
            }
        }
        rt::dcheck!(Self::days_from_year_month(this, *year, *month).wrapping_add(*day).wrapping_sub(1) == save_days);
        (*this).ymd_valid = true;
        (*this).ymd_year = *year;
        (*this).ymd_month = *month;
        (*this).ymd_day = *day;
        (*this).ymd_days = save_days;
    }

    /// Computes the number of days since the epoch for
    /// the first day of the given month in the given year.
    pub unsafe fn days_from_year_month(this: *mut Self, mut year: i32, mut month: i32) -> i32 {
        year = year.wrapping_add(month / 12);
        month %= 12;
        if month < 0 {
            year = year.wrapping_sub(1);
            month += 12;
        }
        rt::dcheck!(month >= 0);
        rt::dcheck!(month < 12);
        // year_delta is an arbitrary number such that:
        // a) year_delta = -1 (mod 400)
        // b) year + year_delta > 0 for years in the range defined by
        //    ECMA 262 - 15.9.1.1, i.e. upto 100,000,000 days on either side of
        //    Jan 1 1970. This is required so that we don't run into integer
        //    division of negative numbers.
        // c) there shouldn't be an overflow for 32-bit integers in the following
        //    operations.
        let year1 = year.wrapping_add(YEAR_DELTA);
        let day_from_year: i32 = 365i32
            .wrapping_mul(year1)
            .wrapping_add(year1 / 4)
            .wrapping_sub(year1 / 100)
            .wrapping_add(year1 / 400)
            .wrapping_sub(BASE_DAY);
        if year % 4 != 0 || (year % 100 == 0 && year % 400 != 0) {
            return day_from_year.wrapping_add(*(DAY_FROM_MONTH.p() as *const i32).offset(month as isize));
        }
        day_from_year.wrapping_add(*(DAY_FROM_MONTH_LEAP.p() as *const i32).offset(month as isize))
    }
}

pub static DAY_FROM_MONTH: rt::Const<[i32; 12]> =
    rt::Const::new([0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334]);

pub static DAY_FROM_MONTH_LEAP: rt::Const<[i32; 12]> =
    rt::Const::new([0, 31, 60, 91, 121, 152, 182, 213, 244, 274, 305, 335]);

/// year_delta is an arbitrary number such that:
/// a) year_delta = -1 (mod 400)
/// b) year + year_delta > 0 for years in the range defined by
///    ECMA 262 - 15.9.1.1, i.e. upto 100,000,000 days on either side of
///    Jan 1 1970. This is required so that we don't run into integer
///    division of negative numbers.
/// c) there shouldn't be an overflow for 32-bit integers in the following
///    operations.
pub const YEAR_DELTA: i32 = 399999;

pub const BASE_DAY: i32 =
    365 * (1970 + YEAR_DELTA) + (1970 + YEAR_DELTA) / 4 - (1970 + YEAR_DELTA) / 100 + (1970 + YEAR_DELTA) / 400;

impl DateCache {
    /// Breaks down the time value.
    pub unsafe fn break_down_time(
        this: *mut Self,
        time_ms: isize,
        year: *mut i32,
        month: *mut i32,
        day: *mut i32,
        weekday: *mut i32,
        hour: *mut i32,
        min: *mut i32,
        sec: *mut i32,
        ms: *mut i32,
    ) {
        let days = Self::days_from_time(time_ms);
        let time_in_day_ms = Self::time_in_day(time_ms, days);
        Self::year_month_day_from_days(this, days, year, month, day);
        *weekday = Self::weekday(this, days);
        *hour = time_in_day_ms / (60 * 60 * 1000);
        *min = time_in_day_ms / (60 * 1000) % 60;
        *sec = time_in_day_ms / 1000 % 60;
        *ms = time_in_day_ms % 1000;
    }

    #[inline(always)]
    pub unsafe fn dyn_get_local_offset_from_os(this: *mut Self, time_ms: isize, is_utc: bool) -> i32 {
        ((**(this as *const *const DateCacheVtable)).get_local_offset_from_os)(this, time_ms, is_utc)
    }

    /// Implements LocalTimeZonedjustment(t, isUTC)
    /// ECMA 262 - https://tc39.es/ecma262/#sec-local-time-zone-adjustment
    pub unsafe fn get_local_offset_from_os(this: *mut Self, mut time_ms: isize, is_utc: bool) -> i32 {
        let mut offset: f64;
        if V8_FLAGS.icu_timezone_data.to_value() {
            offset = TimezoneCache::local_time_offset((*this).tz_cache, time_ms as f64, is_utc);
        } else {
            // When ICU timezone data is not used, we need to compute the timezone
            // offset for a given local time.
            //
            // The following shows that using DST for (t - LocalTZA - hour) produces
            // correct conversion where LocalTZA is the timezone offset in winter (no
            // DST) and the timezone offset is assumed to have no historical change.
            // Note that it does not work for the past and the future if LocalTZA (no
            // DST) is different from the current LocalTZA (no DST). For instance,
            // this will break for Europe/Moscow in 2012 ~ 2013 because LocalTZA was
            // 4h instead of the current 3h (as of 2018).
            //
            // Consider transition to DST at local time L1.
            // Let L0 = L1 - hour, L2 = L1 + hour,
            //     U1 = UTC time that corresponds to L1,
            //     U0 = U1 - hour.
            // Transitioning to DST moves local clock one hour forward L1 => L2, so
            // U0 = UTC time that corresponds to L0 = L0 - LocalTZA,
            // U1 = UTC time that corresponds to L1 = L1 - LocalTZA,
            // U1 = UTC time that corresponds to L2 = L2 - LocalTZA - hour.
            // Note that DST(U0 - hour) = 0, DST(U0) = 0, DST(U1) = 1.
            // U0 = L0 - LocalTZA - DST(L0 - LocalTZA - hour),
            // U1 = L1 - LocalTZA - DST(L1 - LocalTZA - hour),
            // U1 = L2 - LocalTZA - DST(L2 - LocalTZA - hour).
            //
            // Consider transition from DST at local time L1.
            // Let L0 = L1 - hour,
            //     U1 = UTC time that corresponds to L1,
            //     U0 = U1 - hour, U2 = U1 + hour.
            // Transitioning from DST moves local clock one hour back L1 => L0, so
            // U0 = UTC time that corresponds to L0 (before transition)
            //    = L0 - LocalTZA - hour.
            // U1 = UTC time that corresponds to L0 (after transition)
            //    = L0 - LocalTZA = L1 - LocalTZA - hour
            // U2 = UTC time that corresponds to L1 = L1 - LocalTZA.
            // Note that DST(U0) = 1, DST(U1) = 0, DST(U2) = 0.
            // U0 = L0 - LocalTZA - DST(L0 - LocalTZA - hour) = L0 - LocalTZA - DST(U0).
            // U2 = L1 - LocalTZA - DST(L1 - LocalTZA - hour) = L1 - LocalTZA - DST(U1).
            // It is impossible to get U1 from local time.
            if (*this).local_offset_ms == Self::INVALID_LOCAL_OFFSET_IN_MS {
                // This gets the constant LocalTZA (arguments are ignored).
                (*this).local_offset_ms =
                    rt::f64_to_i32(TimezoneCache::local_time_offset((*this).tz_cache, time_ms as f64, is_utc));
            }
            offset = (*this).local_offset_ms as f64;
            if !is_utc {
                let ms_per_hour: i32 = 3600 * 1000;
                time_ms = rt::f64_to_isize(time_ms as f64 - (offset + ms_per_hour as f64));
            }
            offset += Self::daylight_savings_offset_in_ms(this, time_ms) as f64;
        }
        rt::dcheck!(offset < Self::INVALID_LOCAL_OFFSET_IN_MS as f64);
        rt::f64_to_i32(offset)
    }

    /// Extends the after segment with the given point or resets it
    /// if it starts later than the given time + kDefaultDSTDeltaInMs.
    #[inline]
    pub unsafe fn extend_the_after_segment(this: *mut Self, time_ms: isize, offset_ms: i32) {
        if !Self::invalid_segment(this, (*this).after)
            && (*(*this).after).offset_ms == offset_ms
            && (*(*this).after).start_ms.wrapping_sub(Self::DEFAULT_TIME_ZONE_OFFSET_DELTA_IN_MS as isize) <= time_ms
            && time_ms <= (*(*this).after).end_ms
        {
            // Extend the after segment.
            (*(*this).after).start_ms = time_ms;
        } else {
            // The after segment is either invalid or starts too late.
            if !Self::invalid_segment(this, (*this).after) {
                // If the after segment is valid, replace it with a new segment.
                (*this).after = Self::least_recently_used_cache_item(this, (*this).before);
            }
            (*(*this).after).start_ms = time_ms;
            (*(*this).after).end_ms = time_ms;
            (*(*this).after).offset_ms = offset_ms;
            (*this).cache_usage_counter = (*this).cache_usage_counter.wrapping_add(1);
            (*(*this).after).last_used = (*this).cache_usage_counter;
        }
    }

    /// ECMA 262 - https://tc39.es/ecma262/#sec-local-time-zone-adjustment
    pub unsafe fn local_offset_in_ms(this: *mut Self, time_ms: isize, is_utc: bool) -> i32 {
        if !is_utc {
            return Self::dyn_get_local_offset_from_os(this, time_ms, is_utc);
        }
        // Invalidate cache if the usage counter is close to overflow.
        // Note that cache_usage_counter is incremented less than ten times
        // in this function.
        if (*this).cache_usage_counter >= MAX_INT - 10 {
            (*this).cache_usage_counter = 0;
            for i in 0..Self::CACHE_SIZE {
                Self::clear_segment(this, (&raw mut (*this).cache as *mut CacheItem).offset(i as isize));
            }
        }
        // Optimistic fast check.
        if (*(*this).before).start_ms <= time_ms && time_ms <= (*(*this).before).end_ms {
            // Cache hit.
            (*this).cache_usage_counter = (*this).cache_usage_counter.wrapping_add(1);
            (*(*this).before).last_used = (*this).cache_usage_counter;
            return (*(*this).before).offset_ms;
        }
        Self::probe_cache(this, time_ms);
        rt::dcheck!(Self::invalid_segment(this, (*this).before) || (*(*this).before).start_ms <= time_ms);
        rt::dcheck!(Self::invalid_segment(this, (*this).after) || time_ms < (*(*this).after).start_ms);
        if Self::invalid_segment(this, (*this).before) {
            // Cache miss.
            (*(*this).before).start_ms = time_ms;
            (*(*this).before).end_ms = time_ms;
            (*(*this).before).offset_ms = Self::dyn_get_local_offset_from_os(this, time_ms, is_utc);
            (*this).cache_usage_counter = (*this).cache_usage_counter.wrapping_add(1);
            (*(*this).before).last_used = (*this).cache_usage_counter;
            return (*(*this).before).offset_ms;
        }
        if time_ms <= (*(*this).before).end_ms {
            // Cache hit.
            (*this).cache_usage_counter = (*this).cache_usage_counter.wrapping_add(1);
            (*(*this).before).last_used = (*this).cache_usage_counter;
            return (*(*this).before).offset_ms;
        }
        if time_ms.wrapping_sub(Self::DEFAULT_TIME_ZONE_OFFSET_DELTA_IN_MS as isize) > (*(*this).before).end_ms {
            // If the before segment ends too early, then just
            // query for the offset of the time_ms
            let offset_ms = Self::dyn_get_local_offset_from_os(this, time_ms, is_utc);
            Self::extend_the_after_segment(this, time_ms, offset_ms);
            // This swap helps the optimistic fast check in subsequent invocations.
            let temp = (*this).before;
            (*this).before = (*this).after;
            (*this).after = temp;
            return offset_ms;
        }
        // Now the time_ms is between
        // before->end_ms and before->end_ms + default time zone offset delta.
        // Update the usage counter of before since it is going to be used.
        (*this).cache_usage_counter = (*this).cache_usage_counter.wrapping_add(1);
        (*(*this).before).last_used = (*this).cache_usage_counter;
        // Check if after segment is invalid or starts too late.
        let new_after_start_ms =
            (*(*this).before).end_ms.wrapping_add(Self::DEFAULT_TIME_ZONE_OFFSET_DELTA_IN_MS as isize);
        if Self::invalid_segment(this, (*this).after) || new_after_start_ms <= (*(*this).after).start_ms {
            let new_offset_ms = Self::dyn_get_local_offset_from_os(this, new_after_start_ms, is_utc);
            Self::extend_the_after_segment(this, new_after_start_ms, new_offset_ms);
        } else {
            rt::dcheck!(!Self::invalid_segment(this, (*this).after));
            // Update the usage counter of after since it is going to be used.
            (*this).cache_usage_counter = (*this).cache_usage_counter.wrapping_add(1);
            (*(*this).after).last_used = (*this).cache_usage_counter;
        }
        // Now the time_ms is between before->end_ms and after->start_ms.
        // Only one daylight savings offset change can occur in this interval.

        if (*(*this).before).offset_ms == (*(*this).after).offset_ms {
            // Merge two segments if they have the same offset.
            (*(*this).before).end_ms = (*(*this).after).end_ms;
            Self::clear_segment(this, (*this).after);
            return (*(*this).before).offset_ms;
        }
        // Binary search for time zone offset change point,
        // but give up if we don't find it in five iterations.
        let mut i: i32 = 4;
        while i >= 0 {
            let delta = (*(*this).after).start_ms.wrapping_sub((*(*this).before).end_ms);
            let middle_sec: isize = if i == 0 { time_ms } else { (*(*this).before).end_ms.wrapping_add(delta / 2) };
            let offset_ms = Self::dyn_get_local_offset_from_os(this, middle_sec, is_utc);
            if (*(*this).before).offset_ms == offset_ms {
                (*(*this).before).end_ms = middle_sec;
                if time_ms <= (*(*this).before).end_ms {
                    return offset_ms;
                }
                // If we didn't return, we can't be in the last iteration.
                rt::dcheck!(i > 0);
            } else {
                rt::dcheck!((*(*this).after).offset_ms == offset_ms);
                (*(*this).after).start_ms = middle_sec;
                if time_ms >= (*(*this).after).start_ms {
                    // This swap helps the optimistic fast check in subsequent invocations.
                    let temp = (*this).before;
                    (*this).before = (*this).after;
                    (*this).after = temp;
                    return offset_ms;
                }
                // If we didn't return, we can't be in the last iteration.
                rt::dcheck!(i > 0);
            }
            i -= 1;
        }
        // During the last iteration, we set middle_sec = time_ms and return via one
        // of the two return statements above. Thus, we never end up here.
        unreachable!()
    }

    /// Sets the before and the after segments from the timezone offset cache
    /// such that the before segment starts earlier than the given time and the
    /// after segment start later than the given time. Both segments might be
    /// invalid. The last_used counters of the before and after are updated.
    pub unsafe fn probe_cache(this: *mut Self, time_ms: isize) {
        let mut before: *mut CacheItem = ptr::null_mut();
        let mut after: *mut CacheItem = ptr::null_mut();
        rt::dcheck!((*this).before != (*this).after);
        for i in 0..Self::CACHE_SIZE {
            if Self::invalid_segment(this, (&raw mut (*this).cache as *mut CacheItem).offset(i as isize)) {
                continue;
            }
            if (*(&raw mut (*this).cache as *mut CacheItem).offset(i as isize)).start_ms <= time_ms {
                if before.is_null()
                    || (*before).start_ms < (*(&raw mut (*this).cache as *mut CacheItem).offset(i as isize)).start_ms
                {
                    before = (&raw mut (*this).cache as *mut CacheItem).offset(i as isize);
                }
            } else if time_ms < (*(&raw mut (*this).cache as *mut CacheItem).offset(i as isize)).end_ms {
                if after.is_null()
                    || (*after).end_ms > (*(&raw mut (*this).cache as *mut CacheItem).offset(i as isize)).end_ms
                {
                    after = (&raw mut (*this).cache as *mut CacheItem).offset(i as isize);
                }
            }
        }
        // If before or after segments were not found,
        // then set them to any invalid segment.
        if before.is_null() {
            before = if Self::invalid_segment(this, (*this).before) {
                (*this).before
            } else {
                Self::least_recently_used_cache_item(this, after)
            };
        }
        if after.is_null() {
            after = if Self::invalid_segment(this, (*this).after) && before != (*this).after {
                (*this).after
            } else {
                Self::least_recently_used_cache_item(this, before)
            };
        }
        rt::dcheck!(!before.is_null());
        rt::dcheck!(!after.is_null());
        rt::dcheck!(before != after);
        rt::dcheck!(Self::invalid_segment(this, before) || (*before).start_ms <= time_ms);
        rt::dcheck!(Self::invalid_segment(this, after) || time_ms < (*after).start_ms);
        rt::dcheck!(
            Self::invalid_segment(this, before)
                || Self::invalid_segment(this, after)
                || (*before).end_ms < (*after).start_ms
        );
        (*this).before = before;
        (*this).after = after;
    }

    /// Finds the least recently used segment from the timezone offset cache that
    /// is not equal to the given 'skip' segment.
    pub unsafe fn least_recently_used_cache_item(this: *mut Self, skip: *mut CacheItem) -> *mut CacheItem {
        let mut result: *mut CacheItem = ptr::null_mut();
        for i in 0..Self::CACHE_SIZE {
            if (&raw mut (*this).cache as *mut CacheItem).offset(i as isize) == skip {
                continue;
            }
            if result.is_null()
                || (*result).last_used > (*(&raw mut (*this).cache as *mut CacheItem).offset(i as isize)).last_used
            {
                result = (&raw mut (*this).cache as *mut CacheItem).offset(i as isize);
            }
        }
        Self::clear_segment(this, result);
        result
    }
}

/// ES6 section 20.3.1.1 Time Values and Time Range
pub const MIN_YEAR: f64 = -1000000.0;

pub const MAX_YEAR: f64 = 1e06;

pub const MIN_MONTH: f64 = -10000000.0;

pub const MAX_MONTH: f64 = 1e07;

pub const MS_PER_DAY: f64 = 86400000.0;

pub const MS_PER_SECOND: f64 = 1000.0;

pub const MS_PER_MINUTE: f64 = 60000.0;

pub const MS_PER_HOUR: f64 = 3600000.0;

// Routines shared between Date and Temporal

/// ES6 section 20.3.1.14 MakeDate (day, time)
pub unsafe fn make_date(day: f64, time: f64) -> f64 {
    if isfinite_f64(day) && isfinite_f64(time) {
        return time + day * MS_PER_DAY;
    }
    f64::NAN
}

/// ES6 section 20.3.1.13 MakeDay (year, month, date)
pub unsafe fn make_day(year: f64, month: f64, date: f64) -> f64 {
    if MIN_YEAR <= year && year <= MAX_YEAR && (MIN_MONTH <= month && month <= MAX_MONTH) && isfinite_f64(date) {
        let mut y = fast_d2_i(year);
        let mut m = fast_d2_i(month);
        y = y.wrapping_add(m / 12);
        m %= 12;
        if m < 0 {
            m += 12;
            y = y.wrapping_sub(1);
        }
        rt::dcheck!(0 <= m);
        rt::dcheck!(m < 12);
        // MAKE_DAY_YEAR_DELTA is an arbitrary number such that:
        // a) MAKE_DAY_YEAR_DELTA = -1 (mod 400)
        // b) year + MAKE_DAY_YEAR_DELTA > 0 for years in the range defined by
        //    ECMA 262 - 15.9.1.1, i.e. upto 100,000,000 days on either side of
        //    Jan 1 1970. This is required so that we don't run into integer
        //    division of negative numbers.
        // c) there shouldn't be an overflow for 32-bit integers in the following
        //    operations.
        let mut day_from_year: i32 = 365i32
            .wrapping_mul(y.wrapping_add(MAKE_DAY_YEAR_DELTA))
            .wrapping_add(y.wrapping_add(MAKE_DAY_YEAR_DELTA) / 4)
            .wrapping_sub(y.wrapping_add(MAKE_DAY_YEAR_DELTA) / 100)
            .wrapping_add(y.wrapping_add(MAKE_DAY_YEAR_DELTA) / 400)
            .wrapping_sub(MAKE_DAY_BASE_DAY);
        if y % 4 != 0 || (y % 100 == 0 && y % 400 != 0) {
            day_from_year = day_from_year.wrapping_add(*(MAKE_DAY_DAY_FROM_MONTH.p() as *const i32).offset(m as isize));
        } else {
            day_from_year =
                day_from_year.wrapping_add(*(MAKE_DAY_DAY_FROM_MONTH_2.p() as *const i32).offset(m as isize));
        }
        return day_from_year.wrapping_sub(1) as f64 + double_to_integer(date);
    }
    f64::NAN
}

/// MAKE_DAY_YEAR_DELTA is an arbitrary number such that:
/// a) MAKE_DAY_YEAR_DELTA = -1 (mod 400)
/// b) year + MAKE_DAY_YEAR_DELTA > 0 for years in the range defined by
///    ECMA 262 - 15.9.1.1, i.e. upto 100,000,000 days on either side of
///    Jan 1 1970. This is required so that we don't run into integer
///    division of negative numbers.
/// c) there shouldn't be an overflow for 32-bit integers in the following
///    operations.
pub const MAKE_DAY_YEAR_DELTA: i32 = 399999;

pub const MAKE_DAY_BASE_DAY: i32 = 365 * (1970 + MAKE_DAY_YEAR_DELTA) + (1970 + MAKE_DAY_YEAR_DELTA) / 4
    - (1970 + MAKE_DAY_YEAR_DELTA) / 100
    + (1970 + MAKE_DAY_YEAR_DELTA) / 400;

pub static MAKE_DAY_DAY_FROM_MONTH: rt::Const<[i32; 12]> =
    rt::Const::new([0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334]);

pub static MAKE_DAY_DAY_FROM_MONTH_2: rt::Const<[i32; 12]> =
    rt::Const::new([0, 31, 60, 91, 121, 152, 182, 213, 244, 274, 305, 335]);

/// ES6 section 20.3.1.12 MakeTime (hour, min, sec, ms)
pub unsafe fn make_time(hour: f64, min: f64, sec: f64, ms: f64) -> f64 {
    if isfinite_f64(hour) && isfinite_f64(min) && isfinite_f64(sec) && isfinite_f64(ms) {
        let h = double_to_integer(hour);
        let m = double_to_integer(min);
        let s = double_to_integer(sec);
        let milli = double_to_integer(ms);
        return h * MS_PER_HOUR + m * MS_PER_MINUTE + s * MS_PER_SECOND + milli;
    }
    f64::NAN
}

pub static SHORT_WEEK_DAYS: rt::Global<[*const i8; 7]> = rt::Global::new([
    c"Sun".as_ptr(),
    c"Mon".as_ptr(),
    c"Tue".as_ptr(),
    c"Wed".as_ptr(),
    c"Thu".as_ptr(),
    c"Fri".as_ptr(),
    c"Sat".as_ptr(),
]);

pub static SHORT_MONTHS: rt::Global<[*const i8; 12]> = rt::Global::new([
    c"Jan".as_ptr(),
    c"Feb".as_ptr(),
    c"Mar".as_ptr(),
    c"Apr".as_ptr(),
    c"May".as_ptr(),
    c"Jun".as_ptr(),
    c"Jul".as_ptr(),
    c"Aug".as_ptr(),
    c"Sep".as_ptr(),
    c"Oct".as_ptr(),
    c"Nov".as_ptr(),
    c"Dec".as_ptr(),
]);

pub unsafe fn format_date_2(ret: *mut SmallVector<i8, 128>, format: *const i8) {
    SmallVector::construct::<{ INLINE_SIZE_128 }>(ret);
    let _buffer = rt::guard(ret);
    let mut allocator = SmallStringOptimizedAllocator::new(ret);
    let mut sstream =
        StringStream::new(&raw mut allocator as *mut StringAllocator, ObjectPrintMode::PrintObjectVerbose);
    StringStream::add(&raw mut sstream, string_view::from_value(format));
    SmallVector::resize(ret, StringStream::length(&raw const sstream) as usize);
    core::mem::forget(_buffer);
}

pub unsafe fn format_date_i32(
    ret: *mut SmallVector<i8, 128>,
    format: *const i8,
    args: *const i8,
    args_2: *const i8,
    args_3: i32,
    args_4: i32,
    args_5: i32,
    args_6: i32,
    args_7: i32,
    args_8: i8,
    args_9: i32,
    args_10: i32,
    args_11: *const i8,
) {
    SmallVector::construct::<{ INLINE_SIZE_128 }>(ret);
    let _buffer = rt::guard(ret);
    let mut allocator = SmallStringOptimizedAllocator::new(ret);
    let mut sstream =
        StringStream::new(&raw mut allocator as *mut StringAllocator, ObjectPrintMode::PrintObjectVerbose);
    StringStream::add_with_args_str_i32(
        &raw mut sstream,
        string_view::from_value(format),
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
        args_10,
        args_11,
    );
    SmallVector::resize(ret, StringStream::length(&raw const sstream) as usize);
    core::mem::forget(_buffer);
}

pub unsafe fn format_date_str(
    ret: *mut SmallVector<i8, 128>,
    format: *const i8,
    args: *const i8,
    args_2: *const i8,
    args_3: i32,
    args_4: i32,
) {
    SmallVector::construct::<{ INLINE_SIZE_128 }>(ret);
    let _buffer = rt::guard(ret);
    let mut allocator = SmallStringOptimizedAllocator::new(ret);
    let mut sstream =
        StringStream::new(&raw mut allocator as *mut StringAllocator, ObjectPrintMode::PrintObjectVerbose);
    StringStream::add_with_args_str_string_view(
        &raw mut sstream,
        string_view::from_value(format),
        args,
        args_2,
        args_3,
        args_4,
    );
    SmallVector::resize(ret, StringStream::length(&raw const sstream) as usize);
    core::mem::forget(_buffer);
}

pub unsafe fn format_date<Args0: Copy, Args3: Copy, Args6: Copy>(
    ret: *mut SmallVector<i8, 128>,
    format: *const i8,
    args: Args0,
    args_2: i32,
    args_3: Args0,
    args_4: Args3,
    args_5: i32,
    args_6: i32,
    args_7: Args6,
) where
    StringStream: Add<Args0, Args3, Args6>,
{
    SmallVector::construct::<{ INLINE_SIZE_128 }>(ret);
    let _buffer = rt::guard(ret);
    let mut allocator = SmallStringOptimizedAllocator::new(ret);
    let mut sstream =
        StringStream::new(&raw mut allocator as *mut StringAllocator, ObjectPrintMode::PrintObjectVerbose);
    <StringStream as Add<Args0, Args3, Args6>>::add(
        &raw mut sstream,
        string_view::from_value(format),
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
    );
    SmallVector::resize(ret, StringStream::length(&raw const sstream) as usize);
    core::mem::forget(_buffer);
}

pub trait Add<Args0, Args3, Args6>: Sized {
    unsafe fn add(
        this: *mut StringStream,
        format: string_view,
        args: Args0,
        args_2: i32,
        args_3: Args0,
        args_4: Args3,
        args_5: i32,
        args_6: i32,
        args_7: Args6,
    );
}

/// ES6 section 20.3.4.41.1 ToDateString(tv)
pub unsafe fn to_date_string(
    ret: *mut SmallVector<i8, 128>,
    time_val: f64,
    date_cache: *mut DateCache,
    mode: ToDateStringMode,
) {
    if isnan_f64(time_val) {
        format_date_2(ret, c"Invalid Date".as_ptr());
        return;
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms: isize = if matches!(mode, ToDateStringMode::UTCDateAndTime | ToDateStringMode::ISODateAndTime) {
        time_ms
    } else {
        DateCache::to_local(date_cache, time_ms)
    };
    let mut year: i32 = 0;
    let mut month: i32 = 0;
    let mut day: i32 = 0;
    let mut weekday: i32 = 0;
    let mut hour: i32 = 0;
    let mut min: i32 = 0;
    let mut sec: i32 = 0;
    let mut ms: i32 = 0;
    DateCache::break_down_time(
        date_cache,
        local_time_ms,
        &raw mut year,
        &raw mut month,
        &raw mut day,
        &raw mut weekday,
        &raw mut hour,
        &raw mut min,
        &raw mut sec,
        &raw mut ms,
    );
    let timezone_offset = DateCache::timezone_offset(date_cache, time_ms).wrapping_neg();
    let timezone_hour = timezone_offset.wrapping_abs() / 60;
    let timezone_min = timezone_offset.wrapping_abs() % 60;
    let local_timezone = DateCache::local_timezone(date_cache, time_ms);
    match mode {
        ToDateStringMode::LocalDate => {
            format_date_str(
                ret,
                if year < 0 { rt::literal(b"%s %s %02d %05d\0") } else { rt::literal(b"%s %s %02d %04d\0") }
                    as *const i8,
                *(SHORT_WEEK_DAYS.p() as *mut *const i8).offset(weekday as isize),
                *(SHORT_MONTHS.p() as *mut *const i8).offset(month as isize),
                day,
                year,
            );
        }
        ToDateStringMode::LocalTime => {
            format_date::<_, i8, _>(
                ret,
                c"%02d:%02d:%02d GMT%c%02d%02d (%s)".as_ptr(),
                hour,
                min,
                sec,
                if timezone_offset < 0 { b'-' as i8 } else { b'+' as i8 },
                timezone_hour,
                timezone_min,
                local_timezone,
            );
        }
        ToDateStringMode::LocalDateAndTime => {
            format_date_i32(
                ret,
                if year < 0 {
                    rt::literal(b"%s %s %02d %05d %02d:%02d:%02d GMT%c%02d%02d (%s)\0")
                } else {
                    rt::literal(b"%s %s %02d %04d %02d:%02d:%02d GMT%c%02d%02d (%s)\0")
                } as *const i8,
                *(SHORT_WEEK_DAYS.p() as *mut *const i8).offset(weekday as isize),
                *(SHORT_MONTHS.p() as *mut *const i8).offset(month as isize),
                day,
                year,
                hour,
                min,
                sec,
                if timezone_offset < 0 { b'-' as i8 } else { b'+' as i8 },
                timezone_hour,
                timezone_min,
                local_timezone,
            );
        }
        ToDateStringMode::UTCDateAndTime => {
            format_date(
                ret,
                if year < 0 {
                    rt::literal(b"%s, %02d %s %05d %02d:%02d:%02d GMT\0")
                } else {
                    rt::literal(b"%s, %02d %s %04d %02d:%02d:%02d GMT\0")
                } as *const i8,
                *(SHORT_WEEK_DAYS.p() as *mut *const i8).offset(weekday as isize),
                day,
                *(SHORT_MONTHS.p() as *mut *const i8).offset(month as isize),
                year,
                hour,
                min,
                sec,
            );
        }
        ToDateStringMode::ISODateAndTime => {
            if year >= 0 && year <= 9999 {
                format_date(
                    ret,
                    c"%04d-%02d-%02dT%02d:%02d:%02d.%03dZ".as_ptr(),
                    year,
                    month.wrapping_add(1),
                    day,
                    hour,
                    min,
                    sec,
                    ms,
                );
            } else if year < 0 {
                format_date(
                    ret,
                    c"-%06d-%02d-%02dT%02d:%02d:%02d.%03dZ".as_ptr(),
                    year.wrapping_neg(),
                    month.wrapping_add(1),
                    day,
                    hour,
                    min,
                    sec,
                    ms,
                );
                return;
            } else {
                format_date(
                    ret,
                    c"+%06d-%02d-%02dT%02d:%02d:%02d.%03dZ".as_ptr(),
                    year,
                    month.wrapping_add(1),
                    day,
                    hour,
                    min,
                    sec,
                    ms,
                );
                return;
            }
        }
    }
}

/// ES6 section 20.3.1.16 Date Time String Format
pub unsafe fn parse_date_time_string(isolate: *mut Isolate, mut str_: DirectHandle<String>) -> f64 {
    str_ = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, str_, AllocationType::Young);
    rt::local!(out, [f64; DateParser::OUTPUT_SIZE as usize]);
    let no_gc = DisallowGarbageCollection::new();
    let mut str_content = rt::room!(FlatContent);
    String::get_flat_content(&raw mut str_content, str_.arrow().arrow().arrow(), &raw const no_gc);
    let result: bool = if FlatContent::is_one_byte(&raw const str_content) {
        DateParser::parse(isolate, FlatContent::to_one_byte_vector(&raw const str_content), out as *mut f64)
    } else {
        DateParser::parse(isolate, FlatContent::to_uc16_vector(&raw const str_content), out as *mut f64)
    };
    if !result {
        return f64::NAN;
    }
    let day = make_day(
        (*out)[DateParser::YEAR as usize],
        (*out)[DateParser::MONTH as usize],
        (*out)[DateParser::DAY as usize],
    );
    let time = make_time(
        (*out)[DateParser::HOUR as usize],
        (*out)[DateParser::MINUTE as usize],
        (*out)[DateParser::SECOND as usize],
        (*out)[DateParser::MILLISECOND as usize],
    );
    let mut date = make_date(day, time);
    if isnan_f64((*out)[DateParser::UTC_OFFSET as usize]) {
        if date >= -DateCache::MAX_TIME_BEFORE_UTC_IN_MS as f64 && date <= DateCache::MAX_TIME_BEFORE_UTC_IN_MS as f64 {
            date = DateCache::to_utc(Isolate::date_cache(isolate), rt::f64_to_isize(date)) as f64;
        } else {
            return f64::NAN;
        }
    } else {
        date -= (*out)[DateParser::UTC_OFFSET as usize] * 1000.0;
    }
    if !DateCache::try_time_clip(&raw mut date) {
        return f64::NAN;
    }
    date
}
