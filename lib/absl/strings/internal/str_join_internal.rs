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
use crate::lib::absl::base::internal::atomic_hook::AtomicHook;
use crate::lib::absl::base::log_severity::{LogSeverity, log_severity};
use crate::lib::absl::strings::resize_and_overwrite::string_resize_and_overwrite;
use crate::lib::iterator::{__wrap_iter, begin_2, end_2, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;

// A type that's used to overload the JoinAlgorithm() function (defined below)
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
/// This is an overload of the previous JoinAlgorithm() function. Here the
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
    ret: *mut string,
    start: __wrap_iter<*const string>,
    mut end: __wrap_iter<*const string>,
    sep: string_view,
    p4: NoFormatter,
) {
    *ret = string::new();
    let _result = rt::guard(ret);
    if !eq_wrap_iter_wrap_iter::<string>(start, end) {
        // Sums size
        let start_value = start.deref();
        // Use uint64_t to prevent size_t overflow. We assume it is not possible for
        // in memory strings to overflow a uint64_t.
        let mut result_size = string::size(start_value);
        let mut it = start;
        while !eq_wrap_iter_wrap_iter::<string>(*__wrap_iter::<*const string>::inc(&raw mut it), end) {
            result_size = result_size.wrapping_add(sep.size());
            result_size = result_size.wrapping_add(string::size(it.deref()));
        }
        if result_size > 0 {
            let max_size: usize = usize::MAX;
            if !(result_size <= max_size) {
                rt::scoped!(
                    string,
                    death_message =
                        string::with_s(c"Check result_size <= kMaxSize failed: ".as_ptr(), rt::zeroed!(allocator<i8>))
                );
                string::add_assign(
                    &raw mut death_message,
                    &rt::scoped(string::with_s(c"size_t overflow".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                );
                let absl_raw_log_internal_filename: *const i8 =
                    c"../../third_party/abseil-cpp/absl/strings/internal/str_join_internal.h".as_ptr();
                AtomicHook::<Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>>::call(
                    internal_log_function.p(),
                    &mut log_severity::FATAL,
                    &raw const absl_raw_log_internal_filename,
                    &mut 252,
                    &raw mut death_message,
                );
                rt::trap();
            }
            string_resize_and_overwrite(ret, result_size, {
                let start = &raw const start;
                let end = &raw mut end;
                move |mut result_buf: *mut i8, result_buf_size: usize| -> usize {
                    // Joins strings
                    result_buf = c_copy::<*const string, string>(start_value, result_buf);
                    let mut it = *start;
                    while !{
                        let p = __wrap_iter::<*const string>::inc(&raw mut it) as *const __wrap_iter<*const string>;
                        let p_2 = end as *const __wrap_iter<*const string>;
                        eq_wrap_iter_wrap_iter::<string>(*p, *p_2)
                    } {
                        result_buf = c_copy::<string_view, string_view>(sep, result_buf);
                        let value = it.deref();
                        result_buf = c_copy::<*const string, string>(value, result_buf);
                    }
                    result_buf_size
                }
            });
        }
    }
    core::mem::forget(_result);
}

pub unsafe fn join_algorithm_2(
    ret: *mut string,
    start: __wrap_iter<*mut string>,
    mut end: __wrap_iter<*mut string>,
    sep: string_view,
    p4: NoFormatter,
) {
    *ret = string::new();
    let _result = rt::guard(ret);
    if !eq_wrap_iter::<string>(start, end) {
        // Sums size
        let start_value = start.deref();
        // Use uint64_t to prevent size_t overflow. We assume it is not possible for
        // in memory strings to overflow a uint64_t.
        let mut result_size = string::size(start_value);
        let mut it = start;
        while !eq_wrap_iter::<string>(*__wrap_iter::<*mut string>::inc(&raw mut it), end) {
            result_size = result_size.wrapping_add(sep.size());
            result_size = result_size.wrapping_add(string::size(it.deref()));
        }
        if result_size > 0 {
            let max_size: usize = usize::MAX;
            if !(result_size <= max_size) {
                rt::scoped!(
                    string,
                    death_message =
                        string::with_s(c"Check result_size <= kMaxSize failed: ".as_ptr(), rt::zeroed!(allocator<i8>))
                );
                string::add_assign(
                    &raw mut death_message,
                    &rt::scoped(string::with_s(c"size_t overflow".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                );
                let absl_raw_log_internal_filename: *const i8 =
                    c"../../third_party/abseil-cpp/absl/strings/internal/str_join_internal.h".as_ptr();
                AtomicHook::<Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>>::call(
                    internal_log_function.p(),
                    &mut log_severity::FATAL,
                    &raw const absl_raw_log_internal_filename,
                    &mut 252,
                    &raw mut death_message,
                );
                rt::trap();
            }
            string_resize_and_overwrite(ret, result_size, {
                let start = &raw const start;
                let end = &raw mut end;
                move |mut result_buf: *mut i8, result_buf_size: usize| -> usize {
                    // Joins strings
                    result_buf = c_copy::<*const string, string>(start_value, result_buf);
                    let mut it = *start;
                    while !{
                        let p = __wrap_iter::<*mut string>::inc(&raw mut it) as *const __wrap_iter<*mut string>;
                        let p_2 = end as *const __wrap_iter<*mut string>;
                        eq_wrap_iter::<string>(*p, *p_2)
                    } {
                        result_buf = c_copy::<string_view, string_view>(sep, result_buf);
                        let value = it.deref();
                        result_buf = c_copy::<*const string, string>(value, result_buf);
                    }
                    result_buf_size
                }
            });
        }
    }
    core::mem::forget(_result);
}

rt::forward!(*mut string as JoinAlgorithm<*const string, __wrap_iter<*const string>>: join_algorithm(ret: Self, start: __wrap_iter<*const string>, end: __wrap_iter<*const string>, sep: string_view, p4: NoFormatter) = join_algorithm);
rt::forward!(*mut string as JoinAlgorithm<*mut string, __wrap_iter<*mut string>>: join_algorithm(ret: Self, start: __wrap_iter<*mut string>, end: __wrap_iter<*mut string>, sep: string_view, p4: NoFormatter) = join_algorithm_2);

pub trait JoinAlgorithm<T, Iterator_>: Sized {
    unsafe fn join_algorithm(ret: *mut string, start: Iterator_, end: Iterator_, sep: string_view, p4: NoFormatter);
}

pub unsafe fn join_range_ptr<T: Copy>(
    ret: *mut string,
    first: __wrap_iter<T>,
    last: __wrap_iter<T>,
    separator: string_view,
) where
    *mut string: JoinAlgorithm<T, __wrap_iter<T>>,
{
    // No formatter was explicitly given, so a default must be chosen.
    <*mut string as JoinAlgorithm<T, __wrap_iter<T>>>::join_algorithm(
        ret,
        first,
        last,
        separator,
        rt::zeroed!(NoFormatter),
    );
}

pub unsafe fn join_range(ret: *mut string, range: *const vector<string, allocator<string>>, separator: string_view) {
    join_range_ptr::<*const string>(
        ret,
        begin_2::<vector<string, allocator<string>>, __wrap_iter<*const string>>(range),
        end_2::<vector<string, allocator<string>>, __wrap_iter<*const string>>(range),
        separator,
    );
}
