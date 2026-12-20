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
use crate::lib::absl::base::internal::atomic_hook::AtomicHook_3;
use crate::lib::absl::base::log_severity::log_severity;
use crate::lib::absl::strings::resize_and_overwrite::string_resize_and_overwrite;
use crate::lib::iterator::{__wrap_iter, begin_2, end_2, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorStringAllocator;

// A type that's used to overload the JoinAlgorithm() function (defined below)
// for ranges that do not require additional formatting (e.g., a range of
// strings).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoFormatter {
    pub _empty: u8,
}

pub trait JoinAlgorithm<T, Iterator_>: Sized {
    unsafe fn join_algorithm(
        ret: *mut basic_string<i8>,
        start: Iterator_,
        end: Iterator_,
        sep: basic_string_view<i8, CharTraitsI8>,
        p4: NoFormatter,
    );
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
    ret: *mut basic_string<i8>,
    mut start: __wrap_iter<*const basic_string<i8>>,
    mut end: __wrap_iter<*const basic_string<i8>>,
    sep: basic_string_view<i8, CharTraitsI8>,
    p4: NoFormatter,
) {
    <basic_string<i8>>::construct(ret);
    let _result = rt::guard(ret);
    if !eq_wrap_iter_wrap_iter::<basic_string<i8>>(start, end) {
        // Sums size
        let start_value = start.deref();
        // Use uint64_t to prevent size_t overflow. We assume it is not possible for
        // in memory strings to overflow a uint64_t.
        let mut result_size = <basic_string<i8>>::size(start_value);
        let mut it = start;
        while !eq_wrap_iter_wrap_iter::<basic_string<i8>>(
            *__wrap_iter::<*const basic_string<i8>>::inc(&raw mut it),
            end,
        ) {
            result_size = result_size.wrapping_add(sep.size());
            result_size = result_size.wrapping_add(<basic_string<i8>>::size(it.deref()));
        }
        if result_size > 0 {
            let max_size: usize = usize::MAX;
            if !(result_size <= max_size) {
                rt::object!(
                    basic_string<i8>,
                    death_message = <basic_string<i8>>::construct_with_s(
                        c"Check result_size <= kMaxSize failed: ".as_ptr(),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"size_t overflow".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    <basic_string<i8>>::add_assign(death_message, t.live());
                }
                let absl_raw_log_internal_filename: *const i8 =
                    c"../../third_party/abseil-cpp/absl/strings/internal/str_join_internal.h".as_ptr();
                AtomicHook_3::call(
                    internal_log_function.p(),
                    &mut log_severity::FATAL,
                    &raw const absl_raw_log_internal_filename,
                    &mut 252,
                    death_message,
                );
                rt::trap();
            }
            string_resize_and_overwrite::<*const basic_string<i8>>(
                ret,
                result_size,
                JoinAlgorithmClosure::<*const basic_string<i8>> {
                    start: &raw mut start,
                    end: &raw mut end,
                    start_value,
                    sep,
                },
            );
        }
    }
    core::mem::forget(_result);
}

pub unsafe fn join_algorithm_2(
    ret: *mut basic_string<i8>,
    mut start: __wrap_iter<*mut basic_string<i8>>,
    mut end: __wrap_iter<*mut basic_string<i8>>,
    sep: basic_string_view<i8, CharTraitsI8>,
    p4: NoFormatter,
) {
    <basic_string<i8>>::construct(ret);
    let _result = rt::guard(ret);
    if !eq_wrap_iter::<basic_string<i8>>(start, end) {
        // Sums size
        let start_value = start.deref();
        // Use uint64_t to prevent size_t overflow. We assume it is not possible for
        // in memory strings to overflow a uint64_t.
        let mut result_size = <basic_string<i8>>::size(start_value);
        let mut it = start;
        while !eq_wrap_iter::<basic_string<i8>>(*__wrap_iter::<*mut basic_string<i8>>::inc_2(&raw mut it), end) {
            result_size = result_size.wrapping_add(sep.size());
            result_size = result_size.wrapping_add(<basic_string<i8>>::size(it.deref()));
        }
        if result_size > 0 {
            let max_size: usize = usize::MAX;
            if !(result_size <= max_size) {
                rt::object!(
                    basic_string<i8>,
                    death_message = <basic_string<i8>>::construct_with_s(
                        c"Check result_size <= kMaxSize failed: ".as_ptr(),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"size_t overflow".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    <basic_string<i8>>::add_assign(death_message, t.live());
                }
                let absl_raw_log_internal_filename: *const i8 =
                    c"../../third_party/abseil-cpp/absl/strings/internal/str_join_internal.h".as_ptr();
                AtomicHook_3::call(
                    internal_log_function.p(),
                    &mut log_severity::FATAL,
                    &raw const absl_raw_log_internal_filename,
                    &mut 252,
                    death_message,
                );
                rt::trap();
            }
            string_resize_and_overwrite::<*mut basic_string<i8>>(
                ret,
                result_size,
                JoinAlgorithmClosure::<*mut basic_string<i8>> {
                    start: &raw mut start,
                    end: &raw mut end,
                    start_value,
                    sep,
                },
            );
        }
    }
    core::mem::forget(_result);
}

impl JoinAlgorithm<*const basic_string<i8>, __wrap_iter<*const basic_string<i8>>> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn join_algorithm(
        ret: Self,
        start: __wrap_iter<*const basic_string<i8>>,
        end: __wrap_iter<*const basic_string<i8>>,
        sep: basic_string_view<i8, CharTraitsI8>,
        p4: NoFormatter,
    ) {
        join_algorithm(ret, start, end, sep, p4)
    }
}

impl JoinAlgorithm<*mut basic_string<i8>, __wrap_iter<*mut basic_string<i8>>> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn join_algorithm(
        ret: Self,
        start: __wrap_iter<*mut basic_string<i8>>,
        end: __wrap_iter<*mut basic_string<i8>>,
        sep: basic_string_view<i8, CharTraitsI8>,
        p4: NoFormatter,
    ) {
        join_algorithm_2(ret, start, end, sep, p4)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinAlgorithmClosure<T> {
    pub start: *mut __wrap_iter<T>,
    pub end: *mut __wrap_iter<T>,
    pub start_value: T,
    pub sep: basic_string_view<i8, CharTraitsI8>,
}

impl JoinAlgorithmClosure<*const basic_string<i8>> {
    #[inline]
    pub unsafe fn call(this: *const Self, mut result_buf: *mut i8, result_buf_size: usize) -> usize {
        // Joins strings
        result_buf = c_copy::<*const basic_string<i8>, basic_string<i8>>((*this).start_value, result_buf);
        let mut it = *(*this).start;
        while !{
            let p =
                __wrap_iter::<*const basic_string<i8>>::inc(&raw mut it) as *const __wrap_iter<*const basic_string<i8>>;
            let p_2 = (*this).end as *const __wrap_iter<*const basic_string<i8>>;
            eq_wrap_iter_wrap_iter::<basic_string<i8>>(*p, *p_2)
        } {
            result_buf = c_copy::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                (*this).sep,
                result_buf,
            );
            let value = it.deref();
            result_buf = c_copy::<*const basic_string<i8>, basic_string<i8>>(value, result_buf);
        }
        result_buf_size
    }
}

impl JoinAlgorithmClosure<*mut basic_string<i8>> {
    #[inline]
    pub unsafe fn call(this: *const Self, mut result_buf: *mut i8, result_buf_size: usize) -> usize {
        // Joins strings
        result_buf = c_copy::<*const basic_string<i8>, basic_string<i8>>((*this).start_value, result_buf);
        let mut it = *(*this).start;
        while !{
            let p =
                __wrap_iter::<*mut basic_string<i8>>::inc_2(&raw mut it) as *const __wrap_iter<*mut basic_string<i8>>;
            let p_2 = (*this).end as *const __wrap_iter<*mut basic_string<i8>>;
            eq_wrap_iter::<basic_string<i8>>(*p, *p_2)
        } {
            result_buf = c_copy::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                (*this).sep,
                result_buf,
            );
            let value = it.deref();
            result_buf = c_copy::<*const basic_string<i8>, basic_string<i8>>(value, result_buf);
        }
        result_buf_size
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, result_buf: *mut i8, result_buf_size: usize) -> usize;
}

