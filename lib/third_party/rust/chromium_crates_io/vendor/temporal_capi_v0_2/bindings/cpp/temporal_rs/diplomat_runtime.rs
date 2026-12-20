// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/diplomat_runtime.hpp

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::include::v8_persistent_handle;
use crate::lib::memory::{
    UniquePtrDuration, UniquePtrInstant, UniquePtrParsedDate, UniquePtrParsedDateTime, UniquePtrParsedZonedDateTime,
    UniquePtrPlainDate, UniquePtrPlainDateTime, UniquePtrPlainMonthDay, UniquePtrPlainTime, UniquePtrPlainYearMonth,
    UniquePtrProvider, UniquePtrZonedDateTime, default_delete, unique_ptr,
};
use crate::lib::optional::{
    MakeOptional, NULLOPT, __optional_destruct_base, __optional_move_base, make_optional, make_optional_3, nullopt_t,
    optional, optional_2,
};
use crate::lib::string::basic_string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::TemporalError;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
use crate::lib::utility::in_place_index_t;
use crate::lib::variant::{
    AccessUnion, CopyAssignmentTriviallyAvailable, GetAlt_3, GetAlt_4, ImplTimeZone, Index, New_15, UnionAvailable_4,
    UnionTimeZone, ValuelessByException, VariantErr, VariantMonostate, VariantTemporalErrorBool,
    VariantTemporalErrorF64, VariantTemporalErrorI8, VariantTemporalErrorIsize, VariantTemporalErrorString,
    VariantTemporalErrorTimeZone, __base_2, __impl, __traits_3, __variant, get_ok_2, holds_alternative, monostate,
    variant_2,
};
use crate::src::objects::string_forwarding_table::OperatorDelete;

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
    <basic_string<i8>>::resize(string, (*w).len);
}

#[inline]
pub unsafe fn _grow_impl(w: *mut DiplomatWrite, requested: usize) -> bool {
    let string = (*w).context as *mut basic_string<i8>;
    <basic_string<i8>>::resize(string, requested);
    (*w).cap = <basic_string<i8>>::length(string);
    (*w).buf = <basic_string<i8>>::index_mut(string, 0);
    true
}

#[inline]
pub unsafe fn _grow(w: *mut DiplomatWrite, requested: usize) -> bool { _grow_impl(w, requested) }

#[inline]
pub unsafe fn write_from_string(string: *mut basic_string<i8>) -> DiplomatWrite {
    let mut w = rt::room!(DiplomatWrite);
    w.context = string as *mut rt::c_void;
    w.buf = <basic_string<i8>>::index_mut(string, 0);
    w.len = <basic_string<i8>>::length(string);
    w.cap = <basic_string<i8>>::length(string);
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
        T: New<*mut T, false, (), (), (), false>,
    {
        Self { inner: <T as New<*mut T, false, (), (), (), false>>::new(i) }
    }

    ///  copy constructor allowed only for trivially copyable types
    #[inline]
    pub unsafe fn from_i(i: T) -> Self { Self { inner: i } }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self
    where
        T: New<*mut T, false, (), (), (), false>,
    {
        Self { inner: <T as New<*mut T, false, (), (), (), false>>::new(&raw mut (*p1).inner) }
    }
}

impl<T: Copy> Ok<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: OperatorDelete,
    {
        unique_ptr::<T, default_delete<T>>::destroy_7(&raw mut (*this).inner);
    }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for Ok<unique_ptr<T, default_delete<T>>>
where
    T: OperatorDelete,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Ok::<unique_ptr<T, default_delete<T>>>::destroy(this) }
}

impl Ok<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, i: *mut basic_string<i8>) {
        <basic_string<i8>>::construct_move(&raw mut (*this).inner, i);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).inner, &raw mut (*p1).inner);
    }
}

impl Ok<TimeZone> {
    #[inline]
    pub unsafe fn from_time_zone(i: *mut TimeZone) -> Self { Self { inner: *i } }
}

impl rt::Destroy for Ok<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<basic_string<i8>>) { Ok::<basic_string<i8>>::destroy_2(this) }
}

impl rt::Destroy for Ok<UniquePtrDuration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<UniquePtrDuration>) { Ok::<UniquePtrDuration>::destroy(this) }
}

