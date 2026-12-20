// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/diplomat_runtime.hpp

use crate::lib::__optional::make_optional::{
    make_optional_OwnedRelativeTo_0, make_optional_TemporalError_0, make_optional_TimeZone_0, make_optional_bool_0,
    make_optional_f64_0, make_optional_i8_0, make_optional_isize_0, make_optional_string_0,
    make_optional_unique_ptr_Duration_0, make_optional_unique_ptr_Instant_0, make_optional_unique_ptr_ParsedDateTime_0,
    make_optional_unique_ptr_ParsedDate_0, make_optional_unique_ptr_ParsedZonedDateTime_0,
    make_optional_unique_ptr_PlainDateTime_0, make_optional_unique_ptr_PlainDate_0,
    make_optional_unique_ptr_PlainMonthDay_0, make_optional_unique_ptr_PlainTime_0,
    make_optional_unique_ptr_PlainYearMonth_0, make_optional_unique_ptr_Provider_0,
    make_optional_unique_ptr_ZonedDateTime_0,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_string;
use crate::lib::__variant::monostate::monostate;
use crate::lib::string::string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::temporal_rs_OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::temporal_rs_TemporalError;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::temporal_rs_TimeZone;
use crate::lib::variant::{
    get_048e, get_0b02, get_0ec8, get_0fc3, get_102a, get_186d, get_1a19, get_1bb8, get_2629, get_379d, get_5836,
    get_63a5, get_6d80, get_6e35, get_93bb, get_9886, get_98df, get_9bf9, get_Ok__TimeZone_e80b, get_Ok__bool_f708,
    get_Ok__f64_Ok__f64_b210, get_Ok__i8_Ok__i8_Err__TemporalError, get_Ok__isize_3037, get_Ok__string_a23e, get_a1e8,
    get_a36d, get_ad7d, get_b491, get_b585, get_b8c5, get_bb56, get_cd09, get_cde8, get_d90f, get_da6c, get_e322,
    get_e665, holds_alternative_0bfd, holds_alternative_1455, holds_alternative_1b97, holds_alternative_218b,
    holds_alternative_3604, holds_alternative_37ed, holds_alternative_4bfe, holds_alternative_4e9b,
    holds_alternative_59fb, holds_alternative_5f04, holds_alternative_7673, holds_alternative_7f30,
    holds_alternative_8978, holds_alternative_8b5e, holds_alternative_Ok__TimeZone_3ee3,
    holds_alternative_Ok__bool_4cd9, holds_alternative_Ok__f64_Ok__f64_52c6,
    holds_alternative_Ok__i8_Ok__i8_Err__TemporalError, holds_alternative_Ok__isize_2c10,
    holds_alternative_Ok__string_fcb7, holds_alternative_a89c, holds_alternative_a90b, holds_alternative_b0f3,
    holds_alternative_b2b6, holds_alternative_b57e, holds_alternative_b5a8, holds_alternative_b6c8,
    holds_alternative_c4c6, holds_alternative_cd9b, holds_alternative_d070, holds_alternative_d40c,
    holds_alternative_dc3d, holds_alternative_e063, holds_alternative_e1cd, holds_alternative_e234,
    holds_alternative_e520, holds_alternative_f724, variant_0772, variant_0b56, variant_217a, variant_315b,
    variant_3d19, variant_41cd, variant_4cc7, variant_50c2, variant_7873, variant_94bb,
    variant_Ok__TimeZone_Err__TemporalError, variant_Ok__bool_Err__TemporalError, variant_Ok__f64_Err__TemporalError,
    variant_Ok__i8_Err__TemporalError, variant_Ok__isize_Err__TemporalError, variant_Ok__string_Err__TemporalError,
    variant_ba0a, variant_c8e2, variant_f66e,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ParsedDate, unique_ptr_ParsedDateTime,
    unique_ptr_ParsedZonedDateTime, unique_ptr_PlainDate, unique_ptr_PlainDateTime, unique_ptr_PlainMonthDay,
    unique_ptr_PlainTime, unique_ptr_PlainYearMonth, unique_ptr_Provider, unique_ptr_ZonedDateTime,
};
use crate::src::copies::lib::__optional::optional::{
    optional_OwnedRelativeTo, optional_TemporalError, optional_TimeZone, optional_bool, optional_f64, optional_i8,
    optional_isize, optional_unique_ptr_Duration, optional_unique_ptr_Instant, optional_unique_ptr_ParsedDate,
    optional_unique_ptr_ParsedDateTime, optional_unique_ptr_ParsedZonedDateTime, optional_unique_ptr_PlainDate,
    optional_unique_ptr_PlainDateTime, optional_unique_ptr_PlainMonthDay, optional_unique_ptr_PlainTime,
    optional_unique_ptr_PlainYearMonth, optional_unique_ptr_Provider, optional_unique_ptr_ZonedDateTime,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiplomatWrite {
    pub context: *mut rt::c_void,
    pub buf: *mut i8,
    pub len: usize,
    pub cap: usize,
    pub grow_failed: bool,
    pub flush: Option<unsafe extern "C" fn(*mut DiplomatWrite)>,
    pub grow: Option<unsafe extern "C" fn(*mut DiplomatWrite, usize) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionU8 {
    pub ok: u8,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionU16 {
    pub ok: u16,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionI32 {
    pub ok: i32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiplomatU32View {
    pub data: *const u32,
    pub len: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionU32 {
    pub ok: u32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionI64 {
    pub ok: isize,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionF64 {
    pub ok: f64,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiplomatStringView {
    pub data: *const i8,
    pub len: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionStringView {
    pub ok: DiplomatStringView,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiplomatString16View {
    pub data: *const u16,
    pub len: usize,
}

#[inline]
pub unsafe fn _flush(w: *mut DiplomatWrite) {
    let string = (*w).context as *mut string;
    string::resize(string, (*w).len);
}

#[inline]
pub unsafe fn _grow_impl(w: *mut DiplomatWrite, requested: usize) -> bool {
    let string = (*w).context as *mut string;
    string::resize(string, requested);
    (*w).cap = string::length(string);
    (*w).buf = string::op_index(string, 0);
    true
}

#[inline]
pub unsafe fn _grow(w: *mut DiplomatWrite, requested: usize) -> bool { _grow_impl(w, requested) }

#[inline]
pub unsafe fn WriteFromString(string: *mut string) -> DiplomatWrite {
    let mut w = rt::room!(DiplomatWrite);
    w.context = string as *mut rt::c_void;
    w.buf = string::op_index(string, 0);
    w.len = string::length(string);
    w.cap = string::length(string);
    // Will never become true, as _grow is infallible.
    w.grow_failed = false;
    w.flush = rt::c_callback(Some(_flush as unsafe fn(*mut DiplomatWrite)));
    w.grow = rt::c_callback(Some(_grow as unsafe fn(*mut DiplomatWrite, usize) -> bool));
    w
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__bool {
    pub inner: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__f64 {
    pub inner: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__isize {
    pub inner: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__i8 {
    pub inner: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__string {
    pub inner: string,
}

impl rt::Destroy for Ok__string {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__string) { Ok__string::dtor(this) }
}

impl Ok__string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__unique_ptr_Duration {
    pub inner: unique_ptr_Duration,
}

impl rt::Destroy for Ok__unique_ptr_Duration {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__unique_ptr_Duration) { Ok__unique_ptr_Duration::dtor(this) }
}

impl Ok__unique_ptr_Duration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Duration::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__unique_ptr_Instant {
    pub inner: unique_ptr_Instant,
}

impl rt::Destroy for Ok__unique_ptr_Instant {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__unique_ptr_Instant) { Ok__unique_ptr_Instant::dtor(this) }
}

impl Ok__unique_ptr_Instant {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Instant::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__unique_ptr_ParsedDate {
    pub inner: unique_ptr_ParsedDate,
}

impl rt::Destroy for Ok__unique_ptr_ParsedDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__unique_ptr_ParsedDate) { Ok__unique_ptr_ParsedDate::dtor(this) }
}

impl Ok__unique_ptr_ParsedDate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ParsedDate::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__unique_ptr_ParsedDateTime {
    pub inner: unique_ptr_ParsedDateTime,
}

impl rt::Destroy for Ok__unique_ptr_ParsedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__unique_ptr_ParsedDateTime) { Ok__unique_ptr_ParsedDateTime::dtor(this) }
}

impl Ok__unique_ptr_ParsedDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ParsedDateTime::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__unique_ptr_ParsedZonedDateTime {
    pub inner: unique_ptr_ParsedZonedDateTime,
}

impl rt::Destroy for Ok__unique_ptr_ParsedZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__unique_ptr_ParsedZonedDateTime) { Ok__unique_ptr_ParsedZonedDateTime::dtor(this) }
}

impl Ok__unique_ptr_ParsedZonedDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ParsedZonedDateTime::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__unique_ptr_PlainDate {
    pub inner: unique_ptr_PlainDate,
}

impl rt::Destroy for Ok__unique_ptr_PlainDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__unique_ptr_PlainDate) { Ok__unique_ptr_PlainDate::dtor(this) }
}

impl Ok__unique_ptr_PlainDate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_PlainDate::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__unique_ptr_PlainDateTime {
    pub inner: unique_ptr_PlainDateTime,
}

impl rt::Destroy for Ok__unique_ptr_PlainDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__unique_ptr_PlainDateTime) { Ok__unique_ptr_PlainDateTime::dtor(this) }
}

impl Ok__unique_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_PlainDateTime::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__unique_ptr_PlainMonthDay {
    pub inner: unique_ptr_PlainMonthDay,
}

impl rt::Destroy for Ok__unique_ptr_PlainMonthDay {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__unique_ptr_PlainMonthDay) { Ok__unique_ptr_PlainMonthDay::dtor(this) }
}

impl Ok__unique_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_PlainMonthDay::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__unique_ptr_PlainTime {
    pub inner: unique_ptr_PlainTime,
}

impl rt::Destroy for Ok__unique_ptr_PlainTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__unique_ptr_PlainTime) { Ok__unique_ptr_PlainTime::dtor(this) }
}

impl Ok__unique_ptr_PlainTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_PlainTime::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__unique_ptr_PlainYearMonth {
    pub inner: unique_ptr_PlainYearMonth,
}

impl rt::Destroy for Ok__unique_ptr_PlainYearMonth {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__unique_ptr_PlainYearMonth) { Ok__unique_ptr_PlainYearMonth::dtor(this) }
}

impl Ok__unique_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_PlainYearMonth::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__unique_ptr_Provider {
    pub inner: unique_ptr_Provider,
}

impl rt::Destroy for Ok__unique_ptr_Provider {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__unique_ptr_Provider) { Ok__unique_ptr_Provider::dtor(this) }
}

