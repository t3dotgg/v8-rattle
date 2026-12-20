// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/date/date.cc, src/date/date.h

use crate::lib::__math::traits::{isfinite_f64, isnan_f64};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{SmallVector_i8_128, base_kInlineSize_2d434};
use crate::src::base::timezone_cache::{
    TimezoneCache, TimezoneCache_TimeZoneDetection, TimezoneCache_vtable, timezone_cache_time_zone_detection,
};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{allocation_type, kMaxInt};
use crate::src::date::dateparser::DateParser;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::numbers::conversions::{DoubleToInteger, FastD2I};
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::string::{String_, String__FlatContent};
use crate::src::strings::string_stream::{SmallStringOptimizedAllocator_128, StringAllocator, StringStream};

pub const kDaysIn4Years: i32 = 4 * 365 + 1;

pub const kDaysIn100Years: i32 = 25 * kDaysIn4Years - 1;

pub const kDaysIn400Years: i32 = 4 * kDaysIn100Years + 1;

pub const kDays1970to2000: i32 = 30 * 365 + 7;

pub const kDaysOffset: i32 = 1000 * kDaysIn400Years + 5 * kDaysIn400Years - kDays1970to2000;

pub const kYearsOffset: i32 = 400000;

pub static kDaysInMonths: rt::Const<[i8; 12]> = rt::Const::new([31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]);

impl DateCache {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const DateCache_VTABLE.0.0.slots as *const rt::Table;
        (*this).tz_cache_ = Intl::CreateTimeZoneCache();
        Self::ResetDateCache(this, timezone_cache_time_zone_detection::kSkip);
    }

    /// Clears cached timezone information and increments the cache stamp.
    pub unsafe fn ResetDateCache(this: *mut Self, time_zone_detection: TimezoneCache_TimeZoneDetection) {
        for i in 0..Self::kCacheSize {
            Self::ClearSegment(this, (&raw mut (*this).cache_ as *mut DateCache_CacheItem).offset(i as isize));
        }
        (*this).cache_usage_counter_ = 0;
        (*this).before_ = &raw mut (*this).cache_[0];
        (*this).after_ = &raw mut (*this).cache_[1];
        (*this).ymd_valid_ = false;
        if !(*v8_flags.p()).icu_timezone_data.to_bool() {
            (*this).local_offset_ms_ = Self::kInvalidLocalOffsetInMs;
        }
        ((**((*this).tz_cache_ as *const *const TimezoneCache_vtable)).Clear)((*this).tz_cache_, time_zone_detection);
        (*this).tz_name_ = std::ptr::null::<i8>();
        (*this).dst_tz_name_ = std::ptr::null::<i8>();
    }

    /// Makes the given segment invalid.
    #[inline]
    pub unsafe fn ClearSegment(this: *mut Self, segment: *mut DateCache_CacheItem) {
        (*segment).start_ms = 0;
        (*segment).end_ms = -1;
        (*segment).offset_ms = 0;
        (*segment).last_used = 0;
    }

    /// Given the number of days since the epoch, computes
    /// the corresponding year, month, and day.
    pub unsafe fn YearMonthDayFromDays(this: *mut Self, mut days: i32, year: *mut i32, month: *mut i32, day: *mut i32) {
        if (*this).ymd_valid_ {
            // Check conservatively if the given 'days' has
            // the same year and month as the cached 'days'.
            let new_day = (*this).ymd_day_.wrapping_add(days.wrapping_sub((*this).ymd_days_));
            if new_day >= 1 && new_day <= 28 {
                (*this).ymd_day_ = new_day;
                (*this).ymd_days_ = days;
                *year = (*this).ymd_year_;
                *month = (*this).ymd_month_;
                *day = new_day;
                return;
            }
        }
        let save_days = days;
        days = days.wrapping_add(kDaysOffset);
        *year = 400i32.wrapping_mul(days / kDaysIn400Years).wrapping_sub(kYearsOffset);
        days = days % kDaysIn400Years;
        days = days.wrapping_sub(1);
        let yd1 = days / kDaysIn100Years;
        days = days % kDaysIn100Years;
        *year = (*year).wrapping_add(100i32.wrapping_mul(yd1));
        days = days.wrapping_add(1);
        let yd2 = days / kDaysIn4Years;
        days = days % kDaysIn4Years;
        *year = (*year).wrapping_add(4i32.wrapping_mul(yd2));
        days = days.wrapping_sub(1);
        let yd3 = days / 365;
        days = days % 365;
        *year = (*year).wrapping_add(yd3);
        let is_leap = (yd1 == 0 || yd2 != 0) && yd3 == 0;
        days = days.wrapping_add(is_leap as i32);
        // Check if the date is after February.
        if days >= (31i32 + 28).wrapping_add(if is_leap { 1 } else { 0 }) {
            days = days.wrapping_sub((31i32 + 28).wrapping_add(if is_leap { 1 } else { 0 }));
            // Find the date starting from March.
            for i in 2..12i32 {
                if days < *(kDaysInMonths.p() as *const i8).offset(i as isize) as i32 {
                    *month = i;
                    *day = days.wrapping_add(1);
                    break;
                }
                days = days.wrapping_sub(*(kDaysInMonths.p() as *const i8).offset(i as isize) as i32);
            }
        } else {
            // Check January and February.
            if days < 31 {
                *month = 0;
                *day = days.wrapping_add(1);
            } else {
                *month = 1;
                *day = days.wrapping_sub(31).wrapping_add(1);
            }
        }
        (*this).ymd_valid_ = true;
        (*this).ymd_year_ = *year;
        (*this).ymd_month_ = *month;
        (*this).ymd_day_ = *day;
        (*this).ymd_days_ = save_days;
    }

    /// Computes the number of days since the epoch for
    /// the first day of the given month in the given year.
    pub unsafe fn DaysFromYearMonth(this: *mut Self, mut year: i32, mut month: i32) -> i32 {
        year = year.wrapping_add(month / 12);
        month = month % 12;
        if month < 0 {
            year = year.wrapping_sub(1);
            month = month.wrapping_add(12);
        }
        // year_delta is an arbitrary number such that:
        // a) year_delta = -1 (mod 400)
        // b) year + year_delta > 0 for years in the range defined by
        //    ECMA 262 - 15.9.1.1, i.e. upto 100,000,000 days on either side of
        //    Jan 1 1970. This is required so that we don't run into integer
        //    division of negative numbers.
        // c) there shouldn't be an overflow for 32-bit integers in the following
        //    operations.
        let year1 = year.wrapping_add(DateCache_DaysFromYearMonth_year_delta);
        let day_from_year: i32 = 365i32
            .wrapping_mul(year1)
            .wrapping_add(year1 / 4)
            .wrapping_sub(year1 / 100)
            .wrapping_add(year1 / 400)
            .wrapping_sub(DateCache_DaysFromYearMonth_base_day);
        if year % 4 != 0 || (year % 100 == 0 && year % 400 != 0) {
            return day_from_year
                .wrapping_add(*(DateCache_DaysFromYearMonth_day_from_month.p() as *const i32).offset(month as isize));
        }
        day_from_year
            .wrapping_add(*(DateCache_DaysFromYearMonth_day_from_month_leap.p() as *const i32).offset(month as isize))
    }
}