impl rt::Destroy for Ok<UniquePtrInstant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<UniquePtrInstant>) { Ok::<UniquePtrInstant>::destroy(this) }
}

impl rt::Destroy for Ok<UniquePtrParsedDate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<UniquePtrParsedDate>) { Ok::<UniquePtrParsedDate>::destroy(this) }
}

impl rt::Destroy for Ok<UniquePtrParsedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<UniquePtrParsedDateTime>) { Ok::<UniquePtrParsedDateTime>::destroy(this) }
}

impl rt::Destroy for Ok<UniquePtrParsedZonedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<UniquePtrParsedZonedDateTime>) { Ok::<UniquePtrParsedZonedDateTime>::destroy(this) }
}

impl rt::Destroy for Ok<UniquePtrPlainDate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<UniquePtrPlainDate>) { Ok::<UniquePtrPlainDate>::destroy(this) }
}

impl rt::Destroy for Ok<UniquePtrPlainDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<UniquePtrPlainDateTime>) { Ok::<UniquePtrPlainDateTime>::destroy(this) }
}

impl rt::Destroy for Ok<UniquePtrPlainMonthDay> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<UniquePtrPlainMonthDay>) { Ok::<UniquePtrPlainMonthDay>::destroy(this) }
}

impl rt::Destroy for Ok<UniquePtrPlainTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<UniquePtrPlainTime>) { Ok::<UniquePtrPlainTime>::destroy(this) }
}

impl rt::Destroy for Ok<UniquePtrPlainYearMonth> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<UniquePtrPlainYearMonth>) { Ok::<UniquePtrPlainYearMonth>::destroy(this) }
}

impl rt::Destroy for Ok<UniquePtrProvider> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<UniquePtrProvider>) { Ok::<UniquePtrProvider>::destroy(this) }
}

impl rt::Destroy for Ok<UniquePtrZonedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<UniquePtrZonedDateTime>) { Ok::<UniquePtrZonedDateTime>::destroy(this) }
}

impl rt::Destroy for Ok<OwnedRelativeTo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ok<OwnedRelativeTo>) { Ok::<OwnedRelativeTo>::destroy_2(this) }
}

impl ConstructCopy<*mut Ok<basic_string<i8>>, 0, (), (), (), (), (), (), (), (), (), (), 0> for Ok<basic_string<i8>> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { Ok::<basic_string<i8>>::construct_move(this, p1) }
}

impl<T: Copy> New<*mut Ok<T>, false, (), (), (), false> for Ok<T>
where
    T: New<*mut T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { Ok::<T>::new_move(p1) }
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
pub struct result<T, E, U = VariantErr<T, E, UnionAvailable_4<0, Ok<T>, Err<E>, 1, 2>>> {
    pub val: U,
    pub _of: std::marker::PhantomData<(T, E)>,
}

pub type ResultBool = result<bool, TemporalError, VariantTemporalErrorBool>;

pub type ResultF64 = result<f64, TemporalError, VariantTemporalErrorF64>;

pub type ResultIsize = result<isize, TemporalError, VariantTemporalErrorIsize>;

pub type ResultI8 = result<i8, TemporalError, VariantTemporalErrorI8>;

pub type ResultString = result<basic_string<i8>, TemporalError, VariantTemporalErrorString>;

pub type ResultProvider = result<UniquePtrProvider, monostate, VariantMonostate>;

pub type ResultTimeZone = result<TimeZone, TemporalError, VariantTemporalErrorTimeZone>;