impl Ok__unique_ptr_Provider {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Provider::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__unique_ptr_ZonedDateTime {
    pub inner: unique_ptr_ZonedDateTime,
}

impl rt::Destroy for Ok__unique_ptr_ZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__unique_ptr_ZonedDateTime) { Ok__unique_ptr_ZonedDateTime::dtor(this) }
}

impl Ok__unique_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ZonedDateTime::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__OwnedRelativeTo {
    pub inner: temporal_rs_OwnedRelativeTo,
}

impl rt::Destroy for Ok__OwnedRelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok__OwnedRelativeTo) { Ok__OwnedRelativeTo::dtor(this) }
}

impl Ok__OwnedRelativeTo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { temporal_rs_OwnedRelativeTo::dtor(&raw mut (*this).inner); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok__TimeZone {
    pub inner: temporal_rs_TimeZone,
}

impl Ok__string {
    // Move constructor always allowed
    #[inline]
    pub unsafe fn ctor(this: *mut Self, i: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).inner, i);
    }
}

impl Ok__unique_ptr_Duration {
    #[inline]
    pub unsafe fn new(i: *mut unique_ptr_Duration) -> Self { Self { inner: unique_ptr_Duration::new(i) } }
}

impl Ok__unique_ptr_Instant {
    #[inline]
    pub unsafe fn new(i: *mut unique_ptr_Instant) -> Self { Self { inner: unique_ptr_Instant::new(i) } }
}

