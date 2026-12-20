// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/diplomat_runtime.hpp

use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ParsedDate,
    unique_ptr_ParsedDateTime, unique_ptr_ParsedZonedDateTime, unique_ptr_PlainDate, unique_ptr_PlainDateTime,
    unique_ptr_PlainMonthDay, unique_ptr_PlainTime, unique_ptr_PlainYearMonth, unique_ptr_Provider,
    unique_ptr_ZonedDateTime,
};
use crate::lib::__optional::make_optional::{
    __Cr_make_optional_T_67_66c65, __Cr_make_optional_T_67_c4cbb, __Cr_make_optional_T_67_cd38d,
    make_optional_OwnedRelativeTo_0, make_optional_string_0,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_85709, __Cr___optional_move_base_b371d, __Cr_optional_15d95, __Cr_optional_695cf,
    __optional_move_base_OwnedRelativeTo_0, __optional_move_base_unique_ptr_Provider_0, optional_string,
};
use crate::lib::__variant::monostate::monostate;
use crate::lib::string::basic_string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::temporal_rs_OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::temporal_rs_TemporalError;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::temporal_rs_TimeZone;
use crate::lib::variant::{
    __Cr_get_T_1399_0c8d3, __Cr_get_T_1399_0ee07, __Cr_get_T_1399_38b13, __Cr_get_T_1399_764af, __Cr_get_T_1399_87915,
    __Cr_get_T_1399_94709, __Cr_holds_alternative_T_1345_635a5, __Cr_holds_alternative_T_1345_af379,
    __Cr_variant_38731, __Cr_variant_cdab3, __variant_detail___union_b582d, __variant_detail___union_c272f,
    __variant_detail___union_ee079, get_6e35, get_Ok__string_a23e, get_b491,
    holds_alternative_variant_Ok__string_Err__TemporalError_ref, variant_41cd, variant_Ok__TimeZone_Err__TemporalError,
    variant_Ok__bool_Err__TemporalError, variant_Ok__f64_Err__TemporalError, variant_Ok__i8_Err__TemporalError,
    variant_Ok__isize_Err__TemporalError, variant_Ok__string_Err__TemporalError,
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
    let string = (*w).context as *mut basic_string<i8>;
    <basic_string<i8>>::__Cr_resize_usize_e5ae4(string, (*w).len);
}

#[inline]
pub unsafe fn _grow_impl(w: *mut DiplomatWrite, requested: usize) -> bool {
    let string = (*w).context as *mut basic_string<i8>;
    <basic_string<i8>>::__Cr_resize_usize_e5ae4(string, requested);
    (*w).cap = <basic_string<i8>>::__Cr_length_const_f9999(string);
    (*w).buf = <basic_string<i8>>::__Cr_op_index_usize_7901d(string, 0);
    true
}

#[inline]
pub unsafe fn _grow(w: *mut DiplomatWrite, requested: usize) -> bool { _grow_impl(w, requested) }

#[inline]
pub unsafe fn WriteFromString(string: *mut basic_string<i8>) -> DiplomatWrite {
    let mut w = rt::room!(DiplomatWrite);
    w.context = string as *mut rt::c_void;
    w.buf = <basic_string<i8>>::__Cr_op_index_usize_7901d(string, 0);
    w.len = <basic_string<i8>>::__Cr_length_const_f9999(string);
    w.cap = <basic_string<i8>>::__Cr_length_const_f9999(string);
    // Will never become true, as _grow is infallible.
    w.grow_failed = false;
    w.flush = rt::c_callback(Some(_flush as unsafe fn(*mut DiplomatWrite)));
    w.grow = rt::c_callback(Some(_grow as unsafe fn(*mut DiplomatWrite, usize) -> bool));
    w
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ok_<T> {
    pub inner: T,
}

impl rt::Destroy for Ok_<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<basic_string<i8>>) { Ok_::<basic_string<i8>>::diplomat_dtor_c9d48(this) }
}

impl Ok_<basic_string<i8>> {
    #[inline]
    pub unsafe fn diplomat_dtor_c9d48(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).inner); }

    /// Move constructor always allowed
    #[inline]
    pub unsafe fn ctor(this: *mut Self, i: *mut basic_string<i8>) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).inner, i);
    }

    #[inline]
    pub unsafe fn ctor_Ok__string_ref(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).inner, &raw mut (*p1).inner);
    }
}

