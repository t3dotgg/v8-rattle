// Copyright 2020 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// Copyright 2020 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: statusor.h
// -----------------------------------------------------------------------------
//
// An `absl::StatusOr<T>` represents a union of an `absl::Status` object
// and an object of type `T`. The `absl::StatusOr<T>` will either contain an
// object of type `T` (indicating a successful operation), or an error (of type
// `absl::Status`) explaining why such a value is not present.
//
// In general, check the success of an operation returning an
// `absl::StatusOr<T>` like you would an `absl::Status` by using the `ok()`
// member function.
//
// Example:
//
//   StatusOr<Foo> result = Calculation();
//   if (result.ok()) {
//     result->DoSomethingCool();
//   } else {
//     LOG(ERROR) << result.status();
//   }
//
// From third_party/abseil-cpp/absl/status/statusor.cc, third_party/abseil-cpp/absl/status/statusor.h

use crate::imports::{dispose_36, internal_log_function, str_cat};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::base::call_once::{call_once, once_flag};
use crate::lib::absl::base::internal::atomic_hook::AtomicHook;
use crate::lib::absl::base::log_severity::{LogSeverity, log_severity};
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::exception::exception;
use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{TupleListList, tuple_4};
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{Helper, StatusOrData, StatusOrData_2};
use crate::third_party::abseil_cpp::absl::status::status::{Status, internal_error, ok_status, status_to_string_mode};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::Ok;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "unittests")]
use crate::lib::variant::VariantVariant;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant, TupleStringBasicStringCopyableAny,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::TupleList;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, __traits_2, variant_2,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_flags::Flag;

/// BadStatusOrAccess
///
/// This class defines the type of object to throw (if exceptions are enabled),
/// when accessing the value of an `absl::StatusOr<T>` object that does not
/// contain a value. This behavior is analogous to that of
/// `std::bad_optional_access` in the case of accessing an invalid
/// `std::optional` value.
///
/// Example:
///
/// try {
///   absl::StatusOr<int> v = FetchInt();
///   DoWork(v.value());  // Accessing value() when not "OK" may throw
/// } catch (absl::BadStatusOrAccess& ex) {
///   LOG(ERROR) << ex.status();
/// }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BadStatusOrAccess {
    pub base: exception,
    pub status: Status,
    pub init_what: once_flag,
    pub what: string,
}

impl BadStatusOrAccess {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(BAD_STATUS_OR_ACCESS_VTABLE);
        string::destroy(&raw mut (*this).what);
        Status::destroy(&raw mut (*this).status);
        dispose_36(this as *mut exception);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BadStatusOrAccessVtable {
    pub destroy: unsafe extern "C" fn(*mut BadStatusOrAccess),
    pub delete: unsafe extern "C" fn(*mut BadStatusOrAccess),
    pub what: unsafe extern "C" fn(*const BadStatusOrAccess) -> *const i8,
}

unsafe extern "C" fn bad_status_or_access_vtable_destroy(p0: *mut BadStatusOrAccess) { BadStatusOrAccess::destroy(p0) }
unsafe extern "C" fn bad_status_or_access_vtable_delete(p0: *mut BadStatusOrAccess) {
    BadStatusOrAccess::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn bad_status_or_access_vtable_what(p0: *const BadStatusOrAccess) -> *const i8 {
    BadStatusOrAccess::what(p0)
}
pub static BAD_STATUS_OR_ACCESS_VTABLE: rt::Const<(rt::VTable<BadStatusOrAccessVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BadStatusOrAccessVtable {
            destroy: bad_status_or_access_vtable_destroy,
            delete: bad_status_or_access_vtable_delete,
            what: bad_status_or_access_vtable_what,
        },
    },));

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

