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
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::call_once::{call_once_Lambda, once_flag};
use crate::lib::third_party::abseil_cpp::absl::base::internal::atomic_hook::base_internal_AtomicHook_fn_ec1d5;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::log_severity;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::Helper;
use crate::third_party::abseil_cpp::absl::status::status::{InternalError, Status, status_to_string_mode};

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

    pub unsafe fn what(this: *const Self) -> *const i8 {
        Self::InitWhat(this);
        string::c_str(&raw const (*(this as *mut Self)).what_)
    }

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
            })
        };
    }
}

impl Helper {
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
                string_view::__Cr_new_i8_ptr_1bb49(kMessage),
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    82,
                    c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr(),
                ),
            );
            Status::absl_op_assign_Status_ref_664f4(status, t_1.live())
        };
    }

    pub unsafe fn Crash(status: *const Status) -> ! {
        let absl_raw_log_internal_filename: *const i8 =
            c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr();
        {
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_2, string);
            let mut t_4 = rt::room!(AlphaNum);
            rt::temp!(t_1, string);
            base_internal_AtomicHook_fn_ec1d5::call_LogSeverity_dd1a(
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
        base_internal_AtomicHook_fn_ec1d5::call_LogSeverity_dd1a(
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

// BadStatusOrAccess
//
// This class defines the type of object to throw (if exceptions are enabled),
// when accessing the value of an `absl::StatusOr<T>` object that does not
// contain a value. This behavior is analogous to that of
// `std::bad_optional_access` in the case of accessing an invalid
// `std::optional` value.
//
// Example:
//
// try {
//   absl::StatusOr<int> v = FetchInt();
//   DoWork(v.value());  // Accessing value() when not "OK" may throw
// } catch (absl::BadStatusOrAccess& ex) {
//   LOG(ERROR) << ex.status();
// }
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
        string::dtor(&raw mut (*this).what_);
        Status::dtor(&raw mut (*this).status_);
        std__dtor_3cda0(this as *mut exception);
    }
}