impl rt::Destroy for Ok_<unique_ptr_Duration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<unique_ptr_Duration>) { Ok_::<unique_ptr_Duration>::diplomat_dtor_fa5d0(this) }
}

impl Ok_<unique_ptr_Duration> {
    #[inline]
    pub unsafe fn diplomat_dtor_fa5d0(this: *mut Self) { unique_ptr_Duration::__Cr_dtor_d227d(&raw mut (*this).inner); }
}

impl rt::Destroy for Ok_<unique_ptr_Instant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<unique_ptr_Instant>) { Ok_::<unique_ptr_Instant>::diplomat_dtor_7c4e7(this) }
}

impl Ok_<unique_ptr_Instant> {
    #[inline]
    pub unsafe fn diplomat_dtor_7c4e7(this: *mut Self) { unique_ptr_Instant::__Cr_dtor_afd37(&raw mut (*this).inner); }
}

impl rt::Destroy for Ok_<unique_ptr_ParsedDate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<unique_ptr_ParsedDate>) { Ok_::<unique_ptr_ParsedDate>::diplomat_dtor_5a2b0(this) }
}

impl Ok_<unique_ptr_ParsedDate> {
    #[inline]
    pub unsafe fn diplomat_dtor_5a2b0(this: *mut Self) {
        unique_ptr_ParsedDate::__Cr_dtor_ab7f1(&raw mut (*this).inner);
    }
}

impl rt::Destroy for Ok_<unique_ptr_ParsedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<unique_ptr_ParsedDateTime>) {
        Ok_::<unique_ptr_ParsedDateTime>::diplomat_dtor_9eefe(this)
    }
}

impl Ok_<unique_ptr_ParsedDateTime> {
    #[inline]
    pub unsafe fn diplomat_dtor_9eefe(this: *mut Self) {
        unique_ptr_ParsedDateTime::__Cr_dtor_844be(&raw mut (*this).inner);
    }
}

impl rt::Destroy for Ok_<unique_ptr_ParsedZonedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<unique_ptr_ParsedZonedDateTime>) {
        Ok_::<unique_ptr_ParsedZonedDateTime>::diplomat_dtor_6a88a(this)
    }
}

impl Ok_<unique_ptr_ParsedZonedDateTime> {
    #[inline]
    pub unsafe fn diplomat_dtor_6a88a(this: *mut Self) {
        unique_ptr_ParsedZonedDateTime::__Cr_dtor_70203(&raw mut (*this).inner);
    }
}

impl rt::Destroy for Ok_<unique_ptr_PlainDate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<unique_ptr_PlainDate>) { Ok_::<unique_ptr_PlainDate>::diplomat_dtor_fc63c(this) }
}

impl Ok_<unique_ptr_PlainDate> {
    #[inline]
    pub unsafe fn diplomat_dtor_fc63c(this: *mut Self) {
        unique_ptr_PlainDate::__Cr_dtor_ce774(&raw mut (*this).inner);
    }
}

impl rt::Destroy for Ok_<unique_ptr_PlainDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<unique_ptr_PlainDateTime>) {
        Ok_::<unique_ptr_PlainDateTime>::diplomat_dtor_9b34d(this)
    }
}

impl Ok_<unique_ptr_PlainDateTime> {
    #[inline]
    pub unsafe fn diplomat_dtor_9b34d(this: *mut Self) {
        unique_ptr_PlainDateTime::__Cr_dtor_90109(&raw mut (*this).inner);
    }
}

impl rt::Destroy for Ok_<unique_ptr_PlainMonthDay> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<unique_ptr_PlainMonthDay>) {
        Ok_::<unique_ptr_PlainMonthDay>::diplomat_dtor_ea2d2(this)
    }
}

impl Ok_<unique_ptr_PlainMonthDay> {
    #[inline]
    pub unsafe fn diplomat_dtor_ea2d2(this: *mut Self) {
        unique_ptr_PlainMonthDay::__Cr_dtor_fb504(&raw mut (*this).inner);
    }
}

impl rt::Destroy for Ok_<unique_ptr_PlainTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<unique_ptr_PlainTime>) { Ok_::<unique_ptr_PlainTime>::diplomat_dtor_2cccf(this) }
}

impl Ok_<unique_ptr_PlainTime> {
    #[inline]
    pub unsafe fn diplomat_dtor_2cccf(this: *mut Self) {
        unique_ptr_PlainTime::__Cr_dtor_298e4(&raw mut (*this).inner);
    }
}