/// absl::StatusOr<T>
///
/// The `absl::StatusOr<T>` class template is a union of an `absl::Status` object
/// and an object of type `T`. The `absl::StatusOr<T>` models an object that is
/// either a usable object, or an error (of type `absl::Status`) explaining why
/// such an object is not present. An `absl::StatusOr<T>` is typically the return
/// value of a function which may fail.
///
/// An `absl::StatusOr<T>` can never hold an "OK" status (an
/// `absl::StatusCode::Ok` value); instead, the presence of an object of type
/// `T` indicates success. Instead of checking for a `Ok` value, use the
/// `absl::StatusOr<T>::ok()` member function. (It is for this reason, and code
/// readability, that using the `ok()` function is preferred for `absl::Status`
/// as well.)
///
/// Example:
///
///   StatusOr<Foo> result = DoBigCalculationThatCouldFail();
///   if (result.ok()) {
///     result->DoSomethingCool();
///   } else {
///     LOG(ERROR) << result.status();
///   }
///
/// Accessing the object held by an `absl::StatusOr<T>` should be performed via
/// `operator*` or `operator->`, after a call to `ok()` confirms that the
/// `absl::StatusOr<T>` holds an object of type `T`:
///
/// Example:
///
///   absl::StatusOr<int> i = get_count();
///   if (i.ok()) {
///     updated_total += *i;
///   }
///
/// NOTE: using `absl::StatusOr<T>::value()` when no valid value is present will
/// throw an exception if exceptions are enabled or terminate the process when
/// exceptions are not enabled.
///
/// Example:
///
///   StatusOr<Foo> result = DoBigCalculationThatCouldFail();
///   const Foo& foo = result.value();    // Crash/exception if no value present
///   foo.DoSomethingCool();
///
/// A `absl::StatusOr<T*>` can be constructed from a null pointer like any other
/// pointer value, and the result will be that `ok()` returns `true` and
/// `value()` returns `nullptr`. Checking the value of pointer in an
/// `absl::StatusOr<T*>` generally requires a bit more care, to ensure both that
/// a value is present and that value is not null:
///
///  StatusOr<std::unique_ptr<Foo>> result = FooFactory::MakeNewFoo(arg);
///  if (!result.ok()) {
///    LOG(ERROR) << result.status();
///  } else if (*result == nullptr) {
///    LOG(ERROR) << "Unexpected null pointer";
///  } else {
///    (*result)->DoSomethingCool();
///  }
///
/// Example factory implementation returning StatusOr<T>:
///
///  StatusOr<Foo> FooFactory::MakeFoo(int arg) {
///    if (arg <= 0) {
///      return absl::Status(absl::StatusCode::InvalidArgument,
///                          "Arg must be positive");
///    }
///    return Foo(arg);
///  }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr<T, U = StatusOrData<T>> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> StatusOr<T> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) { StatusOrData::<T>::destroy(this as *mut StatusOrData<T>); }

    #[inline]
    pub unsafe fn construct<U: Copy>(this: *mut Self, other: *mut StatusOr<U>)
    where
        StatusOrData<T>: ConstructWithOther<U>,
    {
        <StatusOrData<T> as ConstructWithOther<U>>::construct(
            this as *mut StatusOrData<T>,
            other as *mut StatusOrData<U>,
        );
    }

    /// Constructs the inner value `T` in-place using the provided args, using the
    /// `T(U)` (direct-initialization) constructor. This constructor is only valid
    /// if `T` can be constructed from a `U`. Can accept move or copy constructors.
    ///
    /// This constructor is explicit if `U` is not convertible to `T`. To avoid
    /// ambiguity, this constructor is disabled if `U` is a `StatusOr<J>`, where
    /// `J` is convertible to `T`.
    #[inline]
    pub unsafe fn construct_from_u_3(this: *mut Self, u: T) { Self::construct_in_place_t_3(this, IN_PLACE, u); }

    #[inline]
    pub unsafe fn construct_from_u(this: *mut Self, u: *mut T)
    where
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        Self::construct_in_place_t::<*mut T>(this, IN_PLACE, u);
    }

    #[inline]
    pub unsafe fn construct_from_u_move(this: *mut Self, u: *mut T) {
        Self::construct_in_place_t_move(this, IN_PLACE, u);
    }

    /// StatusOr<T>::ok()
    ///
    /// Returns whether or not this `absl::StatusOr<T>` holds a `T` value. This
    /// member function is analogous to `absl::Status::ok()` and should be used
    /// similarly to check the status of return values.
    ///
    /// Example:
    ///
    /// StatusOr<Foo> result = DoBigCalculationThatCouldFail();
    /// if (result.ok()) {
    ///    // Handle result
    /// else {
    ///    // Handle error
    /// }
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status) }

    /// Constructs the inner value `T` in-place using the provided args, using the
    /// `T(args...)` constructor.
    pub unsafe fn construct_in_place_t_3(this: *mut Self, p1: in_place_t, args: T) {
        StatusOrData::<T>::construct_in_place_t_2(this as *mut StatusOrData<T>, IN_PLACE, args);
    }

    pub unsafe fn construct_in_place_t<U: Copy>(this: *mut Self, p1: in_place_t, args: U)
    where
        T: NewWithZone<U, (), false, (), (), false>,
    {
        StatusOrData::<T>::construct_in_place_t_3::<U>(this as *mut StatusOrData<T>, IN_PLACE, args);
    }

    pub unsafe fn construct_in_place_t_move(this: *mut Self, p1: in_place_t, args: *mut T) {
        StatusOrData::<T>::construct_in_place_t_move(this as *mut StatusOrData<T>, IN_PLACE, args);
    }

    pub unsafe fn status(this: *const Self) -> *const Status { &raw const (*this).base.status }

    pub unsafe fn status_move(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            ok_status(ret);
        } else {
            *ret = Status::new_move(&raw mut (*this).base.status);
        }
    }
}

