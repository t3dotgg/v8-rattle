// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/AnyCalendarKind.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/AnyCalendarKind.hpp

use crate::experimental::redline::fast::scope::New;
use crate::imports::{
    abort, temporal_rs_any_calendar_kind_get_for_str, temporal_rs_any_calendar_kind_parse_temporal_calendar_string,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::DiplomatStringView;

pub type CapiAnyCalendarKind = u32;
pub const ANY_CALENDAR_KIND_ISO: CapiAnyCalendarKind = 0;
pub const ANY_CALENDAR_KIND_BUDDHIST: CapiAnyCalendarKind = 1;
pub const ANY_CALENDAR_KIND_CHINESE: CapiAnyCalendarKind = 2;
pub const ANY_CALENDAR_KIND_COPTIC: CapiAnyCalendarKind = 3;
pub const ANY_CALENDAR_KIND_DANGI: CapiAnyCalendarKind = 4;
pub const ANY_CALENDAR_KIND_ETHIOPIAN: CapiAnyCalendarKind = 5;
pub const ANY_CALENDAR_KIND_ETHIOPIAN_AMETE_ALEM: CapiAnyCalendarKind = 6;
pub const ANY_CALENDAR_KIND_GREGORIAN: CapiAnyCalendarKind = 7;
pub const ANY_CALENDAR_KIND_HEBREW: CapiAnyCalendarKind = 8;
pub const ANY_CALENDAR_KIND_INDIAN: CapiAnyCalendarKind = 9;
pub const ANY_CALENDAR_KIND_HIJRI_TABULAR_TYPE_II_FRIDAY: CapiAnyCalendarKind = 10;
pub const ANY_CALENDAR_KIND_HIJRI_TABULAR_TYPE_II_THURSDAY: CapiAnyCalendarKind = 11;
pub const ANY_CALENDAR_KIND_HIJRI_UMM_AL_QURA: CapiAnyCalendarKind = 12;
pub const ANY_CALENDAR_KIND_JAPANESE: CapiAnyCalendarKind = 13;
pub const ANY_CALENDAR_KIND_JAPANESE_EXTENDED: CapiAnyCalendarKind = 14;
pub const ANY_CALENDAR_KIND_PERSIAN: CapiAnyCalendarKind = 15;
pub const ANY_CALENDAR_KIND_ROC: CapiAnyCalendarKind = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyCalendarKind {
    pub value: AnyCalendarKindValue,
}

pub type AnyCalendarKindValue = u32;
impl AnyCalendarKind {
    pub const ISO: AnyCalendarKindValue = 0;
    pub const BUDDHIST: AnyCalendarKindValue = 1;
    pub const CHINESE: AnyCalendarKindValue = 2;
    pub const COPTIC: AnyCalendarKindValue = 3;
    pub const DANGI: AnyCalendarKindValue = 4;
    pub const ETHIOPIAN: AnyCalendarKindValue = 5;
    pub const ETHIOPIAN_AMETE_ALEM: AnyCalendarKindValue = 6;
    pub const GREGORIAN: AnyCalendarKindValue = 7;
    pub const HEBREW: AnyCalendarKindValue = 8;
    pub const INDIAN: AnyCalendarKindValue = 9;
    pub const HIJRI_TABULAR_TYPE_II_FRIDAY: AnyCalendarKindValue = 10;
    pub const HIJRI_TABULAR_TYPE_II_THURSDAY: AnyCalendarKindValue = 11;
    pub const HIJRI_UMM_AL_QURA: AnyCalendarKindValue = 12;
    pub const JAPANESE: AnyCalendarKindValue = 13;
    pub const JAPANESE_EXTENDED: AnyCalendarKindValue = 14;
    pub const PERSIAN: AnyCalendarKindValue = 15;
    pub const ROC: AnyCalendarKindValue = 16;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::ISO } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn from_any_calendar_kind_value(v: AnyCalendarKindValue) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn to_any_calendar_kind_value(self) -> AnyCalendarKindValue { self.value }
}

impl New for AnyCalendarKind {
    #[inline(always)]
    unsafe fn new() -> Self { AnyCalendarKind::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsAnyCalendarKindGetForStrResult {
    pub ok: CapiAnyCalendarKind,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsAnyCalendarKindParseTemporalCalendarStringResult {
    pub ok: CapiAnyCalendarKind,
    pub is_ok: bool,
}

impl AnyCalendarKind {
    #[inline]
    pub unsafe fn as_ffi(self) -> CapiAnyCalendarKind { self.value }

    #[inline]
    pub unsafe fn from_ffi(c_enum: CapiAnyCalendarKind) -> Self {
        match c_enum {
            ANY_CALENDAR_KIND_ISO
            | ANY_CALENDAR_KIND_BUDDHIST
            | ANY_CALENDAR_KIND_CHINESE
            | ANY_CALENDAR_KIND_COPTIC
            | ANY_CALENDAR_KIND_DANGI
            | ANY_CALENDAR_KIND_ETHIOPIAN
            | ANY_CALENDAR_KIND_ETHIOPIAN_AMETE_ALEM
            | ANY_CALENDAR_KIND_GREGORIAN
            | ANY_CALENDAR_KIND_HEBREW
            | ANY_CALENDAR_KIND_INDIAN
            | ANY_CALENDAR_KIND_HIJRI_TABULAR_TYPE_II_FRIDAY
            | ANY_CALENDAR_KIND_HIJRI_TABULAR_TYPE_II_THURSDAY
            | ANY_CALENDAR_KIND_HIJRI_UMM_AL_QURA
            | ANY_CALENDAR_KIND_JAPANESE
            | ANY_CALENDAR_KIND_JAPANESE_EXTENDED
            | ANY_CALENDAR_KIND_PERSIAN
            | ANY_CALENDAR_KIND_ROC => Self::from_any_calendar_kind_value(c_enum),
            _ => abort(),
        }
    }

    #[inline]
    pub unsafe fn get_for_str(s: basic_string_view<i8, CharTraitsI8>) -> optional<Self> {
        let result: TemporalRsAnyCalendarKindGetForStrResult =
            rt::same_bytes(temporal_rs_any_calendar_kind_get_for_str(DiplomatStringView {
                data: s.data(),
                len: s.size(),
            }));
        if result.is_ok {
            optional::<Self>::from_v(Self::from_ffi(result.ok))
        } else {
            optional::<Self>::from_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn parse_temporal_calendar_string(s: basic_string_view<i8, CharTraitsI8>) -> optional<Self> {
        let result: TemporalRsAnyCalendarKindParseTemporalCalendarStringResult =
            rt::same_bytes(temporal_rs_any_calendar_kind_parse_temporal_calendar_string(DiplomatStringView {
                data: s.data(),
                len: s.size(),
            }));
        if result.is_ok {
            optional::<Self>::from_v(Self::from_ffi(result.ok))
        } else {
            optional::<Self>::from_nullopt_t(NULLOPT)
        }
    }
}
