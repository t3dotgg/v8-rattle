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
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_RELAXED};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::invalid_argument_error;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use rt::{Place as _, Ptr, Text as _};

pub static SANITIZER_ERROR_SUMMARY_CALLBACK: rt::Global<AtomicPtr<Option<unsafe fn(*const i8, usize)>>> =
    rt::Global::zeroed();

pub unsafe fn maybe_extract_tsan_crash_type(
    sanitizer_name: string_view,
    error_summary: string_view,
) -> optional_3<string_view> {
    if !eq(sanitizer_name, string_view::of(c"ThreadSanitizer")) {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    if starts_with(error_summary, string_view::of(c"data race"))
        || starts_with(error_summary, string_view::of(c"race on"))
        || starts_with(error_summary, string_view::of(c"Swift access race"))
    {
        return optional_3::from_value_i8::<10>(Ptr::new(rt::literal(b"data-race\0")));
    }
    if starts_with(error_summary, string_view::of(c"destroy of a locked mutex")) {
        return optional_3::from_value_i8::<21>(Ptr::new(rt::literal(b"destroy-locked-mutex\0")));
    }
    if starts_with(error_summary, string_view::of(c"double lock of a mutex")) {
        return optional_3::from_value_i8::<21>(Ptr::new(rt::literal(b"double-lock-of-mutex\0")));
    }
    if starts_with(error_summary, string_view::of(c"lock-order-inversion")) {
        return optional_3::from_value_i8::<21>(Ptr::new(rt::literal(b"lock-order-inversion\0")));
    }
    if starts_with(error_summary, string_view::of(c"mutex held in the wrong context")) {
        return optional_3::from_value_i8::<28>(Ptr::new(rt::literal(b"mutex-held-in-wrong-context\0")));
    }
    if starts_with(error_summary, string_view::of(c"read lock of a write locked mutex")) {
        return optional_3::from_value_i8::<32>(Ptr::new(rt::literal(b"read-lock-of-write-locked-mutex\0")));
    }
    if starts_with(error_summary, string_view::of(c"read unlock of a write locked mutex")) {
        return optional_3::from_value_i8::<34>(Ptr::new(rt::literal(b"read-unlock-of-write-locked-mutex\0")));
    }
    if starts_with(error_summary, string_view::of(c"signal handler spoils errno")) {
        return optional_3::from_value_i8::<28>(Ptr::new(rt::literal(b"signal-handler-spoils-errno\0")));
    }
    if starts_with(error_summary, string_view::of(c"signal-unsafe call")) {
        return optional_3::from_value_i8::<38>(Ptr::new(rt::literal(b"signal-unsafe-call-inside-of-a-signal\0")));
    }
    if starts_with(error_summary, string_view::of(c"thread leak")) {
        return optional_3::from_value_i8::<12>(Ptr::new(rt::literal(b"thread-leak\0")));
    }
    if starts_with(error_summary, string_view::of(c"unlock of an unlocked mutex")) {
        return optional_3::from_value_i8::<22>(Ptr::new(rt::literal(b"unlock-unlocked-mutex\0")));
    }
    if starts_with(error_summary, string_view::of(c"use of an invalid mutex")) {
        return optional_3::from_value_i8::<18>(Ptr::new(rt::literal(b"use-invalid-mutex\0")));
    }
    optional_3::from_nullopt_t(NULLOPT)
}

/// Parses the crash type from the sanitizer error summary.
/// The summary is expected to be in the format:
/// "SUMMARY: SomeSanitizer: some-crash-type ..."
///
/// The returned `absl::string_view` points either to a static string literal or
/// into `error_summary`, and remains valid for as long as `error_summary` is
/// valid.
pub unsafe fn parse_crash_type_from_sanitizer_summary(ret: Ptr<StatusOr<string_view>>, mut error_summary: string_view) {
    if !consume_prefix(error_summary.p(), string_view::of(c"SUMMARY: ")) {
        {
            let mut t = AlphaNum::new(c"No `SUMMARY: ` prefix in sanitizer error summary: ".p());
            let mut t_3 = AlphaNum::from_string_view(error_summary);
            rt::temp!(t_2, string);
            str_cat(t_2.p().raw(), t.p().raw(), t_3.p().raw());
            rt::object!(
                Status,
                t_4 = invalid_argument_error(
                    t_2.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        86,
                        c"../../third_party/fuzztest/src/fuzztest/internal/sanitizer_interface.cc".p()
                    )
                )
            );
            ret.construct_from_status(t_4);
        }
        return;
    }
    let colon_pos = error_summary.find_str_2(c": ".p(), 0);
    if colon_pos == usize::MAX {
        {
            let mut t = AlphaNum::new(c"No `: ` following the sanitizer name in sanitizer error summary: ".p());
            let mut t_2 = AlphaNum::from_string_view(error_summary);
            rt::temp!(t_3, string);
            str_cat(t_3.p().raw(), t.p().raw(), t_2.p().raw());
            rt::object!(
                Status,
                t_4 = invalid_argument_error(
                    t_3.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        91,
                        c"../../third_party/fuzztest/src/fuzztest/internal/sanitizer_interface.cc".p()
                    )
                )
            );
            ret.construct_from_status(t_4);
        }
        return;
    }
    let sanitizer_name = error_summary.substr_i8(0, colon_pos);
    error_summary.remove_prefix(colon_pos.wrapping_add(2));
    // Explicitly handle summaries like:
    // SUMMARY: AddressSanitizer: 1000 byte(s) leaked in 1000 allocation(s).
    if error_summary.find_str_2(c"byte(s) leaked".p(), 0) != usize::MAX {
        ret.construct_from_value_i8(Ptr::new(rt::literal(b"memory-leak\0")));
        return;
    }
    let tsan_crash_type = maybe_extract_tsan_crash_type(sanitizer_name, error_summary);
    if tsan_crash_type.base.has_value_2() {
        ret.construct_from_value_string_view(*tsan_crash_type.deref_mut());
        return;
    }
    let space_pos = error_summary.find_i8(b' ' as i8, 0);
    ret.construct_from_value_3(error_summary.substr_i8(0, space_pos));
}

