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

use crate::imports::{construct_with_file_and_error_tag, str_cat};
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::match_::starts_with;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::strings::string_view::null_safe_string_view;
use crate::lib::absl::strings::strip::consume_prefix;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::atomic::{AtomicBaseFn_5, AtomicPtr, MEMORY_ORDER_RELAXED};
use crate::lib::optional::{NULLOPT, OptionalStorageBaseStringView, OptionalStringView};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::invalid_argument_error;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOrStringView;

pub static SANITIZER_ERROR_SUMMARY_CALLBACK: rt::Global<AtomicPtr<Option<unsafe fn(*const i8, usize)>>> =
    rt::Global::zeroed();

pub unsafe fn maybe_extract_tsan_crash_type(
    sanitizer_name: basic_string_view<i8, CharTraitsI8>,
    error_summary: basic_string_view<i8, CharTraitsI8>,
) -> OptionalStringView {
    if !eq(
        sanitizer_name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"ThreadSanitizer".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
    ) {
        return OptionalStringView::from_nullopt_t(NULLOPT);
    }
    if starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"data race".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) || starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> { __data: c"race on".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) || starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Swift access race".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
    ) {
        return OptionalStringView::from_v_i8::<10>(rt::literal(b"data-race\0"));
    }
    if starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"destroy of a locked mutex".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
    ) {
        return OptionalStringView::from_v_i8::<21>(rt::literal(b"destroy-locked-mutex\0"));
    }
    if starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"double lock of a mutex".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        },
    ) {
        return OptionalStringView::from_v_i8::<21>(rt::literal(b"double-lock-of-mutex\0"));
    }
    if starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"lock-order-inversion".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
    ) {
        return OptionalStringView::from_v_i8::<21>(rt::literal(b"lock-order-inversion\0"));
    }
    if starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutex held in the wrong context".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    ) {
        return OptionalStringView::from_v_i8::<28>(rt::literal(b"mutex-held-in-wrong-context\0"));
    }
    if starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"read lock of a write locked mutex".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    ) {
        return OptionalStringView::from_v_i8::<32>(rt::literal(b"read-lock-of-write-locked-mutex\0"));
    }
    if starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"read unlock of a write locked mutex".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
    ) {
        return OptionalStringView::from_v_i8::<34>(rt::literal(b"read-unlock-of-write-locked-mutex\0"));
    }
    if starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"signal handler spoils errno".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
    ) {
        return OptionalStringView::from_v_i8::<28>(rt::literal(b"signal-handler-spoils-errno\0"));
    }
    if starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"signal-unsafe call".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
    ) {
        return OptionalStringView::from_v_i8::<38>(rt::literal(b"signal-unsafe-call-inside-of-a-signal\0"));
    }
    if starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"thread leak".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        return OptionalStringView::from_v_i8::<12>(rt::literal(b"thread-leak\0"));
    }
    if starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"unlock of an unlocked mutex".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
    ) {
        return OptionalStringView::from_v_i8::<22>(rt::literal(b"unlock-unlocked-mutex\0"));
    }
    if starts_with(
        error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"use of an invalid mutex".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
    ) {
        return OptionalStringView::from_v_i8::<18>(rt::literal(b"use-invalid-mutex\0"));
    }
    OptionalStringView::from_nullopt_t(NULLOPT)
}

