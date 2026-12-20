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
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType, vector_i32, vector_string, vector_u16};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::list::{__Cr_list_f801f, list_ElementOfImplCorpusType, list_i32, list_tuple_i8};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::call_once::{call_once_Lambda, once_flag};
use crate::lib::third_party::abseil_cpp::absl::base::internal::atomic_hook::base_internal_AtomicHook_fn_ec1d5;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::log_severity;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::time::time::{Duration, Time};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::lib::tuple::{__Cr_tuple_273e7, __Cr_tuple_39ed7, tuple_array_i32_4};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    Helper, StatusOrData_4cde, StatusOrData_array_i32_4, StatusOrData_array_u8_16, StatusOrData_optional_string,
    StatusOrData_string_view, internal_statusor_StatusOrData_af54d, internal_statusor_StatusOrData_c3f43,
};
use crate::third_party::abseil_cpp::absl::status::status::{InternalError, OkStatus, Status, status_to_string_mode};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::__Cr_vector_Edge_d92ad;
#[cfg(feature = "unittests")]
use crate::lib::list::{
    list_6dd3, list_98dd, list_CopyableAny, list_c7b7, list_c801, list_db77, list_ff33,
    list_tuple_ElementOfImplCorpusType_u8, list_tuple_string_CopyableAny, list_tuple_u8_ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_1705, tuple_225c, tuple_292b, tuple_4b37, tuple_59c5, tuple_5abf, tuple_5bd2, tuple_7018, tuple_7caf,
    tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_aefe,
    tuple_ElementOfImplCorpusType_u8, tuple_b38f, tuple_c20e, tuple_cefd, tuple_d73d, tuple_f893, tuple_fff1,
    tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_list_i32_list_i32,
    tuple_string_CopyableAny, tuple_string_string, tuple_vector_i32_i32,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    variant_00fe, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_d3fa, variant_e1d0, variant_ede0,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::list::list_24c3;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_2842, __tuple_impl_d752};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{variant_09ab, variant_1f78};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    StatusOrData_4951, StatusOrData_tuple_CopyableAny_CopyableAny, StatusOrData_tuple_tuple_CopyableAny,
    StatusOrData_tuple_u8_ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::common::crashing_input_filename::InputFileComponents;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::common::remote_file_oss::LocalRemoteFile;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "v8")]
use crate::lib::variant::{
    __Cr_variant_38731, __union_0_0_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32,
    variant_ExitCodeT_SignalT, variant_i8_ElementOfImplCorpusType,
};