impl<T: Copy, U: Copy> StatusOr<T, U> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        U: Destroy,
    {
        <U as Destroy>::destroy(this as *mut U);
    }

    /// Constructs a new `absl::StatusOr<T>` with a non-ok status. After calling
    /// this constructor, `this->ok()` will be `false` and calls to `value()` will
    /// crash, or produce an exception if exceptions are enabled.
    ///
    /// The constructor also takes any type `U` that is convertible to
    /// `absl::Status`. This constructor is explicit if an only if `U` is not of
    /// type `absl::Status` and the conversion from `U` to `Status` is explicit.
    ///
    /// REQUIRES: !Status(std::forward<U>(v)).ok(). This requirement is DCHECKed.
    /// In optimized builds, passing absl::ok_status() here will have the effect
    /// of passing absl::StatusCode::kInternal as a fallback.
    #[inline]
    pub unsafe fn construct_from_status(this: *mut Self, v: *mut Status)
    where
        U: Construct<*mut Status>,
    {
        <U as Construct<*mut Status>>::construct(this as *mut U, v);
    }

    #[inline]
    pub unsafe fn construct_from_status_status(this: *mut Self, v: *const Status)
    where
        U: Construct<*const Status>,
    {
        <U as Construct<*const Status>>::construct(this as *mut U, v);
    }

    #[inline]
    pub unsafe fn construct_from_u_2<V: Copy, U_2: Copy>(this: *mut Self, u: V)
    where
        U: ConstructInPlaceT<V, U_2>,
    {
        Self::construct_in_place_t_2::<V, U_2>(this, IN_PLACE, u);
    }

    pub unsafe fn construct_in_place_t_2<V: Copy, Args0: Copy>(this: *mut Self, p1: in_place_t, args: V)
    where
        U: ConstructInPlaceT<V, Args0>,
    {
        <U as ConstructInPlaceT<V, Args0>>::construct(this as *mut U, IN_PLACE, args);
    }
}

impl<T: Copy> StatusOr<list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        StatusOrData::<list<T, allocator<T>>>::destroy_3(this as *mut StatusOrData<list<T, allocator<T>>>);
    }
}