impl rt::Destroy for Ok_<unique_ptr_PlainYearMonth> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<unique_ptr_PlainYearMonth>) {
        Ok_::<unique_ptr_PlainYearMonth>::diplomat_dtor_a043a(this)
    }
}

impl Ok_<unique_ptr_PlainYearMonth> {
    #[inline]
    pub unsafe fn diplomat_dtor_a043a(this: *mut Self) {
        unique_ptr_PlainYearMonth::__Cr_dtor_00c2f(&raw mut (*this).inner);
    }
}

impl rt::Destroy for Ok_<unique_ptr_Provider> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<unique_ptr_Provider>) { Ok_::<unique_ptr_Provider>::diplomat_dtor_8de47(this) }
}

impl Ok_<unique_ptr_Provider> {
    #[inline]
    pub unsafe fn diplomat_dtor_8de47(this: *mut Self) { unique_ptr_Provider::__Cr_dtor_48de0(&raw mut (*this).inner); }
}

impl rt::Destroy for Ok_<unique_ptr_ZonedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<unique_ptr_ZonedDateTime>) {
        Ok_::<unique_ptr_ZonedDateTime>::diplomat_dtor_0269d(this)
    }
}

impl Ok_<unique_ptr_ZonedDateTime> {
    #[inline]
    pub unsafe fn diplomat_dtor_0269d(this: *mut Self) {
        unique_ptr_ZonedDateTime::__Cr_dtor_b449e(&raw mut (*this).inner);
    }
}

impl rt::Destroy for Ok_<temporal_rs_OwnedRelativeTo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok_<temporal_rs_OwnedRelativeTo>) {
        Ok_::<temporal_rs_OwnedRelativeTo>::diplomat_dtor_8db79(this)
    }
}

impl Ok_<temporal_rs_OwnedRelativeTo> {
    #[inline]
    pub unsafe fn diplomat_dtor_8db79(this: *mut Self) { temporal_rs_OwnedRelativeTo::dtor(&raw mut (*this).inner); }

    #[inline]
    pub unsafe fn new_OwnedRelativeTo_ref(i: *mut temporal_rs_OwnedRelativeTo) -> Self {
        Self { inner: temporal_rs_OwnedRelativeTo::new_OwnedRelativeTo_ref(i) }
    }

    #[inline]
    pub unsafe fn new_Ok__OwnedRelativeTo_ref(p1: *mut Self) -> Self {
        Self { inner: temporal_rs_OwnedRelativeTo::new_OwnedRelativeTo_ref(&raw mut (*p1).inner) }
    }
}

impl<T: Copy> Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    #[inline]
    pub unsafe fn diplomat_new_T_45ef5(i: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>) -> Self {
        Self { inner: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(i) }
    }

    #[inline]
    pub unsafe fn diplomat_new_T_7eb89(p1: *mut Self) -> Self {
        Self { inner: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(&raw mut (*p1).inner) }
    }
}

impl Ok_<temporal_rs_TimeZone> {
    #[inline]
    pub unsafe fn new_TimeZone_ref(i: *mut temporal_rs_TimeZone) -> Self { Self { inner: *i } }
}

impl<T: Copy> Ok_<T> {
    ///  copy constructor allowed only for trivially copyable types
    #[inline]
    pub unsafe fn new_154(i: T) -> Self { Self { inner: i } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Err_<T> {
    pub inner: T,
}

impl Err_<temporal_rs_TemporalError> {
    /// Move constructor always allowed
    #[inline]
    pub unsafe fn new(i: *mut temporal_rs_TemporalError) -> Self { Self { inner: *i } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result<T, E, U = __Cr_variant_cdab3<T, E, __variant_detail___union_b582d<0, Ok_<T>, Err_<E>, 1, 2>>> {
    pub val: U,
    pub _of: std::marker::PhantomData<(T, E)>,
}

pub type result_bool_TemporalError = result<bool, temporal_rs_TemporalError, variant_Ok__bool_Err__TemporalError>;

pub type result_f64_TemporalError = result<f64, temporal_rs_TemporalError, variant_Ok__f64_Err__TemporalError>;

pub type result_isize_TemporalError = result<isize, temporal_rs_TemporalError, variant_Ok__isize_Err__TemporalError>;

pub type result_i8_TemporalError = result<i8, temporal_rs_TemporalError, variant_Ok__i8_Err__TemporalError>;

pub type result_string_TemporalError =
    result<basic_string<i8>, temporal_rs_TemporalError, variant_Ok__string_Err__TemporalError>;

impl rt::Destroy for result_string_TemporalError {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_string_TemporalError) { result_string_TemporalError::diplomat_dtor_13711(this) }
}

impl rt::Destroy for result<unique_ptr_Duration, temporal_rs_TemporalError> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>) {
        <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_dtor_a3680(this)
    }
}

impl rt::Destroy for result<unique_ptr_Instant, temporal_rs_TemporalError> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<unique_ptr_Instant, temporal_rs_TemporalError>) {
        <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_dtor_b9862(this)
    }
}

