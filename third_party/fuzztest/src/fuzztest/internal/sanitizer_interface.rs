// Copyright 2025 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/sanitizer_interface.cc

use crate::imports::{StrCat, ctor_i8_ptr_i32_ErrorTag};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::string::string;
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::match_::StartsWith;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::strings::string_view::NullSafeStringView;
use crate::lib::third_party::abseil_cpp::absl::strings::strip::ConsumePrefix;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::src::copies::lib::__optional::optional::{__optional_storage_base_string_view, optional_string_view};
use crate::test_::unittests::copies::lib::__atomic::atomic::{__Cr___atomic_base_fn_0_84556, __Cr_atomic_fn_10aef};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::InvalidArgumentError_string_void;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::StatusOr_string_view;
use crate::third_party::abseil_cpp::absl::status::status::Status;

pub static sanitizer_error_summary_callback: rt::Global<__Cr_atomic_fn_10aef> = rt::Global::zeroed();

pub unsafe fn MaybeExtractTsanCrashType(
    sanitizer_name: string_view,
    error_summary: string_view,
) -> optional_string_view {
    if !op_eq_i8_char_traits_i8_1(sanitizer_name, string_view { __data_: c"ThreadSanitizer".as_ptr(), __size_: 15 }) {
        return optional_string_view::new_nullopt_t(nullopt);
    }
    if StartsWith(error_summary, string_view { __data_: c"data race".as_ptr(), __size_: 9 })
        || StartsWith(error_summary, string_view { __data_: c"race on".as_ptr(), __size_: 7 })
        || StartsWith(error_summary, string_view { __data_: c"Swift access race".as_ptr(), __size_: 17 })
    {
        return optional_string_view::__Cr_new_i8_array_ref_0_i8_array_ref_389_c8253(
            c"data-race".as_ptr() as *const [i8; 10]
        );
    }
    if StartsWith(error_summary, string_view { __data_: c"destroy of a locked mutex".as_ptr(), __size_: 25 }) {
        return optional_string_view::__Cr_new_i8_array_ref_0_i8_array_ref_389_ad393(
            c"destroy-locked-mutex".as_ptr() as *const [i8; 21]
        );
    }
    if StartsWith(error_summary, string_view { __data_: c"double lock of a mutex".as_ptr(), __size_: 22 }) {
        return optional_string_view::__Cr_new_i8_array_ref_0_i8_array_ref_389_ad393(
            c"double-lock-of-mutex".as_ptr() as *const [i8; 21]
        );
    }
    if StartsWith(error_summary, string_view { __data_: c"lock-order-inversion".as_ptr(), __size_: 20 }) {
        return optional_string_view::__Cr_new_i8_array_ref_0_i8_array_ref_389_ad393(
            c"lock-order-inversion".as_ptr() as *const [i8; 21]
        );
    }
    if StartsWith(error_summary, string_view { __data_: c"mutex held in the wrong context".as_ptr(), __size_: 31 }) {
        return optional_string_view::__Cr_new_i8_array_ref_0_i8_array_ref_389_6881b(
            c"mutex-held-in-wrong-context".as_ptr() as *const [i8; 28],
        );
    }
    if StartsWith(error_summary, string_view { __data_: c"read lock of a write locked mutex".as_ptr(), __size_: 33 }) {
        return optional_string_view::__Cr_new_i8_array_ref_0_i8_array_ref_389_670cc(
            c"read-lock-of-write-locked-mutex".as_ptr() as *const [i8; 32],
        );
    }
    if StartsWith(error_summary, string_view { __data_: c"read unlock of a write locked mutex".as_ptr(), __size_: 35 })
    {
        return optional_string_view::__Cr_new_i8_array_ref_0_i8_array_ref_389_e4148(
            c"read-unlock-of-write-locked-mutex".as_ptr() as *const [i8; 34],
        );
    }
    if StartsWith(error_summary, string_view { __data_: c"signal handler spoils errno".as_ptr(), __size_: 27 }) {
        return optional_string_view::__Cr_new_i8_array_ref_0_i8_array_ref_389_6881b(
            c"signal-handler-spoils-errno".as_ptr() as *const [i8; 28],
        );
    }
    if StartsWith(error_summary, string_view { __data_: c"signal-unsafe call".as_ptr(), __size_: 18 }) {
        return optional_string_view::__Cr_new_i8_array_ref_0_i8_array_ref_389_46476(
            c"signal-unsafe-call-inside-of-a-signal".as_ptr() as *const [i8; 38],
        );
    }
    if StartsWith(error_summary, string_view { __data_: c"thread leak".as_ptr(), __size_: 11 }) {
        return optional_string_view::__Cr_new_i8_array_ref_0_i8_array_ref_389_7da36(
            c"thread-leak".as_ptr() as *const [i8; 12]
        );
    }
    if StartsWith(error_summary, string_view { __data_: c"unlock of an unlocked mutex".as_ptr(), __size_: 27 }) {
        return optional_string_view::__Cr_new_i8_array_ref_0_i8_array_ref_389_1b5c2(
            c"unlock-unlocked-mutex".as_ptr() as *const [i8; 22]
        );
    }
    if StartsWith(error_summary, string_view { __data_: c"use of an invalid mutex".as_ptr(), __size_: 23 }) {
        return optional_string_view::__Cr_new_i8_array_ref_0_i8_array_ref_389_76396(
            c"use-invalid-mutex".as_ptr() as *const [i8; 18]
        );
    }
    optional_string_view::new_nullopt_t(nullopt)
}