impl Ok__unique_ptr_ParsedDate {
    #[inline]
    pub unsafe fn new(i: *mut unique_ptr_ParsedDate) -> Self { Self { inner: unique_ptr_ParsedDate::new(i) } }
}

impl Ok__unique_ptr_ParsedDateTime {
    #[inline]
    pub unsafe fn new(i: *mut unique_ptr_ParsedDateTime) -> Self { Self { inner: unique_ptr_ParsedDateTime::new(i) } }
}

impl Ok__unique_ptr_ParsedZonedDateTime {
    #[inline]
    pub unsafe fn new(i: *mut unique_ptr_ParsedZonedDateTime) -> Self {
        Self { inner: unique_ptr_ParsedZonedDateTime::new(i) }
    }
}

impl Ok__unique_ptr_PlainDate {
    #[inline]
    pub unsafe fn new(i: *mut unique_ptr_PlainDate) -> Self { Self { inner: unique_ptr_PlainDate::new(i) } }
}

impl Ok__unique_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn new(i: *mut unique_ptr_PlainDateTime) -> Self { Self { inner: unique_ptr_PlainDateTime::new(i) } }
}

impl Ok__unique_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn new(i: *mut unique_ptr_PlainMonthDay) -> Self { Self { inner: unique_ptr_PlainMonthDay::new(i) } }
}

impl Ok__unique_ptr_PlainTime {
    #[inline]
    pub unsafe fn new(i: *mut unique_ptr_PlainTime) -> Self { Self { inner: unique_ptr_PlainTime::new(i) } }
}

impl Ok__unique_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn new(i: *mut unique_ptr_PlainYearMonth) -> Self { Self { inner: unique_ptr_PlainYearMonth::new(i) } }
}

impl Ok__unique_ptr_Provider {
    #[inline]
    pub unsafe fn new(i: *mut unique_ptr_Provider) -> Self { Self { inner: unique_ptr_Provider::new(i) } }
}

impl Ok__unique_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn new(i: *mut unique_ptr_ZonedDateTime) -> Self { Self { inner: unique_ptr_ZonedDateTime::new(i) } }
}

impl Ok__OwnedRelativeTo {
    #[inline]
    pub unsafe fn new(i: *mut temporal_rs_OwnedRelativeTo) -> Self {
        Self { inner: temporal_rs_OwnedRelativeTo::new_OwnedRelativeTo_ref(i) }
    }
}

impl Ok__TimeZone {
    #[inline]
    pub unsafe fn new(i: *mut temporal_rs_TimeZone) -> Self { Self { inner: *i } }
}

impl Ok__bool {
    //  copy constructor allowed only for trivially copyable types
    #[inline]
    pub unsafe fn new_bool_void(i: bool) -> Self { Self { inner: i } }
}

impl Ok__f64 {
    #[inline]
    pub unsafe fn new_f64_void(i: f64) -> Self { Self { inner: i } }
}

impl Ok__isize {
    #[inline]
    pub unsafe fn new_isize_void(i: isize) -> Self { Self { inner: i } }
}

impl Ok__i8 {
    #[inline]
    pub unsafe fn new_i8_void(i: i8) -> Self { Self { inner: i } }
}

impl Ok__string {
    #[inline]
    pub unsafe fn ctor_Ok__string_ref(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).inner, &raw mut (*p1).inner);
    }
}

impl Ok__unique_ptr_Duration {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Duration_ref(p1: *mut Self) -> Self {
        Self { inner: unique_ptr_Duration::new(&raw mut (*p1).inner) }
    }
}

impl Ok__unique_ptr_Instant {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Instant_ref(p1: *mut Self) -> Self {
        Self { inner: unique_ptr_Instant::new(&raw mut (*p1).inner) }
    }
}

impl Ok__unique_ptr_ParsedDate {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ParsedDate_ref(p1: *mut Self) -> Self {
        Self { inner: unique_ptr_ParsedDate::new(&raw mut (*p1).inner) }
    }
}

impl Ok__unique_ptr_ParsedDateTime {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ParsedDateTime_ref(p1: *mut Self) -> Self {
        Self { inner: unique_ptr_ParsedDateTime::new(&raw mut (*p1).inner) }
    }
}

impl Ok__unique_ptr_ParsedZonedDateTime {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ParsedZonedDateTime_ref(p1: *mut Self) -> Self {
        Self { inner: unique_ptr_ParsedZonedDateTime::new(&raw mut (*p1).inner) }
    }
}

