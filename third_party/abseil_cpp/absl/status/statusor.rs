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

use crate::imports::{StrCat, internal_log_function, std__dtor_3cda0};
use crate::lib::__exception::exception::exception;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::list::__Cr_list_f801f;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::call_once::{call_once_Lambda, once_flag};
use crate::lib::third_party::abseil_cpp::absl::base::internal::atomic_hook::base_internal_AtomicHook_fn_ec1d5;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::log_severity;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::lib::tuple::__Cr_tuple_39ed7;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    Helper, internal_statusor_StatusOrData_af54d, internal_statusor_StatusOrData_c3f43,
};
use crate::third_party::abseil_cpp::absl::status::status::{InternalError, OkStatus, Status, status_to_string_mode};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;

impl BadStatusOrAccess {
    pub unsafe fn ctor(this: *mut Self, status: *mut Status) {
        *(this as *mut exception) = exception::new();
        (*this).base.vptr = &raw const BadStatusOrAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).status_ = Status::absl_new_Status_ref_58f20(status);
        (*this).init_what_ = once_flag::new();
        <basic_string<i8>>::ctor(&raw mut (*this).what_);
    }

    pub unsafe fn absl_ctor_BadStatusOrAccess_ref_1ea82(this: *mut Self, other: *const Self) {
        *(this as *mut exception) = exception::new();
        (*this).base.vptr = &raw const BadStatusOrAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).status_ = Status::absl_new_Status_ref_6cf16(&raw const (*other).status_);
        (*this).init_what_ = once_flag::new();
        <basic_string<i8>>::ctor(&raw mut (*this).what_);
    }

    pub unsafe fn absl_op_assign_BadStatusOrAccess_ref_9783f(this: *mut Self, other: *const Self) -> *mut Self {
        // Ensure assignment is correct regardless of whether this->InitWhat() has
        // already been called.
        Self::InitWhat(other);
        Status::absl_op_assign_Status_ref_a826a(&raw mut (*this).status_, &raw const (*other).status_);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).what_,
            &raw const (*(other as *mut Self)).what_,
        );
        this
    }

    pub unsafe fn absl_op_assign_BadStatusOrAccess_ref_ebcce(this: *mut Self, other: *mut Self) -> *mut Self {
        // Ensure assignment is correct regardless of whether this->InitWhat() has
        // already been called.
        Self::InitWhat(other);
        Status::absl_op_assign_Status_ref_664f4(&raw mut (*this).status_, &raw mut (*other).status_);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).what_, &raw mut (*other).what_);
        this
    }

    pub unsafe fn absl_ctor_BadStatusOrAccess_ref_2e6bd(this: *mut Self, other: *mut Self) {
        *(this as *mut exception) = exception::new();
        (*this).base.vptr = &raw const BadStatusOrAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).status_ = Status::absl_new_Status_ref_58f20(&raw mut (*other).status_);
        (*this).init_what_ = once_flag::new();
        <basic_string<i8>>::ctor(&raw mut (*this).what_);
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
        Self::InitWhat(this);
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*(this as *mut Self)).what_)
    }

    /// BadStatusOrAccess::status()
    ///
    /// Returns the associated `absl::Status` of the `absl::StatusOr<T>` object's
    /// error.
    pub unsafe fn status(this: *const Self) -> *const Status { &raw const (*this).status_ }

    pub unsafe fn InitWhat(this: *const Self) {
        call_once_Lambda(
            &raw mut (*(this as *mut Self)).init_what_,
            &mut BadStatusOrAccess_InitWhat_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BadStatusOrAccess_InitWhat_Lambda {
    pub this_: *const BadStatusOrAccess,
}

impl BadStatusOrAccess_InitWhat_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_4 = rt::room!(AlphaNum);
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                &raw mut (*((*this).this_ as *mut BadStatusOrAccess)).what_,
                {
                    StrCat(
                        t_1.p(),
                        {
                            t_3 = AlphaNum::new(c"Bad StatusOr access: ".as_ptr());
                            &raw const t_3
                        },
                        {
                            Status::ToString(
                                t_2.p(),
                                &raw const (*(*this).this_).status_,
                                status_to_string_mode::kDefault,
                            );
                            t_4 = AlphaNum::new_allocator_i8(t_2.live());
                            &raw const t_4
                        },
                    );
                    t_1.live()
                },
            );
        }
    }
}

