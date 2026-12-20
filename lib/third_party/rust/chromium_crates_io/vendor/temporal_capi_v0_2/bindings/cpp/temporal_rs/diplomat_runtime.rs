// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/diplomat_runtime.hpp

use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::memory::{NewWithArg, NewWithIsolate, OperatorDelete, default_delete, unique_ptr};
use crate::lib::optional::{
    NULLOPT, __optional_destruct_base, __optional_move_base, make_optional, make_optional_2, make_optional_3, optional,
    optional_2,
};
use crate::lib::string::string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDate::ParsedDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDateTime::ParsedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedZonedDateTime::ParsedZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::TemporalError;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::lib::utility::in_place_index_t;
use crate::lib::variant::{
    CopyAssignmentBool, CopyAssignmentF64, CopyAssignmentI8I8, CopyAssignmentIsize, CopyAssignmentTimeZone,
    GetAltDuration, UnionAvailable_3, UnionAvailable_4, UnionBool, UnionI8Ok, UnionOk, UnionTimeZone,
    UnionTriviallyAvailable, UnionTriviallyAvailable_2, ValuelessByException, VariantBool, VariantF64, VariantI8I8,
    VariantIsize, VariantOk, VariantProvider, VariantTimeZone, __impl, __traits_2, __variant, get_ok_2,
    holds_alternative, monostate, variant_2,
};
use crate::src::objects::js_temporal_objects;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::Index;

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
    (*w).buf = string::index_mut(string, 0);
    true
}

#[inline]
pub unsafe fn _grow(w: *mut DiplomatWrite, requested: usize) -> bool { _grow_impl(w, requested) }

#[inline]
pub unsafe fn write_from_string(string: *mut string) -> DiplomatWrite {
    let mut w = rt::room!(DiplomatWrite);
    w.context = string as *mut rt::c_void;
    w.buf = string::index_mut(string, 0);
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
pub struct Ok<T> {
    pub inner: T,
}

impl<T: Copy> Ok<T> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        <T as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).inner);
    }

    /// Move constructor always allowed
    #[inline]
    pub unsafe fn new(i: *mut T) -> Self
    where
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        Self { inner: <T as NewWithZone<*mut T, (), false, (), (), false>>::new(i) }
    }

    ///  copy constructor allowed only for trivially copyable types
    #[inline]
    pub unsafe fn from_copy(i: T) -> Self { Self { inner: i } }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        Self { inner: <T as NewWithZone<*mut T, (), false, (), (), false>>::new(&raw mut (*other).inner) }
    }
}

impl<T: Copy> Ok<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: OperatorDelete,
    {
        unique_ptr::<T, default_delete<T>>::destroy_5(&raw mut (*this).inner);
    }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for Ok<unique_ptr<T, default_delete<T>>>
where
    T: OperatorDelete,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Ok::<unique_ptr<T, default_delete<T>>>::destroy(this) }
}

impl Ok<TimeZone> {
    #[inline]
    pub unsafe fn from_time_zone(i: *mut TimeZone) -> Self { Self { inner: *i } }
}

impl rt::Destroy for Ok<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<string>) { Ok::<string>::destroy_2(this) }
}

impl rt::Destroy for Ok<unique_ptr<Duration, default_delete<Duration>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<Duration, default_delete<Duration>>>) {
        Ok::<unique_ptr<Duration, default_delete<Duration>>>::destroy(this)
    }
}

impl rt::Destroy for Ok<unique_ptr<Instant, default_delete<Instant>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<Instant, default_delete<Instant>>>) {
        Ok::<unique_ptr<Instant, default_delete<Instant>>>::destroy(this)
    }
}

impl rt::Destroy for Ok<unique_ptr<ParsedDate, default_delete<ParsedDate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<ParsedDate, default_delete<ParsedDate>>>) {
        Ok::<unique_ptr<ParsedDate, default_delete<ParsedDate>>>::destroy(this)
    }
}

impl rt::Destroy for Ok<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>) {
        Ok::<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>::destroy(this)
    }
}

impl rt::Destroy for Ok<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>) {
        Ok::<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>::destroy(this)
    }
}

impl rt::Destroy for Ok<unique_ptr<PlainDate, default_delete<PlainDate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<PlainDate, default_delete<PlainDate>>>) {
        Ok::<unique_ptr<PlainDate, default_delete<PlainDate>>>::destroy(this)
    }
}

impl rt::Destroy for Ok<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>) {
        Ok::<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>::destroy(this)
    }
}

impl rt::Destroy for Ok<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>) {
        Ok::<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>::destroy(this)
    }
}

impl rt::Destroy for Ok<unique_ptr<PlainTime, default_delete<PlainTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<PlainTime, default_delete<PlainTime>>>) {
        Ok::<unique_ptr<PlainTime, default_delete<PlainTime>>>::destroy(this)
    }
}

impl rt::Destroy for Ok<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>) {
        Ok::<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>::destroy(this)
    }
}