impl Call for JoinAlgorithmClosure<*const basic_string<i8>> {
    #[inline(always)]
    unsafe fn call(this: *const Self, result_buf: *mut i8, result_buf_size: usize) -> usize {
        JoinAlgorithmClosure::<*const basic_string<i8>>::call(this, result_buf, result_buf_size)
    }
}

impl Call for JoinAlgorithmClosure<*mut basic_string<i8>> {
    #[inline(always)]
    unsafe fn call(this: *const Self, result_buf: *mut i8, result_buf_size: usize) -> usize {
        JoinAlgorithmClosure::<*mut basic_string<i8>>::call(this, result_buf, result_buf_size)
    }
}

pub unsafe fn join_range_ptr<T: Copy>(
    ret: *mut basic_string<i8>,
    first: __wrap_iter<T>,
    last: __wrap_iter<T>,
    separator: basic_string_view<i8, CharTraitsI8>,
) where
    *mut basic_string<i8>: JoinAlgorithm<T, __wrap_iter<T>>,
{
    // No formatter was explicitly given, so a default must be chosen.
    <*mut basic_string<i8> as JoinAlgorithm<T, __wrap_iter<T>>>::join_algorithm(
        ret,
        first,
        last,
        separator,
        rt::zeroed!(NoFormatter),
    );
}

pub unsafe fn join_range(
    ret: *mut basic_string<i8>,
    range: *const VectorStringAllocator,
    separator: basic_string_view<i8, CharTraitsI8>,
) {
    join_range_ptr::<*const basic_string<i8>>(
        ret,
        begin_2::<VectorStringAllocator, __wrap_iter<*const basic_string<i8>>>(range),
        end_2::<VectorStringAllocator, __wrap_iter<*const basic_string<i8>>>(range),
        separator,
    );
}
