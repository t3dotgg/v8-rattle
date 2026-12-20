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
use crate::lib::__atomic::atomic::{__Cr___atomic_base_fn_0_84556, __Cr_atomic_d8969};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__optional_storage_base_string_view, optional_string_view};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::match_::StartsWith;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::strings::string_view::NullSafeStringView;
use crate::lib::third_party::abseil_cpp::absl::strings::strip::ConsumePrefix;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::InvalidArgumentError_string_void;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr_string_view;

pub static sanitizer_error_summary_callback: rt::Global<__Cr_atomic_d8969<Option<unsafe fn(*const i8, usize)>>> =
    rt::Global::zeroed();

pub unsafe fn MaybeExtractTsanCrashType(
    sanitizer_name: basic_string_view<i8, char_traits_i8>,
    error_summary: basic_string_view<i8, char_traits_i8>,
) -> optional_string_view {
    if !op_eq_i8_char_traits_i8_1(
        sanitizer_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"ThreadSanitizer".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional_string_view::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    if StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"data race".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"race on".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"Swift access race".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional_string_view::new_i8_array_ref::<10>(c"data-race".as_ptr() as *const [i8; 10]);
    }
    if StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"destroy of a locked mutex".as_ptr(),
            __size_: 25,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional_string_view::new_i8_array_ref::<21>(c"destroy-locked-mutex".as_ptr() as *const [i8; 21]);
    }
    if StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"double lock of a mutex".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional_string_view::new_i8_array_ref::<21>(c"double-lock-of-mutex".as_ptr() as *const [i8; 21]);
    }
    if StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"lock-order-inversion".as_ptr(),
            __size_: 20,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional_string_view::new_i8_array_ref::<21>(c"lock-order-inversion".as_ptr() as *const [i8; 21]);
    }
    if StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutex held in the wrong context".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional_string_view::new_i8_array_ref::<28>(c"mutex-held-in-wrong-context".as_ptr() as *const [i8; 28]);
    }
    if StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"read lock of a write locked mutex".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional_string_view::new_i8_array_ref::<32>(
            c"read-lock-of-write-locked-mutex".as_ptr() as *const [i8; 32]
        );
    }
    if StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"read unlock of a write locked mutex".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional_string_view::new_i8_array_ref::<34>(
            c"read-unlock-of-write-locked-mutex".as_ptr() as *const [i8; 34]
        );
    }
    if StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"signal handler spoils errno".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional_string_view::new_i8_array_ref::<28>(c"signal-handler-spoils-errno".as_ptr() as *const [i8; 28]);
    }
    if StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"signal-unsafe call".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional_string_view::new_i8_array_ref::<38>(
            c"signal-unsafe-call-inside-of-a-signal".as_ptr() as *const [i8; 38]
        );
    }
    if StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"thread leak".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional_string_view::new_i8_array_ref::<12>(c"thread-leak".as_ptr() as *const [i8; 12]);
    }
    if StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"unlock of an unlocked mutex".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional_string_view::new_i8_array_ref::<22>(c"unlock-unlocked-mutex".as_ptr() as *const [i8; 22]);
    }
    if StartsWith(
        error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"use of an invalid mutex".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional_string_view::new_i8_array_ref::<18>(c"use-invalid-mutex".as_ptr() as *const [i8; 18]);
    }
    optional_string_view::__Cr_new_nullopt_t_7c9c5(nullopt)
}

