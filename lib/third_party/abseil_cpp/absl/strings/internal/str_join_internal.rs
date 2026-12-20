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
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::algorithm::container::{
    c_copy_string_i8_ptr_ref, c_copy_string_view_i8_ptr_ref,
};
use crate::lib::third_party::abseil_cpp::absl::base::internal::atomic_hook::base_internal_AtomicHook_fn_ec1d5;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::log_severity;
use crate::lib::third_party::abseil_cpp::absl::strings::resize_and_overwrite::{
    absl_StringResizeAndOverwrite_string_Lambda_string_ref_usize_Lambda_186_4d773,
    absl_StringResizeAndOverwrite_string_Lambda_string_ref_usize_Lambda_186_ea53e,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    op_eq___wrap_iter_const_string_ptr_ref, op_eq___wrap_iter_string_ptr_ref,
};
use crate::test_::shared::copies::lib::__iterator::access::{begin_vector_string, end_vector_string};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoFormatter {
    pub _empty: u8,
}

// A joining algorithm that's optimized for a forward iterator range of
// string-like objects that do not need any additional formatting. This is to
// optimize the common case of joining, say, a std::vector<string> or a
// std::vector<absl::string_view>.
//
// This is an overload of the previous JoinAlgorithm() function. Here the
// Formatter argument is of type NoFormatter. Since NoFormatter is an internal
// type, this overload is only invoked when strings::Join() is called with a
// range of string-like objects (e.g., std::string, absl::string_view), and an
// explicit Formatter argument was NOT specified.
//
// The optimization is that the needed space will be reserved in the output
// string to avoid the need to resize while appending. To do this, the iterator
// range will be traversed twice: once to calculate the total needed size, and
// then again to copy the elements and delimiters to the output string.
pub unsafe fn JoinAlgorithm_0c6e(
    ret: *mut string,
    mut start: __wrap_iter_const_string_ptr,
    mut end: __wrap_iter_const_string_ptr,
    sep: string_view,
    p4: NoFormatter,
) {
    string::ctor(ret);
    let _result = rt::guard(ret);
    if !op_eq___wrap_iter_const_string_ptr_ref(start, end) {
        // Sums size
        let start_value: *const string = start.__Cr_op_deref_const_9c544();
        // Use uint64_t to prevent size_t overflow. We assume it is not possible for
        // in memory strings to overflow a uint64_t.
        let mut result_size = string::size(start_value);
        let mut it = start;
        while !{
            let p_1 = __wrap_iter_const_string_ptr::op_inc(&raw mut it) as *const __wrap_iter_const_string_ptr;
            op_eq___wrap_iter_const_string_ptr_ref(*p_1, end)
        } {
            result_size = result_size.wrapping_add(sep.__Cr_size_const_ed89c());
            result_size = result_size.wrapping_add(string::size(it.__Cr_op_deref_const_9c544()));
        }
        if result_size > 0 {
            let kMaxSize: usize = usize::MAX;
            if result_size > kMaxSize {
                let mut death_message = rt::room!(string);
                string::ctor_0(
                    &raw mut death_message,
                    c"Check result_size <= kMaxSize failed: ".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                let _death_message = rt::guard(&raw mut death_message);
                {
                    rt::temp!(t_3, string);
                    string::ctor_0(t_3.p(), c"size_t overflow".as_ptr(), rt::zeroed!(allocator_i8));
                    string::op_add_assign_string_ref(&raw mut death_message, t_3.live())
                };
                let absl_raw_log_internal_filename: *const i8 =
                    c"../../third_party/abseil-cpp/absl/strings/internal/str_join_internal.h".as_ptr();
                base_internal_AtomicHook_fn_ec1d5::call_LogSeverity_b945(
                    internal_log_function.p(),
                    &mut log_severity::kFatal,
                    &raw const absl_raw_log_internal_filename,
                    &mut 252,
                    &raw mut death_message,
                );
                rt::trap();
            }
            absl_StringResizeAndOverwrite_string_Lambda_string_ref_usize_Lambda_186_4d773(
                ret,
                result_size,
                JoinAlgorithm_0c6e_Lambda { start: &raw mut start, end: &raw mut end, start_value, sep },
            );
        }
    }
    _result.forget();
}

pub unsafe fn JoinAlgorithm___wrap_iter_string_ptr_void(
    ret: *mut string,
    mut start: __wrap_iter_string_ptr,
    mut end: __wrap_iter_string_ptr,
    sep: string_view,
    p4: NoFormatter,
) {
    string::ctor(ret);
    let _result = rt::guard(ret);
    if !op_eq___wrap_iter_string_ptr_ref(start, end) {
        // Sums size
        let start_value: *mut string = start.__Cr_op_deref_const_52dff();
        // Use uint64_t to prevent size_t overflow. We assume it is not possible for
        // in memory strings to overflow a uint64_t.
        let mut result_size = string::size(start_value);
        let mut it = start;
        while !{
            let p_1 = __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut it) as *const __wrap_iter_string_ptr;
            op_eq___wrap_iter_string_ptr_ref(*p_1, end)
        } {
            result_size = result_size.wrapping_add(sep.__Cr_size_const_ed89c());
            result_size = result_size.wrapping_add(string::size(it.__Cr_op_deref_const_52dff()));
        }
        if result_size > 0 {
            let kMaxSize: usize = usize::MAX;
            if result_size > kMaxSize {
                let mut death_message = rt::room!(string);
                string::ctor_0(
                    &raw mut death_message,
                    c"Check result_size <= kMaxSize failed: ".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                let _death_message = rt::guard(&raw mut death_message);
                {
                    rt::temp!(t_3, string);
                    string::ctor_0(t_3.p(), c"size_t overflow".as_ptr(), rt::zeroed!(allocator_i8));
                    string::op_add_assign_string_ref(&raw mut death_message, t_3.live())
                };
                let absl_raw_log_internal_filename: *const i8 =
                    c"../../third_party/abseil-cpp/absl/strings/internal/str_join_internal.h".as_ptr();
                base_internal_AtomicHook_fn_ec1d5::call_LogSeverity_b945(
                    internal_log_function.p(),
                    &mut log_severity::kFatal,
                    &raw const absl_raw_log_internal_filename,
                    &mut 252,
                    &raw mut death_message,
                );
                rt::trap();
            }
            absl_StringResizeAndOverwrite_string_Lambda_string_ref_usize_Lambda_186_ea53e(
                ret,
                result_size,
                JoinAlgorithm___wrap_iter_string_ptr_void_Lambda {
                    start: &raw mut start,
                    end: &raw mut end,
                    start_value,
                    sep,
                },
            );
        }
    }
    _result.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinAlgorithm_0c6e_Lambda {
    pub start: *mut __wrap_iter_const_string_ptr,
    pub end: *mut __wrap_iter_const_string_ptr,
    pub start_value: *const string,
    pub sep: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinAlgorithm___wrap_iter_string_ptr_void_Lambda {
    pub start: *mut __wrap_iter_string_ptr,
    pub end: *mut __wrap_iter_string_ptr,
    pub start_value: *mut string,
    pub sep: string_view,
}

impl JoinAlgorithm_0c6e_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut result_buf: *mut i8, result_buf_size: usize) -> usize {
        // Joins strings
        result_buf = c_copy_string_i8_ptr_ref((*this).start_value, &raw mut result_buf);
        let mut it = *(*this).start;
        while !{
            let p_1 = __wrap_iter_const_string_ptr::op_inc(&raw mut it) as *const __wrap_iter_const_string_ptr;
            let p_2 = (*this).end as *const __wrap_iter_const_string_ptr;
            op_eq___wrap_iter_const_string_ptr_ref(*p_1, *p_2)
        } {
            result_buf = c_copy_string_view_i8_ptr_ref((*this).sep, result_buf);
            let value: *const string = it.__Cr_op_deref_const_9c544();
            result_buf = c_copy_string_i8_ptr_ref(value, &raw mut result_buf);
        }
        result_buf_size
    }
}

impl JoinAlgorithm___wrap_iter_string_ptr_void_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut result_buf: *mut i8, result_buf_size: usize) -> usize {
        // Joins strings
        result_buf = c_copy_string_i8_ptr_ref((*this).start_value, &raw mut result_buf);
        let mut it = *(*this).start;
        while !{
            let p_1 = __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut it) as *const __wrap_iter_string_ptr;
            let p_2 = (*this).end as *const __wrap_iter_string_ptr;
            op_eq___wrap_iter_string_ptr_ref(*p_1, *p_2)
        } {
            result_buf = c_copy_string_view_i8_ptr_ref((*this).sep, result_buf);
            let value: *mut string = it.__Cr_op_deref_const_52dff();
            result_buf = c_copy_string_i8_ptr_ref(value, &raw mut result_buf);
        }
        result_buf_size
    }
}

pub unsafe fn JoinRange___wrap_iter_const_string_ptr(
    ret: *mut string,
    first: __wrap_iter_const_string_ptr,
    last: __wrap_iter_const_string_ptr,
    separator: string_view,
) {
    // No formatter was explicitly given, so a default must be chosen.
    JoinAlgorithm_0c6e(ret, first, last, separator, rt::zeroed!(NoFormatter));
}

pub unsafe fn JoinRange___wrap_iter_string_ptr(
    ret: *mut string,
    first: __wrap_iter_string_ptr,
    last: __wrap_iter_string_ptr,
    separator: string_view,
) {
    // No formatter was explicitly given, so a default must be chosen.
    JoinAlgorithm___wrap_iter_string_ptr_void(ret, first, last, separator, rt::zeroed!(NoFormatter));
}

pub unsafe fn JoinRange_vector_string(ret: *mut string, range: *const vector_string, separator: string_view) {
    JoinRange___wrap_iter_const_string_ptr(ret, begin_vector_string(range), end_vector_string(range), separator);
}
