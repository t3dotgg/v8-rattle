// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/diplomat_runtime.hpp

use std::marker::PhantomData;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::memory::{NewWithArg, NewWithIsolate, OperatorDelete, default_delete, unique_ptr};
use crate::lib::optional::{
    NULLOPT, New, __optional_destruct_base, __optional_move_assign_base, __optional_move_base, make_optional,
    make_optional_2, make_optional_3, optional, optional_2, optional_3,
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
    AccessUnion, Destroy, DestroyClosure, Destroy_3, Get, GetAltUnion, UnionAvailable_2, UnionAvailable_3,
    UnionTriviallyAvailable_2, UnionTriviallyAvailable_3, VariantOk, VariantProvider, VariantString, VariantTimeZone,
    VisitAlt, VisitationBase, __base, __dtor, __traits_2, get_ok_2, monostate, variant_3,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiplomatWrite {
    pub context: Ptr<rt::c_void>,
    pub buf: Ptr<i8>,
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
    pub data: Ptr<u32>,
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
    pub data: Ptr<i8>,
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
    pub data: Ptr<u16>,
    pub len: usize,
}

#[inline]
pub unsafe fn _flush(w: *mut DiplomatWrite) {
    let w = Ptr::new(w);
    let string = w.context.cast::<string>();
    string.resize(w.len);
}

#[inline]
pub unsafe fn _grow_impl(w: *mut DiplomatWrite, requested: usize) -> bool {
    let w = Ptr::new(w);
    let string = w.context.cast::<string>();
    string.resize(requested);
    w.m().cap = string.length();
    w.m().buf = string.index_mut(0);
    true
}

#[inline]
pub unsafe fn _grow(w: *mut DiplomatWrite, requested: usize) -> bool {
    let w = Ptr::new(w);
    _grow_impl(w.raw(), requested)
}

#[inline]
pub unsafe fn write_from_string(string: Ptr<string>) -> DiplomatWrite {
    let mut w = rt::room!(DiplomatWrite);
    w.context = string.cast();
    w.buf = string.index_mut(0);
    w.len = string.length();
    w.cap = string.length();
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

impl Ok<string> {
    #[inline]
    pub unsafe fn destroy(&self) { self.inner.destroy(); }
}

impl<T: Copy> Ok<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        T: OperatorDelete,
    {
        self.inner.destroy_3();
    }
}

impl Ok<OwnedRelativeTo> {
    #[inline]
    pub unsafe fn destroy(&self) { self.inner.destroy(); }
}

rt::forward!(Ok<string> as Destroy_3: destroy(&self) = Self::destroy);

impl<T: Copy> Destroy_3 for Ok<unique_ptr<T, default_delete<T>>>
where
    T: OperatorDelete,
{
    #[inline(always)]
    unsafe fn destroy(&self) { Ok::<unique_ptr<T, default_delete<T>>>::destroy(self) }
}

rt::forward!(Ok<OwnedRelativeTo> as Destroy_3: destroy(&self) = Self::destroy);

impl<T: Copy> Ok<T> {
    /// Move constructor always allowed
    #[inline]
    pub unsafe fn new(i: Ptr<T>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self { inner: <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(i) }
    }

    ///  copy constructor allowed only for trivially copyable types
    #[inline]
    pub unsafe fn from_copy(i: T) -> Self { Self { inner: i } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self { inner: <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(other.inner.p()) }
    }
}

impl Ok<TimeZone> {
    #[inline]
    pub unsafe fn from_time_zone(i: Ptr<TimeZone>) -> Self { Self { inner: *i } }
}

impl rt::Destroy for Ok<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<string>) { Ok::<string>::destroy(&*this) }
}

impl rt::Destroy for Ok<unique_ptr<Duration, default_delete<Duration>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<Duration, default_delete<Duration>>>) {
        Ok::<unique_ptr<Duration, default_delete<Duration>>>::destroy(&*this)
    }
}

impl rt::Destroy for Ok<unique_ptr<Instant, default_delete<Instant>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<Instant, default_delete<Instant>>>) {
        Ok::<unique_ptr<Instant, default_delete<Instant>>>::destroy(&*this)
    }
}

impl rt::Destroy for Ok<unique_ptr<ParsedDate, default_delete<ParsedDate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<ParsedDate, default_delete<ParsedDate>>>) {
        Ok::<unique_ptr<ParsedDate, default_delete<ParsedDate>>>::destroy(&*this)
    }
}

impl rt::Destroy for Ok<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>) {
        Ok::<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>::destroy(&*this)
    }
}