impl Helper {
    /// Move type-agnostic error handling to the .cc.
    pub unsafe fn HandleInvalidStatusCtorArg(status: *mut Status) {
        let mut kMessage: *const i8 = c"An OK status is not a valid constructor argument to StatusOr<T>".as_ptr();
        let absl_raw_log_internal_filename: *const i8 =
            c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr();
        base_internal_AtomicHook_fn_ec1d5::call_LogSeverity_32ec(
            internal_log_function.p(),
            &mut log_severity::kError,
            &raw const absl_raw_log_internal_filename,
            &mut 77,
            &raw mut kMessage,
        );
        // In optimized builds, we will fall back to InternalError.
        {
            rt::temp!(t_1, Status);
            InternalError(
                t_1.p(),
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(kMessage),
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    82,
                    c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr(),
                ),
            );
            Status::absl_op_assign_Status_ref_664f4(status, t_1.live());
        }
    }

    pub unsafe fn Crash(status: *const Status) -> ! {
        let absl_raw_log_internal_filename: *const i8 =
            c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr();
        {
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_4 = rt::room!(AlphaNum);
            rt::temp!(t_1, basic_string<i8>);
            base_internal_AtomicHook_fn_ec1d5::call(
                internal_log_function.p(),
                &mut log_severity::kFatal,
                &raw const absl_raw_log_internal_filename,
                &mut 89,
                {
                    StrCat(
                        t_1.p(),
                        {
                            t_3 = AlphaNum::new(c"Attempting to fetch value instead of handling error ".as_ptr());
                            &raw const t_3
                        },
                        {
                            Status::ToString(t_2.p(), status, status_to_string_mode::kDefault);
                            t_4 = AlphaNum::new_allocator_i8(t_2.live());
                            &raw const t_4
                        },
                    );
                    t_1.live()
                },
            );
        }
        rt::trap()
    }
}

pub unsafe fn ThrowBadStatusOrAccess(status: *mut Status) -> ! {
    let absl_raw_log_internal_filename: *const i8 = c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr();
    {
        let mut t_3 = rt::room!(AlphaNum);
        rt::temp!(t_2, basic_string<i8>);
        let mut t_4 = rt::room!(AlphaNum);
        rt::temp!(t_1, basic_string<i8>);
        base_internal_AtomicHook_fn_ec1d5::call(
            internal_log_function.p(),
            &mut log_severity::kFatal,
            &raw const absl_raw_log_internal_filename,
            &mut 99,
            {
                StrCat(
                    t_1.p(),
                    {
                        t_3 = AlphaNum::new(c"Attempting to fetch value instead of handling error ".as_ptr());
                        &raw const t_3
                    },
                    {
                        Status::ToString(t_2.p(), status, status_to_string_mode::kDefault);
                        t_4 = AlphaNum::new_allocator_i8(t_2.live());
                        &raw const t_4
                    },
                );
                t_1.live()
            },
        );
    }
    rt::trap()
}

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
    pub status_: Status,
    pub init_what_: once_flag,
    pub what_: basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BadStatusOrAccess_vtable {
    pub destroy: unsafe extern "C" fn(*mut BadStatusOrAccess),
    pub delete: unsafe extern "C" fn(*mut BadStatusOrAccess),
    pub what: unsafe extern "C" fn(*const BadStatusOrAccess) -> *const i8,
}

unsafe extern "C" fn BadStatusOrAccess_VTABLE_0(p0: *mut BadStatusOrAccess) { BadStatusOrAccess::dtor(p0) }
unsafe extern "C" fn BadStatusOrAccess_VTABLE_1(p0: *mut BadStatusOrAccess) {
    BadStatusOrAccess::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn BadStatusOrAccess_VTABLE_2(p0: *const BadStatusOrAccess) -> *const i8 {
    BadStatusOrAccess::what(p0)
}
pub static BadStatusOrAccess_VTABLE: rt::Const<(rt::VTable<BadStatusOrAccess_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BadStatusOrAccess_vtable {
            destroy: BadStatusOrAccess_VTABLE_0,
            delete: BadStatusOrAccess_VTABLE_1,
            what: BadStatusOrAccess_VTABLE_2,
        },
    },));