pub static DateCache_DaysFromYearMonth_day_from_month: rt::Const<[i32; 12]> =
    rt::Const::new([0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334]);

pub static DateCache_DaysFromYearMonth_day_from_month_leap: rt::Const<[i32; 12]> =
    rt::Const::new([0, 31, 60, 91, 121, 152, 182, 213, 244, 274, 305, 335]);

/// year_delta is an arbitrary number such that:
/// a) year_delta = -1 (mod 400)
/// b) year + year_delta > 0 for years in the range defined by
///    ECMA 262 - 15.9.1.1, i.e. upto 100,000,000 days on either side of
///    Jan 1 1970. This is required so that we don't run into integer
///    division of negative numbers.
/// c) there shouldn't be an overflow for 32-bit integers in the following
///    operations.
pub const DateCache_DaysFromYearMonth_year_delta: i32 = 399999;

pub const DateCache_DaysFromYearMonth_base_day: i32 = 365 * (1970 + DateCache_DaysFromYearMonth_year_delta)
    + (1970 + DateCache_DaysFromYearMonth_year_delta) / 4
    - (1970 + DateCache_DaysFromYearMonth_year_delta) / 100
    + (1970 + DateCache_DaysFromYearMonth_year_delta) / 400;

impl DateCache {
    /// Breaks down the time value.
    pub unsafe fn BreakDownTime(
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
        let days = Self::DaysFromTime(time_ms);
        let time_in_day_ms = Self::TimeInDay(time_ms, days);
        Self::YearMonthDayFromDays(this, days, year, month, day);
        *weekday = Self::Weekday(this, days);
        *hour = time_in_day_ms / (60 * 60 * 1000);
        *min = time_in_day_ms / (60 * 1000) % 60;
        *sec = time_in_day_ms / 1000 % 60;
        *ms = time_in_day_ms % 1000;
    }

    /// Implements LocalTimeZonedjustment(t, isUTC)
    /// ECMA 262 - https://tc39.es/ecma262/#sec-local-time-zone-adjustment
    pub unsafe fn GetLocalOffsetFromOS(this: *mut Self, mut time_ms: isize, is_utc: bool) -> i32 {
        let mut offset: f64;
        if (*v8_flags.p()).icu_timezone_data.to_bool() {
            offset = ((**((*this).tz_cache_ as *const *const TimezoneCache_vtable)).LocalTimeOffset)(
                (*this).tz_cache_,
                time_ms as f64,
                is_utc,
            );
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
            if (*this).local_offset_ms_ == Self::kInvalidLocalOffsetInMs {
                // This gets the constant LocalTZA (arguments are ignored).
                (*this).local_offset_ms_ = rt::f64_to_i32(((**((*this).tz_cache_
                    as *const *const TimezoneCache_vtable))
                    .LocalTimeOffset)(
                    (*this).tz_cache_, time_ms as f64, is_utc
                ));
            }
            offset = (*this).local_offset_ms_ as f64;
            if !is_utc {
                let kMsPerHour: i32 = 3600 * 1000;
                time_ms = rt::f64_to_isize(time_ms as f64 - (offset + kMsPerHour as f64));
            }
            offset += Self::DaylightSavingsOffsetInMs(this, time_ms) as f64;
        }
        rt::f64_to_i32(offset)
    }

    /// Extends the after_ segment with the given point or resets it
    /// if it starts later than the given time + kDefaultDSTDeltaInMs.
    #[inline]
    pub unsafe fn ExtendTheAfterSegment(this: *mut Self, time_ms: isize, offset_ms: i32) {
        if !Self::InvalidSegment(this, (*this).after_)
            && (*(*this).after_).offset_ms == offset_ms
            && (*(*this).after_).start_ms.wrapping_sub(Self::kDefaultTimeZoneOffsetDeltaInMs as isize) <= time_ms
            && time_ms <= (*(*this).after_).end_ms
        {
            // Extend the after_ segment.
            (*(*this).after_).start_ms = time_ms;
        } else {
            // The after_ segment is either invalid or starts too late.
            if !Self::InvalidSegment(this, (*this).after_) {
                // If the after_ segment is valid, replace it with a new segment.
                (*this).after_ = Self::LeastRecentlyUsedCacheItem(this, (*this).before_);
            }
            (*(*this).after_).start_ms = time_ms;
            (*(*this).after_).end_ms = time_ms;
            (*(*this).after_).offset_ms = offset_ms;
            (*this).cache_usage_counter_ = (*this).cache_usage_counter_.wrapping_add(1);
            (*(*this).after_).last_used = (*this).cache_usage_counter_;
        }
    }