#[unsafe(export_name = "__sanitizer_report_error_summary")]
pub unsafe extern "C" fn __sanitizer_report_error_summary_c(p0: *const i8) {
    __sanitizer_report_error_summary(Ptr::new(p0))
}

pub unsafe fn __sanitizer_report_error_summary(error_summary: Ptr<i8>) {
    let callback = SANITIZER_ERROR_SUMMARY_CALLBACK.p().load(MEMORY_ORDER_RELAXED);
    if callback.is_none() {
        return;
    }
    rt::object!(
        StatusOr<string_view>,
        crash_type = parse_crash_type_from_sanitizer_summary(null_safe_string_view(error_summary))
    );
    if !crash_type.ok() {
        rt::temp!(t, LogMessage);
        construct_with_file_and_error_tag(
            t.p().raw(),
            c"../../third_party/fuzztest/src/fuzztest/internal/sanitizer_interface.cc".as_ptr(),
            123,
        );
        rt::zeroed!(Voidify).and(
            t.live()
                .internal_stream()
                .shl_i8::<41>(Ptr::new(rt::literal(b"Failed to extract sanitizer crash type: \0")))
                .shl_value_3(crash_type.status()),
        );
    }
    let resolved_crash_type = crash_type.value_or(Ptr::new(rt::literal(b"Sanitizer crash\0")));
    rt::known(callback)(resolved_crash_type.data().raw(), resolved_crash_type.size());
}

pub unsafe fn __sanitizer_report_error_summary_plain(p0: *const i8) { __sanitizer_report_error_summary(Ptr::new(p0)) }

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
    rt::store_volatile(hook.p(), Some(__sanitizer_report_error_summary_plain as unsafe fn(*const i8)));
    rt::load_volatile(hook.p());
    SANITIZER_ERROR_SUMMARY_CALLBACK.p().store(callback, MEMORY_ORDER_RELAXED);
}