#[cfg(feature = "unittests")]
pub type StatusOrCopyableAnyTuple = StatusOr<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type StatusOrElementOfImplCorpusTypeTupleCopyableAny =
    StatusOr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>;

pub type StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType =
    StatusOr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type StatusOrCopyableAnyList = StatusOr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type StatusOrI32 = StatusOr<TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrString =
    StatusOr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrElementOfImplCorpusTypeTupleVariant =
    StatusOr<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrTuple = StatusOr<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type StatusOrVariant = StatusOr<TupleList<list<VariantVariant, allocator<VariantVariant>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrI8 = StatusOr<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type StatusOrElementOfImplCorpusTypeVariantI32 =
    StatusOr<variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type StatusOrElementOfImplCorpusTypeVariantU32 =
    StatusOr<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type StatusOrFlag = StatusOr<variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

impl<T: Copy> StatusOr<T, StatusOrData_2<T>> {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status) }

    pub unsafe fn status_move(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            ok_status(ret);
        } else {
            *ret = Status::new_move(&raw mut (*this).base.status);
        }
    }
}

pub trait ConstructWithOther<U>: Sized {
    unsafe fn construct(this: *mut Self, other: *mut StatusOrData<U>);
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, v: T);
}

impl<T: Copy> Ok for StatusOr<T> {
    #[inline(always)]
    unsafe fn ok(this: *const Self) -> bool { <StatusOr<T>>::ok(this) }
}

impl<T: Copy> Ok for StatusOr<T, StatusOrData_2<T>> {
    #[inline(always)]
    unsafe fn ok(this: *const Self) -> bool { StatusOr::<T, StatusOrData_2<T>>::ok(this) }
}

pub trait ConstructInPlaceT<T, Args0>: Sized {
    unsafe fn construct(this: *mut Self, p1: in_place_t, args: T);
}

impl<T: Copy> aggregate_of_impl::Status for StatusOr<T> {
    #[inline(always)]
    unsafe fn status(ret: *mut Status, this: *mut Self) { <StatusOr<T>>::status_move(ret, this) }
}

impl<T: Copy> aggregate_of_impl::Status for StatusOr<T, StatusOrData_2<T>> {
    #[inline(always)]
    unsafe fn status(ret: *mut Status, this: *mut Self) { StatusOr::<T, StatusOrData_2<T>>::status_move(ret, this) }
}

impl BadStatusOrAccess {
    pub unsafe fn construct(this: *mut Self, status: *mut Status) {
        *(this as *mut exception) = exception::new();
        (*this).base.vptr = rt::table!(BAD_STATUS_OR_ACCESS_VTABLE);
        (*this).status = Status::new_move(status);
        (*this).init_what = once_flag::new();
        (*this).what = string::new();
    }

    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut exception) = exception::new();
        (*this).base.vptr = rt::table!(BAD_STATUS_OR_ACCESS_VTABLE);
        (*this).status = Status::new_copy(&raw const (*other).status);
        (*this).init_what = once_flag::new();
        (*this).what = string::new();
    }

    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        // Ensure assignment is correct regardless of whether this->init_what() has
        // already been called.
        Self::init_what(other);
        Status::assign(&raw mut (*this).status, &raw const (*other).status);
        string::assign_str_str_2(&raw mut (*this).what, &raw const (*(other as *mut Self)).what);
        this
    }

    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        // Ensure assignment is correct regardless of whether this->init_what() has
        // already been called.
        Self::init_what(other);
        Status::assign_move(&raw mut (*this).status, &raw mut (*other).status);
        string::assign_move(&raw mut (*this).what, &raw mut (*other).what);
        this
    }

    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut exception) = exception::new();
        (*this).base.vptr = rt::table!(BAD_STATUS_OR_ACCESS_VTABLE);
        (*this).status = Status::new_move(&raw mut (*other).status);
        (*this).init_what = once_flag::new();
        (*this).what = string::new();
    }

    /// BadStatusOrAccess::what()
    ///
    /// Returns the associated explanatory string of the `absl::StatusOr<T>`
    /// object's error code. This function contains information about the failing
    /// status, but its exact formatting may change and should not be depended on.
    ///
    /// The pointer of this string is guaranteed to be valid until any non-const
    /// function is invoked on the exception object.
    pub unsafe fn what(this: *const Self) -> *const i8 {
        Self::init_what(this);
        string::c_str(&raw const (*(this as *mut Self)).what)
    }

    /// BadStatusOrAccess::status()
    ///
    /// Returns the associated `absl::Status` of the `absl::StatusOr<T>` object's
    /// error.
    pub unsafe fn status(this: *const Self) -> *const Status { &raw const (*this).status }

    pub unsafe fn init_what(this: *const Self) {
        call_once(&raw mut (*(this as *mut Self)).init_what, move || {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_2, string);
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_4, string);
            str_cat(
                t_4.p(),
                {
                    t = AlphaNum::new(c"Bad StatusOr access: ".as_ptr());
                    &raw const t
                },
                {
                    Status::to_string(t_2.p(), &raw const (*this).status, status_to_string_mode::DEFAULT);
                    t_3 = AlphaNum::from_string(t_2.live());
                    &raw const t_3
                },
            );
            string::assign_move(&raw mut (*(this as *mut Self)).what, t_4.live());
        });
    }
}