impl rt::Destroy for Ok<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>) {
        Ok::<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>::destroy(&*this)
    }
}

impl rt::Destroy for Ok<unique_ptr<PlainDate, default_delete<PlainDate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<PlainDate, default_delete<PlainDate>>>) {
        Ok::<unique_ptr<PlainDate, default_delete<PlainDate>>>::destroy(&*this)
    }
}

impl rt::Destroy for Ok<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>) {
        Ok::<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>::destroy(&*this)
    }
}

impl rt::Destroy for Ok<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>) {
        Ok::<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>::destroy(&*this)
    }
}

impl rt::Destroy for Ok<unique_ptr<PlainTime, default_delete<PlainTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<PlainTime, default_delete<PlainTime>>>) {
        Ok::<unique_ptr<PlainTime, default_delete<PlainTime>>>::destroy(&*this)
    }
}

impl rt::Destroy for Ok<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>) {
        Ok::<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>::destroy(&*this)
    }
}

impl rt::Destroy for Ok<unique_ptr<Provider, default_delete<Provider>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<Provider, default_delete<Provider>>>) {
        Ok::<unique_ptr<Provider, default_delete<Provider>>>::destroy(&*this)
    }
}

impl rt::Destroy for Ok<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>) {
        Ok::<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>::destroy(&*this)
    }
}

impl rt::Destroy for Ok<OwnedRelativeTo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<OwnedRelativeTo>) { Ok::<OwnedRelativeTo>::destroy(&*this) }
}