impl Ok__unique_ptr_PlainDate {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainDate_ref(p1: *mut Self) -> Self {
        Self { inner: unique_ptr_PlainDate::new(&raw mut (*p1).inner) }
    }
}

impl Ok__unique_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainDateTime_ref(p1: *mut Self) -> Self {
        Self { inner: unique_ptr_PlainDateTime::new(&raw mut (*p1).inner) }
    }
}

impl Ok__unique_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainMonthDay_ref(p1: *mut Self) -> Self {
        Self { inner: unique_ptr_PlainMonthDay::new(&raw mut (*p1).inner) }
    }
}

impl Ok__unique_ptr_PlainTime {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainTime_ref(p1: *mut Self) -> Self {
        Self { inner: unique_ptr_PlainTime::new(&raw mut (*p1).inner) }
    }
}

impl Ok__unique_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainYearMonth_ref(p1: *mut Self) -> Self {
        Self { inner: unique_ptr_PlainYearMonth::new(&raw mut (*p1).inner) }
    }
}

impl Ok__unique_ptr_Provider {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Provider_ref(p1: *mut Self) -> Self {
        Self { inner: unique_ptr_Provider::new(&raw mut (*p1).inner) }
    }
}

impl Ok__unique_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ZonedDateTime_ref(p1: *mut Self) -> Self {
        Self { inner: unique_ptr_ZonedDateTime::new(&raw mut (*p1).inner) }
    }
}