impl BadStatusOrAccess {
    pub unsafe fn ctor(this: *mut Self, status: *mut Status) {
        *(this as *mut exception) = exception::new();
        (*this).base.vptr = &raw const BadStatusOrAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).status_ = Status::absl_new_Status_ref_58f20(status);
        (*this).init_what_ = once_flag::new();
        string::ctor(&raw mut (*this).what_);
    }

    pub unsafe fn absl_ctor_BadStatusOrAccess_ref_1ea82(this: *mut Self, other: *const Self) {
        *(this as *mut exception) = exception::new();
        (*this).base.vptr = &raw const BadStatusOrAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).status_ = Status::absl_new_Status_ref_6cf16(&raw const (*other).status_);
        (*this).init_what_ = once_flag::new();
        string::ctor(&raw mut (*this).what_);
    }

    pub unsafe fn absl_op_assign_BadStatusOrAccess_ref_9783f(this: *mut Self, other: *const Self) -> *mut Self {
        // Ensure assignment is correct regardless of whether this->InitWhat() has
        // already been called.
        Self::InitWhat(other);
        Status::absl_op_assign_Status_ref_a826a(&raw mut (*this).status_, &raw const (*other).status_);
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).what_, &raw const (*(other as *mut Self)).what_);
        this
    }

    pub unsafe fn absl_op_assign_BadStatusOrAccess_ref_ebcce(this: *mut Self, other: *mut Self) -> *mut Self {
        // Ensure assignment is correct regardless of whether this->InitWhat() has
        // already been called.
        Self::InitWhat(other);
        Status::absl_op_assign_Status_ref_664f4(&raw mut (*this).status_, &raw mut (*other).status_);
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).what_, &raw mut (*other).what_);
        this
    }

    pub unsafe fn absl_ctor_BadStatusOrAccess_ref_2e6bd(this: *mut Self, other: *mut Self) {
        *(this as *mut exception) = exception::new();
        (*this).base.vptr = &raw const BadStatusOrAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).status_ = Status::absl_new_Status_ref_58f20(&raw mut (*other).status_);
        (*this).init_what_ = once_flag::new();
        string::ctor(&raw mut (*this).what_);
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
        string::__Cr_c_str_const_e0295(&raw const (*(this as *mut Self)).what_)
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
            rt::temp!(t_2, string);
            let mut t_4 = rt::room!(AlphaNum);
            rt::temp!(t_1, string);
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*((*this).this_ as *mut BadStatusOrAccess)).what_, {
                StrCat(
                    t_1.p(),
                    {
                        t_3 = AlphaNum::new(c"Bad StatusOr access: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        Status::ToString(t_2.p(), &raw const (*(*this).this_).status_, status_to_string_mode::kDefault);
                        t_4 = AlphaNum::new_allocator_i8(t_2.live());
                        &raw const t_4
                    },
                );
                t_1.live()
            });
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
            rt::temp!(t_2, string);
            let mut t_4 = rt::room!(AlphaNum);
            rt::temp!(t_1, string);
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
        rt::temp!(t_2, string);
        let mut t_4 = rt::room!(AlphaNum);
        rt::temp!(t_1, string);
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
    pub what_: string,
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
        string::__Cr_dtor_8796b(&raw mut (*this).what_);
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
pub struct StatusOr<T, U> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type StatusOr_Duration = StatusOr<Duration, internal_statusor_StatusOrData_c3f43<Duration>>;