impl rt::Destroy for Ok<unique_ptr<Provider, default_delete<Provider>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<Provider, default_delete<Provider>>>) {
        Ok::<unique_ptr<Provider, default_delete<Provider>>>::destroy(this)
    }
}

impl rt::Destroy for Ok<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>) {
        Ok::<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>::destroy(this)
    }
}

impl rt::Destroy for Ok<OwnedRelativeTo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<OwnedRelativeTo>) { Ok::<OwnedRelativeTo>::destroy_2(this) }
}

impl<T: Copy> NewWithZone<*mut Ok<T>, (), false, (), (), false> for Ok<T>
where
    T: NewWithZone<*mut T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { Ok::<T>::new_move(other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Err<T> {
    pub inner: T,
}

impl Err<TemporalError> {
    /// Move constructor always allowed
    #[inline]
    pub unsafe fn new(i: *mut TemporalError) -> Self { Self { inner: *i } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result<T, E, U = VariantOk<Ok<T>, Err<E>, UnionAvailable_3<4, 0, Ok<T>, UnionAvailable_4<1, Err<E>, 2>>>> {
    pub val: U,
    pub _of: std::marker::PhantomData<(T, E)>,
}

pub type ResultDuration = result<unique_ptr<Duration, default_delete<Duration>>, TemporalError>;

pub type ResultInstant = result<unique_ptr<Instant, default_delete<Instant>>, TemporalError>;

pub type ResultParsedDate = result<unique_ptr<ParsedDate, default_delete<ParsedDate>>, TemporalError>;

pub type ResultParsedDateTime = result<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>, TemporalError>;

pub type ResultParsedZonedDateTime =
    result<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>, TemporalError>;

pub type ResultPlainDate = result<unique_ptr<PlainDate, default_delete<PlainDate>>, TemporalError>;

pub type ResultPlainDateTime = result<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>, TemporalError>;

pub type ResultPlainMonthDay = result<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>, TemporalError>;

pub type ResultPlainTime = result<unique_ptr<PlainTime, default_delete<PlainTime>>, TemporalError>;

pub type ResultPlainYearMonth = result<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>, TemporalError>;

pub type ResultProvider = result<unique_ptr<Provider, default_delete<Provider>>, monostate, VariantProvider>;

pub type ResultZonedDateTime = result<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>, TemporalError>;

impl<T: Copy, U: Copy> result<T, TemporalError, variant_2<__traits_2<Ok<T>, Err<TemporalError>>, U>> {
    #[inline]
    pub unsafe fn from_ok_move(v: Ok<T>) -> Self
    where
        U: NewWithIsolate<in_place_index_t<0>, Ok<T>, Ok<T>>,
    {
        Self {
            val: variant_2::<__traits_2<Ok<T>, Err<TemporalError>>, U>::from_0::<Ok<T>, Ok<T>>(v),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, E: Copy, U: Copy> result<T, E, U> {
    #[inline]
    pub unsafe fn new(v: *mut Ok<T>) -> Self
    where
        U: NewWithArg<*mut Ok<T>, Ok<T>, Ok<T>, 0>,
    {
        Self { val: <U as NewWithArg<*mut Ok<T>, Ok<T>, Ok<T>, 0>>::new(v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        <U as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).val);
    }

    #[inline]
    pub unsafe fn is_ok(this: *const Self) -> bool
    where
        U: Index,
    {
        holds_alternative::<*const U, 0>(&raw const (*this).val)
    }

    #[inline]
    pub unsafe fn ok<V: Copy, W: Copy>(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *mut Self,
    ) where
        U: Index + ValuelessByException,
        T: NewWithZone<*mut T, (), false, (), (), false>,
        __variant: GetAltDuration<U, 0, Ok<T>, U, V, W, W, ()>,
    {
        if !Self::is_ok(this) {
            *ret = optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::from_nullopt_t(NULLOPT);
            return;
        }
        make_optional_3::<T>(ret, &raw mut (*get_ok_2::<U, Ok<T>, 0, V, W, W, ()>(&raw mut (*this).val)).inner);
    }
}

impl result<TimeZone, TemporalError, VariantTimeZone> {
    #[inline]
    pub unsafe fn from_time_zone(v: *mut Ok<TimeZone>) -> Self {
        Self { val: VariantTimeZone::from_move(v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ok_time_zone(this: *mut Self) -> optional<TimeZone> {
        if !Self::is_ok(this) {
            return optional::from_nullopt_t(NULLOPT);
        }
        make_optional_2::<TimeZone>(
            &raw mut (*get_ok_2::<
                VariantTimeZone,
                Ok<TimeZone>,
                0,
                __impl<CopyAssignmentTimeZone>,
                UnionTimeZone,
                (),
                (),
            >(&raw mut (*this).val))
            .inner,
        )
    }
}

impl<T: Copy>
    result<
        T,
        TemporalError,
        variant_2<
            __traits_2<Ok<T>, Err<TemporalError>>,
            UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, Err<TemporalError>, 2>, 0, Ok<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn from_err_2(v: *mut Err<TemporalError>) -> Self {
        Self {
            val: variant_2::<
                __traits_2<Ok<T>, Err<TemporalError>>,
                UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, Err<TemporalError>, 2>, 0, Ok<T>>,
            >::from_temporal_error(v),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy> result<T, TemporalError, U> {
    #[inline]
    pub unsafe fn from_err(v: *mut Err<TemporalError>) -> Self
    where
        U: New<*mut Err<TemporalError>, Err<TemporalError>, Err<TemporalError>>,
    {
        Self {
            val: <U as New<*mut Err<TemporalError>, Err<TemporalError>, Err<TemporalError>>>::new(v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool
    where
        U: Index,
    {
        holds_alternative::<*const U, 1>(&raw const (*this).val)
    }

    #[inline]
    pub unsafe fn err<V: Copy, W: Copy, X: Copy, Y: Copy>(this: *mut Self) -> optional<TemporalError>
    where
        U: Index + ValuelessByException,
        __variant: GetAltDuration<U, 1, Err<TemporalError>, U, V, W, X, Y>,
    {
        if !Self::is_err(this) {
            return optional::from_nullopt_t(NULLOPT);
        }
        make_optional_2::<TemporalError>(
            &raw mut (*get_ok_2::<U, Err<TemporalError>, 1, V, W, X, Y>(&raw mut (*this).val)).inner,
        )
    }
}

impl ResultProvider {
    #[inline]
    pub unsafe fn from_err(v: Err<monostate>) -> Self {
        Self { val: VariantProvider::new::<Err<monostate>>(v), _of: std::marker::PhantomData }
    }
}

impl result<bool, TemporalError, VariantBool> {
    #[inline]
    pub unsafe fn ok_bool(this: *mut Self) -> optional<bool> {
        if !Self::is_ok(this) {
            return optional::<bool>::from_nullopt_t_bool(NULLOPT);
        }
        make_optional::<bool>(
            (*get_ok_2::<VariantBool, Ok<bool>, 0, __impl<CopyAssignmentBool>, UnionBool, (), ()>(
                &raw mut (*this).val,
            ))
            .inner,
        )
    }
}

impl result<f64, TemporalError, VariantF64> {
    #[inline]
    pub unsafe fn ok_f64(this: *mut Self) -> optional<f64> {
        if !Self::is_ok(this) {
            return optional::<f64>::from_nullopt_t_f64(NULLOPT);
        }
        make_optional::<f64>(
            (*get_ok_2::<VariantF64, Ok<f64>, 0, __impl<CopyAssignmentF64>, UnionOk<Ok<f64>>, (), ()>(
                &raw mut (*this).val,
            ))
            .inner,
        )
    }
}

impl result<isize, TemporalError, VariantIsize> {
    #[inline]
    pub unsafe fn ok_isize(this: *mut Self) -> optional<isize> {
        if !Self::is_ok(this) {
            return optional::<isize>::from_nullopt_t_isize(NULLOPT);
        }
        make_optional::<isize>(
            (*get_ok_2::<VariantIsize, Ok<isize>, 0, __impl<CopyAssignmentIsize>, UnionOk<Ok<isize>>, (), ()>(
                &raw mut (*this).val,
            ))
            .inner,
        )
    }
}

impl result<i8, TemporalError, VariantI8I8> {
    #[inline]
    pub unsafe fn ok_i8(this: *mut Self) -> optional<i8> {
        if !Self::is_ok(this) {
            return optional::<i8>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        make_optional::<i8>(
            (*get_ok_2::<VariantI8I8, Ok<i8>, 0, __impl<CopyAssignmentI8I8>, UnionI8Ok, (), ()>(&raw mut (*this).val))
                .inner,
        )
    }
}

impl<T: Copy, E: Copy, U: Copy> rt::Destroy for result<T, E, U>
where
    U: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut result<T, E, U>) { result::<T, E, U>::destroy(this) }
}

pub trait New<T, _Arg, _Tp>: Sized {
    unsafe fn new(__arg: T) -> Self;
}

rt::forward!(result<bool, TemporalError, VariantBool> as js_temporal_objects::Ok<bool>: ok(this: *mut Self) -> optional<bool> = result::<bool, TemporalError, VariantBool>::ok_bool);
rt::forward!(result<f64, TemporalError, VariantF64> as js_temporal_objects::Ok<f64>: ok(this: *mut Self) -> optional<f64> = result::<f64, TemporalError, VariantF64>::ok_f64);
rt::forward!(result<isize, TemporalError, VariantIsize> as js_temporal_objects::Ok<isize>: ok(this: *mut Self) -> optional<isize> = result::<isize, TemporalError, VariantIsize>::ok_isize);
rt::forward!(result<i8, TemporalError, VariantI8I8> as js_temporal_objects::Ok<i8>: ok(this: *mut Self) -> optional<i8> = result::<i8, TemporalError, VariantI8I8>::ok_i8);