    /// ECMA 262 - https://tc39.es/ecma262/#sec-local-time-zone-adjustment
    pub unsafe fn LocalOffsetInMs(this: *mut Self, time_ms: isize, is_utc: bool) -> i32 {
        if !is_utc {
            return ((**(this as *const *const DateCache_vtable)).GetLocalOffsetFromOS)(this, time_ms, is_utc);
        }
        // Invalidate cache if the usage counter is close to overflow.
        // Note that cache_usage_counter is incremented less than ten times
        // in this function.
        if (*this).cache_usage_counter_ >= kMaxInt - 10 {
            (*this).cache_usage_counter_ = 0;
            for i in 0..Self::kCacheSize {
                Self::ClearSegment(this, (&raw mut (*this).cache_ as *mut DateCache_CacheItem).offset(i as isize));
            }
        }
        // Optimistic fast check.
        if (*(*this).before_).start_ms <= time_ms && time_ms <= (*(*this).before_).end_ms {
            // Cache hit.
            (*this).cache_usage_counter_ = (*this).cache_usage_counter_.wrapping_add(1);
            (*(*this).before_).last_used = (*this).cache_usage_counter_;
            return (*(*this).before_).offset_ms;
        }
        Self::ProbeCache(this, time_ms);
        if Self::InvalidSegment(this, (*this).before_) {
            // Cache miss.
            (*(*this).before_).start_ms = time_ms;
            (*(*this).before_).end_ms = time_ms;
            (*(*this).before_).offset_ms =
                ((**(this as *const *const DateCache_vtable)).GetLocalOffsetFromOS)(this, time_ms, is_utc);
            (*this).cache_usage_counter_ = (*this).cache_usage_counter_.wrapping_add(1);
            (*(*this).before_).last_used = (*this).cache_usage_counter_;
            return (*(*this).before_).offset_ms;
        }
        if time_ms <= (*(*this).before_).end_ms {
            // Cache hit.
            (*this).cache_usage_counter_ = (*this).cache_usage_counter_.wrapping_add(1);
            (*(*this).before_).last_used = (*this).cache_usage_counter_;
            return (*(*this).before_).offset_ms;
        }
        if time_ms.wrapping_sub(Self::kDefaultTimeZoneOffsetDeltaInMs as isize) > (*(*this).before_).end_ms {
            // If the before_ segment ends too early, then just
            // query for the offset of the time_ms
            let offset_ms: i32 =
                ((**(this as *const *const DateCache_vtable)).GetLocalOffsetFromOS)(this, time_ms, is_utc);
            Self::ExtendTheAfterSegment(this, time_ms, offset_ms);
            // This swap helps the optimistic fast check in subsequent invocations.
            let temp = (*this).before_;
            (*this).before_ = (*this).after_;
            (*this).after_ = temp;
            return offset_ms;
        }
        // Now the time_ms is between
        // before_->end_ms and before_->end_ms + default time zone offset delta.
        // Update the usage counter of before_ since it is going to be used.
        (*this).cache_usage_counter_ = (*this).cache_usage_counter_.wrapping_add(1);
        (*(*this).before_).last_used = (*this).cache_usage_counter_;
        // Check if after_ segment is invalid or starts too late.
        let new_after_start_ms = (*(*this).before_).end_ms.wrapping_add(Self::kDefaultTimeZoneOffsetDeltaInMs as isize);
        if Self::InvalidSegment(this, (*this).after_) || new_after_start_ms <= (*(*this).after_).start_ms {
            let new_offset_ms: i32 =
                ((**(this as *const *const DateCache_vtable)).GetLocalOffsetFromOS)(this, new_after_start_ms, is_utc);
            Self::ExtendTheAfterSegment(this, new_after_start_ms, new_offset_ms);
        } else {
            // Update the usage counter of after_ since it is going to be used.
            (*this).cache_usage_counter_ = (*this).cache_usage_counter_.wrapping_add(1);
            (*(*this).after_).last_used = (*this).cache_usage_counter_;
        }
        // Now the time_ms is between before_->end_ms and after_->start_ms.
        // Only one daylight savings offset change can occur in this interval.

        if (*(*this).before_).offset_ms == (*(*this).after_).offset_ms {
            // Merge two segments if they have the same offset.
            (*(*this).before_).end_ms = (*(*this).after_).end_ms;
            Self::ClearSegment(this, (*this).after_);
            return (*(*this).before_).offset_ms;
        }
        // Binary search for time zone offset change point,
        // but give up if we don't find it in five iterations.
        let mut i: i32 = 4;
        while i >= 0 {
            let delta = (*(*this).after_).start_ms.wrapping_sub((*(*this).before_).end_ms);
            let middle_sec: isize = if i == 0 { time_ms } else { (*(*this).before_).end_ms.wrapping_add(delta / 2) };
            let offset_ms: i32 =
                ((**(this as *const *const DateCache_vtable)).GetLocalOffsetFromOS)(this, middle_sec, is_utc);
            if (*(*this).before_).offset_ms == offset_ms {
                (*(*this).before_).end_ms = middle_sec;
                if time_ms <= (*(*this).before_).end_ms {
                    return offset_ms;
                }
                // If we didn't return, we can't be in the last iteration.
            } else {
                (*(*this).after_).start_ms = middle_sec;
                if time_ms >= (*(*this).after_).start_ms {
                    // This swap helps the optimistic fast check in subsequent invocations.
                    let temp = (*this).before_;
                    (*this).before_ = (*this).after_;
                    (*this).after_ = temp;
                    return offset_ms;
                }
                // If we didn't return, we can't be in the last iteration.
            }
            i = i.wrapping_sub(1);
        }
        // During the last iteration, we set middle_sec = time_ms and return via one
        // of the two return statements above. Thus, we never end up here.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Sets the before_ and the after_ segments from the timezone offset cache
    /// such that the before_ segment starts earlier than the given time and the
    /// after_ segment start later than the given time. Both segments might be
    /// invalid. The last_used counters of the before_ and after_ are updated.
    pub unsafe fn ProbeCache(this: *mut Self, time_ms: isize) {
        let mut before: *mut DateCache_CacheItem = std::ptr::null_mut::<DateCache_CacheItem>();
        let mut after: *mut DateCache_CacheItem = std::ptr::null_mut::<DateCache_CacheItem>();
        for i in 0..Self::kCacheSize {
            if Self::InvalidSegment(this, (&raw mut (*this).cache_ as *mut DateCache_CacheItem).offset(i as isize)) {
                continue;
            }
            if (*(&raw mut (*this).cache_ as *mut DateCache_CacheItem).offset(i as isize)).start_ms <= time_ms {
                if before.is_null()
                    || (*before).start_ms
                        < (*(&raw mut (*this).cache_ as *mut DateCache_CacheItem).offset(i as isize)).start_ms
                {
                    before = (&raw mut (*this).cache_ as *mut DateCache_CacheItem).offset(i as isize);
                }
            } else if time_ms < (*(&raw mut (*this).cache_ as *mut DateCache_CacheItem).offset(i as isize)).end_ms {
                if after.is_null()
                    || (*after).end_ms
                        > (*(&raw mut (*this).cache_ as *mut DateCache_CacheItem).offset(i as isize)).end_ms
                {
                    after = (&raw mut (*this).cache_ as *mut DateCache_CacheItem).offset(i as isize);
                }
            }
        }
        // If before or after segments were not found,
        // then set them to any invalid segment.
        if before.is_null() {
            before = if Self::InvalidSegment(this, (*this).before_) {
                (*this).before_
            } else {
                Self::LeastRecentlyUsedCacheItem(this, after)
            };
        }
        if after.is_null() {
            after = if Self::InvalidSegment(this, (*this).after_) && before != (*this).after_ {
                (*this).after_
            } else {
                Self::LeastRecentlyUsedCacheItem(this, before)
            };
        }
        (*this).before_ = before;
        (*this).after_ = after;
    }

    /// Finds the least recently used segment from the timezone offset cache that
    /// is not equal to the given 'skip' segment.
    pub unsafe fn LeastRecentlyUsedCacheItem(
        this: *mut Self,
        skip: *mut DateCache_CacheItem,
    ) -> *mut DateCache_CacheItem {
        let mut result: *mut DateCache_CacheItem = std::ptr::null_mut::<DateCache_CacheItem>();
        for i in 0..Self::kCacheSize {
            if (&raw mut (*this).cache_ as *mut DateCache_CacheItem).offset(i as isize) == skip {
                continue;
            }
            if result.is_null()
                || (*result).last_used
                    > (*(&raw mut (*this).cache_ as *mut DateCache_CacheItem).offset(i as isize)).last_used
            {
                result = (&raw mut (*this).cache_ as *mut DateCache_CacheItem).offset(i as isize);
            }
        }
        Self::ClearSegment(this, result);
        result
    }
}

/// ES6 section 20.3.1.1 Time Values and Time Range
pub const kMinYear: f64 = -1000000.0;

pub const kMaxYear: f64 = 1e06;

pub const kMinMonth: f64 = -10000000.0;

pub const kMaxMonth: f64 = 1e07;

pub const kMsPerDay: f64 = 86400000.0;

pub const kMsPerSecond: f64 = 1000.0;

pub const kMsPerMinute: f64 = 60000.0;

pub const kMsPerHour_: f64 = 3600000.0;

// Routines shared between Date and Temporal

/// ES6 section 20.3.1.14 MakeDate (day, time)
pub unsafe fn MakeDate(day: f64, time: f64) -> f64 {
    if isfinite_f64(day) && isfinite_f64(time) {
        return time + day * kMsPerDay;
    }
    f64::NAN
}

/// ES6 section 20.3.1.13 MakeDay (year, month, date)
pub unsafe fn MakeDay(year: f64, month: f64, date: f64) -> f64 {
    if kMinYear <= year && year <= kMaxYear && (kMinMonth <= month && month <= kMaxMonth) && isfinite_f64(date) {
        let mut y = FastD2I(year);
        let mut m = FastD2I(month);
        y = y.wrapping_add(m / 12);
        m = m % 12;
        if m < 0 {
            m = m.wrapping_add(12);
            y = y.wrapping_sub(1);
        }
        // kYearDelta is an arbitrary number such that:
        // a) kYearDelta = -1 (mod 400)
        // b) year + kYearDelta > 0 for years in the range defined by
        //    ECMA 262 - 15.9.1.1, i.e. upto 100,000,000 days on either side of
        //    Jan 1 1970. This is required so that we don't run into integer
        //    division of negative numbers.
        // c) there shouldn't be an overflow for 32-bit integers in the following
        //    operations.
        let mut day_from_year: i32 = 365i32
            .wrapping_mul(y.wrapping_add(MakeDay_kYearDelta))
            .wrapping_add(y.wrapping_add(MakeDay_kYearDelta) / 4)
            .wrapping_sub(y.wrapping_add(MakeDay_kYearDelta) / 100)
            .wrapping_add(y.wrapping_add(MakeDay_kYearDelta) / 400)
            .wrapping_sub(MakeDay_kBaseDay);
        if y % 4 != 0 || (y % 100 == 0 && y % 400 != 0) {
            day_from_year =
                day_from_year.wrapping_add(*(MakeDay_kDayFromMonth_521.p() as *const i32).offset(m as isize));
        } else {
            day_from_year =
                day_from_year.wrapping_add(*(MakeDay_kDayFromMonth_525.p() as *const i32).offset(m as isize));
        }
        return day_from_year.wrapping_sub(1) as f64 + DoubleToInteger(date);
    }
    f64::NAN
}

/// kYearDelta is an arbitrary number such that:
/// a) kYearDelta = -1 (mod 400)
/// b) year + kYearDelta > 0 for years in the range defined by
///    ECMA 262 - 15.9.1.1, i.e. upto 100,000,000 days on either side of
///    Jan 1 1970. This is required so that we don't run into integer
///    division of negative numbers.
/// c) there shouldn't be an overflow for 32-bit integers in the following
///    operations.
pub const MakeDay_kYearDelta: i32 = 399999;

pub const MakeDay_kBaseDay: i32 = 365 * (1970 + MakeDay_kYearDelta) + (1970 + MakeDay_kYearDelta) / 4
    - (1970 + MakeDay_kYearDelta) / 100
    + (1970 + MakeDay_kYearDelta) / 400;

pub static MakeDay_kDayFromMonth_521: rt::Const<[i32; 12]> =
    rt::Const::new([0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334]);

pub static MakeDay_kDayFromMonth_525: rt::Const<[i32; 12]> =
    rt::Const::new([0, 31, 60, 91, 121, 152, 182, 213, 244, 274, 305, 335]);

/// ES6 section 20.3.1.12 MakeTime (hour, min, sec, ms)
pub unsafe fn MakeTime(hour: f64, min: f64, sec: f64, ms: f64) -> f64 {
    if isfinite_f64(hour) && isfinite_f64(min) && isfinite_f64(sec) && isfinite_f64(ms) {
        let h = DoubleToInteger(hour);
        let m = DoubleToInteger(min);
        let s = DoubleToInteger(sec);
        let milli = DoubleToInteger(ms);
        return h * kMsPerHour_ + m * kMsPerMinute + s * kMsPerSecond + milli;
    }
    f64::NAN
}

pub static kShortWeekDays: rt::Global<[*const i8; 7]> = rt::Global::new([
    c"Sun".as_ptr(),
    c"Mon".as_ptr(),
    c"Tue".as_ptr(),
    c"Wed".as_ptr(),
    c"Thu".as_ptr(),
    c"Fri".as_ptr(),
    c"Sat".as_ptr(),
]);

pub static kShortMonths: rt::Global<[*const i8; 12]> = rt::Global::new([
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

pub unsafe fn FormatDate(ret: *mut SmallVector_i8_128, format: *const i8) {
    SmallVector_i8_128::ctor::<{ base_kInlineSize_2d434 }>(ret);
    let _buffer = rt::guard(ret);
    let mut allocator = SmallStringOptimizedAllocator_128::new(ret);
    let mut sstream = StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
    StringStream::Add(&raw mut sstream, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(format));
    SmallVector_i8_128::base_resize_usize_0a733(ret, StringStream::length(&raw const sstream) as usize);
    core::mem::forget(_buffer);
}

pub unsafe fn FormatDate_const_i8_ptr_43bf(
    ret: *mut SmallVector_i8_128,
    format: *const i8,
    args: *const i8,
    args_3: *const i8,
    args_4: i32,
    args_5: i32,
    args_6: i32,
    args_7: i32,
    args_8: i32,
    args_9: i8,
    args_10: i32,
    args_11: i32,
    args_12: *const i8,
) {
    SmallVector_i8_128::ctor::<{ base_kInlineSize_2d434 }>(ret);
    let _buffer = rt::guard(ret);
    let mut allocator = SmallStringOptimizedAllocator_128::new(ret);
    let mut sstream = StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
    StringStream::Add_const_i8_ptr_f46e(
        &raw mut sstream,
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(format),
        args,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
        args_10,
        args_11,
        args_12,
    );
    SmallVector_i8_128::base_resize_usize_0a733(ret, StringStream::length(&raw const sstream) as usize);
    core::mem::forget(_buffer);
}

pub unsafe fn FormatDate_const_i8_ptr_65a8(
    ret: *mut SmallVector_i8_128,
    format: *const i8,
    args: *const i8,
    args_3: *const i8,
    args_4: i32,
    args_5: i32,
) {
    SmallVector_i8_128::ctor::<{ base_kInlineSize_2d434 }>(ret);
    let _buffer = rt::guard(ret);
    let mut allocator = SmallStringOptimizedAllocator_128::new(ret);
    let mut sstream = StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
    StringStream::Add_const_i8_ptr_c2d5(
        &raw mut sstream,
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(format),
        args,
        args_3,
        args_4,
        args_5,
    );
    SmallVector_i8_128::base_resize_usize_0a733(ret, StringStream::length(&raw const sstream) as usize);
    core::mem::forget(_buffer);
}

pub unsafe fn FormatDate_const_i8_ptr_i32_4b62(
    ret: *mut SmallVector_i8_128,
    format: *const i8,
    args: *const i8,
    args_3: i32,
    args_4: *const i8,
    args_5: i32,
    args_6: i32,
    args_7: i32,
    args_8: i32,
) {
    SmallVector_i8_128::ctor::<{ base_kInlineSize_2d434 }>(ret);
    let _buffer = rt::guard(ret);
    let mut allocator = SmallStringOptimizedAllocator_128::new(ret);
    let mut sstream = StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
    StringStream::Add_const_i8_ptr_i32_e4b7(
        &raw mut sstream,
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(format),
        args,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
    SmallVector_i8_128::base_resize_usize_0a733(ret, StringStream::length(&raw const sstream) as usize);
    core::mem::forget(_buffer);
}

pub unsafe fn FormatDate_i32_i32_i32_i8_e50b(
    ret: *mut SmallVector_i8_128,
    format: *const i8,
    args: i32,
    args_3: i32,
    args_4: i32,
    args_5: i8,
    args_6: i32,
    args_7: i32,
    args_8: *const i8,
) {
    SmallVector_i8_128::ctor::<{ base_kInlineSize_2d434 }>(ret);
    let _buffer = rt::guard(ret);
    let mut allocator = SmallStringOptimizedAllocator_128::new(ret);
    let mut sstream = StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
    StringStream::Add_i32_i32_i32_i8_a54a(
        &raw mut sstream,
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(format),
        args,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
    SmallVector_i8_128::base_resize_usize_0a733(ret, StringStream::length(&raw const sstream) as usize);
    core::mem::forget(_buffer);
}

pub unsafe fn FormatDate_i32_i32_i32_i32_i32_i32_i32(
    ret: *mut SmallVector_i8_128,
    format: *const i8,
    args: i32,
    args_3: i32,
    args_4: i32,
    args_5: i32,
    args_6: i32,
    args_7: i32,
    args_8: i32,
) {
    SmallVector_i8_128::ctor::<{ base_kInlineSize_2d434 }>(ret);
    let _buffer = rt::guard(ret);
    let mut allocator = SmallStringOptimizedAllocator_128::new(ret);
    let mut sstream = StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
    StringStream::Add_i32_i32_i32_i32_i32_i32_i32(
        &raw mut sstream,
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(format),
        args,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
    SmallVector_i8_128::base_resize_usize_0a733(ret, StringStream::length(&raw const sstream) as usize);
    core::mem::forget(_buffer);
}

/// ES6 section 20.3.4.41.1 ToDateString(tv)
pub unsafe fn ToDateString(
    ret: *mut SmallVector_i8_128,
    time_val: f64,
    date_cache: *mut DateCache,
    mode: ToDateStringMode,
) {
    if isnan_f64(time_val) {
        FormatDate(ret, c"Invalid Date".as_ptr());
        return;
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms: isize =
        if mode == to_date_string_mode::kUTCDateAndTime || mode == to_date_string_mode::kISODateAndTime {
            time_ms
        } else {
            DateCache::ToLocal(date_cache, time_ms)
        };
    let mut year: i32 = 0;
    let mut month: i32 = 0;
    let mut day: i32 = 0;
    let mut weekday: i32 = 0;
    let mut hour: i32 = 0;
    let mut min: i32 = 0;
    let mut sec: i32 = 0;
    let mut ms: i32 = 0;
    DateCache::BreakDownTime(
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
    let timezone_offset = DateCache::TimezoneOffset(date_cache, time_ms).wrapping_neg();
    let timezone_hour = timezone_offset.wrapping_abs() / 60;
    let timezone_min = timezone_offset.wrapping_abs() % 60;
    let local_timezone = DateCache::LocalTimezone(date_cache, time_ms);
    match mode {
        to_date_string_mode::kLocalDate => {
            FormatDate_const_i8_ptr_65a8(
                ret,
                if year < 0 {
                    c"%s %s %02d %05d".as_ptr() as *const [i8; 16]
                } else {
                    c"%s %s %02d %04d".as_ptr() as *const [i8; 16]
                } as *const i8,
                *(kShortWeekDays.p() as *mut *const i8).offset(weekday as isize),
                *(kShortMonths.p() as *mut *const i8).offset(month as isize),
                day,
                year,
            );
            return;
        }
        to_date_string_mode::kLocalTime => {
            FormatDate_i32_i32_i32_i8_e50b(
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
            return;
        }
        to_date_string_mode::kLocalDateAndTime => {
            FormatDate_const_i8_ptr_43bf(
                ret,
                if year < 0 {
                    c"%s %s %02d %05d %02d:%02d:%02d GMT%c%02d%02d (%s)".as_ptr() as *const [i8; 50]
                } else {
                    c"%s %s %02d %04d %02d:%02d:%02d GMT%c%02d%02d (%s)".as_ptr() as *const [i8; 50]
                } as *const i8,
                *(kShortWeekDays.p() as *mut *const i8).offset(weekday as isize),
                *(kShortMonths.p() as *mut *const i8).offset(month as isize),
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
            return;
        }
        to_date_string_mode::kUTCDateAndTime => {
            FormatDate_const_i8_ptr_i32_4b62(
                ret,
                if year < 0 {
                    c"%s, %02d %s %05d %02d:%02d:%02d GMT".as_ptr() as *const [i8; 36]
                } else {
                    c"%s, %02d %s %04d %02d:%02d:%02d GMT".as_ptr() as *const [i8; 36]
                } as *const i8,
                *(kShortWeekDays.p() as *mut *const i8).offset(weekday as isize),
                day,
                *(kShortMonths.p() as *mut *const i8).offset(month as isize),
                year,
                hour,
                min,
                sec,
            );
            return;
        }
        to_date_string_mode::kISODateAndTime => {
            if year >= 0 && year <= 9999 {
                FormatDate_i32_i32_i32_i32_i32_i32_i32(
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
                return;
            } else if year < 0 {
                FormatDate_i32_i32_i32_i32_i32_i32_i32(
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
                FormatDate_i32_i32_i32_i32_i32_i32_i32(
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
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// ES6 section 20.3.1.16 Date Time String Format
pub unsafe fn ParseDateTimeString(isolate: *mut Isolate, mut str_: DirectHandle<String_>) -> f64 {
    str_ = String_::Flatten_String__DirectHandle(isolate, str_, allocation_type::kYoung);
    rt::local!(out, [f64; DateParser::OUTPUT_SIZE as usize]);
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let mut str_content = rt::room!(String__FlatContent);
    String_::GetFlatContent(
        &raw mut str_content,
        str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw const no_gc,
    );
    let result: bool = if String__FlatContent::IsOneByte(&raw const str_content) {
        DateParser::Parse_const_u8(
            isolate,
            String__FlatContent::ToOneByteVector(&raw const str_content),
            out as *mut f64,
        )
    } else {
        DateParser::Parse_const_u16(isolate, String__FlatContent::ToUC16Vector(&raw const str_content), out as *mut f64)
    };
    if !result {
        return f64::NAN;
    }
    let day = MakeDay((*out)[0], (*out)[1], (*out)[2]);
    let time = MakeTime((*out)[3], (*out)[4], (*out)[5], (*out)[6]);
    let mut date = MakeDate(day, time);
    if isnan_f64((*out)[7]) {
        if date >= -DateCache::kMaxTimeBeforeUTCInMs as f64 && date <= DateCache::kMaxTimeBeforeUTCInMs as f64 {
            date = DateCache::ToUTC(Isolate::date_cache(isolate), rt::f64_to_isize(date)) as f64;
        } else {
            return f64::NAN;
        }
    } else {
        date -= (*out)[7] * 1000.0;
    }
    if !DateCache::TryTimeClip(&raw mut date) {
        return f64::NAN;
    }
    date
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCache_vtable {
    pub destroy: unsafe fn(*mut DateCache),
    pub delete: unsafe fn(*mut DateCache),
    pub GetDaylightSavingsOffsetFromOS: unsafe fn(*mut DateCache, isize) -> i32,
    pub GetLocalOffsetFromOS: unsafe fn(*mut DateCache, isize, bool) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCache {
    pub vptr: *const rt::Table,
    /// Daylight Saving Time cache.
    pub cache_: [DateCache_CacheItem; DateCache::kCacheSize as usize],
    pub cache_usage_counter_: i32,
    pub before_: *mut DateCache_CacheItem,
    pub after_: *mut DateCache_CacheItem,
    pub local_offset_ms_: i32,
    /// Year/Month/Day cache.
    pub ymd_valid_: bool,
    pub ymd_days_: i32,
    pub ymd_year_: i32,
    pub ymd_month_: i32,
    pub ymd_day_: i32,
    /// Timezone name cache
    pub tz_name_: *const i8,
    pub dst_tz_name_: *const i8,
    pub tz_cache_: *mut TimezoneCache,
}

impl rt::Destroy for DateCache {
    #[inline(always)]
    unsafe fn destroy(this: *mut DateCache) { DateCache::dtor(this) }
}

pub static DateCache_VTABLE: rt::Const<(rt::VTable<DateCache_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DateCache_vtable {
        destroy: DateCache::dtor,
        delete: |p0| unsafe {
            DateCache::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetDaylightSavingsOffsetFromOS: DateCache::GetDaylightSavingsOffsetFromOS,
        GetLocalOffsetFromOS: DateCache::GetLocalOffsetFromOS,
    },
},));

impl DateCache {
    pub const kMsPerMin: i32 = 60 * 1000;

    pub const kSecPerDay: i32 = 24 * 60 * 60;

    pub const kMsPerDay: isize = (Self::kSecPerDay * 1000) as isize;

    pub const kMsPerMonth: isize = Self::kMsPerDay * 30;

    pub const kMaxEpochTimeInMs: isize = kMaxInt as isize * 1000;

    /// The largest time that can be stored in JSDate.
    pub const kMaxTimeInMs: isize = 864000000 * 10000000;

    /// Conservative upper bound on time that can be stored in JSDate
    /// before UTC conversion.
    pub const kMaxTimeBeforeUTCInMs: isize = Self::kMaxTimeInMs + Self::kMsPerMonth;

    /// Sentinel that denotes an invalid local offset.
    pub const kInvalidLocalOffsetInMs: i32 = kMaxInt;

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const DateCache_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).tz_cache_.is_null() {
            ((**((*this).tz_cache_ as *const *const TimezoneCache_vtable)).delete)((*this).tz_cache_);
        }
        (*this).tz_cache_ = std::ptr::null_mut::<TimezoneCache>();
    }

    /// Computes floor(time_ms / kMsPerDay).
    #[inline]
    pub unsafe fn DaysFromTime(mut time_ms: isize) -> i32 {
        if time_ms < 0 {
            time_ms = time_ms.wrapping_sub(Self::kMsPerDay - 1);
        }
        (time_ms / Self::kMsPerDay) as i32
    }

    /// Computes modulo(time_ms, kMsPerDay) given that
    /// days = floor(time_ms / kMsPerDay).
    #[inline]
    pub unsafe fn TimeInDay(time_ms: isize, days: i32) -> i32 {
        time_ms.wrapping_sub((days as isize).wrapping_mul(Self::kMsPerDay)) as i32
    }

    /// Performs the success path of the ECMA 262 TimeClip operation (when the
    /// value is within the range, truncates it to an integer). Returns false if
    /// the value is outside the range, and should be clipped to NaN.
    /// ECMA 262 - https://tc39.es/ecma262/#sec-timeclip TimeClip (time)
    #[inline]
    pub unsafe fn TryTimeClip(time: *mut f64) -> bool {
        if -Self::kMaxTimeInMs as f64 <= *time && *time <= Self::kMaxTimeInMs as f64 {
            // Inline the finite part of DoubleToInteger here, since the range check
            // already covers the non-finite checks.
            *time = if *time > 0.0 { rt::math::floor(*time) } else { rt::math::ceil(*time) } + 0.0;
            return true;
        }
        false
    }

    /// Given the number of days since the epoch, computes the weekday.
    /// ECMA 262 - 15.9.1.6.
    #[inline]
    pub unsafe fn Weekday(this: *mut Self, days: i32) -> i32 {
        let result = days.wrapping_add(4) % 7;
        if result >= 0 { result } else { result.wrapping_add(7) }
    }

    #[inline]
    pub unsafe fn IsLeap(this: *mut Self, year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }

    #[inline]
    pub unsafe fn LocalTimezone(this: *mut Self, mut time_ms: isize) -> *const i8 {
        if time_ms < 0 || time_ms > Self::kMaxEpochTimeInMs {
            time_ms = Self::EquivalentTime(this, time_ms);
        }
        let is_dst = Self::DaylightSavingsOffsetInMs(this, time_ms) != 0;
        let name: *mut *const i8 = if is_dst { &raw mut (*this).dst_tz_name_ } else { &raw mut (*this).tz_name_ };
        if (*name).is_null() {
            *name = ((**((*this).tz_cache_ as *const *const TimezoneCache_vtable)).LocalTimezone)(
                (*this).tz_cache_,
                time_ms as f64,
            );
        }
        *name
    }

    /// The offset of UTC from local time. Not always a whole number of minutes:
    /// local mean time offsets have second precision.
    #[inline]
    pub unsafe fn TimezoneOffsetMs(this: *mut Self, time_ms: isize) -> i32 {
        time_ms.wrapping_sub(Self::ToLocal(this, time_ms)) as i32
    }

    /// ECMA 262 - https://tc39.es/ecma262/#sec-timezoneestring
    #[inline]
    pub unsafe fn TimezoneOffset(this: *mut Self, time_ms: isize) -> i32 {
        Self::TimezoneOffsetMs(this, time_ms) / Self::kMsPerMin
    }

    /// ECMA 262 - https://tc39.es/ecma262/#sec-localtime-t
    /// LocalTime(t) = t + LocalTZA(t, true)
    #[inline]
    pub unsafe fn ToLocal(this: *mut Self, time_ms: isize) -> isize {
        time_ms.wrapping_add(Self::LocalOffsetInMs(this, time_ms, true) as isize)
    }

    /// ECMA 262 - https://tc39.es/ecma262/#sec-utc-t
    /// UTC(t) = t - LocalTZA(t, false)
    #[inline]
    pub unsafe fn ToUTC(this: *mut Self, time_ms: isize) -> isize {
        time_ms.wrapping_sub(Self::LocalOffsetInMs(this, time_ms, false) as isize)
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
    pub unsafe fn EquivalentTime(this: *mut Self, time_ms: isize) -> isize {
        let days = Self::DaysFromTime(time_ms);
        let time_within_day_ms = time_ms.wrapping_sub((days as isize).wrapping_mul(Self::kMsPerDay)) as i32;
        let mut year: i32 = 0;
        let mut month: i32 = 0;
        let mut day: i32 = 0;
        Self::YearMonthDayFromDays(this, days, &raw mut year, &raw mut month, &raw mut day);
        let new_days =
            Self::DaysFromYearMonth(this, Self::EquivalentYear(this, year), month).wrapping_add(day).wrapping_sub(1);
        (new_days as isize).wrapping_mul(Self::kMsPerDay).wrapping_add(time_within_day_ms as isize)
    }

    /// Returns an equivalent year in the range [2008-2035] matching
    /// - leap year,
    /// - week day of first day.
    /// ECMA 262 - 15.9.1.9.
    #[inline]
    pub unsafe fn EquivalentYear(this: *mut Self, year: i32) -> i32 {
        let week_day = Self::Weekday(this, Self::DaysFromYearMonth(this, year, 0));
        let recent_year: i32 =
            (if Self::IsLeap(this, year) { 1956i32 } else { 1967i32 }).wrapping_add(week_day.wrapping_mul(12) % 28);
        // Find the year in the range 2008..2037 that is equivalent mod 28.
        // Add 3*28 to give a positive argument to the modulus operator.
        2008i32.wrapping_add(recent_year.wrapping_add(3 * 28).wrapping_sub(2008) % 28)
    }

    /// These functions are virtual so that we can override them when testing.
    #[inline]
    pub unsafe fn GetDaylightSavingsOffsetFromOS(this: *mut Self, time_sec: isize) -> i32 {
        let time_ms = time_sec.wrapping_mul(1000) as f64;
        rt::f64_to_i32(((**((*this).tz_cache_ as *const *const TimezoneCache_vtable)).DaylightSavingsOffset)(
            (*this).tz_cache_,
            time_ms,
        ))
    }

    /// The implementation relies on the fact that no time zones have more than one
    /// time zone offset change (including DST offset changes) per 19 days. In
    /// Egypt in 2010 they decided to suspend DST during Ramadan. This led to a
    /// short interval where DST is in effect from September 10 to September 30.
    pub const kDefaultTimeZoneOffsetDeltaInMs: i32 = 19 * Self::kSecPerDay * 1000;

    pub const kCacheSize: i32 = 32;
}

/// Stores a segment of time where time zone offset does not change.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCache_CacheItem {
    pub start_ms: isize,
    pub end_ms: isize,
    pub offset_ms: i32,
    pub last_used: i32,
}

impl DateCache {
    /// Computes the daylight savings offset for the given time.
    /// ECMA 262 - 15.9.1.8
    #[inline]
    pub unsafe fn DaylightSavingsOffsetInMs(this: *mut Self, time_ms: isize) -> i32 {
        let time_sec: i32 = if time_ms >= 0 && time_ms <= Self::kMaxEpochTimeInMs {
            (time_ms / 1000) as i32
        } else {
            (Self::EquivalentTime(this, time_ms) / 1000) as i32
        };
        ((**(this as *const *const DateCache_vtable)).GetDaylightSavingsOffsetFromOS)(this, time_sec as isize)
    }

    #[inline]
    pub unsafe fn InvalidSegment(this: *mut Self, segment: *mut DateCache_CacheItem) -> bool {
        (*segment).start_ms > (*segment).end_ms
    }
}

pub type ToDateStringMode = i32;
pub mod to_date_string_mode {
    pub const kLocalDate: i32 = 0;
    pub const kLocalTime: i32 = 1;
    pub const kLocalDateAndTime: i32 = 2;
    pub const kUTCDateAndTime: i32 = 3;
    pub const kISODateAndTime: i32 = 4;
}