/// Parses the crash type from the sanitizer error summary.
/// The summary is expected to be in the format:
/// "SUMMARY: SomeSanitizer: some-crash-type ..."
///
/// The returned `absl::string_view` points either to a static string literal or
/// into `error_summary`, and remains valid for as long as `error_summary` is
/// valid.
pub unsafe fn ParseCrashTypeFromSanitizerSummary(
    ret: *mut StatusOr_string_view,
    mut error_summary: basic_string_view<i8, char_traits_i8>,
) {
    if !ConsumePrefix(
        &raw mut error_summary,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"SUMMARY: ".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            let mut t_3 = rt::room!(AlphaNum);
            let mut t_4 = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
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
            StatusOr_string_view::absl_ctor_Status_ref_374_99855(ret, t_1.live());
        }
        return;
    }
    let colon_pos = error_summary.__Cr_find_i8_ptr_usize_const_47807(c": ".as_ptr(), 0);
    if colon_pos == usize::MAX {
        {
            let mut t_7 = rt::room!(AlphaNum);
            let mut t_8 = rt::room!(AlphaNum);
            rt::temp!(t_6, basic_string<i8>);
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
            StatusOr_string_view::absl_ctor_Status_ref_374_99855(ret, t_5.live());
        }
        return;
    }
    let sanitizer_name = error_summary.__Cr_substr_usize_usize_const_620df(0, colon_pos);
    basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut error_summary, colon_pos.wrapping_add(2));
    // Explicitly handle summaries like:
    // SUMMARY: AddressSanitizer: 1000 byte(s) leaked in 1000 allocation(s).
    if error_summary.__Cr_find_i8_ptr_usize_const_47807(c"byte(s) leaked".as_ptr(), 0) != usize::MAX {
        StatusOr_string_view::ctor_i8_array_ref_0(ret, c"memory-leak".as_ptr() as *const [i8; 12]);
        return;
    }
    let mut tsan_crash_type = MaybeExtractTsanCrashType(sanitizer_name, error_summary);
    if __optional_storage_base_string_view::__Cr_has_value_const_8f61d(
        &raw const tsan_crash_type.base.base.base.base.base,
    ) {
        StatusOr_string_view::absl_ctor_T_442_15f49(
            ret,
            *optional_string_view::__Cr_op_deref_c7901(&raw mut tsan_crash_type),
        );
        return;
    }
    let space_pos = error_summary.find(b' ' as i8, 0);
    StatusOr_string_view::absl_ctor_T_442_15f49(ret, error_summary.__Cr_substr_usize_usize_const_620df(0, space_pos));
}

#[unsafe(export_name = "__sanitizer_report_error_summary")]
pub unsafe extern "C" fn __sanitizer_report_error_summary_c(p0: *const i8) { __sanitizer_report_error_summary(p0) }

pub unsafe fn __sanitizer_report_error_summary(error_summary: *const i8) {
    let callback = __Cr___atomic_base_fn_0_84556::__Cr_load_memory_order_const_a0a8f(
        sanitizer_error_summary_callback.p() as *const __Cr___atomic_base_fn_0_84556,
        memory_order_relaxed,
    );
    if callback.is_none() {
        return;
    }
    rt::local!(crash_type, StatusOr_string_view);
    ParseCrashTypeFromSanitizerSummary(crash_type, NullSafeStringView(error_summary));
    let _crash_type = rt::guard(crash_type);
    {
        rt::temp!(t_1, LogMessage);
        if !StatusOr_string_view::absl_ok_const_2a577(crash_type) {
            ctor_i8_ptr_i32_ErrorTag(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/sanitizer_interface.cc".as_ptr(),
                123,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_Status(
                LogMessage::op_shl_i8_array_ref::<41>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Failed to extract sanitizer crash type: ".as_ptr() as *const [i8; 41],
                ),
                StatusOr_string_view::status_const(crash_type),
            ));
        }
    }
    let resolved_crash_type =
        StatusOr_string_view::value_or_i8_array_ref_0(crash_type, c"Sanitizer crash".as_ptr() as *const [i8; 16]);
    rt::known(callback)(resolved_crash_type.data(), resolved_crash_type.size());
}

/// Registers a callback to be invoked with the parsed crash type whenever the
/// sanitizer runtime reports an error summary.
///
/// The `(crash_type_data, crash_type_size)` slice passed to `callback` is
/// non-null and non-empty (`crash_type_size > 0`), points either to a static
/// string literal or into the `error_summary` buffer passed by the sanitizer
/// runtime, and is valid for reads for the duration of the callback invocation
/// (or longer if the input `error_summary` outlives the call).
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