impl rt::Destroy for result<unique_ptr_ParsedDate, temporal_rs_TemporalError> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>) {
        <result<unique_ptr_ParsedDate, temporal_rs_TemporalError>>::diplomat_dtor_31021(this)
    }
}

impl rt::Destroy for result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>) {
        <result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>>::diplomat_dtor_a65ce(this)
    }
}

impl rt::Destroy for result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>) {
        <result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>>::diplomat_dtor_f48da(this)
    }
}

impl rt::Destroy for result<unique_ptr_PlainDate, temporal_rs_TemporalError> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<unique_ptr_PlainDate, temporal_rs_TemporalError>) {
        <result<unique_ptr_PlainDate, temporal_rs_TemporalError>>::diplomat_dtor_48d4d(this)
    }
}

impl rt::Destroy for result<unique_ptr_PlainDateTime, temporal_rs_TemporalError> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<unique_ptr_PlainDateTime, temporal_rs_TemporalError>) {
        <result<unique_ptr_PlainDateTime, temporal_rs_TemporalError>>::diplomat_dtor_9d0b9(this)
    }
}

impl rt::Destroy for result<unique_ptr_PlainMonthDay, temporal_rs_TemporalError> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<unique_ptr_PlainMonthDay, temporal_rs_TemporalError>) {
        <result<unique_ptr_PlainMonthDay, temporal_rs_TemporalError>>::diplomat_dtor_9b820(this)
    }
}

impl rt::Destroy for result<unique_ptr_PlainTime, temporal_rs_TemporalError> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>) {
        <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_dtor_feaa9(this)
    }
}

impl rt::Destroy for result<unique_ptr_PlainYearMonth, temporal_rs_TemporalError> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<unique_ptr_PlainYearMonth, temporal_rs_TemporalError>) {
        <result<unique_ptr_PlainYearMonth, temporal_rs_TemporalError>>::diplomat_dtor_baab3(this)
    }
}

pub type result_unique_ptr_Provider_monostate = result<unique_ptr_Provider, monostate, variant_41cd>;

impl rt::Destroy for result_unique_ptr_Provider_monostate {
    #[inline(always)]
    unsafe fn destroy(this: *mut result_unique_ptr_Provider_monostate) {
        result_unique_ptr_Provider_monostate::diplomat_dtor_634b1(this)
    }
}

impl rt::Destroy for result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>) {
        <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_dtor_55b63(this)
    }
}

impl rt::Destroy for result<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError>) {
        <result<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError>>::diplomat_dtor_734fd(this)
    }
}

pub type result_TimeZone_TemporalError =
    result<temporal_rs_TimeZone, temporal_rs_TemporalError, variant_Ok__TimeZone_Err__TemporalError>;