impl<T: Copy> NewWithZone<Ptr<Ok<T>>, false, (), (), (), false> for Ok<T>
where
    T: NewWithZone<Ptr<T>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<Ok<T>>) -> Self { Ok::<T>::new_move(other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Err<T> {
    pub inner: T,
}

impl Err<TemporalError> {
    /// Move constructor always allowed
    #[inline]
    pub unsafe fn new(i: Ptr<TemporalError>) -> Self { Self { inner: *i } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result<T, E, U = VariantOk<Ok<T>, Err<E>, UnionAvailable_2<4, 0, Ok<T>, UnionAvailable_3<1, Err<E>, 2>>>> {
    pub val: U,
    pub _of: PhantomData<(T, E)>,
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

impl<T: Copy, U: Copy> result<T, TemporalError, variant_3<__traits_2<Ok<T>, Err<TemporalError>>, U>> {
    #[inline]
    pub unsafe fn from_ok_move(v: Ok<T>) -> Self
    where
        U: NewWithIsolate<in_place_index_t<0>, Ok<T>, Ok<T>>,
    {
        Self { val: variant_3::<__traits_2<Ok<T>, Err<TemporalError>>, U>::from_0::<Ok<T>, Ok<T>>(v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn ok_2(&self) -> optional_2<T>
    where
        __optional_move_assign_base<T>: New,
        AccessUnion: GetAltUnion<U, 0, Ok<T>, U>,
    {
        if !self.is_ok() {
            return optional_2::<T>::from_nullopt_t(NULLOPT);
        }
        make_optional(get_ok_2::<Ok<T>, _, 0, _, _, ()>(self.val.p()).inner)
    }
}

impl<T: Copy, E: Copy, U: Copy> result<T, E, U> {
    #[inline]
    pub unsafe fn new(v: Ptr<Ok<T>>) -> Self
    where
        U: NewWithArg<Ptr<Ok<T>>, Ok<T>, Ok<T>, 0>,
    {
        Self { val: <U as NewWithArg<Ptr<Ok<T>>, Ok<T>, Ok<T>, 0>>::new(v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn is_ok(&self) -> bool
    where
        Ptr<U>: HoldsAlternative<0>,
    {
        <Ptr<U> as HoldsAlternative<0>>::holds_alternative(self.val.p())
    }

    #[inline]
    pub unsafe fn ok(&self, ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>)
    where
        Ptr<U>: HoldsAlternative<0> + Get<Ok<T>, 0, Ok<T>, Err<E>, ()>,
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        if !self.is_ok() {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        make_optional_3(ret, get_ok_2::<Ok<T>, _, 0, T, E, ()>(self.val.p()).inner.p());
    }
}

impl result<TimeZone, TemporalError, VariantTimeZone> {
    #[inline]
    pub unsafe fn from_time_zone(v: Ptr<Ok<TimeZone>>) -> Self {
        Self { val: VariantTimeZone::from_0_move(v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn ok_time_zone(&self) -> optional_3<TimeZone> {
        if !self.is_ok() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        make_optional_2(get_ok_2::<Ok<TimeZone>, _, 0, _, _, ()>(self.val.p()).inner.p())
    }
}

impl<T: Copy>
    result<
        T,
        TemporalError,
        variant_3<
            __traits_2<Ok<T>, Err<TemporalError>>,
            UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, Err<TemporalError>, 2>, 0, Ok<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn from_err_2(v: Ptr<Err<TemporalError>>) -> Self {
        Self { val: variant_3::from_temporal_error(v), _of: PhantomData }
    }
}

impl<T: Copy, U: Copy> result<T, TemporalError, U> {
    #[inline]
    pub unsafe fn from_err(v: Ptr<Err<TemporalError>>) -> Self
    where
        U: NewWithArg<Ptr<Err<TemporalError>>, Err<TemporalError>, Err<TemporalError>, 1>,
    {
        Self {
            val: <U as NewWithArg<Ptr<Err<TemporalError>>, Err<TemporalError>, Err<TemporalError>, 1>>::new(v),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn is_err(&self) -> bool
    where
        Ptr<U>: HoldsAlternative<1>,
    {
        <Ptr<U> as HoldsAlternative<1>>::holds_alternative(self.val.p())
    }

    #[inline]
    pub unsafe fn err<V: Copy>(&self) -> optional_3<TemporalError>
    where
        Ptr<U>: HoldsAlternative<1> + Get<Err<TemporalError>, 1, Ok<T>, Err<TemporalError>, V>,
    {
        if !self.is_err() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        make_optional_2(get_ok_2::<Err<TemporalError>, _, 1, T, TemporalError, V>(self.val.p()).inner.p())
    }
}

impl ResultProvider {
    #[inline]
    pub unsafe fn from_err(v: Err<monostate>) -> Self { Self { val: VariantProvider::new(v), _of: PhantomData } }
}

impl result<string, TemporalError, VariantString> {
    #[inline]
    pub unsafe fn destroy(&self) { self.val.destroy(); }
}

impl<T: Copy, E: Copy, U: Copy> result<T, E, VariantOk<Ok<T>, Err<E>, U>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<
                __traits_2<Ok<T>, Err<E>>,
                U,
                DestroyClosure<__traits_2<Ok<T>, Err<E>>>,
                Ptr<__dtor<__traits_2<Ok<T>, Err<E>>, U>>,
            >,
        __base<U>: Destroy,
    {
        self.val.destroy();
    }
}

impl rt::Destroy for result<string, TemporalError, VariantString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<string, TemporalError, VariantString>) {
        result::<string, TemporalError, VariantString>::destroy(&*this)
    }
}

impl rt::Destroy for ResultDuration {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultDuration) { ResultDuration::destroy(&*this) }
}

impl rt::Destroy for ResultInstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultInstant) { ResultInstant::destroy(&*this) }
}

impl rt::Destroy for ResultParsedDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultParsedDate) { ResultParsedDate::destroy(&*this) }
}

impl rt::Destroy for ResultParsedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultParsedDateTime) { ResultParsedDateTime::destroy(&*this) }
}

impl rt::Destroy for ResultParsedZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultParsedZonedDateTime) { ResultParsedZonedDateTime::destroy(&*this) }
}

impl rt::Destroy for ResultPlainDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultPlainDate) { ResultPlainDate::destroy(&*this) }
}

impl rt::Destroy for ResultPlainDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultPlainDateTime) { ResultPlainDateTime::destroy(&*this) }
}

impl rt::Destroy for ResultPlainMonthDay {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultPlainMonthDay) { ResultPlainMonthDay::destroy(&*this) }
}

impl rt::Destroy for ResultPlainTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultPlainTime) { ResultPlainTime::destroy(&*this) }
}

impl rt::Destroy for ResultPlainYearMonth {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultPlainYearMonth) { ResultPlainYearMonth::destroy(&*this) }
}

impl rt::Destroy for ResultProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultProvider) { ResultProvider::destroy(&*this) }
}

impl rt::Destroy for ResultZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultZonedDateTime) { ResultZonedDateTime::destroy(&*this) }
}

impl rt::Destroy for result<OwnedRelativeTo, TemporalError> {
    #[inline(always)]
    unsafe fn destroy(this: *mut result<OwnedRelativeTo, TemporalError>) {
        <result<OwnedRelativeTo, TemporalError>>::destroy(&*this)
    }
}

pub trait HoldsAlternative<const N: usize>: Sized {
    unsafe fn holds_alternative(__v: Self) -> bool;
}