impl Helper {
    /// Move type-agnostic error handling to the .cc.
    pub unsafe fn handle_invalid_status_ctor_arg(status: *mut Status) {
        let mut message: *const i8 = c"An OK status is not a valid constructor argument to StatusOr<T>".as_ptr();
        let absl_raw_log_internal_filename: *const i8 =
            c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr();
        AtomicHook::<Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>>::call_str(
            internal_log_function.p(),
            &mut log_severity::ERROR,
            &raw const absl_raw_log_internal_filename,
            &mut 77,
            &raw mut message,
        );
        // In optimized builds, we will fall back to internal_error.
        {
            rt::temp!(t, Status);
            internal_error(
                t.p(),
                string_view::from_s(message),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    82,
                    c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr(),
                ),
            );
            Status::assign_move(status, t.live());
        }
    }

    pub unsafe fn crash(status: *const Status) -> ! {
        let absl_raw_log_internal_filename: *const i8 =
            c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr();
        {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_2, string);
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_4, string);
            AtomicHook::<Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>>::call(
                internal_log_function.p(),
                &mut log_severity::FATAL,
                &raw const absl_raw_log_internal_filename,
                &mut 89,
                {
                    str_cat(
                        t_4.p(),
                        {
                            t = AlphaNum::new(c"Attempting to fetch value instead of handling error ".as_ptr());
                            &raw const t
                        },
                        {
                            Status::to_string(t_2.p(), status, status_to_string_mode::DEFAULT);
                            t_3 = AlphaNum::from_string(t_2.live());
                            &raw const t_3
                        },
                    );
                    t_4.live()
                },
            );
        }
        rt::trap();
    }
}

pub unsafe fn throw_bad_status_or_access(status: *mut Status) -> ! {
    let absl_raw_log_internal_filename: *const i8 = c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr();
    {
        let mut t = rt::room!(AlphaNum);
        rt::temp!(t_2, string);
        let mut t_3 = rt::room!(AlphaNum);
        rt::temp!(t_4, string);
        AtomicHook::<Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>>::call(
            internal_log_function.p(),
            &mut log_severity::FATAL,
            &raw const absl_raw_log_internal_filename,
            &mut 99,
            {
                str_cat(
                    t_4.p(),
                    {
                        t = AlphaNum::new(c"Attempting to fetch value instead of handling error ".as_ptr());
                        &raw const t
                    },
                    {
                        Status::to_string(t_2.p(), status, status_to_string_mode::DEFAULT);
                        t_3 = AlphaNum::from_string(t_2.live());
                        &raw const t_3
                    },
                );
                t_4.live()
            },
        );
    }
    rt::trap();
}