impl Ok__OwnedRelativeTo {
    #[inline]
    pub unsafe fn new_Ok__OwnedRelativeTo_ref(p1: *mut Self) -> Self {
        Self { inner: temporal_rs_OwnedRelativeTo::new_OwnedRelativeTo_ref(&raw mut (*p1).inner) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Err__monostate {
    pub inner: monostate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Err__TemporalError {
    pub inner: temporal_rs_TemporalError,
}

impl Err__TemporalError {
    // Move constructor always allowed
    #[inline]
    pub unsafe fn new(i: *mut temporal_rs_TemporalError) -> Self { Self { inner: *i } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_bool_TemporalError {
    pub val: variant_Ok__bool_Err__TemporalError,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_f64_TemporalError {
    pub val: variant_Ok__f64_Err__TemporalError,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_isize_TemporalError {
    pub val: variant_Ok__isize_Err__TemporalError,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_i8_TemporalError {
    pub val: variant_Ok__i8_Err__TemporalError,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_string_TemporalError {
    pub val: variant_Ok__string_Err__TemporalError,
}

impl rt::Destroy for result_string_TemporalError {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_string_TemporalError) { result_string_TemporalError::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_c981 {
    pub val: variant_7873,
}

impl rt::Destroy for result_c981 {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_c981) { result_c981::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_unique_ptr_Instant_TemporalError {
    pub val: variant_ba0a,
}

impl rt::Destroy for result_unique_ptr_Instant_TemporalError {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_unique_ptr_Instant_TemporalError) {
        result_unique_ptr_Instant_TemporalError::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_d01c {
    pub val: variant_4cc7,
}

impl rt::Destroy for result_d01c {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_d01c) { result_d01c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_a482 {
    pub val: variant_50c2,
}

impl rt::Destroy for result_a482 {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_a482) { result_a482::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_03af {
    pub val: variant_94bb,
}

impl rt::Destroy for result_03af {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_03af) { result_03af::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_ad16 {
    pub val: variant_0b56,
}

impl rt::Destroy for result_ad16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_ad16) { result_ad16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_a930 {
    pub val: variant_f66e,
}

impl rt::Destroy for result_a930 {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_a930) { result_a930::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_ed68 {
    pub val: variant_217a,
}

impl rt::Destroy for result_ed68 {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_ed68) { result_ed68::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_a136 {
    pub val: variant_c8e2,
}

impl rt::Destroy for result_a136 {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_a136) { result_a136::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_6482 {
    pub val: variant_3d19,
}

impl rt::Destroy for result_6482 {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_6482) { result_6482::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_unique_ptr_Provider_monostate {
    pub val: variant_41cd,
}

impl rt::Destroy for result_unique_ptr_Provider_monostate {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_unique_ptr_Provider_monostate) {
        result_unique_ptr_Provider_monostate::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_c9b7 {
    pub val: variant_315b,
}

impl rt::Destroy for result_c9b7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_c9b7) { result_c9b7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_OwnedRelativeTo_TemporalError {
    pub val: variant_0772,
}

impl rt::Destroy for result_OwnedRelativeTo_TemporalError {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_OwnedRelativeTo_TemporalError) {
        result_OwnedRelativeTo_TemporalError::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result_TimeZone_TemporalError {
    pub val: variant_Ok__TimeZone_Err__TemporalError,
}

impl result_bool_TemporalError {
    #[inline]
    pub unsafe fn new(v: Ok__bool) -> Self {
        Self { val: variant_Ok__bool_Err__TemporalError::new_Ok__bool_0_0_0_Ok__bool_0_0(v) }
    }
}

impl result_f64_TemporalError {
    #[inline]
    pub unsafe fn new(v: Ok__f64) -> Self {
        Self { val: variant_Ok__f64_Err__TemporalError::new_Ok__f64_0_0_0_Ok__f64_0_0(v) }
    }
}

impl result_isize_TemporalError {
    #[inline]
    pub unsafe fn new(v: Ok__isize) -> Self {
        Self { val: variant_Ok__isize_Err__TemporalError::new_Ok__isize_0_0_0_Ok__isize_0_0(v) }
    }
}

impl result_i8_TemporalError {
    #[inline]
    pub unsafe fn new(v: Ok__i8) -> Self {
        Self { val: variant_Ok__i8_Err__TemporalError::new_Ok__i8_0_0_0_Ok__i8_0_0(v) }
    }
}

impl result_string_TemporalError {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, v: *mut Ok__string) {
        variant_Ok__string_Err__TemporalError::ctor_Ok__string_0_0_0_Ok__string_0_0(&raw mut (*this).val, v);
    }
}

impl result_c981 {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Duration_ref(v: *mut Ok__unique_ptr_Duration) -> Self {
        Self { val: variant_7873::new_585a(v) }
    }
}

impl result_unique_ptr_Instant_TemporalError {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Instant_ref(v: *mut Ok__unique_ptr_Instant) -> Self {
        Self { val: variant_ba0a::new_c753(v) }
    }
}

impl result_d01c {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ParsedDate_ref(v: *mut Ok__unique_ptr_ParsedDate) -> Self {
        Self { val: variant_4cc7::new_b7d5(v) }
    }
}

impl result_a482 {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ParsedDateTime_ref(v: *mut Ok__unique_ptr_ParsedDateTime) -> Self {
        Self { val: variant_50c2::new_4810(v) }
    }
}

impl result_03af {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ParsedZonedDateTime_ref(v: *mut Ok__unique_ptr_ParsedZonedDateTime) -> Self {
        Self { val: variant_94bb::new_5a91(v) }
    }
}

impl result_ad16 {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainDate_ref(v: *mut Ok__unique_ptr_PlainDate) -> Self {
        Self { val: variant_0b56::new_968f(v) }
    }
}

impl result_a930 {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainDateTime_ref(v: *mut Ok__unique_ptr_PlainDateTime) -> Self {
        Self { val: variant_f66e::new_e282(v) }
    }
}

impl result_ed68 {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainMonthDay_ref(v: *mut Ok__unique_ptr_PlainMonthDay) -> Self {
        Self { val: variant_217a::new_a305(v) }
    }
}

impl result_a136 {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainTime_ref(v: *mut Ok__unique_ptr_PlainTime) -> Self {
        Self { val: variant_c8e2::new_347b(v) }
    }
}

impl result_6482 {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainYearMonth_ref(v: *mut Ok__unique_ptr_PlainYearMonth) -> Self {
        Self { val: variant_3d19::new_8073(v) }
    }
}

impl result_unique_ptr_Provider_monostate {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Provider_ref(v: *mut Ok__unique_ptr_Provider) -> Self {
        Self { val: variant_41cd::new_2875(v) }
    }
}

impl result_c9b7 {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ZonedDateTime_ref(v: *mut Ok__unique_ptr_ZonedDateTime) -> Self {
        Self { val: variant_315b::new_b27a(v) }
    }
}

impl result_OwnedRelativeTo_TemporalError {
    #[inline]
    pub unsafe fn new_Ok__OwnedRelativeTo_ref(v: *mut Ok__OwnedRelativeTo) -> Self {
        Self { val: variant_0772::new_a7e7(v) }
    }
}

impl result_TimeZone_TemporalError {
    #[inline]
    pub unsafe fn new(v: *mut Ok__TimeZone) -> Self {
        Self { val: variant_Ok__TimeZone_Err__TemporalError::new_Ok__TimeZone_0_0_22d9(v) }
    }
}

impl result_bool_TemporalError {
    #[inline]
    pub unsafe fn new_Err__TemporalError_ref(v: *mut Err__TemporalError) -> Self {
        Self { val: variant_Ok__bool_Err__TemporalError::new_2c1a(v) }
    }
}

impl result_f64_TemporalError {
    #[inline]
    pub unsafe fn new_Err__TemporalError_ref(v: *mut Err__TemporalError) -> Self {
        Self { val: variant_Ok__f64_Err__TemporalError::new_8d2e(v) }
    }
}

impl result_isize_TemporalError {
    #[inline]
    pub unsafe fn new_Err__TemporalError_ref(v: *mut Err__TemporalError) -> Self {
        Self { val: variant_Ok__isize_Err__TemporalError::new_0ce3(v) }
    }
}

impl result_i8_TemporalError {
    #[inline]
    pub unsafe fn new_Err__TemporalError_ref(v: *mut Err__TemporalError) -> Self {
        Self { val: variant_Ok__i8_Err__TemporalError::new_0bbb(v) }
    }
}

impl result_string_TemporalError {
    #[inline]
    pub unsafe fn new(v: *mut Err__TemporalError) -> Self {
        Self { val: variant_Ok__string_Err__TemporalError::new_6662(v) }
    }
}

impl result_c981 {
    #[inline]
    pub unsafe fn new(v: *mut Err__TemporalError) -> Self { Self { val: variant_7873::new_eabc(v) } }
}

impl result_unique_ptr_Instant_TemporalError {
    #[inline]
    pub unsafe fn new(v: *mut Err__TemporalError) -> Self { Self { val: variant_ba0a::new_0f24(v) } }
}

impl result_d01c {
    #[inline]
    pub unsafe fn new(v: *mut Err__TemporalError) -> Self { Self { val: variant_4cc7::new_7a48(v) } }
}

impl result_a482 {
    #[inline]
    pub unsafe fn new(v: *mut Err__TemporalError) -> Self { Self { val: variant_50c2::new_8031(v) } }
}

impl result_03af {
    #[inline]
    pub unsafe fn new(v: *mut Err__TemporalError) -> Self { Self { val: variant_94bb::new_4b41(v) } }
}

impl result_ad16 {
    #[inline]
    pub unsafe fn new(v: *mut Err__TemporalError) -> Self { Self { val: variant_0b56::new_08dc(v) } }
}

impl result_a930 {
    #[inline]
    pub unsafe fn new(v: *mut Err__TemporalError) -> Self { Self { val: variant_f66e::new_cb34(v) } }
}

impl result_ed68 {
    #[inline]
    pub unsafe fn new(v: *mut Err__TemporalError) -> Self { Self { val: variant_217a::new_ba97(v) } }
}

impl result_a136 {
    #[inline]
    pub unsafe fn new(v: *mut Err__TemporalError) -> Self { Self { val: variant_c8e2::new_a90a(v) } }
}

impl result_6482 {
    #[inline]
    pub unsafe fn new(v: *mut Err__TemporalError) -> Self { Self { val: variant_3d19::new_b41d(v) } }
}

impl result_unique_ptr_Provider_monostate {
    #[inline]
    pub unsafe fn new(v: Err__monostate) -> Self { Self { val: variant_41cd::new_Err__monostate_0_0dd8(v) } }
}

impl result_c9b7 {
    #[inline]
    pub unsafe fn new(v: *mut Err__TemporalError) -> Self { Self { val: variant_315b::new_4cf8(v) } }
}

impl result_OwnedRelativeTo_TemporalError {
    #[inline]
    pub unsafe fn new(v: *mut Err__TemporalError) -> Self { Self { val: variant_0772::new_ff10(v) } }
}

impl result_TimeZone_TemporalError {
    #[inline]
    pub unsafe fn new_Err__TemporalError_ref(v: *mut Err__TemporalError) -> Self {
        Self { val: variant_Ok__TimeZone_Err__TemporalError::new_7e41(v) }
    }
}

impl result_string_TemporalError {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_Ok__string_Err__TemporalError::dtor(&raw mut (*this).val); }
}

impl result_c981 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_7873::dtor(&raw mut (*this).val); }
}

impl result_unique_ptr_Instant_TemporalError {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_ba0a::dtor(&raw mut (*this).val); }
}

impl result_d01c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_4cc7::dtor(&raw mut (*this).val); }
}

impl result_a482 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_50c2::dtor(&raw mut (*this).val); }
}

impl result_03af {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_94bb::dtor(&raw mut (*this).val); }
}

impl result_ad16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_0b56::dtor(&raw mut (*this).val); }
}

impl result_a930 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_f66e::dtor(&raw mut (*this).val); }
}

impl result_ed68 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_217a::dtor(&raw mut (*this).val); }
}

impl result_a136 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_c8e2::dtor(&raw mut (*this).val); }
}

impl result_6482 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_3d19::dtor(&raw mut (*this).val); }
}

impl result_unique_ptr_Provider_monostate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_41cd::dtor(&raw mut (*this).val); }
}