impl<T: Copy> StatusOr<T, internal_statusor_StatusOrData_c3f43<T>> {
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

pub type StatusOr_Time = StatusOr<Time, internal_statusor_StatusOrData_c3f43<Time>>;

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

pub type StatusOr_f64 = StatusOr<f64, internal_statusor_StatusOrData_c3f43<f64>>;

#[cfg(feature = "unittests")]
pub type StatusOr_LocalRemoteFile_ptr =
    StatusOr<*mut LocalRemoteFile, internal_statusor_StatusOrData_c3f43<*mut LocalRemoteFile>>;

#[cfg(feature = "unittests")]
pub type StatusOr_Configuration = StatusOr<Configuration, internal_statusor_StatusOrData_c3f43<Configuration>>;

#[cfg(feature = "unittests")]
pub type StatusOr_CopyableAny = StatusOr<CopyableAny, internal_statusor_StatusOrData_c3f43<CopyableAny>>;

pub type StatusOr_ElementOfImplCorpusType = StatusOr<usize, internal_statusor_StatusOrData_c3f43<usize>>;

#[cfg(feature = "unittests")]
pub type StatusOr_InputFileComponents =
    StatusOr<InputFileComponents, internal_statusor_StatusOrData_c3f43<InputFileComponents>>;

#[cfg(feature = "unittests")]
pub type StatusOr_RemoteFile_ptr = StatusOr<*mut RemoteFile, internal_statusor_StatusOrData_c3f43<*mut RemoteFile>>;

pub type StatusOr_TimeBudgetType = StatusOr<i32, internal_statusor_StatusOrData_c3f43<i32>>;

#[cfg(feature = "unittests")]
pub type StatusOr_ASTNode = StatusOr<ASTNode, internal_statusor_StatusOrData_c3f43<ASTNode>>;

pub type StatusOr_isize = StatusOr<isize, internal_statusor_StatusOrData_c3f43<isize>>;

pub type StatusOr_array_i32_4 = StatusOr<__Cr_array_b7f31<i32, 4>, StatusOrData_array_i32_4>;

pub type StatusOr_array_u8_16 = StatusOr<__Cr_array_b7f31<u8, 16>, StatusOrData_array_u8_16>;

#[cfg(feature = "unittests")]
pub type StatusOr_list_CopyableAny = StatusOr<list_CopyableAny, internal_statusor_StatusOrData_c3f43<list_CopyableAny>>;

pub type StatusOr_list_ElementOfImplCorpusType =
    StatusOr<list_ElementOfImplCorpusType, internal_statusor_StatusOrData_c3f43<list_ElementOfImplCorpusType>>;

impl<T: Copy>
    StatusOr<__Cr_list_f801f<T, allocator<T>>, internal_statusor_StatusOrData_c3f43<__Cr_list_f801f<T, allocator<T>>>>
{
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

pub type StatusOr_list_i32 = StatusOr<list_i32, internal_statusor_StatusOrData_c3f43<list_i32>>;

pub type StatusOr_list_tuple_i8 = StatusOr<list_tuple_i8, internal_statusor_StatusOrData_c3f43<list_tuple_i8>>;

#[cfg(feature = "unittests")]
pub type StatusOr_47b1 = StatusOr<list_db77, internal_statusor_StatusOrData_c3f43<list_db77>>;

#[cfg(feature = "unittests")]
pub type StatusOr_4c5d = StatusOr<
    list_tuple_ElementOfImplCorpusType_u8,
    internal_statusor_StatusOrData_c3f43<list_tuple_ElementOfImplCorpusType_u8>,
>;

#[cfg(feature = "unittests")]
pub type StatusOr_3c9e = StatusOr<list_6dd3, internal_statusor_StatusOrData_c3f43<list_6dd3>>;

#[cfg(feature = "unittests")]
pub type StatusOr_list_tuple_string_CopyableAny =
    StatusOr<list_tuple_string_CopyableAny, internal_statusor_StatusOrData_c3f43<list_tuple_string_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type StatusOr_abb4 = StatusOr<list_ff33, internal_statusor_StatusOrData_c3f43<list_ff33>>;

#[cfg(feature = "unittests")]
pub type StatusOr_bba2 = StatusOr<list_98dd, internal_statusor_StatusOrData_c3f43<list_98dd>>;

#[cfg(feature = "unittests")]
pub type StatusOr_66a2 = StatusOr<list_c7b7, internal_statusor_StatusOrData_c3f43<list_c7b7>>;

#[cfg(feature = "unittests")]
pub type StatusOr_bd8f = StatusOr<list_c801, internal_statusor_StatusOrData_c3f43<list_c801>>;

#[cfg(feature = "unittests")]
pub type StatusOr_bec1 = StatusOr<
    list_tuple_u8_ElementOfImplCorpusType,
    internal_statusor_StatusOrData_c3f43<list_tuple_u8_ElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type StatusOr_81aa = StatusOr<list_24c3, internal_statusor_StatusOrData_c3f43<list_24c3>>;

pub type StatusOr_optional_string =
    StatusOr<__Cr_optional_695cf<string, __optional_move_base_string_0>, StatusOrData_optional_string>;

pub type StatusOr_string = StatusOr<string, internal_statusor_StatusOrData_c3f43<string>>;

pub type StatusOr_string_view = StatusOr<basic_string_view<i8, char_traits_i8>, StatusOrData_string_view>;

pub type StatusOr_tuple_bool =
    StatusOr<__Cr_tuple_39ed7<bool>, internal_statusor_StatusOrData_af54d<__Cr_tuple_39ed7<bool>>>;

pub type StatusOr_tuple_i8 = StatusOr<__Cr_tuple_39ed7<i8>, internal_statusor_StatusOrData_af54d<__Cr_tuple_39ed7<i8>>>;

pub type StatusOr_tuple_f64 =
    StatusOr<__Cr_tuple_39ed7<f64>, internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<f64>>>;

#[cfg(feature = "unittests")]
pub type StatusOr_2655 = StatusOr<tuple_CopyableAny_7dda, internal_statusor_StatusOrData_c3f43<tuple_CopyableAny_7dda>>;

#[cfg(feature = "unittests")]
pub type StatusOr_4dbb = StatusOr<tuple_CopyableAny_aefe, internal_statusor_StatusOrData_c3f43<tuple_CopyableAny_aefe>>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_CopyableAny_CopyableAny =
    StatusOr<__Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>, StatusOrData_tuple_CopyableAny_CopyableAny>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_CopyableAny =
    StatusOr<__Cr_tuple_39ed7<CopyableAny>, internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type StatusOr_e147 = StatusOr<tuple_b38f, internal_statusor_StatusOrData_c3f43<tuple_b38f>>;

#[cfg(feature = "unittests")]
pub type StatusOr_103a = StatusOr<tuple_1705, internal_statusor_StatusOrData_c3f43<tuple_1705>>;

#[cfg(feature = "unittests")]
pub type StatusOr_3fb6 = StatusOr<tuple_c20e, internal_statusor_StatusOrData_c3f43<tuple_c20e>>;

#[cfg(feature = "unittests")]
pub type StatusOr_6ff8 = StatusOr<tuple_5abf, internal_statusor_StatusOrData_c3f43<tuple_5abf>>;

#[cfg(feature = "unittests")]
pub type StatusOr_8702 = StatusOr<tuple_8723, internal_statusor_StatusOrData_c3f43<tuple_8723>>;

#[cfg(feature = "unittests")]
pub type StatusOr_cd92 = StatusOr<tuple_59c5, internal_statusor_StatusOrData_c3f43<tuple_59c5>>;

#[cfg(feature = "unittests")]
pub type StatusOr_f401 = StatusOr<tuple_cefd, internal_statusor_StatusOrData_c3f43<tuple_cefd>>;

#[cfg(feature = "unittests")]
pub type StatusOr_6f44 = StatusOr<tuple_225c, internal_statusor_StatusOrData_c3f43<tuple_225c>>;

#[cfg(feature = "unittests")]
pub type StatusOr_e584 = StatusOr<tuple_292b, internal_statusor_StatusOrData_c3f43<tuple_292b>>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_ElementOfImplCorpusType_u8 =
    StatusOr<tuple_ElementOfImplCorpusType_u8, internal_statusor_StatusOrData_c3f43<tuple_ElementOfImplCorpusType_u8>>;

pub type StatusOr_tuple_ElementOfImplCorpusType =
    StatusOr<__Cr_tuple_39ed7<usize>, internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type StatusOr_84ae = StatusOr<
    tuple_ASTNode_CopyableAny_CopyableAny,
    internal_statusor_StatusOrData_c3f43<tuple_ASTNode_CopyableAny_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_i32_i32_tuple_i32 =
    StatusOr<tuple_i32_i32_tuple_i32, internal_statusor_StatusOrData_c3f43<tuple_i32_i32_tuple_i32>>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_i32_i32_vector_u8_bool =
    StatusOr<tuple_i32_i32_vector_u8_bool, internal_statusor_StatusOrData_c3f43<tuple_i32_i32_vector_u8_bool>>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_i32_i32_vector_u8 =
    StatusOr<tuple_i32_i32_vector_u8, internal_statusor_StatusOrData_c3f43<tuple_i32_i32_vector_u8>>;

pub type StatusOr_tuple_i32 =
    StatusOr<__Cr_tuple_39ed7<i32>, internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<i32>>>;

pub type StatusOr_tuple_array_i32_4 =
    StatusOr<tuple_array_i32_4, internal_statusor_StatusOrData_c3f43<tuple_array_i32_4>>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_list_CopyableAny = StatusOr<
    __Cr_tuple_39ed7<list_CopyableAny>,
    internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<list_CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_list_i32_list_i32 =
    StatusOr<tuple_list_i32_list_i32, internal_statusor_StatusOrData_c3f43<tuple_list_i32_list_i32>>;

#[cfg(feature = "unittests")]
pub type StatusOr_7747 = StatusOr<tuple_fff1, internal_statusor_StatusOrData_c3f43<tuple_fff1>>;

#[cfg(feature = "unittests")]
pub type StatusOr_1a1c = StatusOr<
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type StatusOr_f579 = StatusOr<tuple_4b37, internal_statusor_StatusOrData_c3f43<tuple_4b37>>;

#[cfg(feature = "unittests")]
pub type StatusOr_ddc9 = StatusOr<tuple_7018, internal_statusor_StatusOrData_c3f43<tuple_7018>>;

#[cfg(feature = "unittests")]
pub type StatusOr_d821 =
    StatusOr<__Cr_tuple_39ed7<list_c801>, internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<list_c801>>>;

#[cfg(feature = "unittests")]
pub type StatusOr_bae4 = StatusOr<tuple_5bd2, internal_statusor_StatusOrData_c3f43<tuple_5bd2>>;

#[cfg(feature = "unittests")]
pub type StatusOr_6a39 =
    StatusOr<__Cr_tuple_39ed7<list_24c3>, internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<list_24c3>>>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_string_CopyableAny =
    StatusOr<tuple_string_CopyableAny, internal_statusor_StatusOrData_c3f43<tuple_string_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_string_string =
    StatusOr<tuple_string_string, internal_statusor_StatusOrData_c3f43<tuple_string_string>>;

pub type StatusOr_tuple_string =
    StatusOr<__Cr_tuple_39ed7<string>, internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<string>>>;

#[cfg(feature = "unittests")]
pub type StatusOr_6dbf = StatusOr<tuple_8356, internal_statusor_StatusOrData_c3f43<tuple_8356>>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_tuple_CopyableAny =
    StatusOr<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>, StatusOrData_tuple_tuple_CopyableAny>;

pub type StatusOr_5edc = StatusOr<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>, StatusOrData_4cde>;

#[cfg(feature = "unittests")]
pub type StatusOr_4693 =
    StatusOr<__Cr_tuple_39ed7<tuple_fff1>, internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<tuple_fff1>>>;

#[cfg(feature = "unittests")]
pub type StatusOr_14a7 =
    StatusOr<__Cr_tuple_39ed7<tuple_f893>, internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<tuple_f893>>>;

#[cfg(feature = "unittests")]
pub type StatusOr_feb7 = StatusOr<
    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type StatusOr_4d45 = StatusOr<tuple_7caf, internal_statusor_StatusOrData_c3f43<tuple_7caf>>;

#[cfg(feature = "unittests")]
pub type StatusOr_00e4 =
    StatusOr<__Cr_tuple_39ed7<variant_09ab>, internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<variant_09ab>>>;

#[cfg(feature = "unittests")]
pub type StatusOr_e301 = StatusOr<tuple_d73d, internal_statusor_StatusOrData_c3f43<tuple_d73d>>;

#[cfg(feature = "unittests")]
pub type StatusOr_02d2 = StatusOr<tuple_f893, internal_statusor_StatusOrData_c3f43<tuple_f893>>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_variant_Flag_Flag = StatusOr<
    __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>,
>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_vector_i32_i32 =
    StatusOr<tuple_vector_i32_i32, internal_statusor_StatusOrData_c3f43<tuple_vector_i32_i32>>;

#[cfg(feature = "unittests")]
pub type StatusOr_tuple_u8_ElementOfImplCorpusType = StatusOr<
    __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
    StatusOrData_tuple_u8_ElementOfImplCorpusType,
>;

pub type StatusOr_tuple_u32 =
    StatusOr<__Cr_tuple_39ed7<u32>, internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<u32>>>;

#[cfg(feature = "unittests")]
pub type StatusOr_c69a = StatusOr<
    variant_i8_ElementOfImplCorpusType,
    internal_statusor_StatusOrData_c3f43<variant_i8_ElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type StatusOr_dac1 =
    StatusOr<variant_CopyableAny_dc04, internal_statusor_StatusOrData_c3f43<variant_CopyableAny_dc04>>;

#[cfg(feature = "unittests")]
pub type StatusOr_7880 =
    StatusOr<variant_CopyableAny_f486, internal_statusor_StatusOrData_c3f43<variant_CopyableAny_f486>>;

#[cfg(feature = "unittests")]
pub type StatusOr_c1d8 = StatusOr<variant_ede0, internal_statusor_StatusOrData_c3f43<variant_ede0>>;

#[cfg(feature = "unittests")]
pub type StatusOr_4eef = StatusOr<
    __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
    StatusOrData_4951,
>;

#[cfg(feature = "unittests")]
pub type StatusOr_fbb2 = StatusOr<variant_d3fa, internal_statusor_StatusOrData_c3f43<variant_d3fa>>;

#[cfg(feature = "unittests")]
pub type StatusOr_5ea9 = StatusOr<variant_e1d0, internal_statusor_StatusOrData_c3f43<variant_e1d0>>;

#[cfg(feature = "unittests")]
pub type StatusOr_99e3 = StatusOr<
    variant_ElementOfImplCorpusType_u32,
    internal_statusor_StatusOrData_c3f43<variant_ElementOfImplCorpusType_u32>,
>;

#[cfg(feature = "unittests")]
pub type StatusOr_5ffb = StatusOr<variant_09ab, internal_statusor_StatusOrData_c3f43<variant_09ab>>;

#[cfg(feature = "unittests")]
pub type StatusOr_3308 = StatusOr<variant_00fe, internal_statusor_StatusOrData_c3f43<variant_00fe>>;

#[cfg(feature = "unittests")]
pub type StatusOr_149d = StatusOr<variant_1f78, internal_statusor_StatusOrData_c3f43<variant_1f78>>;

#[cfg(feature = "unittests")]
pub type StatusOr_variant_Flag_Flag =
    StatusOr<variant_ExitCodeT_SignalT, internal_statusor_StatusOrData_c3f43<variant_ExitCodeT_SignalT>>;

#[cfg(feature = "unittests")]
pub type StatusOr_vector_Edge =
    StatusOr<__Cr_vector_Edge_d92ad, internal_statusor_StatusOrData_c3f43<__Cr_vector_Edge_d92ad>>;

impl<T: Copy>
    StatusOr<
        __Cr_vector_a38e9<T, allocator<T>>,
        internal_statusor_StatusOrData_c3f43<__Cr_vector_a38e9<T, allocator<T>>>,
    >
{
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

pub type StatusOr_vector_i32 = StatusOr<vector_i32, internal_statusor_StatusOrData_c3f43<vector_i32>>;

pub type StatusOr_vector_string = StatusOr<vector_string, internal_statusor_StatusOrData_c3f43<vector_string>>;

pub type StatusOr_vector_u8 = StatusOr<vector_JsType, internal_statusor_StatusOrData_c3f43<vector_JsType>>;

pub type StatusOr_vector_u16 = StatusOr<vector_u16, internal_statusor_StatusOrData_c3f43<vector_u16>>;

pub type StatusOr_u32 = StatusOr<u32, internal_statusor_StatusOrData_c3f43<u32>>;

pub type StatusOr_u16 = StatusOr<u16, internal_statusor_StatusOrData_c3f43<u16>>;

impl<T: Copy>
    StatusOr<
        __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
        internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
    >
{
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
