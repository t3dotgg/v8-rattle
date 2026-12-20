// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/AnyCalendarKind.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/AnyCalendarKind.hpp

use crate::imports::{
    abort, temporal_rs_AnyCalendarKind_get_for_str, temporal_rs_AnyCalendarKind_parse_temporal_calendar_string,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::DiplomatStringView;

pub type capi_AnyCalendarKind = u32;
pub const AnyCalendarKind_Iso: capi_AnyCalendarKind = 0;
pub const AnyCalendarKind_Buddhist: capi_AnyCalendarKind = 1;
pub const AnyCalendarKind_Chinese: capi_AnyCalendarKind = 2;
pub const AnyCalendarKind_Coptic: capi_AnyCalendarKind = 3;
pub const AnyCalendarKind_Dangi: capi_AnyCalendarKind = 4;
pub const AnyCalendarKind_Ethiopian: capi_AnyCalendarKind = 5;
pub const AnyCalendarKind_EthiopianAmeteAlem: capi_AnyCalendarKind = 6;
pub const AnyCalendarKind_Gregorian: capi_AnyCalendarKind = 7;
pub const AnyCalendarKind_Hebrew: capi_AnyCalendarKind = 8;
pub const AnyCalendarKind_Indian: capi_AnyCalendarKind = 9;
pub const AnyCalendarKind_HijriTabularTypeIIFriday: capi_AnyCalendarKind = 10;
pub const AnyCalendarKind_HijriTabularTypeIIThursday: capi_AnyCalendarKind = 11;
pub const AnyCalendarKind_HijriUmmAlQura: capi_AnyCalendarKind = 12;
pub const AnyCalendarKind_Japanese: capi_AnyCalendarKind = 13;
pub const AnyCalendarKind_JapaneseExtended: capi_AnyCalendarKind = 14;
pub const AnyCalendarKind_Persian: capi_AnyCalendarKind = 15;
pub const AnyCalendarKind_Roc: capi_AnyCalendarKind = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_AnyCalendarKind {
    pub value: AnyCalendarKind_Value,
}

pub type AnyCalendarKind_Value = u32;
impl temporal_rs_AnyCalendarKind {
    pub const Iso: AnyCalendarKind_Value = 0;
    pub const Buddhist: AnyCalendarKind_Value = 1;
    pub const Chinese: AnyCalendarKind_Value = 2;
    pub const Coptic: AnyCalendarKind_Value = 3;
    pub const Dangi: AnyCalendarKind_Value = 4;
    pub const Ethiopian: AnyCalendarKind_Value = 5;
    pub const EthiopianAmeteAlem: AnyCalendarKind_Value = 6;
    pub const Gregorian: AnyCalendarKind_Value = 7;
    pub const Hebrew: AnyCalendarKind_Value = 8;
    pub const Indian: AnyCalendarKind_Value = 9;
    pub const HijriTabularTypeIIFriday: AnyCalendarKind_Value = 10;
    pub const HijriTabularTypeIIThursday: AnyCalendarKind_Value = 11;
    pub const HijriUmmAlQura: AnyCalendarKind_Value = 12;
    pub const Japanese: AnyCalendarKind_Value = 13;
    pub const JapaneseExtended: AnyCalendarKind_Value = 14;
    pub const Persian: AnyCalendarKind_Value = 15;
    pub const Roc: AnyCalendarKind_Value = 16;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::Iso } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new_Value(v: AnyCalendarKind_Value) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn to_Value(self) -> AnyCalendarKind_Value { self.value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_AnyCalendarKind_get_for_str_result {
    pub ok: capi_AnyCalendarKind,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_AnyCalendarKind_parse_temporal_calendar_string_result {
    pub ok: capi_AnyCalendarKind,
    pub is_ok: bool,
}

impl temporal_rs_AnyCalendarKind {
    #[inline]
    pub unsafe fn AsFFI(self) -> capi_AnyCalendarKind { self.value }

    #[inline]
    pub unsafe fn FromFFI(c_enum: capi_AnyCalendarKind) -> Self {
        match c_enum {
            AnyCalendarKind_Iso
            | AnyCalendarKind_Buddhist
            | AnyCalendarKind_Chinese
            | AnyCalendarKind_Coptic
            | AnyCalendarKind_Dangi
            | AnyCalendarKind_Ethiopian
            | AnyCalendarKind_EthiopianAmeteAlem
            | AnyCalendarKind_Gregorian
            | AnyCalendarKind_Hebrew
            | AnyCalendarKind_Indian
            | AnyCalendarKind_HijriTabularTypeIIFriday
            | AnyCalendarKind_HijriTabularTypeIIThursday
            | AnyCalendarKind_HijriUmmAlQura
            | AnyCalendarKind_Japanese
            | AnyCalendarKind_JapaneseExtended
            | AnyCalendarKind_Persian
            | AnyCalendarKind_Roc => Self::new_Value(c_enum),
            _ => abort(),
        }
    }

    #[inline]
    pub unsafe fn get_for_str(s: basic_string_view<i8, char_traits_i8>) -> __Cr_optional_15d95<Self> {
        let result: temporal_rs_AnyCalendarKind_get_for_str_result =
            rt::same_bytes(temporal_rs_AnyCalendarKind_get_for_str(DiplomatStringView {
                data: s.data(),
                len: s.size(),
            }));
        if result.is_ok {
            __Cr_optional_15d95::<Self>::__Cr_new_T_389_124fd(Self::FromFFI(result.ok))
        } else {
            __Cr_optional_15d95::<Self>::__Cr_new_nullopt_t_7c9c5(nullopt)
        }
    }

    #[inline]
    pub unsafe fn parse_temporal_calendar_string(
        s: basic_string_view<i8, char_traits_i8>,
    ) -> __Cr_optional_15d95<Self> {
        let result: temporal_rs_AnyCalendarKind_parse_temporal_calendar_string_result =
            rt::same_bytes(temporal_rs_AnyCalendarKind_parse_temporal_calendar_string(DiplomatStringView {
                data: s.data(),
                len: s.size(),
            }));
        if result.is_ok {
            __Cr_optional_15d95::<Self>::__Cr_new_T_389_124fd(Self::FromFFI(result.ok))
        } else {
            __Cr_optional_15d95::<Self>::__Cr_new_nullopt_t_7c9c5(nullopt)
        }
    }
}