impl result_c9b7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_315b::dtor(&raw mut (*this).val); }
}

impl result_OwnedRelativeTo_TemporalError {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_0772::dtor(&raw mut (*this).val); }
}

impl result_bool_TemporalError {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_Ok__bool_4cd9(&raw const (*this).val) }
}

impl result_f64_TemporalError {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_Ok__f64_Ok__f64_52c6(&raw const (*this).val) }
}

impl result_isize_TemporalError {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_Ok__isize_2c10(&raw const (*this).val) }
}

impl result_i8_TemporalError {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool {
        holds_alternative_Ok__i8_Ok__i8_Err__TemporalError(&raw const (*this).val)
    }
}

impl result_string_TemporalError {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_Ok__string_fcb7(&raw const (*this).val) }
}

impl result_c981 {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_4bfe(&raw const (*this).val) }
}

impl result_unique_ptr_Instant_TemporalError {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_b2b6(&raw const (*this).val) }
}

impl result_d01c {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_1455(&raw const (*this).val) }
}

impl result_a482 {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_e234(&raw const (*this).val) }
}

impl result_03af {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_b57e(&raw const (*this).val) }
}

impl result_ad16 {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_1b97(&raw const (*this).val) }
}

impl result_a930 {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_5f04(&raw const (*this).val) }
}

impl result_ed68 {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_3604(&raw const (*this).val) }
}

impl result_a136 {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_d070(&raw const (*this).val) }
}

impl result_6482 {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_7f30(&raw const (*this).val) }
}

impl result_unique_ptr_Provider_monostate {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_a89c(&raw const (*this).val) }
}

impl result_c9b7 {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_d40c(&raw const (*this).val) }
}

impl result_OwnedRelativeTo_TemporalError {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_e063(&raw const (*this).val) }
}

impl result_TimeZone_TemporalError {
    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool { holds_alternative_Ok__TimeZone_3ee3(&raw const (*this).val) }
}

impl result_bool_TemporalError {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_b0f3(&raw const (*this).val) }
}

impl result_f64_TemporalError {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_b5a8(&raw const (*this).val) }
}

impl result_isize_TemporalError {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_dc3d(&raw const (*this).val) }
}

impl result_i8_TemporalError {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_8b5e(&raw const (*this).val) }
}

impl result_string_TemporalError {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_f724(&raw const (*this).val) }
}

impl result_c981 {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_59fb(&raw const (*this).val) }
}

impl result_unique_ptr_Instant_TemporalError {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_218b(&raw const (*this).val) }
}