/// Parses the crash type from the sanitizer error summary.
/// The summary is expected to be in the format:
/// "SUMMARY: SomeSanitizer: some-crash-type ..."
///
/// The returned `absl::string_view` points either to a static string literal or
/// into `error_summary`, and remains valid for as long as `error_summary` is
/// valid.
pub unsafe fn parse_crash_type_from_sanitizer_summary(
    ret: *mut StatusOrStringView,
    mut error_summary: basic_string_view<i8, CharTraitsI8>,
) {
    if !consume_prefix(
        &raw mut error_summary,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"SUMMARY: ".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            let mut t = rt::room!(AlphaNum);
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, Status);
            invalid_argument_error(
                t_4.p(),
                {
                    str_cat(
                        t_2.p(),
                        {
                            t = AlphaNum::new(c"No `SUMMARY: ` prefix in sanitizer error summary: ".as_ptr());
                            &raw const t
                        },
                        {
                            t_3 = AlphaNum::from_string_view(error_summary);
                            &raw const t_3
                        },
                    );
                    t_2.live()
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    86,
                    c"../../third_party/fuzztest/src/fuzztest/internal/sanitizer_interface.cc".as_ptr(),
                ),
            );
            StatusOrStringView::construct_from_status(ret, t_4.live());
        }
        return;
    }
    let colon_pos = error_summary.find_str_2(c": ".as_ptr(), 0);
    if colon_pos == usize::MAX {
        {
            let mut t = rt::room!(AlphaNum);
            let mut t_2 = rt::room!(AlphaNum);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, Status);
            invalid_argument_error(
                t_4.p(),
                {
                    str_cat(
                        t_3.p(),
                        {
                            t = AlphaNum::new(
                                c"No `: ` following the sanitizer name in sanitizer error summary: ".as_ptr(),
                            );
                            &raw const t
                        },
                        {
                            t_2 = AlphaNum::from_string_view(error_summary);
                            &raw const t_2
                        },
                    );
                    t_3.live()
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    91,
                    c"../../third_party/fuzztest/src/fuzztest/internal/sanitizer_interface.cc".as_ptr(),
                ),
            );
            StatusOrStringView::construct_from_status(ret, t_4.live());
        }
        return;
    }
    let sanitizer_name = error_summary.substr_i8(0, colon_pos);
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut error_summary, colon_pos.wrapping_add(2));
    // Explicitly handle summaries like:
    // SUMMARY: AddressSanitizer: 1000 byte(s) leaked in 1000 allocation(s).
    if error_summary.find_str_2(c"byte(s) leaked".as_ptr(), 0) != usize::MAX {
        StatusOrStringView::construct_from_u_3::<*const [i8; 12], *const [i8; 12]>(ret, rt::literal(b"memory-leak\0"));
        return;
    }
    let mut tsan_crash_type = maybe_extract_tsan_crash_type(sanitizer_name, error_summary);
    if OptionalStorageBaseStringView::has_value_3(&raw const tsan_crash_type.base.base.base.base.base) {
        StatusOrStringView::construct_from_u_2(ret, *OptionalStringView::deref_mut_2(&raw mut tsan_crash_type));
        return;
    }
    let space_pos = error_summary.find_i8(b' ' as i8, 0);
    StatusOrStringView::construct_from_u_2(ret, error_summary.substr_i8(0, space_pos));
}

#[unsafe(export_name = "__sanitizer_report_error_summary")]
pub unsafe extern "C" fn __sanitizer_report_error_summary_c(p0: *const i8) { __sanitizer_report_error_summary(p0) }

pub unsafe fn __sanitizer_report_error_summary(error_summary: *const i8) {
    let callback =
        AtomicBaseFn_5::load(SANITIZER_ERROR_SUMMARY_CALLBACK.p() as *const AtomicBaseFn_5, MEMORY_ORDER_RELAXED);
    if callback.is_none() {
        return;
    }
    rt::object!(
        StatusOrStringView,
        crash_type = parse_crash_type_from_sanitizer_summary(null_safe_string_view(error_summary))
    );
    {
        rt::temp!(t, LogMessage);
        if !StatusOrStringView::ok(crash_type) {
            construct_with_file_and_error_tag(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/sanitizer_interface.cc".as_ptr(),
                123,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_v_2::<*const Status>(
                LogMessage::shl_i8::<41>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"Failed to extract sanitizer crash type: \0"),
                ),
                StatusOrStringView::status(crash_type),
            ));
        }
    }
    let resolved_crash_type = StatusOrStringView::value_or(crash_type, rt::literal(b"Sanitizer crash\0"));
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
pub unsafe fn fuzz_test_set_sanitizer_error_summary_callback(callback: Option<unsafe fn(*const i8, usize)>) {
    // Ensure the sanitizer error summary hook is retained by the linker (e.g.,
    // under -Wl,--gc-sections) whenever a callback is registered.
    let mut hook: Option<unsafe fn(*const i8)> = None;
    rt::store_volatile(&raw mut hook, Some(__sanitizer_report_error_summary as unsafe fn(*const i8)));
    rt::load_volatile(&raw mut hook);
    AtomicBaseFn_5::store(SANITIZER_ERROR_SUMMARY_CALLBACK.p() as *mut AtomicBaseFn_5, callback, MEMORY_ORDER_RELAXED);
}
