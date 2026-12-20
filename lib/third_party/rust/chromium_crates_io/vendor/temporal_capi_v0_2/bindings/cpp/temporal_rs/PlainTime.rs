// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainTime.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_plain_time_add, temporal_rs_plain_time_clone, temporal_rs_plain_time_compare,
    temporal_rs_plain_time_destroy, temporal_rs_plain_time_epoch_ms_for_utc, temporal_rs_plain_time_equals,
    temporal_rs_plain_time_from_partial, temporal_rs_plain_time_from_utf16, temporal_rs_plain_time_from_utf8,
    temporal_rs_plain_time_hour, temporal_rs_plain_time_microsecond, temporal_rs_plain_time_millisecond,
    temporal_rs_plain_time_minute, temporal_rs_plain_time_nanosecond, temporal_rs_plain_time_round,
    temporal_rs_plain_time_second, temporal_rs_plain_time_since, temporal_rs_plain_time_subtract,
    temporal_rs_plain_time_to_ixdtf_string, temporal_rs_plain_time_try_new, temporal_rs_plain_time_until,
    temporal_rs_plain_time_with,
};
use crate::lib::memory::{UniquePtrDuration, UniquePtrPlainTime};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, CharTraitsU16, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::{ArithmeticOverflow,
ArithmeticOverflowOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::PartialTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::{Hour,
Microsecond, Millisecond, Minute, Nanosecond, Second};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err, Ok, ResultIsize, ResultString, result, write_from_string};
use crate::opaque::Duration;
use crate::src::objects::string_forwarding_table::OperatorDelete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainTime {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeTryNewResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeTryNewResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainTime { &raw const self.bytes as *mut *mut opaque::PlainTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeFromPartialResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeFromPartialResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainTime { &raw const self.bytes as *mut *mut opaque::PlainTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeEpochMsForUtcResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeEpochMsForUtcResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut isize { &raw const self.bytes as *mut isize }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeWithResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeWithResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainTime { &raw const self.bytes as *mut *mut opaque::PlainTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeFromUtf8Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeFromUtf8Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainTime { &raw const self.bytes as *mut *mut opaque::PlainTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainTime { &raw const self.bytes as *mut *mut opaque::PlainTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeAddResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeAddResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainTime { &raw const self.bytes as *mut *mut opaque::PlainTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeSubtractResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeSubtractResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainTime { &raw const self.bytes as *mut *mut opaque::PlainTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeUntilResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeUntilResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut Duration { &raw const self.bytes as *mut *mut Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeSinceResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeSinceResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut Duration { &raw const self.bytes as *mut *mut Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeRoundResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeRoundResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainTime { &raw const self.bytes as *mut *mut opaque::PlainTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeToIxdtfStringResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

impl PlainTime {
    #[inline]
    pub unsafe fn try_new(
        ret: *mut result<UniquePtrPlainTime, TemporalError>,
        hour: u8,
        minute: u8,
        second: u8,
        millisecond: u16,
        microsecond: u16,
        nanosecond: u16,
    ) {
        let mut result = temporal_rs_plain_time_try_new(hour, minute, second, millisecond, microsecond, nanosecond);
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainTime>::new(
                        &mut rt::scoped(UniquePtrPlainTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: *mut result<UniquePtrPlainTime, TemporalError>,
        partial: PartialTime,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_time_from_partial(
            PartialTime::as_ffi(&raw const partial),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.base.base.base.base.has_value() {
                ArithmeticOverflowOption {
                    ok: (*optional::<ArithmeticOverflow>::value_mut(&raw mut overflow)).as_ffi(),
                    is_ok: true,
                }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainTime>::new(
                        &mut rt::scoped(UniquePtrPlainTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_ms_for_utc(this: *const Self) -> ResultIsize {
        let mut result = temporal_rs_plain_time_epoch_ms_for_utc(Self::as_ffi(this));
        if result.is_ok {
            ResultIsize::from_ok_move(Ok::<isize>::from_i(*result.ok()))
        } else {
            ResultIsize::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
        }
    }

    #[inline]
    pub unsafe fn with(
        ret: *mut result<UniquePtrPlainTime, TemporalError>,
        this: *const Self,
        partial: PartialTime,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_time_with(
            Self::as_ffi(this),
            PartialTime::as_ffi(&raw const partial),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.base.base.base.base.has_value() {
                ArithmeticOverflowOption {
                    ok: (*optional::<ArithmeticOverflow>::value_mut(&raw mut overflow)).as_ffi(),
                    is_ok: true,
                }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainTime>::new(
                        &mut rt::scoped(UniquePtrPlainTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf8(
        ret: *mut result<UniquePtrPlainTime, TemporalError>,
        s: basic_string_view<i8, CharTraitsI8>,
    ) {
        let mut result = temporal_rs_plain_time_from_utf8(DiplomatStringView { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainTime>::new(
                        &mut rt::scoped(UniquePtrPlainTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(
        ret: *mut result<UniquePtrPlainTime, TemporalError>,
        s: basic_string_view<u16, CharTraitsU16>,
    ) {
        let mut result = temporal_rs_plain_time_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainTime>::new(
                        &mut rt::scoped(UniquePtrPlainTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn hour(this: *const Self) -> u8 {
        let result = temporal_rs_plain_time_hour(Self::as_ffi(this));
        result
    }
}

impl Hour for PlainTime {
    #[inline(always)]
    unsafe fn hour(this: *const Self) -> u8 { PlainTime::hour(this) }
}

impl PlainTime {
    #[inline]
    pub unsafe fn minute(this: *const Self) -> u8 {
        let result = temporal_rs_plain_time_minute(Self::as_ffi(this));
        result
    }
}

impl Minute for PlainTime {
    #[inline(always)]
    unsafe fn minute(this: *const Self) -> u8 { PlainTime::minute(this) }
}

impl PlainTime {
    #[inline]
    pub unsafe fn second(this: *const Self) -> u8 {
        let result = temporal_rs_plain_time_second(Self::as_ffi(this));
        result
    }
}

impl Second for PlainTime {
    #[inline(always)]
    unsafe fn second(this: *const Self) -> u8 { PlainTime::second(this) }
}

impl PlainTime {
    #[inline]
    pub unsafe fn millisecond(this: *const Self) -> u16 {
        let result = temporal_rs_plain_time_millisecond(Self::as_ffi(this));
        result
    }
}

impl Millisecond for PlainTime {
    #[inline(always)]
    unsafe fn millisecond(this: *const Self) -> u16 { PlainTime::millisecond(this) }
}

impl PlainTime {
    #[inline]
    pub unsafe fn microsecond(this: *const Self) -> u16 {
        let result = temporal_rs_plain_time_microsecond(Self::as_ffi(this));
        result
    }
}

impl Microsecond for PlainTime {
    #[inline(always)]
    unsafe fn microsecond(this: *const Self) -> u16 { PlainTime::microsecond(this) }
}

impl PlainTime {
    #[inline]
    pub unsafe fn nanosecond(this: *const Self) -> u16 {
        let result = temporal_rs_plain_time_nanosecond(Self::as_ffi(this));
        result
    }
}

impl Nanosecond for PlainTime {
    #[inline(always)]
    unsafe fn nanosecond(this: *const Self) -> u16 { PlainTime::nanosecond(this) }
}

impl PlainTime {
    #[inline]
    pub unsafe fn add(
        ret: *mut result<UniquePtrPlainTime, TemporalError>,
        this: *const Self,
        duration: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration,
    ) {
        let mut result = temporal_rs_plain_time_add(Self::as_ffi(this), crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::as_ffi(duration));
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainTime>::new(
                        &mut rt::scoped(UniquePtrPlainTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        ret: *mut result<UniquePtrPlainTime, TemporalError>,
        this: *const Self,
        duration: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration,
    ) {
        let mut result = temporal_rs_plain_time_subtract(Self::as_ffi(this), crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::as_ffi(duration));
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainTime>::new(
                        &mut rt::scoped(UniquePtrPlainTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn until(
        ret: *mut result<UniquePtrDuration, TemporalError>,
        this: *const Self,
        other: *const Self,
        settings: DifferenceSettings,
    ) {
        let mut result = temporal_rs_plain_time_until(
            Self::as_ffi(this),
            Self::as_ffi(other),
            DifferenceSettings::as_ffi(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrDuration, TemporalError>>::new(&mut rt::scoped(Ok::<UniquePtrDuration>::new(&mut rt::scoped(UniquePtrDuration::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::from_ffi(*result.ok()))).0)).0)
            } else {
                <result<UniquePtrDuration, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn since(
        ret: *mut result<UniquePtrDuration, TemporalError>,
        this: *const Self,
        other: *const Self,
        settings: DifferenceSettings,
    ) {
        let mut result = temporal_rs_plain_time_since(
            Self::as_ffi(this),
            Self::as_ffi(other),
            DifferenceSettings::as_ffi(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrDuration, TemporalError>>::new(&mut rt::scoped(Ok::<UniquePtrDuration>::new(&mut rt::scoped(UniquePtrDuration::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::from_ffi(*result.ok()))).0)).0)
            } else {
                <result<UniquePtrDuration, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, other: *const Self) -> bool {
        let result = temporal_rs_plain_time_equals(Self::as_ffi(this), Self::as_ffi(other));
        result
    }

    #[inline]
    pub unsafe fn compare(one: *const Self, two: *const Self) -> i8 {
        let result = temporal_rs_plain_time_compare(Self::as_ffi(one), Self::as_ffi(two));
        result
    }

    #[inline]
    pub unsafe fn round(
        ret: *mut result<UniquePtrPlainTime, TemporalError>,
        this: *const Self,
        options: RoundingOptions,
    ) {
        let mut result = temporal_rs_plain_time_round(Self::as_ffi(this), RoundingOptions::as_ffi(&raw const options));
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainTime>::new(
                        &mut rt::scoped(UniquePtrPlainTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn to_ixdtf_string(ret: *mut ResultString, this: *const Self, options: ToStringRoundingOptions) {
        rt::object!(basic_string<i8>, output = <basic_string<i8>>::construct());
        let mut write = write_from_string(output);
        let result = temporal_rs_plain_time_to_ixdtf_string(
            Self::as_ffi(this),
            ToStringRoundingOptions::as_ffi(&raw const options),
            &raw mut write,
        );
        {
            rt::temp!(t, Ok<basic_string<i8>>);
            if result.is_ok {
                Ok::<basic_string<i8>>::construct(t.p(), output);
                ResultString::construct(ret, t.live());
            } else {
                *ret = ResultString::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(result.err)));
            }
        }
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> UniquePtrPlainTime {
        let result = temporal_rs_plain_time_clone(Self::as_ffi(this));
        UniquePtrPlainTime::with_p(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> *const opaque::PlainTime { this as *const opaque::PlainTime }

    #[inline]
    pub unsafe fn from_ffi(ptr: *mut opaque::PlainTime) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn operator_delete(ptr: *mut rt::c_void) {
        temporal_rs_plain_time_destroy(ptr as *mut opaque::PlainTime);
    }
}

impl OperatorDelete for PlainTime {
    #[inline(always)]
    unsafe fn operator_delete(ptr: *mut rt::c_void) { PlainTime::operator_delete(ptr) }
}