impl<T: Copy, U: Copy> result<T, TemporalError, variant_2<Ok<T>, Err<TemporalError>, U>> {
    #[inline]
    pub unsafe fn from_ok_move(v: Ok<T>) -> Self
    where
        U: v8_persistent_handle::New<in_place_index_t<0>, Ok<T>, Ok<T>>,
    {
        Self { val: variant_2::<Ok<T>, Err<TemporalError>, U>::new_2::<Ok<T>>(v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ok_2(this: *mut Self) -> optional<T>
    where
        optional<T>: New<nullopt_t, false, (), (), (), false>,
        AccessUnion: GetAlt_4<U, 0, Ok<T>, U>,
    {
        if !Self::is_ok(this) {
            return <optional<T> as New<nullopt_t, false, (), (), (), false>>::new(NULLOPT);
        }
        make_optional::<T>(
            (*get_ok_2::<
                variant_2<Ok<T>, Err<TemporalError>, U>,
                Ok<T>,
                0,
                __impl<
                    Ok<T>,
                    Err<TemporalError>,
                    CopyAssignmentTriviallyAvailable<
                        __traits_3<Ok<T>, Err<TemporalError>>,
                        __base_2<0, Ok<T>, Err<TemporalError>, U>,
                    >,
                >,
                U,
                0,
            >(&raw mut (*this).val))
            .inner,
        )
    }
}

impl ResultString {
    #[inline]
    pub unsafe fn construct(this: *mut Self, v: *mut Ok<basic_string<i8>>) {
        VariantTemporalErrorString::construct(&raw mut (*this).val, v);
    }
}

impl<T: Copy, E: Copy, U: Copy> result<T, E, VariantErr<T, E, U>> {
    #[inline]
    pub unsafe fn new(v: *mut Ok<T>) -> Self
    where
        U: v8_persistent_handle::New<in_place_index_t<0>, *mut Ok<T>, Ok<T>>,
    {
        Self { val: VariantErr::<T, E, U>::from_ok(v), _of: std::marker::PhantomData }
    }
}

impl ResultTimeZone {
    #[inline]
    pub unsafe fn from_time_zone(v: *mut Ok<TimeZone>) -> Self {
        Self { val: VariantTemporalErrorTimeZone::from_time_zone(v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ok_time_zone(this: *mut Self) -> optional<TimeZone> {
        if !Self::is_ok(this) {
            return optional::from_nullopt_t(NULLOPT);
        }
        make_optional_3::<TimeZone>(
            &raw mut (*get_ok_2::<VariantTemporalErrorTimeZone, Ok<TimeZone>, 0, ImplTimeZone, UnionTimeZone, 0>(
                &raw mut (*this).val,
            ))
            .inner,
        )
    }
}

impl<T: Copy, U: Copy> result<T, TemporalError, U> {
    #[inline]
    pub unsafe fn from_err(v: *mut Err<TemporalError>) -> Self
    where
        U: New_15<*mut Err<TemporalError>, Err<TemporalError>>,
    {
        Self { val: <U as New_15<*mut Err<TemporalError>, Err<TemporalError>>>::new(v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn is_err(this: *const Self) -> bool
    where
        U: Index,
    {
        holds_alternative::<U, 1>(&raw const (*this).val)
    }

    #[inline]
    pub unsafe fn err<V: Copy, W: Copy, const N: i32>(this: *mut Self) -> optional<TemporalError>
    where
        U: Index + ValuelessByException,
        __variant: GetAlt_3<U, 1, Err<TemporalError>, U, V, W, N>,
    {
        if !Self::is_err(this) {
            return optional::from_nullopt_t(NULLOPT);
        }
        make_optional_3::<TemporalError>(
            &raw mut (*get_ok_2::<U, Err<TemporalError>, 1, V, W, N>(&raw mut (*this).val)).inner,
        )
    }
}

impl ResultProvider {
    #[inline]
    pub unsafe fn from_err_provider(v: Err<monostate>) -> Self {
        Self { val: VariantMonostate::new::<Err<monostate>>(v), _of: std::marker::PhantomData }
    }
}

impl<T: Copy, E: Copy, U: Copy> result<T, E, U> {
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
        holds_alternative::<U, 0>(&raw const (*this).val)
    }

    #[inline]
    pub unsafe fn ok<V: Copy, W: Copy, const N: i32>(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *mut Self,
    ) where
        U: Index + ValuelessByException,
        *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: MakeOptional<T>,
        __variant: GetAlt_3<U, 0, Ok<T>, U, V, W, N>,
    {
        if !Self::is_ok(this) {
            *ret = optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::from_nullopt_t(NULLOPT);
            return;
        }
        <*mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>> as MakeOptional<T>>::make_optional(
            ret,
            &raw mut (*get_ok_2::<U, Ok<T>, 0, V, W, N>(&raw mut (*this).val)).inner,
        );
    }
}

impl<T: Copy, E: Copy, U: Copy> rt::Destroy for result<T, E, U>
where
    U: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut result<T, E, U>) { result::<T, E, U>::destroy(this) }
}
