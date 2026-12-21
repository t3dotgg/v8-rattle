// Copyright 2022 The Centipede Authors.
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
// From third_party/fuzztest/src/common/logging.h

use rt::{Place as _, Ptr, Text as _};

// NOTE: these macros are for internal use within the FuzzTest codebase.
macro_rules! fuzztest_check {
    ($cond:expr, $text:literal, $n:literal, $text_2:literal) => {
        if !$cond {
            rt::temp!(t, crate::lib::absl::log::internal::log_message::LogMessageFatal);
            crate::imports::construct_with_file_and_failure_msg(t.p().raw(), $text.as_ptr(), $n, $text_2.as_ptr());
            rt::zeroed!(crate::lib::absl::log::internal::voidify::Voidify).and(t.live().internal_stream());
        }
    };
}
pub(crate) use fuzztest_check;

macro_rules! fuzztest_check_ge {
    ($a:expr, $b:expr, $text:literal, $n:literal) => {
        loop {
            let absl_log_internal_check_op_result =
                crate::lib::absl::log::internal::check_op::check_ge_impl(Ptr::to(&mut $a), Ptr::to(&mut $b), $text.p());
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            rt::temp!(t, crate::lib::absl::log::internal::log_message::LogMessageFatal);
            crate::imports::construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                $n,
                absl_log_internal_check_op_result.raw(),
            );
            rt::zeroed!(crate::lib::absl::log::internal::voidify::Voidify).and(t.live().internal_stream());
        }
    };
}
pub(crate) use fuzztest_check_ge;

macro_rules! fuzztest_check_ok {
    ($this:expr, $text:literal, $n:literal) => {
        let mut absl_log_internal_check_ok_goo = crate::lib::utility::pair::<
            Ptr<crate::third_party::abseil_cpp::absl::status::status::Status>,
            Ptr<i8>,
        >::new_check_pair_construction();
        while {
            rt::object!(crate::third_party::abseil_cpp::absl::status::status::Status, t = $this.close());
            absl_log_internal_check_ok_goo.first = crate::lib::absl::log::internal::check_op::as_status(t);
            absl_log_internal_check_ok_goo.second = if absl_log_internal_check_ok_goo.first.ok() {
                Ptr::new(rt::EMPTY.as_ptr())
            } else {
                crate::third_party::abseil_cpp::absl::status::internal::status_internal::make_check_fail_string(
                    absl_log_internal_check_ok_goo.first,
                    $text.p(),
                )
            };
            !absl_log_internal_check_ok_goo.first.ok()
        } {
            rt::temp!(t, crate::lib::absl::log::internal::log_message::LogMessageFatal);
            crate::imports::construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                $n,
                absl_log_internal_check_ok_goo.second.raw(),
            );
            rt::zeroed!(crate::lib::absl::log::internal::voidify::Voidify).and(t.live().internal_stream());
        }
    };
}
pub(crate) use fuzztest_check_ok;

macro_rules! fuzztest_pcheck {
    ($cond:expr, $n:literal, $text:literal) => {
        if !$cond {
            rt::temp!(t, crate::lib::absl::log::internal::log_message::LogMessageFatal);
            crate::imports::construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                $n,
                $text.as_ptr(),
            );
            rt::zeroed!(crate::lib::absl::log::internal::voidify::Voidify)
                .and(Ptr::new(crate::imports::with_perror(t.live().internal_stream().raw())));
        }
    };
}
pub(crate) use fuzztest_pcheck;