impl<T: Copy>
    result<
        T,
        temporal_rs_TemporalError,
        __Cr_variant_38731<
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >,
    >
{
    #[inline]
    pub unsafe fn diplomat_new_T_e50bb(v: Ok_<T>) -> Self {
        Self {
            val: __Cr_variant_38731::<
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
            >::__Cr_new_T_1199_64c7d(v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn diplomat_new_Err__TemporalError_ref_48ed9(v: *mut Err_<temporal_rs_TemporalError>) -> Self {
        Self {
            val: __Cr_variant_38731::<
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
            >::__Cr_new_Err__TemporalError_ref_1199_34769(v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn diplomat_err_215_e6d3b(this: *mut Self) -> __Cr_optional_15d95<temporal_rs_TemporalError> {
        if !Self::diplomat_is_err_const_ec743(this) {
            return __Cr_optional_15d95::<temporal_rs_TemporalError>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_make_optional_T_67_c4cbb::<temporal_rs_TemporalError>(
            &raw mut (*__Cr_get_T_1399_764af::<T>(&raw mut (*this).val)).inner,
        )
    }
}

impl<T: Copy>
    result<
        T,
        temporal_rs_TemporalError,
        __Cr_variant_38731<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>,
    >
{
    #[inline]
    pub unsafe fn diplomat_new_T_863f9(v: Ok_<T>) -> Self {
        Self { val: __Cr_variant_38731::<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>::__Cr_new_T_1199_a7af1(v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn diplomat_new_Err__TemporalError_ref_96df9(v: *mut Err_<temporal_rs_TemporalError>) -> Self {
        Self { val: __Cr_variant_38731::<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>::__Cr_new_Err__TemporalError_ref_1199_7594f(v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn diplomat_err_215_3c2a9(this: *mut Self) -> __Cr_optional_15d95<temporal_rs_TemporalError> {
        if !Self::diplomat_is_err_const_ec743(this) {
            return __Cr_optional_15d95::<temporal_rs_TemporalError>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_make_optional_T_67_c4cbb::<temporal_rs_TemporalError>(
            &raw mut (*__Cr_get_T_1399_87915::<T>(&raw mut (*this).val)).inner,
        )
    }
}

impl result_string_TemporalError {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, v: *mut Ok_<basic_string<i8>>) {
        variant_Ok__string_Err__TemporalError::ctor_Ok__string_0_0_0_Ok__string_0_0(&raw mut (*this).val, v);
    }

    #[inline]
    pub unsafe fn diplomat_new_Err__TemporalError_ref_b56be(v: *mut Err_<temporal_rs_TemporalError>) -> Self {
        Self { val: variant_Ok__string_Err__TemporalError::new_6662(v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn diplomat_dtor_13711(this: *mut Self) {
        variant_Ok__string_Err__TemporalError::__Cr_dtor_d92ee(&raw mut (*this).val);
    }

    #[inline]
    pub unsafe fn diplomat_is_ok_const_d003d(this: *const Self) -> bool {
        holds_alternative_variant_Ok__string_Err__TemporalError_ref::<0>(&raw const (*this).val)
    }

    #[inline]
    pub unsafe fn diplomat_is_err_const_67801(this: *const Self) -> bool {
        holds_alternative_variant_Ok__string_Err__TemporalError_ref::<1>(&raw const (*this).val)
    }

    #[inline]
    pub unsafe fn ok_string(ret: *mut optional_string, this: *mut Self) {
        if !Self::diplomat_is_ok_const_d003d(this) {
            *ret = optional_string::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        make_optional_string_0(ret, &raw mut (*get_Ok__string_a23e(&raw mut (*this).val)).inner);
    }

    #[inline]
    pub unsafe fn err_TemporalError(this: *mut Self) -> __Cr_optional_15d95<temporal_rs_TemporalError> {
        if !Self::diplomat_is_err_const_67801(this) {
            return __Cr_optional_15d95::<temporal_rs_TemporalError>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_make_optional_T_67_c4cbb::<temporal_rs_TemporalError>(&raw mut (*get_6e35(&raw mut (*this).val)).inner)
    }
}

impl<T: Copy> result<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn diplomat_new_T_640c7(v: *mut Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>) -> Self {
        Self {
            val: <__Cr_variant_cdab3<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::new(v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ok(
        ret: *mut __Cr_optional_695cf<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >,
        this: *mut Self,
    ) {
        if !Self::diplomat_is_ok_const_a3803(this) {
            *ret = __Cr_optional_695cf::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        __Cr_make_optional_T_67_cd38d::<T>(
            ret,
            &raw mut (*__Cr_get_T_1399_38b13::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>(
                &raw mut (*this).val,
            ))
            .inner,
        );
    }
}

impl result_unique_ptr_Provider_monostate {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Provider_ref(v: *mut Ok_<unique_ptr_Provider>) -> Self {
        Self { val: variant_41cd::new_2875(v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_Err__monostate_ref(v: Err_<monostate>) -> Self {
        Self { val: variant_41cd::new_Err__monostate_0_0dd8(v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn diplomat_dtor_634b1(this: *mut Self) { variant_41cd::__Cr_dtor_a75ad(&raw mut (*this).val); }

    #[inline]
    pub unsafe fn ok_unique_ptr_Provider(
        ret: *mut __Cr_optional_695cf<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0>,
        this: *mut Self,
    ) {
        if !Self::diplomat_is_ok_const_a3803(this) {
            *ret = __Cr_optional_695cf::<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        __Cr_make_optional_T_67_cd38d::<Provider>(ret, &raw mut (*get_b491(&raw mut (*this).val)).inner);
    }
}

impl result<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn new_Ok__OwnedRelativeTo_ref(v: *mut Ok_<temporal_rs_OwnedRelativeTo>) -> Self {
        Self { val: <__Cr_variant_cdab3<temporal_rs_OwnedRelativeTo>>::new_a7e7(v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn diplomat_dtor_734fd(this: *mut Self) {
        <__Cr_variant_cdab3<temporal_rs_OwnedRelativeTo>>::__Cr_dtor_a0db3(&raw mut (*this).val);
    }

    #[inline]
    pub unsafe fn ok_OwnedRelativeTo(
        ret: *mut __Cr_optional_695cf<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0>,
        this: *mut Self,
    ) {
        if !Self::diplomat_is_ok_const_a3803(this) {
            *ret = __Cr_optional_695cf::<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        make_optional_OwnedRelativeTo_0(
            ret,
            &raw mut (*__Cr_get_T_1399_38b13::<temporal_rs_OwnedRelativeTo>(&raw mut (*this).val)).inner,
        );
    }
}

impl result_TimeZone_TemporalError {
    #[inline]
    pub unsafe fn new_Ok__TimeZone_ref(v: *mut Ok_<temporal_rs_TimeZone>) -> Self {
        Self {
            val: variant_Ok__TimeZone_Err__TemporalError::new_Ok__TimeZone_0_0_22d9(v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ok_TimeZone(this: *mut Self) -> __Cr_optional_15d95<temporal_rs_TimeZone> {
        if !Self::diplomat_is_ok_const_2bf19(this) {
            return __Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_make_optional_T_67_c4cbb::<temporal_rs_TimeZone>(
            &raw mut (*__Cr_get_T_1399_94709::<temporal_rs_TimeZone>(&raw mut (*this).val)).inner,
        )
    }
}

impl<T: Copy> result<T, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn diplomat_new_Err__TemporalError_ref_3c7b1(v: *mut Err_<temporal_rs_TemporalError>) -> Self {
        Self { val: <__Cr_variant_cdab3<T>>::new_Err__TemporalError_ref(v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn diplomat_is_err_const_8a0c7(this: *const Self) -> bool {
        __Cr_holds_alternative_T_1345_af379::<
            T,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
            1,
        >(&raw const (*this).val)
    }

    #[inline]
    pub unsafe fn diplomat_err_215_5c807(this: *mut Self) -> __Cr_optional_15d95<temporal_rs_TemporalError> {
        if !Self::diplomat_is_err_const_8a0c7(this) {
            return __Cr_optional_15d95::<temporal_rs_TemporalError>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_make_optional_T_67_c4cbb::<temporal_rs_TemporalError>(
            &raw mut (*__Cr_get_T_1399_0ee07::<T>(&raw mut (*this).val)).inner,
        )
    }
}

impl result<unique_ptr_Duration, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn diplomat_dtor_a3680(this: *mut Self) {
        <__Cr_variant_cdab3<unique_ptr_Duration>>::__Cr_dtor_65ce6(&raw mut (*this).val);
    }
}

impl result<unique_ptr_Instant, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn diplomat_dtor_b9862(this: *mut Self) {
        <__Cr_variant_cdab3<unique_ptr_Instant>>::__Cr_dtor_39c92(&raw mut (*this).val);
    }
}

impl result<unique_ptr_ParsedDate, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn diplomat_dtor_31021(this: *mut Self) {
        <__Cr_variant_cdab3<unique_ptr_ParsedDate>>::__Cr_dtor_23934(&raw mut (*this).val);
    }
}

impl result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn diplomat_dtor_a65ce(this: *mut Self) {
        <__Cr_variant_cdab3<unique_ptr_ParsedDateTime>>::__Cr_dtor_bb740(&raw mut (*this).val);
    }
}

impl result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn diplomat_dtor_f48da(this: *mut Self) {
        <__Cr_variant_cdab3<unique_ptr_ParsedZonedDateTime>>::__Cr_dtor_3c730(&raw mut (*this).val);
    }
}

impl result<unique_ptr_PlainDate, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn diplomat_dtor_48d4d(this: *mut Self) {
        <__Cr_variant_cdab3<unique_ptr_PlainDate>>::__Cr_dtor_f6392(&raw mut (*this).val);
    }
}

impl result<unique_ptr_PlainDateTime, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn diplomat_dtor_9d0b9(this: *mut Self) {
        <__Cr_variant_cdab3<unique_ptr_PlainDateTime>>::__Cr_dtor_5819f(&raw mut (*this).val);
    }
}

impl result<unique_ptr_PlainMonthDay, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn diplomat_dtor_9b820(this: *mut Self) {
        <__Cr_variant_cdab3<unique_ptr_PlainMonthDay>>::__Cr_dtor_92c91(&raw mut (*this).val);
    }
}

impl result<unique_ptr_PlainTime, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn diplomat_dtor_feaa9(this: *mut Self) {
        <__Cr_variant_cdab3<unique_ptr_PlainTime>>::__Cr_dtor_3daed(&raw mut (*this).val);
    }
}

impl result<unique_ptr_PlainYearMonth, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn diplomat_dtor_baab3(this: *mut Self) {
        <__Cr_variant_cdab3<unique_ptr_PlainYearMonth>>::__Cr_dtor_8134e(&raw mut (*this).val);
    }
}

impl result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError> {
    #[inline]
    pub unsafe fn diplomat_dtor_55b63(this: *mut Self) {
        <__Cr_variant_cdab3<unique_ptr_ZonedDateTime>>::__Cr_dtor_c4335(&raw mut (*this).val);
    }
}

impl<T: Copy, U: Copy>
    result<T, temporal_rs_TemporalError, __Cr_variant_38731<Ok_<T>, Err_<temporal_rs_TemporalError>, U>>
{
    #[inline]
    pub unsafe fn diplomat_is_ok_const_2bf19(this: *const Self) -> bool {
        __Cr_holds_alternative_T_1345_635a5::<Ok_<T>, Err_<temporal_rs_TemporalError>, U, 0>(&raw const (*this).val)
    }

    #[inline]
    pub unsafe fn diplomat_is_err_const_ec743(this: *const Self) -> bool {
        __Cr_holds_alternative_T_1345_635a5::<Ok_<T>, Err_<temporal_rs_TemporalError>, U, 1>(&raw const (*this).val)
    }
}

impl<T: Copy, E: Copy, U: Copy> result<T, E, __Cr_variant_cdab3<T, E, U>> {
    #[inline]
    pub unsafe fn diplomat_is_ok_const_a3803(this: *const Self) -> bool {
        __Cr_holds_alternative_T_1345_af379::<T, E, U, 0>(&raw const (*this).val)
    }
}

impl result_bool_TemporalError {
    #[inline]
    pub unsafe fn ok_bool(this: *mut Self) -> __Cr_optional_15d95<bool> {
        if !Self::diplomat_is_ok_const_2bf19(this) {
            return __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
        }
        __Cr_make_optional_T_67_66c65::<bool>((*__Cr_get_T_1399_94709::<bool>(&raw mut (*this).val)).inner)
    }
}

impl result_f64_TemporalError {
    #[inline]
    pub unsafe fn ok_f64(this: *mut Self) -> __Cr_optional_15d95<f64> {
        if !Self::diplomat_is_ok_const_2bf19(this) {
            return __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt);
        }
        __Cr_make_optional_T_67_66c65::<f64>((*__Cr_get_T_1399_0c8d3::<f64>(&raw mut (*this).val)).inner)
    }
}

impl result_isize_TemporalError {
    #[inline]
    pub unsafe fn ok_isize(this: *mut Self) -> __Cr_optional_15d95<isize> {
        if !Self::diplomat_is_ok_const_2bf19(this) {
            return __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt);
        }
        __Cr_make_optional_T_67_66c65::<isize>((*__Cr_get_T_1399_0c8d3::<isize>(&raw mut (*this).val)).inner)
    }
}

impl result_i8_TemporalError {
    #[inline]
    pub unsafe fn ok_i8(this: *mut Self) -> __Cr_optional_15d95<i8> {
        if !Self::diplomat_is_ok_const_2bf19(this) {
            return __Cr_optional_15d95::<i8>::__Cr_new_nullopt_t_06fbd(nullopt);
        }
        __Cr_make_optional_T_67_66c65::<i8>((*__Cr_get_T_1399_94709::<i8>(&raw mut (*this).val)).inner)
    }
}