pub unsafe fn ParseCrashTypeFromSanitizerSummary(ret: *mut StatusOr_string_view, mut error_summary: string_view) {
    if !ConsumePrefix(&raw mut error_summary, string_view { __data_: c"SUMMARY: ".as_ptr(), __size_: 9 }) {
        {
            let mut t_3 = rt::room!(AlphaNum);
            let mut t_4 = rt::room!(AlphaNum);
            rt::temp!(t_2, string);
            rt::temp!(t_1, Status);
            InvalidArgumentError_string_void(
                t_1.p(),
                {
                    StrCat(
                        t_2.p(),
                        {
                            t_3 = AlphaNum::new(c"No `SUMMARY: ` prefix in sanitizer error summary: ".as_ptr());
                            &raw const t_3
                        },
                        {
                            t_4 = AlphaNum::new_string_view(error_summary);
                            &raw const t_4
                        },
                    );
                    t_2.live()
                },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    86,
                    c"../../third_party/fuzztest/src/fuzztest/internal/sanitizer_interface.cc".as_ptr(),
                ),
            );
            StatusOr_string_view::ctor_Status_0(ret, t_1.live());
        }
        return;
    }
    let colon_pos: usize = error_summary.__Cr_find_i8_ptr_usize_const_47807(c": ".as_ptr(), 0);
    if colon_pos == usize::MAX {
        {
            let mut t_7 = rt::room!(AlphaNum);
            let mut t_8 = rt::room!(AlphaNum);
            rt::temp!(t_6, string);
            rt::temp!(t_5, Status);
            InvalidArgumentError_string_void(
                t_5.p(),
                {
                    StrCat(
                        t_6.p(),
                        {
                            t_7 = AlphaNum::new(
                                c"No `: ` following the sanitizer name in sanitizer error summary: ".as_ptr(),
                            );
                            &raw const t_7
                        },
                        {
                            t_8 = AlphaNum::new_string_view(error_summary);
                            &raw const t_8
                        },
                    );
                    t_6.live()
                },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    91,
                    c"../../third_party/fuzztest/src/fuzztest/internal/sanitizer_interface.cc".as_ptr(),
                ),
            );
            StatusOr_string_view::ctor_Status_0(ret, t_5.live());
        }
        return;
    }
    let sanitizer_name: string_view = error_summary.__Cr_substr_usize_usize_const_620df(0, colon_pos);
    string_view::__Cr_remove_prefix_usize_12681(&raw mut error_summary, colon_pos.wrapping_add(2));
    // Explicitly handle summaries like:
    // SUMMARY: AddressSanitizer: 1000 byte(s) leaked in 1000 allocation(s).
    if error_summary.__Cr_find_i8_ptr_usize_const_47807(c"byte(s) leaked".as_ptr(), 0) != usize::MAX {
        StatusOr_string_view::ctor_i8_array_ref_0(ret, c"memory-leak".as_ptr() as *const [i8; 12]);
        return;
    }
    let mut tsan_crash_type = MaybeExtractTsanCrashType(sanitizer_name, error_summary);
    if __optional_storage_base_string_view::has_value(&raw const tsan_crash_type.base.base.base.base.base) {
        StatusOr_string_view::ctor_string_view_ref_0(ret, *optional_string_view::op_deref(&raw mut tsan_crash_type));
        return;
    }
    let space_pos: usize = error_summary.find(b' ' as i8, 0);
    StatusOr_string_view::ctor_string_view_0(ret, error_summary.__Cr_substr_usize_usize_const_620df(0, space_pos));
}

#[unsafe(export_name = "__sanitizer_report_error_summary")]
pub unsafe extern "C" fn __sanitizer_report_error_summary_c(p0: *const i8) { __sanitizer_report_error_summary(p0) }

pub unsafe fn __sanitizer_report_error_summary(error_summary: *const i8) {
    let callback = __Cr___atomic_base_fn_0_84556::load(
        sanitizer_error_summary_callback.p() as *const __Cr___atomic_base_fn_0_84556,
        memory_order_relaxed,
    );
    if callback.is_none() {
        return;
    }
    let mut crash_type = rt::room!(StatusOr_string_view);
    ParseCrashTypeFromSanitizerSummary(&raw mut crash_type, NullSafeStringView(error_summary));
    let _crash_type = rt::guard(&raw mut crash_type);
    {
        rt::temp!(t_1, LogMessage);
        if !StatusOr_string_view::ok(&raw const crash_type) {
            ctor_i8_ptr_i32_ErrorTag(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/sanitizer_interface.cc".as_ptr(),
                123,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_Status(
                LogMessage::op_shl_41(
                    LogMessage::InternalStream(t_1.live()),
                    c"Failed to extract sanitizer crash type: ".as_ptr() as *const [i8; 41],
                ),
                StatusOr_string_view::status(&raw const crash_type),
            ));
        }
    }
    let resolved_crash_type = StatusOr_string_view::value_or_i8_array_ref_0(
        &raw const crash_type,
        c"Sanitizer crash".as_ptr() as *const [i8; 16],
    );
    rt::known(callback)(resolved_crash_type.__Cr_data_const_6cc5d(), resolved_crash_type.__Cr_size_const_ed89c());
}

pub unsafe fn FuzzTestSetSanitizerErrorSummaryCallback(callback: Option<unsafe fn(*const i8, usize)>) {
    // Ensure the sanitizer error summary hook is retained by the linker (e.g.,
    // under -Wl,--gc-sections) whenever a callback is registered.
    let mut hook: Option<unsafe fn(*const i8)> = None;
    rt::store_volatile(&raw mut hook, Some(__sanitizer_report_error_summary as unsafe fn(*const i8)));
    rt::load_volatile(&raw mut hook);
    __Cr___atomic_base_fn_0_84556::store(
        sanitizer_error_summary_callback.p() as *mut __Cr___atomic_base_fn_0_84556,
        callback,
        memory_order_relaxed,
    );
}
