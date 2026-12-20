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
use crate::lib::__iterator::access::{__Cr_begin_T_42_ce755, __Cr_end_T_57_eb96f};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::algorithm::container::{
    c_copy_string_i8_ptr_ref, c_copy_string_view_i8_ptr_ref,
};
use crate::lib::third_party::abseil_cpp::absl::base::internal::atomic_hook::base_internal_AtomicHook_fn_ec1d5;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::log_severity;
use crate::lib::third_party::abseil_cpp::absl::strings::resize_and_overwrite::{
    absl_StringResizeAndOverwrite_string_Lambda_string_ref_usize_Lambda_186_4d773,
    absl_StringResizeAndOverwrite_string_Lambda_string_ref_usize_Lambda_186_ea53e,
};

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
/// type, this overload is only invoked when strings::Join() is called with a
/// range of string-like objects (e.g., std::string, absl::string_view), and an
/// explicit Formatter argument was NOT specified.
///
/// The optimization is that the needed space will be reserved in the output
/// string to avoid the need to resize while appending. To do this, the iterator
/// range will be traversed twice: once to calculate the total needed size, and
/// then again to copy the elements and delimiters to the output string.
pub unsafe fn JoinAlgorithm_0c6e(
    ret: *mut basic_string<i8>,
    mut start: __wrap_iter<*const basic_string<i8>>,
    mut end: __wrap_iter<*const basic_string<i8>>,
    sep: basic_string_view<i8, char_traits_i8>,
    p4: NoFormatter,
) {
    <basic_string<i8>>::ctor(ret);
    let _result = rt::guard(ret);
    if !__Cr_op_eq_T_T_1f82b::<basic_string<i8>>(start, end) {
        // Sums size
        let start_value = start.op_deref();
        // Use uint64_t to prevent size_t overflow. We assume it is not possible for
        // in memory strings to overflow a uint64_t.
        let mut result_size = <basic_string<i8>>::__Cr_size_const_a6eef(start_value);
        let mut it = start;
        while !__Cr_op_eq_T_T_1f82b::<basic_string<i8>>(
            *__wrap_iter::<*const basic_string<i8>>::__Cr_op_inc_9f5ff(&raw mut it),
            end,
        ) {
            result_size = result_size.wrapping_add(sep.size());
            result_size = result_size.wrapping_add(<basic_string<i8>>::__Cr_size_const_a6eef(it.op_deref()));
        }
        if result_size > 0 {
            let kMaxSize: usize = usize::MAX;
            if result_size > kMaxSize {
                rt::local!(death_message, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    death_message,
                    c"Check result_size <= kMaxSize failed: ".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                let _death_message = rt::guard(death_message);
                {
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_3.p(), c"size_t overflow".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::op_add_assign_string_ref(death_message, t_3.live());
                }
                let absl_raw_log_internal_filename: *const i8 =
                    c"../../third_party/abseil-cpp/absl/strings/internal/str_join_internal.h".as_ptr();
                base_internal_AtomicHook_fn_ec1d5::call(
                    internal_log_function.p(),
                    &mut log_severity::kFatal,
                    &raw const absl_raw_log_internal_filename,
                    &mut 252,
                    death_message,
                );
                rt::trap();
            }
            absl_StringResizeAndOverwrite_string_Lambda_string_ref_usize_Lambda_186_4d773(
                ret,
                result_size,
                JoinAlgorithm_Lambda::<*const basic_string<i8>> {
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

pub unsafe fn JoinAlgorithm___wrap_iter_string_ptr_void(
    ret: *mut basic_string<i8>,
    mut start: __wrap_iter<*mut basic_string<i8>>,
    mut end: __wrap_iter<*mut basic_string<i8>>,
    sep: basic_string_view<i8, char_traits_i8>,
    p4: NoFormatter,
) {
    <basic_string<i8>>::ctor(ret);
    let _result = rt::guard(ret);
    if !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(start, end) {
        // Sums size
        let start_value = start.op_deref();
        // Use uint64_t to prevent size_t overflow. We assume it is not possible for
        // in memory strings to overflow a uint64_t.
        let mut result_size = <basic_string<i8>>::__Cr_size_const_a6eef(start_value);
        let mut it = start;
        while !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
            *__wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut it),
            end,
        ) {
            result_size = result_size.wrapping_add(sep.size());
            result_size = result_size.wrapping_add(<basic_string<i8>>::__Cr_size_const_a6eef(it.op_deref()));
        }
        if result_size > 0 {
            let kMaxSize: usize = usize::MAX;
            if result_size > kMaxSize {
                rt::local!(death_message, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    death_message,
                    c"Check result_size <= kMaxSize failed: ".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                let _death_message = rt::guard(death_message);
                {
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_3.p(), c"size_t overflow".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::op_add_assign_string_ref(death_message, t_3.live());
                }
                let absl_raw_log_internal_filename: *const i8 =
                    c"../../third_party/abseil-cpp/absl/strings/internal/str_join_internal.h".as_ptr();
                base_internal_AtomicHook_fn_ec1d5::call(
                    internal_log_function.p(),
                    &mut log_severity::kFatal,
                    &raw const absl_raw_log_internal_filename,
                    &mut 252,
                    death_message,
                );
                rt::trap();
            }
            absl_StringResizeAndOverwrite_string_Lambda_string_ref_usize_Lambda_186_ea53e(
                ret,
                result_size,
                JoinAlgorithm_Lambda::<*mut basic_string<i8>> {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinAlgorithm_Lambda<T> {
    pub start: *mut __wrap_iter<T>,
    pub end: *mut __wrap_iter<T>,
    pub start_value: T,
    pub sep: basic_string_view<i8, char_traits_i8>,
}

impl JoinAlgorithm_Lambda<*const basic_string<i8>> {
    #[inline]
    pub unsafe fn strings_internal_call_i8_ptr_usize_const_42b77(
        this: *const Self,
        mut result_buf: *mut i8,
        result_buf_size: usize,
    ) -> usize {
        // Joins strings
        result_buf = c_copy_string_i8_ptr_ref((*this).start_value, result_buf);
        let mut it = *(*this).start;
        while !{
            let p_1 = __wrap_iter::<*const basic_string<i8>>::__Cr_op_inc_9f5ff(&raw mut it)
                as *const __wrap_iter<*const basic_string<i8>>;
            let p_2 = (*this).end as *const __wrap_iter<*const basic_string<i8>>;
            __Cr_op_eq_T_T_1f82b::<basic_string<i8>>(*p_1, *p_2)
        } {
            result_buf = c_copy_string_view_i8_ptr_ref((*this).sep, result_buf);
            let value = it.op_deref();
            result_buf = c_copy_string_i8_ptr_ref(value, result_buf);
        }
        result_buf_size
    }
}

impl JoinAlgorithm_Lambda<*mut basic_string<i8>> {
    #[inline]
    pub unsafe fn strings_internal_call_i8_ptr_usize_const_25090(
        this: *const Self,
        mut result_buf: *mut i8,
        result_buf_size: usize,
    ) -> usize {
        // Joins strings
        result_buf = c_copy_string_i8_ptr_ref((*this).start_value, result_buf);
        let mut it = *(*this).start;
        while !{
            let p_1 = __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut it)
                as *const __wrap_iter<*mut basic_string<i8>>;
            let p_2 = (*this).end as *const __wrap_iter<*mut basic_string<i8>>;
            __Cr_op_eq_T_T_bc68b::<basic_string<i8>>(*p_1, *p_2)
        } {
            result_buf = c_copy_string_view_i8_ptr_ref((*this).sep, result_buf);
            let value = it.op_deref();
            result_buf = c_copy_string_i8_ptr_ref(value, result_buf);
        }
        result_buf_size
    }
}

pub unsafe fn JoinRange___wrap_iter_const_string_ptr(
    ret: *mut basic_string<i8>,
    first: __wrap_iter<*const basic_string<i8>>,
    last: __wrap_iter<*const basic_string<i8>>,
    separator: basic_string_view<i8, char_traits_i8>,
) {
    // No formatter was explicitly given, so a default must be chosen.
    JoinAlgorithm_0c6e(ret, first, last, separator, rt::zeroed!(NoFormatter));
}

pub unsafe fn JoinRange___wrap_iter_string_ptr(
    ret: *mut basic_string<i8>,
    first: __wrap_iter<*mut basic_string<i8>>,
    last: __wrap_iter<*mut basic_string<i8>>,
    separator: basic_string_view<i8, char_traits_i8>,
) {
    // No formatter was explicitly given, so a default must be chosen.
    JoinAlgorithm___wrap_iter_string_ptr_void(ret, first, last, separator, rt::zeroed!(NoFormatter));
}

pub unsafe fn JoinRange_vector_string(
    ret: *mut basic_string<i8>,
    range: *const vector_string,
    separator: basic_string_view<i8, char_traits_i8>,
) {
    JoinRange___wrap_iter_const_string_ptr(
        ret,
        __Cr_begin_T_42_ce755::<basic_string<i8>>(range),
        __Cr_end_T_57_eb96f::<basic_string<i8>>(range),
        separator,
    );
}