impl result_d01c {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_e1cd(&raw const (*this).val) }
}

impl result_a482 {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_c4c6(&raw const (*this).val) }
}

impl result_03af {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_0bfd(&raw const (*this).val) }
}

impl result_ad16 {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_37ed(&raw const (*this).val) }
}

impl result_a930 {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_4e9b(&raw const (*this).val) }
}

impl result_ed68 {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_b6c8(&raw const (*this).val) }
}

impl result_a136 {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_7673(&raw const (*this).val) }
}

impl result_6482 {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_e520(&raw const (*this).val) }
}

impl result_c9b7 {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_8978(&raw const (*this).val) }
}

impl result_OwnedRelativeTo_TemporalError {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_cd9b(&raw const (*this).val) }
}

impl result_TimeZone_TemporalError {
    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool { holds_alternative_a90b(&raw const (*this).val) }
}

impl result_bool_TemporalError {
    #[inline]
    pub unsafe fn ok_bool(this: *mut Self) -> optional_bool {
        if !Self::is_ok(this) {
            return optional_bool::new_nullopt_t(nullopt);
        }
        make_optional_bool_0((*get_Ok__bool_f708(&raw mut (*this).val)).inner)
    }
}

impl result_f64_TemporalError {
    #[inline]
    pub unsafe fn ok_f64(this: *mut Self) -> optional_f64 {
        if !Self::is_ok(this) {
            return optional_f64::new_nullopt_t(nullopt);
        }
        make_optional_f64_0((*get_Ok__f64_Ok__f64_b210(&raw mut (*this).val)).inner)
    }
}

impl result_isize_TemporalError {
    #[inline]
    pub unsafe fn ok_isize(this: *mut Self) -> optional_isize {
        if !Self::is_ok(this) {
            return optional_isize::new_nullopt_t(nullopt);
        }
        make_optional_isize_0((*get_Ok__isize_3037(&raw mut (*this).val)).inner)
    }
}

impl result_i8_TemporalError {
    #[inline]
    pub unsafe fn ok_i8(this: *mut Self) -> optional_i8 {
        if !Self::is_ok(this) {
            return optional_i8::new(nullopt);
        }
        make_optional_i8_0((*get_Ok__i8_Ok__i8_Err__TemporalError(&raw mut (*this).val)).inner)
    }
}

impl result_string_TemporalError {
    #[inline]
    pub unsafe fn ok_string(ret: *mut optional_string, this: *mut Self) {
        if !Self::is_ok(this) {
            *ret = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
            return;
        }
        make_optional_string_0(ret, &raw mut (*get_Ok__string_a23e(&raw mut (*this).val)).inner);
    }
}

impl result_c981 {
    #[inline]
    pub unsafe fn ok_unique_ptr_Duration(ret: *mut optional_unique_ptr_Duration, this: *mut Self) {
        if !Self::is_ok(this) {
            *ret = optional_unique_ptr_Duration::new(nullopt);
            return;
        }
        make_optional_unique_ptr_Duration_0(ret, &raw mut (*get_0ec8(&raw mut (*this).val)).inner);
    }
}

impl result_unique_ptr_Instant_TemporalError {
    #[inline]
    pub unsafe fn ok_unique_ptr_Instant(ret: *mut optional_unique_ptr_Instant, this: *mut Self) {
        if !Self::is_ok(this) {
            *ret = optional_unique_ptr_Instant::new(nullopt);
            return;
        }
        make_optional_unique_ptr_Instant_0(ret, &raw mut (*get_1bb8(&raw mut (*this).val)).inner);
    }
}

impl result_d01c {
    #[inline]
    pub unsafe fn ok_unique_ptr_ParsedDate(ret: *mut optional_unique_ptr_ParsedDate, this: *mut Self) {
        if !Self::is_ok(this) {
            *ret = optional_unique_ptr_ParsedDate::new(nullopt);
            return;
        }
        make_optional_unique_ptr_ParsedDate_0(ret, &raw mut (*get_b8c5(&raw mut (*this).val)).inner);
    }
}

impl result_a482 {
    #[inline]
    pub unsafe fn ok_unique_ptr_ParsedDateTime(ret: *mut optional_unique_ptr_ParsedDateTime, this: *mut Self) {
        if !Self::is_ok(this) {
            *ret = optional_unique_ptr_ParsedDateTime::new(nullopt);
            return;
        }
        make_optional_unique_ptr_ParsedDateTime_0(ret, &raw mut (*get_d90f(&raw mut (*this).val)).inner);
    }
}

impl result_03af {
    #[inline]
    pub unsafe fn ok_unique_ptr_ParsedZonedDateTime(
        ret: *mut optional_unique_ptr_ParsedZonedDateTime,
        this: *mut Self,
    ) {
        if !Self::is_ok(this) {
            *ret = optional_unique_ptr_ParsedZonedDateTime::new(nullopt);
            return;
        }
        make_optional_unique_ptr_ParsedZonedDateTime_0(ret, &raw mut (*get_63a5(&raw mut (*this).val)).inner);
    }
}

impl result_ad16 {
    #[inline]
    pub unsafe fn ok_unique_ptr_PlainDate(ret: *mut optional_unique_ptr_PlainDate, this: *mut Self) {
        if !Self::is_ok(this) {
            *ret = optional_unique_ptr_PlainDate::new(nullopt);
            return;
        }
        make_optional_unique_ptr_PlainDate_0(ret, &raw mut (*get_048e(&raw mut (*this).val)).inner);
    }
}

