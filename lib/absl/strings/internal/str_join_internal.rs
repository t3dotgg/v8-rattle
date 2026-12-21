//
// Copyright 2017 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/strings/internal/str_join_internal.h

use crate::imports::internal_log_function;
use crate::lib::absl::algorithm::container::c_copy;
use crate::lib::absl::base::log_severity::log_severity;
use crate::lib::absl::strings::resize_and_overwrite::string_resize_and_overwrite;
use crate::lib::iterator::{__wrap_iter, begin_vector, end_vector, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

// A type that's used to overload the join_algorithm() function (defined below)
// for ranges that do not require additional formatting (e.g., a range of
// strings).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoFormatter {
    pub _empty: u8,
}

/// A joining algorithm that's optimized for a forward iterator range of
/// string-like objects that do not need any additional formatting. This is to
/// optimize the common case of joining, say, a std::vector<string> or a
/// std::vector<absl::string_view>.
///
/// This is an overload of the previous join_algorithm() function. Here the
/// Formatter argument is of type NoFormatter. Since NoFormatter is an internal
/// type, this overload is only invoked when strings::join() is called with a
/// range of string-like objects (e.g., std::string, absl::string_view), and an
/// explicit Formatter argument was NOT specified.
///
/// The optimization is that the needed space will be reserved in the output
/// string to avoid the need to resize while appending. To do this, the iterator
/// range will be traversed twice: once to calculate the total needed size, and
/// then again to copy the elements and delimiters to the output string.
pub unsafe fn join_algorithm(
    ret: Ptr<string>,
    start: __wrap_iter<Ptr<string>>,
    mut end: __wrap_iter<Ptr<string>>,
    sep: string_view,
    p4: NoFormatter,
) {
    *ret.m() = string::new();
    let _result = rt::guard(ret);
    if !eq_wrap_iter(start, end) {
        // Sums size
        let start_value = start.deref();
        // Use uint64_t to prevent size_t overflow. We assume it is not possible for
        // in memory strings to overflow a uint64_t.
        let mut result_size = start_value.size();
        let it = start;
        while !eq_wrap_iter(*it.inc(), end) {
            result_size = result_size.wrapping_add(sep.size());
            result_size = result_size.wrapping_add(it.deref().size());
        }
        if result_size > 0 {
            let max_size: usize = usize::MAX;
            if !(result_size <= max_size) {
                rt::scoped!(
                    string,
                    death_message =
                        string::with_value(c"Check result_size <= kMaxSize failed: ".p(), rt::zeroed!(allocator<i8>))
                );
                death_message.add_assign(Ptr::to(
                    &mut rt::scoped(string::with_value(c"size_t overflow".p(), rt::zeroed!(allocator<i8>))).0,
                ));
                let absl_raw_log_internal_filename =
                    c"../../third_party/abseil-cpp/absl/strings/internal/str_join_internal.h".p();
                internal_log_function.p().call(
                    Ptr::to(&mut log_severity::FATAL),
                    absl_raw_log_internal_filename.p(),
                    Ptr::to(&mut 252),
                    death_message.p(),
                );
                rt::trap();
            }
            string_resize_and_overwrite(ret, result_size, {
                let start = start.p();
                let end = end.p();
                move |mut result_buf: Ptr<i8>, result_buf_size: usize| -> usize {
                    // Joins strings
                    result_buf = c_copy::<string, _>(start_value, result_buf);
                    let it = *start;
                    while !{
                        let p = it.inc();
                        let p_2 = end;
                        eq_wrap_iter(*p, *p_2)
                    } {
                        result_buf = c_copy(sep, result_buf);
                        let value = it.deref();
                        result_buf = c_copy::<string, _>(value, result_buf);
                    }
                    result_buf_size
                }
            });
        }
    }
    core::mem::forget(_result);
}

pub unsafe fn join_range_ptr(
    ret: Ptr<string>,
    first: __wrap_iter<Ptr<string>>,
    last: __wrap_iter<Ptr<string>>,
    separator: string_view,
) {
    // No formatter was explicitly given, so a default must be chosen.
    join_algorithm(ret, first, last, separator, rt::zeroed!(NoFormatter));
}

pub unsafe fn join_range(ret: Ptr<string>, range: Ptr<vector<string, allocator<string>>>, separator: string_view) {
    join_range_ptr(ret, begin_vector(range), end_vector(range), separator);
}