impl BadStatusOrAccess {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const BadStatusOrAccess_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).what_);
        Status::dtor(&raw mut (*this).status_);
        std__dtor_3cda0(this as *mut exception);
    }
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
/// `absl::StatusCode::kOk` value); instead, the presence of an object of type
/// `T` indicates success. Instead of checking for a `kOk` value, use the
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
///   absl::StatusOr<int> i = GetCount();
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
///      return absl::Status(absl::StatusCode::kInvalidArgument,
///                          "Arg must be positive");
///    }
///    return Foo(arg);
///  }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr<T, U = internal_statusor_StatusOrData_c3f43<T>> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> StatusOr<T> {
    #[inline]
    pub unsafe fn absl_dtor_4c959(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<T>::internal_statusor_dtor_de2c7(
            this as *mut internal_statusor_StatusOrData_c3f43<T>,
        );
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
    /// In optimized builds, passing absl::OkStatus() here will have the effect
    /// of passing absl::StatusCode::kInternal as a fallback.
    #[inline]
    pub unsafe fn absl_ctor_Status_ref_374_99855(this: *mut Self, v: *mut Status) {
        internal_statusor_StatusOrData_c3f43::<T>::internal_statusor_ctor_Status_ref_338_47697(
            this as *mut internal_statusor_StatusOrData_c3f43<T>,
            v,
        );
    }

    #[inline]
    pub unsafe fn absl_ctor_Status_ref_374_736bf(this: *mut Self, v: *const Status) {
        internal_statusor_StatusOrData_c3f43::<T>::internal_statusor_ctor_Status_ref_338_c1c07(
            this as *mut internal_statusor_StatusOrData_c3f43<T>,
            v,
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
    pub unsafe fn absl_ctor_T_442_15f49(this: *mut Self, u: T) {
        Self::absl_ctor_in_place_t_T_783_661af(this, in_place, u);
    }

    #[inline]
    pub unsafe fn absl_ctor_T_442_df1f9(this: *mut Self, u: *mut T) {
        Self::absl_ctor_in_place_t_T_783_faed7(this, in_place, u);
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
    pub unsafe fn absl_ok_const_2a577(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }

    /// Constructs the inner value `T` in-place using the provided args, using the
    /// `T(args...)` constructor.
    pub unsafe fn absl_ctor_in_place_t_T_783_661af(this: *mut Self, p1: in_place_t, args: T) {
        internal_statusor_StatusOrData_c3f43::<T>::internal_statusor_ctor_in_place_t_T_330_4587f(
            this as *mut internal_statusor_StatusOrData_c3f43<T>,
            in_place,
            args,
        );
    }

    pub unsafe fn absl_ctor_in_place_t_T_783_faed7(this: *mut Self, p1: in_place_t, args: *mut T) {
        internal_statusor_StatusOrData_c3f43::<T>::internal_statusor_ctor_in_place_t_T_330_3a1eb(
            this as *mut internal_statusor_StatusOrData_c3f43<T>,
            in_place,
            args,
        );
    }

    pub unsafe fn status_const(this: *const Self) -> *const Status { &raw const (*this).base.status_ }

    pub unsafe fn absl_status_97f4b(ret: *mut Status, this: *mut Self) {
        if Self::absl_ok_const_2a577(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

pub type StatusOr_bool = StatusOr<bool, internal_statusor_StatusOrData_af54d<bool>>;

impl<T: Copy> StatusOr<T, internal_statusor_StatusOrData_af54d<T>> {
    #[inline]
    pub unsafe fn absl_dtor_bf963(this: *mut Self) {
        internal_statusor_StatusOrData_af54d::<T>::dtor(this as *mut internal_statusor_StatusOrData_af54d<T>);
    }

    #[inline]
    pub unsafe fn absl_ctor_Status_ref_374_9f517(this: *mut Self, v: *const Status) {
        internal_statusor_StatusOrData_af54d::<T>::ctor(this as *mut internal_statusor_StatusOrData_af54d<T>, v);
    }

    #[inline]
    pub unsafe fn absl_ctor_T_442_07089(this: *mut Self, u: T) {
        Self::absl_ctor_in_place_t_T_783_36f99(this, in_place, u);
    }

    #[inline]
    pub unsafe fn absl_ok_const_85209(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }

    pub unsafe fn absl_ctor_in_place_t_T_783_36f99(this: *mut Self, p1: in_place_t, args: T) {
        internal_statusor_StatusOrData_af54d::<T>::ctor_in_place_t(
            this as *mut internal_statusor_StatusOrData_af54d<T>,
            in_place,
            args,
        );
    }

    pub unsafe fn absl_status_667df(ret: *mut Status, this: *mut Self) {
        if Self::absl_ok_const_85209(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

pub type StatusOr_i8 = StatusOr<i8, internal_statusor_StatusOrData_af54d<i8>>;

pub type StatusOr_array_i32_4 = StatusOr<__Cr_array_b7f31<i32, 4>>;

pub type StatusOr_array_u8_16 = StatusOr<__Cr_array_b7f31<u8, 16>>;

impl<T: Copy> StatusOr<__Cr_list_f801f<T, allocator<T>>> {
    #[inline]
    pub unsafe fn absl_dtor_f481d(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<__Cr_list_f801f<T, allocator<T>>>::internal_statusor_dtor_40bcb(
            this as *mut internal_statusor_StatusOrData_c3f43<__Cr_list_f801f<T, allocator<T>>>,
        );
    }

    #[inline]
    pub unsafe fn absl_ctor_T_442_9ae1f(this: *mut Self, u: *mut __Cr_list_f801f<T, allocator<T>>) {
        Self::absl_ctor_in_place_t_T_783_4bae9(this, in_place, u);
    }

    pub unsafe fn absl_ctor_in_place_t_T_783_4bae9(
        this: *mut Self,
        p1: in_place_t,
        args: *mut __Cr_list_f801f<T, allocator<T>>,
    ) {
        internal_statusor_StatusOrData_c3f43::<__Cr_list_f801f<T, allocator<T>>>::internal_statusor_ctor_in_place_t_T_330_0a6c7(this as *mut internal_statusor_StatusOrData_c3f43<__Cr_list_f801f<T, allocator<T>>>, in_place, args);
    }
}

pub type StatusOr_string_view = StatusOr<basic_string_view<i8, char_traits_i8>>;

pub type StatusOr_tuple_bool =
    StatusOr<__Cr_tuple_39ed7<bool>, internal_statusor_StatusOrData_af54d<__Cr_tuple_39ed7<bool>>>;

pub type StatusOr_tuple_i8 = StatusOr<__Cr_tuple_39ed7<i8>, internal_statusor_StatusOrData_af54d<__Cr_tuple_39ed7<i8>>>;

pub type StatusOr_tuple_string = StatusOr<__Cr_tuple_39ed7<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_tuple_CopyableAny = StatusOr<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>;

pub type StatusOr_5edc = StatusOr<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

impl<T: Copy> StatusOr<__Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn absl_dtor_7dba5(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<__Cr_vector_a38e9<T, allocator<T>>>::internal_statusor_dtor_6459b(
            this as *mut internal_statusor_StatusOrData_c3f43<__Cr_vector_a38e9<T, allocator<T>>>,
        );
    }

    #[inline]
    pub unsafe fn absl_ctor_T_442_8166d(this: *mut Self, u: *mut __Cr_vector_a38e9<T, allocator<T>>) {
        Self::absl_ctor_in_place_t_T_783_22f61(this, in_place, u);
    }

    pub unsafe fn absl_ctor_in_place_t_T_783_22f61(
        this: *mut Self,
        p1: in_place_t,
        args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        internal_statusor_StatusOrData_c3f43::<__Cr_vector_a38e9<T, allocator<T>>>::internal_statusor_ctor_in_place_t_T_330_959e5(this as *mut internal_statusor_StatusOrData_c3f43<__Cr_vector_a38e9<T, allocator<T>>>, in_place, args);
    }
}

pub type StatusOr_u8 = StatusOr<u8, internal_statusor_StatusOrData_af54d<u8>>;

impl<T: Copy> StatusOr<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn absl_ctor_T_442_7947d(this: *mut Self, u: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>) {
        Self::absl_ctor_in_place_t_T_783_4f287(this, in_place, u);
    }

    pub unsafe fn absl_ctor_in_place_t_T_783_4f287(
        this: *mut Self,
        p1: in_place_t,
        args: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
    ) {
        internal_statusor_StatusOrData_c3f43::<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>::internal_statusor_ctor_in_place_t_T_330_30851(this as *mut internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>, in_place, args);
    }
}