impl result_a930 {
    #[inline]
    pub unsafe fn ok_unique_ptr_PlainDateTime(ret: *mut optional_unique_ptr_PlainDateTime, this: *mut Self) {
        if !Self::is_ok(this) {
            *ret = optional_unique_ptr_PlainDateTime::new(nullopt);
            return;
        }
        make_optional_unique_ptr_PlainDateTime_0(ret, &raw mut (*get_93bb(&raw mut (*this).val)).inner);
    }
}

impl result_ed68 {
    #[inline]
    pub unsafe fn ok_unique_ptr_PlainMonthDay(ret: *mut optional_unique_ptr_PlainMonthDay, this: *mut Self) {
        if !Self::is_ok(this) {
            *ret = optional_unique_ptr_PlainMonthDay::new(nullopt);
            return;
        }
        make_optional_unique_ptr_PlainMonthDay_0(ret, &raw mut (*get_ad7d(&raw mut (*this).val)).inner);
    }
}

impl result_a136 {
    #[inline]
    pub unsafe fn ok_unique_ptr_PlainTime(ret: *mut optional_unique_ptr_PlainTime, this: *mut Self) {
        if !Self::is_ok(this) {
            *ret = optional_unique_ptr_PlainTime::new(nullopt);
            return;
        }
        make_optional_unique_ptr_PlainTime_0(ret, &raw mut (*get_6d80(&raw mut (*this).val)).inner);
    }
}

impl result_6482 {
    #[inline]
    pub unsafe fn ok_unique_ptr_PlainYearMonth(ret: *mut optional_unique_ptr_PlainYearMonth, this: *mut Self) {
        if !Self::is_ok(this) {
            *ret = optional_unique_ptr_PlainYearMonth::new(nullopt);
            return;
        }
        make_optional_unique_ptr_PlainYearMonth_0(ret, &raw mut (*get_0b02(&raw mut (*this).val)).inner);
    }
}

impl result_unique_ptr_Provider_monostate {
    #[inline]
    pub unsafe fn ok_unique_ptr_Provider(ret: *mut optional_unique_ptr_Provider, this: *mut Self) {
        if !Self::is_ok(this) {
            *ret = optional_unique_ptr_Provider::new(nullopt);
            return;
        }
        make_optional_unique_ptr_Provider_0(ret, &raw mut (*get_b491(&raw mut (*this).val)).inner);
    }
}

impl result_c9b7 {
    #[inline]
    pub unsafe fn ok_unique_ptr_ZonedDateTime(ret: *mut optional_unique_ptr_ZonedDateTime, this: *mut Self) {
        if !Self::is_ok(this) {
            *ret = optional_unique_ptr_ZonedDateTime::new(nullopt);
            return;
        }
        make_optional_unique_ptr_ZonedDateTime_0(ret, &raw mut (*get_9886(&raw mut (*this).val)).inner);
    }
}

impl result_OwnedRelativeTo_TemporalError {
    #[inline]
    pub unsafe fn ok_OwnedRelativeTo(ret: *mut optional_OwnedRelativeTo, this: *mut Self) {
        if !Self::is_ok(this) {
            *ret = optional_OwnedRelativeTo::new(nullopt);
            return;
        }
        make_optional_OwnedRelativeTo_0(ret, &raw mut (*get_e665(&raw mut (*this).val)).inner);
    }
}

impl result_TimeZone_TemporalError {
    #[inline]
    pub unsafe fn ok_TimeZone(this: *mut Self) -> optional_TimeZone {
        if !Self::is_ok(this) {
            return optional_TimeZone::new_nullopt_t(nullopt);
        }
        make_optional_TimeZone_0(&raw mut (*get_Ok__TimeZone_e80b(&raw mut (*this).val)).inner)
    }
}

impl result_bool_TemporalError {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_2629(&raw mut (*this).val)).inner)
    }
}

impl result_f64_TemporalError {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_a36d(&raw mut (*this).val)).inner)
    }
}

impl result_isize_TemporalError {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_bb56(&raw mut (*this).val)).inner)
    }
}

impl result_i8_TemporalError {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_a1e8(&raw mut (*this).val)).inner)
    }
}

impl result_string_TemporalError {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_6e35(&raw mut (*this).val)).inner)
    }
}

impl result_c981 {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_0fc3(&raw mut (*this).val)).inner)
    }
}

impl result_unique_ptr_Instant_TemporalError {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_379d(&raw mut (*this).val)).inner)
    }
}

impl result_d01c {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_e322(&raw mut (*this).val)).inner)
    }
}

impl result_a482 {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_da6c(&raw mut (*this).val)).inner)
    }
}

impl result_03af {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_cd09(&raw mut (*this).val)).inner)
    }
}

impl result_ad16 {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_5836(&raw mut (*this).val)).inner)
    }
}

impl result_a930 {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_1a19(&raw mut (*this).val)).inner)
    }
}

impl result_ed68 {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_102a(&raw mut (*this).val)).inner)
    }
}

impl result_a136 {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_98df(&raw mut (*this).val)).inner)
    }
}

impl result_6482 {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_cde8(&raw mut (*this).val)).inner)
    }
}

impl result_c9b7 {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_b585(&raw mut (*this).val)).inner)
    }
}

impl result_OwnedRelativeTo_TemporalError {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_186d(&raw mut (*this).val)).inner)
    }
}

impl result_TimeZone_TemporalError {
    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> optional_TemporalError {
        if !Self::is_err(this) {
            return optional_TemporalError::new(nullopt);
        }
        make_optional_TemporalError_0(&raw mut (*get_9bf9(&raw mut (*this).val)).inner)
    }
}
