// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/buffer.h, third_party/libc++/src/include/__format/format_arg.h, third_party/libc++/src/include/__format/format_arg_store.h, third_party/libc++/src/include/__format/format_args.h, third_party/libc++/src/include/__format/format_context.h, third_party/libc++/src/include/__format/format_functions.h, third_party/libc++/src/include/__format/format_parse_context.h, third_party/libc++/src/include/__format/format_string.h, third_party/libc++/src/include/__format/formatter_bool.h, third_party/libc++/src/include/__format/formatter_bool_impl.h, third_party/libc++/src/include/__format/formatter_char.h, third_party/libc++/src/include/__format/formatter_floating_point.h, third_party/libc++/src/include/__format/formatter_integer.h, third_party/libc++/src/include/__format/formatter_integral.h, third_party/libc++/src/include/__format/formatter_output.h, third_party/libc++/src/include/__format/formatter_pointer.h, third_party/libc++/src/include/__format/formatter_string.h, third_party/libc++/src/include/__format/parser_std_format_spec.h, third_party/libc++/src/include/__format/parser_std_format_spec_data.h, third_party/libc++/src/include/__format/unicode.h, third_party/libc++/src/include/__format/write_escaped.h

use crate::imports::{
    __libcpp_verbose_abort, construct_12, construct_copy_locale, to_chars, to_chars_f64, to_chars_f64_with_fmt,
    to_chars_f64_with_fmt_and_precision, to_chars_rtf80, to_chars_rtf80_with_fmt,
    to_chars_rtf80_with_fmt_and_precision, to_chars_with_fmt, to_chars_with_fmt_and_precision,
};
use crate::lib::{charconv, type_traits};
use crate::lib::algorithm::{copy_n_str, fill_n, rotate};
use crate::lib::array::array;
use crate::lib::charconv::{__complement_usize, __hex_to_upper, chars_format};
use crate::lib::compare::{CmpUnspecifiedParam, le_2, lt_strong_ordering_2};
use crate::lib::format::{
    BOOL_STRINGS_FALSE, BOOL_STRINGS_TRUE, FIELDS_BOOL, FIELDS_FLOATING_POINT, FIELDS_INTEGRAL, FIELDS_POINTER,
    FIELDS_STRING, FormatterI8, NUMBER_MAX, PACKED_ARG_T_BITS, TraitsF32, TraitsF64, __alignment, __alignment_,
    __arg_t, __arg_t_, __chrono, __code_point, __code_point_view, __column_width_rounding, __column_width_rounding_,
    __consume_result, __create_type_mask, __estimated_width, __extended_grapheme_cluster_break, __fields,
    __float_buffer, __format_buffer, __format_integer, __format_locale_specific_form, __get_packed_type, __is_ascii,
    __max_output_size, __packed_format_arg_store, __padding_size, __padding_size_result,
    __process_display_type_pointer, __process_display_type_string, __sign, __sign_, __std, __throw_format_error,
    __throw_invalid_option_format_error, __throw_invalid_type_format_error, __type, __type_,
    __use_packed_format_arg_store, __write_with_size,
};
use crate::lib::functional::{invoke, invoke_3, invoke_4};
use crate::lib::iterator::{
    __wrap_iter, back_insert_iterator, begin_const, cmp, cmp_ptr, eq_reverse_iterator, eq_wrap_iter_wrap_iter,
    reverse_iterator, sub_wrap_iter, sub_wrap_iter_ptr_ptr,
};
use crate::lib::locale_dir::{locale, numpunct};
use crate::lib::math::{isfinite, isfinite_f64, isfinite_rtf80, isnan, isnan_f64, isnan_rtf80};
use crate::lib::memory::{__allocate_at_least_mut_allocator_2, allocator, to_address};
use crate::lib::optional::{
    NULLOPT, OptionalLocale, OptionalStringBasicString, __optional_destruct_base, __optional_storage_base,
};
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::type_traits::__to_unsigned_like_i32;
use crate::lib::utility::__libcpp_unreachable;
use crate::lib::variant::monostate;
use crate::src::copies::lib::math::{signbit, signbit_f64};
use crate::test_::shared::copies::lib::{algorithm, math};
use crate::test_::shared::copies::lib::algorithm::{copy_n_i8, transform_wrap_iter};
use crate::test_::shared::copies::lib::bit::countl_one;
use crate::test_::shared::copies::lib::charconv::__complement;
use crate::test_::shared::copies::lib::chrono::__statically_widen;
use crate::test_::shared::copies::lib::functional::{
    invoke_i32, invoke_i64, invoke_monostate, invoke_rtf80, invoke_u32, invoke_u64,
};
use crate::test_::shared::copies::lib::locale_dir::use_facet;
use crate::test_::shared::copies::lib::type_traits::__to_unsigned_like;

/// A "buffer" that handles writing to the proper iterator.
///
/// This helper is used together with the @ref back_insert_iterator to offer
/// type-erasure for the formatting functions. This reduces the number to
/// template instantiations.
///
/// The design is the following:
/// - There is an external object that connects the buffer to the output.
/// - This buffer object:
///   - inherits publicly from this class.
///   - has a static or dynamic buffer.
///   - has a static member function to make space in its buffer write
///     operations. This can be done by increasing the size of the internal
///     buffer or by writing the contents of the buffer to the output iterator.
///
///     This member function is a constructor argument, so its name is not
///     fixed. The code uses the name __prepare_write.
/// - The number of output code units can be limited by a __max_output_size
///   object. This is used in format_to_n This object:
///   - Contains the maximum number of code units to be written.
///   - Contains the number of code units that are requested to be written.
///     This number is returned to the user of format_to_n.
///   - The write functions call the object's __request_write member function.
///     This function:
///     - Updates the number of code units that are requested to be written.
///     - Returns the number of code units that can be written without
///       exceeding the maximum number of code units to be written.
///
/// Documentation for the buffer usage members:
/// - __ptr_
///   The start of the buffer.
/// - __capacity_
///   The number of code units that can be written. This means
///   [__ptr_, __ptr_ + __capacity_) is a valid range to write to.
/// - __size_
///   The number of code units written in the buffer. The next code unit will
///   be written at __ptr_ + __size_. This __size_ may NOT contain the total
///   number of code units written by the __output_buffer. Whether or not it
///   does depends on the sub-class used. Typically the total number of code
///   units written is not interesting. It is interesting for format_to_n which
///   has its own way to track this number.
///
/// Documentation for the modifying buffer operations:
/// The subclasses have a function with the following signature:
///
///   static void __prepare_write(
///     __output_buffer<_CharT>& __buffer, size_t __code_units);
///
/// This function is called when a write function writes more code units than
/// the buffer's available space. When an __max_output_size object is provided
/// the number of code units is the number of code units returned from
/// __max_output_size::__request_write function.
///
/// - The __buffer contains *this. Since the class containing this function
///   inherits from __output_buffer it's safe to cast it to the subclass being
///   used.
/// - The __code_units is the number of code units the caller will write + 1.
///   - This value does not take the available space of the buffer into account.
///   - The push_back function is more efficient when writing before resizing,
///     this means the buffer should always have room for one code unit. Hence
///     the + 1 is the size.
/// - When the function returns there is room for at least one additional code
///   unit. There is no requirement there is room for __code_units code units:
///   - The class has some "bulk" operations. For example, __copy which copies
///     the contents of a basic_string_view to the output. If the sub-class has
///     a fixed size buffer the size of the basic_string_view may be larger
///     than the buffer. In that case it's impossible to honor the requested
///     size.
///   - When the buffer has room for at least one code unit the function may be
///     a no-op.
/// - When the function makes space for more code units it uses one for these
///   functions to signal the change:
///   - __buffer_flushed()
///     - This function is typically used for a fixed sized buffer.
///     - The current contents of [__ptr_, __ptr_ + __size_) have been
///       processed.
///     - __ptr_ remains unchanged.
///     - __capacity_ remains unchanged.
///     - __size_ will be set to 0.
///   - __buffer_moved(_CharT* __ptr, size_t __capacity)
///     - This function is typically used for a dynamic sized buffer. There the
///       location of the buffer changes due to reallocations.
///     - __ptr_ will be set to __ptr. (This value may be the old value of
///       __ptr_).
///     - __capacity_ will be set to __capacity. (This value may be the old
///       value of __capacity_).
///     - __size_ remains unchanged,
///     - The range [__ptr, __ptr + __size_) contains the original data of the
///       range [__ptr_, __ptr_ + __size_).
///
/// The push_back function expects a valid buffer and a capacity of at least 1.
/// This means:
/// - The class is constructed with a valid buffer,
/// - __buffer_moved is called with a valid buffer is used before the first
///   write operation,
/// - no write function is ever called, or
/// - the class is constructed with a __max_output_size object with __max_size 0.
///
/// The latter option allows formatted_size to use the output buffer without
/// ever writing anything to the buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __output_buffer {
    pub __ptr: *mut i8,
    pub __capacity: usize,
    pub __size: usize,
    pub __prepare_write: Option<unsafe fn(*mut __output_buffer, usize)>,
    pub __max_output_size: *mut __max_output_size,
}

impl __output_buffer {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut i8,
        __capacity: usize,
        __function: Option<unsafe fn(*mut Self, usize)>,
        __max_output_size: *mut __max_output_size,
    ) -> Self {
        Self { __ptr, __capacity, __size: 0, __prepare_write: __function, __max_output_size }
    }

    #[inline]
    pub unsafe fn __buffer_moved(this: *mut Self, __ptr: *mut i8, __capacity: usize) {
        (*this).__ptr = __ptr;
        (*this).__capacity = __capacity;
    }

    #[inline]
    pub unsafe fn __make_output_iterator(this: *mut Self) -> back_insert_iterator<Self> {
        back_insert_iterator::<Self>::new(this)
    }

    /// Used in std::back_insert_iterator.
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __c: i8) {
        if !(*this).__max_output_size.is_null() && __max_output_size::__write_request((*this).__max_output_size, 1) == 0
        {
            return;
        }
        *(*this).__ptr.add({
            let v = (*this).__size;
            (*this).__size = v.wrapping_add(1);
            v
        }) = __c;
        // Profiling showed flushing after adding is more efficient than flushing
        // when entering the function.
        if (*this).__size == (*this).__capacity {
            Self::__prepare_write(this, 0);
        }
    }

    /// Copies the input __str to the buffer.
    ///
    /// Since some of the input is generated by std::to_chars, there needs to be a
    /// conversion when _CharT is wchar_t.
    #[inline]
    pub unsafe fn __copy(this: *mut Self, __str: string_view) {
        // When the underlying iterator is a simple iterator the __capacity_ is
        // infinite. For a string or container back_inserter it isn't. This means
        // that adding a large string to the buffer can cause some overhead. In that
        // case a better approach could be:
        // - flush the buffer
        // - container.append(__str.begin(), __str.end());
        // The same holds true for the fill.
        // For transform it might be slightly harder, however the use case for
        // transform is slightly less common; it converts hexadecimal values to
        // upper case. For integral these strings are short.
        // TODO FMT Look at the improvements above.
        let mut n = __str.size();
        if !(*this).__max_output_size.is_null() {
            n = __max_output_size::__write_request((*this).__max_output_size, n);
            if n == 0 {
                return;
            }
        }
        let mut first = __str.data();
        loop {
            Self::__prepare_write(this, n);
            let chunk = n.min(Self::__available(this));
            copy_n_str::<i8>(first, chunk, (*this).__ptr.add((*this).__size));
            (*this).__size = (*this).__size.wrapping_add(chunk);
            first = first.add(chunk);
            n = n.wrapping_sub(chunk);
            if n == 0 {
                break;
            }
        }
    }

    /// A std::transform wrapper.
    ///
    /// Like @ref __copy it may need to do type conversion.
    #[inline]
    pub unsafe fn __transform(
        this: *mut Self,
        mut __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __operation: Option<unsafe fn(i8) -> i8>,
    ) {
        let mut n = sub_wrap_iter_ptr_ptr::<i8>(__last, __first) as usize;
        if !(*this).__max_output_size.is_null() {
            n = __max_output_size::__write_request((*this).__max_output_size, n);
            if n == 0 {
                return;
            }
        }
        loop {
            Self::__prepare_write(this, n);
            let chunk = n.min(Self::__available(this));
            transform_wrap_iter(__first, __first.add(chunk as isize), (*this).__ptr.add((*this).__size), __operation);
            (*this).__size = (*this).__size.wrapping_add(chunk);
            __wrap_iter::<*mut i8>::add_assign(&raw mut __first, chunk as isize);
            n = n.wrapping_sub(chunk);
            if n == 0 {
                break;
            }
        }
    }

    /// A \c fill_n wrapper.
    #[inline]
    pub unsafe fn __fill(this: *mut Self, mut __n: usize, __value: i8) {
        if !(*this).__max_output_size.is_null() {
            __n = __max_output_size::__write_request((*this).__max_output_size, __n);
            if __n == 0 {
                return;
            }
        }
        loop {
            Self::__prepare_write(this, __n);
            let chunk = __n.min(Self::__available(this));
            fill_n::<*mut i8, usize, i8>((*this).__ptr.add((*this).__size), chunk, &raw const __value);
            (*this).__size = (*this).__size.wrapping_add(chunk);
            __n = __n.wrapping_sub(chunk);
            if __n == 0 {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size }

    #[inline]
    pub unsafe fn __available(this: *const Self) -> usize { (*this).__capacity.wrapping_sub((*this).__size) }

    #[inline]
    pub unsafe fn __prepare_write(this: *mut Self, mut __code_units: usize) {
        // Always have space for one additional code unit. This is a precondition of the push_back function.
        __code_units = __code_units.wrapping_add(1);
        if Self::__available(this) < __code_units {
            rt::known((*this).__prepare_write)(this, __code_units.wrapping_add(1));
        }
    }
}

/// A dynamically growing buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocating_buffer {
    pub base: __output_buffer,
    pub __small_buffer: [i8; 256],
    pub __ptr: *mut i8,
}

impl __allocating_buffer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Self::construct_with_max_output_size(this, std::ptr::null_mut::<__max_output_size>());
    }

    #[inline]
    pub unsafe fn construct_with_max_output_size(this: *mut Self, __max_output_size: *mut __max_output_size) {
        *(this as *mut __output_buffer) = __output_buffer::new(
            &raw mut (*this).__small_buffer as *mut i8,
            256,
            Some(Self::__prepare_write_i8),
            __max_output_size,
        );
        (*this).__ptr = &raw mut (*this).__small_buffer as *mut i8;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).__ptr != &raw mut (*this).__small_buffer as *mut i8 {
            allocator::<i8>::deallocate(
                &mut rt::zeroed!(allocator<i8>),
                (*this).__ptr,
                __output_buffer::__capacity(this as *const __output_buffer),
            );
        }
    }

    #[inline]
    pub unsafe fn __view(this: *mut Self) -> string_view {
        string_view::with_s((*this).__ptr, __output_buffer::__size(this as *const __output_buffer))
    }

    #[inline]
    pub unsafe fn __grow_buffer(this: *mut Self, __capacity: usize) {
        if __capacity < 256 {
            return;
        }
        // _CharT is an implicit lifetime type so can be used without explicit
        // construction or destruction.
        let mut alloc_ = rt::room!(allocator<i8>);
        let result = __allocate_at_least_mut_allocator_2::<i8>(&raw mut alloc_, __capacity);
        copy_n_i8((*this).__ptr, __output_buffer::__size(this as *const __output_buffer), result.ptr);
        if (*this).__ptr != &raw mut (*this).__small_buffer as *mut i8 {
            allocator::<i8>::deallocate(
                &raw mut alloc_,
                (*this).__ptr,
                __output_buffer::__capacity(this as *const __output_buffer),
            );
        }
        (*this).__ptr = result.ptr;
        __output_buffer::__buffer_moved(this as *mut __output_buffer, (*this).__ptr, result.count);
    }

    #[inline]
    pub unsafe fn __prepare_write(this: *mut Self, __size_hint: usize) {
        Self::__grow_buffer(
            this,
            __output_buffer::__capacity(this as *const __output_buffer)
                .wrapping_add(__size_hint)
                .max(rt::f64_to_usize(__output_buffer::__capacity(this as *const __output_buffer) as f64 * 1.6)),
        );
    }

    #[inline]
    pub unsafe fn __prepare_write_i8(__buffer: *mut __output_buffer, __size_hint: usize) {
        Self::__prepare_write(__buffer as *mut Self, __size_hint);
    }
}

impl rt::Destroy for __allocating_buffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocating_buffer) { __allocating_buffer::destroy(this) }
}

/// This function is not user observable, so it can directly use the non-standard
/// types of the "variant". See __arg_t for more details.
pub unsafe fn __visit_format_arg_handle_replacement_field_closure(
    __vis: *mut HandleReplacementFieldClosure,
    mut __arg: basic_format_arg,
) {
    match __arg.__type {
        __arg_t_::NONE => {
            invoke::<HandleReplacementFieldClosure, monostate, monostate>(__vis, monostate { _empty: 0 });
            return;
        }
        __arg_t_::BOOLEAN => {
            invoke::<HandleReplacementFieldClosure, bool, bool>(__vis, *__arg.__value.__boolean());
            return;
        }
        __arg_t_::CHAR_TYPE => {
            invoke::<HandleReplacementFieldClosure, i8, i8>(__vis, *__arg.__value.__char_type());
            return;
        }
        __arg_t_::INT => {
            invoke::<HandleReplacementFieldClosure, i32, i32>(__vis, *__arg.__value.__int());
            return;
        }
        __arg_t_::LONG_LONG => {
            invoke::<HandleReplacementFieldClosure, i64, i64>(__vis, *__arg.__value.__long_long());
            return;
        }
        __arg_t_::I128 => {
            invoke::<HandleReplacementFieldClosure, i128, i128>(__vis, __arg.__value.__i128);
            return;
        }
        __arg_t_::UNSIGNED => {
            invoke::<HandleReplacementFieldClosure, u32, u32>(__vis, *__arg.__value.__unsigned());
            return;
        }
        __arg_t_::UNSIGNED_LONG_LONG => {
            invoke::<HandleReplacementFieldClosure, u64, u64>(__vis, *__arg.__value.__unsigned_long_long());
            return;
        }
        __arg_t_::U128 => {
            invoke::<HandleReplacementFieldClosure, u128, u128>(__vis, *__arg.__value.__u128());
            return;
        }
        __arg_t_::FLOAT => {
            invoke::<HandleReplacementFieldClosure, f32, f32>(__vis, *__arg.__value.__float());
            return;
        }
        __arg_t_::DOUBLE => {
            invoke::<HandleReplacementFieldClosure, f64, f64>(__vis, *__arg.__value.__double());
            return;
        }
        __arg_t_::LONG_DOUBLE => {
            invoke_rtf80(__vis, __arg.__value.__long_double());
            return;
        }
        __arg_t_::CONST_CHAR_TYPE_PTR => {
            invoke::<HandleReplacementFieldClosure, *const i8, *const i8>(
                __vis,
                *__arg.__value.__const_char_type_ptr(),
            );
            return;
        }
        __arg_t_::STRING_VIEW => {
            invoke::<HandleReplacementFieldClosure, string_view, string_view>(__vis, *__arg.__value.__string_view());
            return;
        }
        __arg_t_::PTR => {
            invoke::<HandleReplacementFieldClosure, *const rt::c_void, *const rt::c_void>(
                __vis,
                *__arg.__value.__ptr(),
            );
            return;
        }
        __arg_t_::HANDLE => {
            invoke::<HandleReplacementFieldClosure, basic_format_arg_handle, basic_format_arg_handle>(
                __vis,
                basic_format_arg_handle::new(__arg.__value.__handle()),
            );
            return;
        }
        _ => {}
    }
    __libcpp_unreachable()
}

pub unsafe fn __visit_format_arg_substitute_arg_id_closure(
    __vis: *mut SubstituteArgIdClosure,
    mut __arg: basic_format_arg,
) -> u32 {
    match __arg.__type {
        __arg_t_::NONE => return invoke_monostate(__vis, monostate { _empty: 0 }),
        __arg_t_::BOOLEAN => {
            return invoke_3::<SubstituteArgIdClosure, bool, u32, bool>(__vis, *__arg.__value.__boolean());
        }
        __arg_t_::CHAR_TYPE => {
            return invoke_3::<SubstituteArgIdClosure, i8, u32, i8>(__vis, *__arg.__value.__char_type());
        }
        __arg_t_::INT => return invoke_i32(__vis, *__arg.__value.__int()),
        __arg_t_::LONG_LONG => return invoke_i64(__vis, *__arg.__value.__long_long()),
        __arg_t_::I128 => return invoke_3::<SubstituteArgIdClosure, i128, u32, i128>(__vis, __arg.__value.__i128),
        __arg_t_::UNSIGNED => return invoke_u32(__vis, *__arg.__value.__unsigned()),
        __arg_t_::UNSIGNED_LONG_LONG => return invoke_u64(__vis, *__arg.__value.__unsigned_long_long()),
        __arg_t_::U128 => return invoke_3::<SubstituteArgIdClosure, u128, u32, u128>(__vis, *__arg.__value.__u128()),
        __arg_t_::FLOAT => return invoke_3::<SubstituteArgIdClosure, f32, u32, f32>(__vis, *__arg.__value.__float()),
        __arg_t_::DOUBLE => return invoke_3::<SubstituteArgIdClosure, f64, u32, f64>(__vis, *__arg.__value.__double()),
        __arg_t_::LONG_DOUBLE => {
            return invoke_4::<*mut SubstituteArgIdClosure, *mut rt::f80, u32, SubstituteArgIdClosure, 0>(
                __vis,
                __arg.__value.__long_double(),
            );
        }
        __arg_t_::CONST_CHAR_TYPE_PTR => {
            return invoke_3::<SubstituteArgIdClosure, *const i8, u32, *const i8>(
                __vis,
                *__arg.__value.__const_char_type_ptr(),
            );
        }
        __arg_t_::STRING_VIEW => {
            return invoke_3::<SubstituteArgIdClosure, string_view, u32, string_view>(
                __vis,
                *__arg.__value.__string_view(),
            );
        }
        __arg_t_::PTR => {
            return invoke_3::<SubstituteArgIdClosure, *const rt::c_void, u32, *const rt::c_void>(
                __vis,
                *__arg.__value.__ptr(),
            );
        }
        __arg_t_::HANDLE => {
            return invoke_3::<SubstituteArgIdClosure, basic_format_arg_handle, u32, basic_format_arg_handle>(
                __vis,
                basic_format_arg_handle::new(__arg.__value.__handle()),
            );
        }
        _ => {}
    }
    __libcpp_unreachable()
}

/// Contains the values used in basic_format_arg.
///
/// This is a separate type so it's possible to store the values and types in
/// separate arrays.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __basic_format_arg_value {
    pub __i128: i128,
}

impl __basic_format_arg_value {
    #[inline(always)]
    pub unsafe fn __monostate(&self) -> *mut monostate { &raw const self.__i128 as *mut monostate }

    #[inline(always)]
    pub unsafe fn __boolean(&self) -> *mut bool { &raw const self.__i128 as *mut bool }

    #[inline(always)]
    pub unsafe fn __char_type(&self) -> *mut i8 { &raw const self.__i128 as *mut i8 }

    #[inline(always)]
    pub unsafe fn __int(&self) -> *mut i32 { &raw const self.__i128 as *mut i32 }

    #[inline(always)]
    pub unsafe fn __unsigned(&self) -> *mut u32 { &raw const self.__i128 as *mut u32 }

    #[inline(always)]
    pub unsafe fn __long_long(&self) -> *mut i64 { &raw const self.__i128 as *mut i64 }

    #[inline(always)]
    pub unsafe fn __unsigned_long_long(&self) -> *mut u64 { &raw const self.__i128 as *mut u64 }

    #[inline(always)]
    pub unsafe fn __u128(&self) -> *mut u128 { &raw const self.__i128 as *mut u128 }

    #[inline(always)]
    pub unsafe fn __float(&self) -> *mut f32 { &raw const self.__i128 as *mut f32 }

    #[inline(always)]
    pub unsafe fn __double(&self) -> *mut f64 { &raw const self.__i128 as *mut f64 }

    #[inline(always)]
    pub unsafe fn __long_double(&self) -> *mut rt::f80 { &raw const self.__i128 as *mut rt::f80 }

    #[inline(always)]
    pub unsafe fn __const_char_type_ptr(&self) -> *mut *const i8 { &raw const self.__i128 as *mut *const i8 }

    #[inline(always)]
    pub unsafe fn __string_view(&self) -> *mut string_view { &raw const self.__i128 as *mut string_view }

    #[inline(always)]
    pub unsafe fn __ptr(&self) -> *mut *const rt::c_void { &raw const self.__i128 as *mut *const rt::c_void }

    #[inline(always)]
    pub unsafe fn __handle(&self) -> *mut __basic_format_arg_value_handle {
        &raw const self.__i128 as *mut __basic_format_arg_value_handle
    }
}

/// Contains the implementation for basic_format_arg::handle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __basic_format_arg_value_handle {
    pub __ptr: *const rt::c_void,
    pub __format: Option<unsafe fn(*mut format_parse_context, *mut format_context, *const rt::c_void)>,
}

impl __basic_format_arg_value {
    // These constructors contain the exact storage type used. If adjustments are
    // required, these will be done in __create_format_arg.

    #[inline]
    pub unsafe fn new() -> Self { Self { __i128: 0 } }

    #[inline]
    pub unsafe fn from_string_view(__value: string_view) -> Self {
        let mut this = Self { __i128: 0 };
        *this.__string_view() = __value;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_arg {
    // TODO FMT Implement constrain [format.arg]/4
    // Constraints: The template specialization
    //   typename Context::template formatter_type<T>
    // meets the Formatter requirements ([formatter.requirements]).  The extent
    // to which an implementation determines that the specialization meets the
    // Formatter requirements is unspecified, except that as a minimum the
    // expression
    //   typename Context::template formatter_type<T>()
    //    .format(declval<const T&>(), declval<Context&>())
    // shall be well-formed when treated as an unevaluated operand.
    pub __value: __basic_format_arg_value,
    pub __type: __arg_t,
}

impl basic_format_arg {
    #[inline]
    pub unsafe fn new() -> Self { Self { __value: __basic_format_arg_value::new(), __type: __arg_t_::NONE } }

    #[inline]
    pub unsafe fn with_type(__type: __arg_t, __value: __basic_format_arg_value) -> Self { Self { __value, __type } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_arg_handle {
    pub __handle: *mut __basic_format_arg_value_handle,
}

impl basic_format_arg_handle {
    #[inline]
    pub unsafe fn format(self, __parse_ctx: *mut format_parse_context, __ctx: *mut format_context) {
        rt::known((*self.__handle).__format)(__parse_ctx, __ctx, (*self.__handle).__ptr);
    }

    #[inline]
    pub unsafe fn new(__handle: *mut __basic_format_arg_value_handle) -> Self { Self { __handle } }
}

/// Pseudo constuctor for basic_format_arg
///
/// Modeled after template<class T> explicit basic_format_arg(T& v) noexcept;
/// [format.arg]/4-6
pub unsafe fn __create_format_arg_i8(__value: *const [i8; 1]) -> basic_format_arg {
    let arg = __arg_t_::STRING_VIEW;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    // Using std::size on a character array will add the NUL-terminator to the size.
    // When the _Traits or _Allocator are different an implicit conversion will fail.
    let pbegin = begin_const::<i8, 1>(__value);
    let pzero = CharTraitsI8::find_2(pbegin, 1, 0);
    rt::check!(!pzero.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"format_arg_store.h:204: libc++ Hardening assertion __pzero != nullptr failed: formatting a non-null-terminated array\n".as_ptr()));
    basic_format_arg::with_type(
        arg,
        __basic_format_arg_value::from_string_view(string_view::with_s(pbegin, rt::ptr_diff(pzero, pbegin) as usize)),
    )
}

pub unsafe fn __create_format_arg_string(__value: *mut string) -> basic_format_arg {
    let arg = __arg_t_::STRING_VIEW;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    // Using std::size on a character array will add the NUL-terminator to the size.
    // When the _Traits or _Allocator are different an implicit conversion will fail.
    basic_format_arg::with_type(
        arg,
        __basic_format_arg_value::from_string_view(string_view::with_s(
            string::data_mut(__value),
            string::size(__value),
        )),
    )
}

pub unsafe fn __create_format_arg_string_view(__value: string_view) -> basic_format_arg {
    let arg = __arg_t_::STRING_VIEW;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    // Using std::size on a character array will add the NUL-terminator to the size.
    // When the _Traits or _Allocator are different an implicit conversion will fail.
    basic_format_arg::with_type(
        arg,
        __basic_format_arg_value::from_string_view(string_view::with_s(__value.data(), __value.size())),
    )
}

pub unsafe fn __create_packed_storage(
    __types: *mut usize,
    mut __values: *mut __basic_format_arg_value,
    __args: *const [i8; 1],
) {
    let mut shift: i32 = 0;
    let arg = __create_format_arg_i8(__args);
    if shift != 0 {
        *__types |= (arg.__type as usize).wrapping_shl(shift as u32);
    } else {
        // Assigns the initial value.
        *__types = arg.__type as usize;
    }
    shift = shift.wrapping_add(PACKED_ARG_T_BITS as i32);
    *__values = arg.__value;
    __values = __values.add(1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgStoreI8 {
    pub __storage: __packed_format_arg_store<1>,
}

impl FormatArgStoreI8 {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __args: *const [i8; 1]) {
        (*this).__storage = __packed_format_arg_store::<1>::new();
        __create_packed_storage(
            &raw mut (*this).__storage.__types,
            &raw mut (*this).__storage.__values as *mut __basic_format_arg_value,
            __args,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_args {
    pub __size: usize,
    pub __values: *const __basic_format_arg_value,
    pub __types: usize,
}

impl basic_format_args {
    #[inline(always)]
    pub unsafe fn __args(&self) -> *mut *const basic_format_arg {
        &raw const self.__values as *mut *const basic_format_arg
    }
}

impl basic_format_args {
    #[inline]
    pub unsafe fn from_i8(__store: *const FormatArgStoreI8) -> Self {
        let mut this = Self { __size: 1, __values: std::ptr::null::<__basic_format_arg_value>(), __types: 0 };
        this.__values = &raw const (*__store).__storage.__values as *const __basic_format_arg_value;
        this.__types = (*__store).__storage.__types;
        this
    }

    #[inline]
    pub unsafe fn get(this: *const Self, __id: usize) -> basic_format_arg {
        if __id >= (*this).__size {
            return basic_format_arg::new();
        }
        if __use_packed_format_arg_store((*this).__size) {
            return basic_format_arg::with_type(__get_packed_type((*this).__types, __id), *(*this).__values.add(__id));
        }
        *(*(*this).__args()).add(__id)
    }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size }
}

/// Helper to create a basic_format_context.
///
/// This is needed since the constructor is private.
pub unsafe fn __format_context_create(
    ret: *mut format_context,
    __out_it: back_insert_iterator<__output_buffer>,
    __args: basic_format_args,
    __loc: *mut OptionalLocale,
) {
    format_context::construct(ret, __out_it, __args, __loc);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct format_context {
    pub __out_it: back_insert_iterator<__output_buffer>,
    pub __args: basic_format_args,
    /// The Standard doesn't specify how the locale is stored.
    /// [format.context]/6
    /// std::locale locale();
    ///   Returns: The locale passed to the formatting function if the latter
    ///   takes one, and std::locale() otherwise.
    /// This is done by storing the locale of the constructor in this optional. If
    /// locale() is called and the optional has no value the value will be created.
    /// This allows the implementation to lazily create the locale.
    /// TODO FMT Validate whether lazy creation is the best solution.
    pub __loc: OptionalLocale,
}

impl format_context {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalLocale::destroy_locale(&raw mut (*this).__loc); }

    #[inline]
    pub unsafe fn arg(this: *const Self, __id: usize) -> basic_format_arg {
        basic_format_args::get(&raw const (*this).__args, __id)
    }

    #[inline]
    pub unsafe fn locale(ret: *mut locale, this: *mut Self) {
        if !OptionalLocale::to_bool(&raw const (*this).__loc) {
            {
                rt::temp!(t, locale);
                construct_12(t.p());
                OptionalLocale::assign_v_locale(&raw mut (*this).__loc, t.live());
            }
        }
        construct_copy_locale(ret, OptionalLocale::deref_mut(&raw mut (*this).__loc));
    }

    #[inline]
    pub unsafe fn out(this: *mut Self) -> back_insert_iterator<__output_buffer> { (*this).__out_it }

    #[inline]
    pub unsafe fn advance_to(this: *mut Self, __it: back_insert_iterator<__output_buffer>) { (*this).__out_it = __it; }

    /// Note: the Standard doesn't specify the required constructors.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __out_it: back_insert_iterator<__output_buffer>,
        __args: basic_format_args,
        __loc: *mut OptionalLocale,
    ) {
        (*this).__out_it = __out_it;
        (*this).__args = __args;
        OptionalLocale::construct_move_locale(&raw mut (*this).__loc, __loc);
    }
}

impl rt::Destroy for format_context {
    #[inline(always)]
    unsafe fn destroy(this: *mut format_context) { format_context::destroy(this) }
}

pub unsafe fn make_format_args(__args: *const [i8; 1]) -> FormatArgStoreI8 {
    rt::local!(v = FormatArgStoreI8::construct(__args));
    *v
}

#[inline]
pub unsafe fn __handle_replacement_field(
    mut __begin: __wrap_iter<*const i8>,
    __end: __wrap_iter<*const i8>,
    __parse_ctx: *mut format_parse_context,
    __ctx: *mut format_context,
) -> __wrap_iter<*const i8> {
    let r = __parse_arg_id(__begin, __end, __parse_ctx);
    if eq_wrap_iter_wrap_iter::<i8>(r.__last, __end) {
        __throw_format_error(c"The argument index should end with a ':' or a '}'".as_ptr());
    }
    let mut parse = *r.__last.deref() as u8 == b':';
    match *r.__last.deref() {
        58 => {
            // The arg-id has a format-specifier, advance the input to the format-spec.
            format_parse_context::advance_to(__parse_ctx, r.__last.add(1));
        }
        125 => {
            // The arg-id has no format-specifier.
            format_parse_context::advance_to(__parse_ctx, r.__last);
        }
        _ => {
            __throw_format_error(c"The argument index should end with a ':' or a '}'".as_ptr());
        }
    }
    __visit_format_arg_handle_replacement_field_closure(
        &mut HandleReplacementFieldClosure { __parse_ctx, __ctx, __parse: &raw mut parse },
        format_context::arg(__ctx, r.__value as usize),
    );
    __begin = format_parse_context::begin(__parse_ctx);
    if eq_wrap_iter_wrap_iter::<i8>(__begin, __end) || *__begin.deref() as u8 != b'}' {
        __throw_format_error(c"The replacement field misses a terminating '}'".as_ptr());
    }
    *__wrap_iter::<*const i8>::inc(&raw mut __begin)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleReplacementFieldClosure {
    pub __parse_ctx: *mut format_parse_context,
    pub __ctx: *mut format_context,
    pub __parse: *mut bool,
}

impl HandleReplacementFieldClosure {
    #[inline]
    pub unsafe fn call_i128(this: *const Self, __arg: i128) {
        let mut formatter = FormatterI128::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format::<i128>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_bool(this: *const Self, __arg: bool) {
        let mut formatter = FormatterBool::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                FormatterBool::parse(&raw mut formatter, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.format(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_i8(this: *const Self, __arg: i8) {
        let mut formatter = FormatterI8::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_char::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_str(this: *const Self, __arg: *const i8) {
        let mut formatter = FormatterPtrStr::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_string::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.format(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_void(this: *const Self, __arg: *const rt::c_void) {
        let mut formatter = FormatterPtrVoid::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_pointer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_f64(this: *const Self, __arg: f64) {
        let mut formatter = FormatterF64::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_floating_point::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format::<f64>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_f32(this: *const Self, __arg: f32) {
        let mut formatter = FormatterF32::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_floating_point::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format::<f32>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_i32(this: *const Self, __arg: i32) {
        let mut formatter = FormatterI32::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format::<i32>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_rtf80(this: *const Self, __arg: rt::f80) {
        let mut formatter = FormatterRtf80::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_floating_point::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format::<rt::f80>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_i64(this: *const Self, __arg: i64) {
        let mut formatter = FormatterI64::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_i64(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_basic_format_arg_handle(this: *const Self, __arg: basic_format_arg_handle) {
        __arg.format((*this).__parse_ctx, (*this).__ctx);
    }

    #[inline]
    pub unsafe fn call_monostate(this: *const Self, __arg: monostate) {
        __throw_format_error(c"The argument index value is too large for the number of arguments supplied".as_ptr())
    }

    #[inline]
    pub unsafe fn call_string_view(this: *const Self, __arg: string_view) {
        let mut formatter = FormatterBasicStringView::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_string::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.format(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_u128(this: *const Self, __arg: u128) {
        let mut formatter = FormatterU128::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_2::<u128>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, __arg: u32) {
        let mut formatter = FormatterU32::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_2::<u32>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_u64(this: *const Self, __arg: u64) {
        let mut formatter = FormatterU64::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_u64(__arg, (*this).__ctx));
    }
}

#[inline]
pub unsafe fn __vformat_to(
    __parse_ctx: *mut format_parse_context,
    __ctx: *mut format_context,
) -> back_insert_iterator<__output_buffer> {
    let mut begin = format_parse_context::begin(__parse_ctx);
    let end = format_parse_context::end(__parse_ctx);
    let mut out_it = format_context::out(__ctx);
    while !eq_wrap_iter_wrap_iter::<i8>(begin, end) {
        match *begin.deref() {
            123 => {
                __wrap_iter::<*const i8>::inc(&raw mut begin);
                if eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                    __throw_format_error(c"The format string terminates at a '{'".as_ptr());
                }
                if *begin.deref() as u8 != b'{' {
                    format_context::advance_to(__ctx, out_it);
                    begin = __handle_replacement_field(begin, end, __parse_ctx, __ctx);
                    out_it = format_context::out(__ctx);
                    // The output is written and __begin points to the next character. So
                    // start the next iteration.
                    continue;
                }
            }
            125 => {
                __wrap_iter::<*const i8>::inc(&raw mut begin);
                if eq_wrap_iter_wrap_iter::<i8>(begin, end) || *begin.deref() as u8 != b'}' {
                    __throw_format_error(c"The format string contains an invalid escape sequence".as_ptr());
                }
            }
            _ => {}
        }
        // Copy the character to the output verbatim.
        let p = __wrap_iter::<*const i8>::post_inc(&raw mut begin, 0).deref();
        back_insert_iterator::<__output_buffer>::assign_copy::<i8>(
            back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                &raw mut out_it,
                0,
            )),
            *p,
        );
    }
    out_it
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicFormatStringI8 {
    pub __str: string_view,
}

impl BasicFormatStringI8 {
    #[inline]
    pub unsafe fn get(self) -> string_view { self.__str }
}

pub unsafe fn __vformat_to_i8(
    __out_it: back_insert_iterator<__output_buffer>,
    __fmt: string_view,
    __args: basic_format_args,
) -> back_insert_iterator<__output_buffer> {
    rt::temp!(t, OptionalLocale);
    rt::temp!(t_2, format_context);
    __vformat_to(&mut format_parse_context::new(__fmt, basic_format_args::__size(&raw const __args)), {
        __format_context_create(t_2.p(), __out_it, __args, {
            *t.p() = OptionalLocale::from_nullopt_t(NULLOPT);
            t.live()
        });
        t_2.live()
    })
}

/// The function is _LIBCPP_ALWAYS_INLINE since the compiler is bad at inlining
/// https://reviews.llvm.org/D110499#inline-1180704
/// TODO FMT Evaluate whether we want to file a Clang bug report regarding this.
#[inline(always)]
pub unsafe fn vformat_to(
    __out_it: back_insert_iterator<__output_buffer>,
    __fmt: string_view,
    __args: basic_format_args,
) -> back_insert_iterator<__output_buffer> {
    __vformat_to_i8(__out_it, __fmt, __args)
}

// Try constant folding the format string instead of going through the whole formatting machinery. If there is no
// constant folding no extra code should be emitted (with optimizations enabled) and the function returns nullopt. When
// constant folding is successful, the formatting is performed and the resulting string is returned.

pub unsafe fn __try_constant_folding(
    ret: *mut OptionalStringBasicString,
    __fmt: string_view,
    __args: basic_format_args,
) {
    // Fold strings not containing '{' or '}' to just return the string
    // Make sure the compiler knows this call can be eliminated
    // Fold '{}' to the appropriate conversion function
    eq(__fmt, string_view::from_s(__statically_widen(c"{}".as_ptr(), (const { &[123, 125, 0i32] }).as_ptr())));
    *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
}

/// TODO FMT This needs to be a template or std::to_chars(floating-point) availability markup
/// fires too eagerly, see http://llvm.org/PR61563.
#[inline(always)]
pub unsafe fn vformat(ret: *mut string, __fmt: string_view, __args: basic_format_args) {
    let mut result = rt::room!(OptionalStringBasicString);
    __try_constant_folding(&raw mut result, __fmt, __args);
    let _result = rt::guard(&raw mut result);
    if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
        &raw const result.base.base.base.base.base,
    ) {
        *ret = string::new_move(OptionalStringBasicString::deref_move(&raw mut result));
        return;
    }
    rt::object!(buffer = __allocating_buffer::construct());
    vformat_to(__output_buffer::__make_output_iterator(buffer as *mut __output_buffer), __fmt, __args);
    *ret = string::with_t(__allocating_buffer::__view(buffer), rt::zeroed!(allocator<i8>));
}

#[inline(always)]
pub unsafe fn format(ret: *mut string, __fmt: BasicFormatStringI8, __args: *const [i8; 1]) {
    vformat(ret, __fmt.get(), basic_format_args::from_i8(&make_format_args(__args)));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct format_parse_context {
    pub __begin: __wrap_iter<*const i8>,
    pub __end: __wrap_iter<*const i8>,
    pub __indexing: BasicFormatParseContextIndexing,
    pub __next_arg_id: usize,
    pub __num_args: usize,
}

pub type BasicFormatParseContextIndexing = u32;
impl format_parse_context {
    pub const UNKNOWN: BasicFormatParseContextIndexing = 0;
    pub const MANUAL: BasicFormatParseContextIndexing = 1;
    pub const AUTOMATIC: BasicFormatParseContextIndexing = 2;

    #[inline]
    pub unsafe fn new(__fmt: string_view, __num_args: usize) -> Self {
        Self { __begin: __fmt.begin(), __end: __fmt.end(), __indexing: Self::UNKNOWN, __next_arg_id: 0, __num_args }
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter<*const i8> { (*this).__begin }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter<*const i8> { (*this).__end }

    #[inline]
    pub unsafe fn advance_to(this: *mut Self, __it: __wrap_iter<*const i8>) { (*this).__begin = __it; }

    #[inline]
    pub unsafe fn next_arg_id(this: *mut Self) -> usize {
        if (*this).__indexing == Self::MANUAL {
            __throw_format_error(c"Using automatic argument numbering in manual argument numbering mode".as_ptr());
        }
        if (*this).__indexing == Self::UNKNOWN {
            (*this).__indexing = Self::AUTOMATIC;
        }
        // Throws an exception to make the expression a non core constant
        // expression as required by:
        // [format.parse.ctx]/8
        //   Remarks: Let cur-arg-id be the value of next_arg_id prior to this
        //   call. Call expressions where cur-arg-id >= num_args_ is true are not
        //   core constant expressions (7.7 [expr.const]).
        // Note: the Throws clause [format.parse.ctx]/9 doesn't specify the
        // behavior when id >= num_args.
        let v = (*this).__next_arg_id;
        (*this).__next_arg_id = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn check_arg_id(this: *mut Self, __id: usize) {
        if (*this).__indexing == Self::AUTOMATIC {
            __throw_format_error(c"Using manual argument numbering in automatic argument numbering mode".as_ptr());
        }
        if (*this).__indexing == Self::UNKNOWN {
            (*this).__indexing = Self::MANUAL;
        }
        // Throws an exception to make the expression a non core constant
        // expression as required by:
        // [format.parse.ctx]/11
        //   Remarks: Call expressions where id >= num_args are not core constant
        //   expressions ([expr.const]).
        // Note: the Throws clause [format.parse.ctx]/10 doesn't specify the
        // behavior when id >= num_args.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __parse_number_result {
    pub __last: __wrap_iter<*const i8>,
    pub __value: u32,
}

#[inline]
pub unsafe fn __parse_zero(
    mut __begin: __wrap_iter<*const i8>,
    p2: __wrap_iter<*const i8>,
    __parse_ctx: *mut format_parse_context,
) -> __parse_number_result {
    format_parse_context::check_arg_id(__parse_ctx, 0);
    // can never be larger than the maximum.
    __parse_number_result { __last: *__wrap_iter::<*const i8>::inc(&raw mut __begin), __value: 0 }
}

#[inline]
pub unsafe fn __parse_automatic(
    __begin: __wrap_iter<*const i8>,
    p2: __wrap_iter<*const i8>,
    __parse_ctx: *mut format_parse_context,
) -> __parse_number_result {
    let value = format_parse_context::next_arg_id(__parse_ctx);
    rt::check!(value <= NUMBER_MAX as usize, __libcpp_verbose_abort(c"%s".as_ptr(), c"format_string.h:68: libc++ Hardening assertion __value <= __number_max failed: Compilers don't support this number of arguments\n".as_ptr()));
    __parse_number_result { __last: __begin, __value: value as u32 }
}

#[inline]
pub unsafe fn __parse_manual(
    __begin: __wrap_iter<*const i8>,
    __end: __wrap_iter<*const i8>,
    __parse_ctx: *mut format_parse_context,
) -> __parse_number_result {
    let r = __parse_number(__begin, __end);
    format_parse_context::check_arg_id(__parse_ctx, r.__value as usize);
    r
}

/// Parses a number.
///
/// The number is used for the 31-bit values @em width and @em precision. This
/// allows a maximum value of 2147483647.
#[inline]
pub unsafe fn __parse_number(
    mut __begin: __wrap_iter<*const i8>,
    __end_input: __wrap_iter<*const i8>,
) -> __parse_number_result {
    // Limit the input to 9 digits, otherwise we need two checks during every
    // iteration:
    // - Are we at the end of the input?
    // - Does the value exceed width of an uint32_t? (Switching to uint64_t would
    //  have the same issue, but with a higher maximum.)
    let end: __wrap_iter<*const i8> =
        if sub_wrap_iter::<i8>(__end_input, __begin) > 9 { __begin.add(9) } else { __end_input };
    let mut value = (*__begin.deref() as u32).wrapping_sub(b'0' as u32);
    while !eq_wrap_iter_wrap_iter::<i8>(*__wrap_iter::<*const i8>::inc(&raw mut __begin), end) {
        if *__begin.deref() < b'0' as i8 || *__begin.deref() > b'9' as i8 {
            return __parse_number_result { __last: __begin, __value: value };
        }
        value = value.wrapping_mul(10).wrapping_add(*__begin.deref() as u32).wrapping_sub(b'0' as u32);
    }
    if !eq_wrap_iter_wrap_iter::<i8>(__begin, __end_input)
        && *__begin.deref() >= b'0' as i8
        && *__begin.deref() <= b'9' as i8
    {
        // There are more than 9 digits, do additional validations:
        // - Does the 10th digit exceed the maximum allowed value?
        // - Are there more than 10 digits?
        // (More than 10 digits always overflows the maximum.)
        let v = (value as usize * 10)
            .wrapping_add(*__wrap_iter::<*const i8>::post_inc(&raw mut __begin, 0).deref() as usize)
            .wrapping_sub(b'0' as usize);
        if v > NUMBER_MAX as usize
            || (!eq_wrap_iter_wrap_iter::<i8>(__begin, __end_input)
                && *__begin.deref() >= b'0' as i8
                && *__begin.deref() <= b'9' as i8)
        {
            __throw_format_error(c"The numeric value of the format specifier is too large".as_ptr());
        }
        value = v as u32;
    }
    __parse_number_result { __last: __begin, __value: value }
}

/// Multiplexer for all parse functions.
///
/// The parser will return a pointer beyond the last consumed character. This
/// should be the closing '}' of the arg-id.
#[inline]
pub unsafe fn __parse_arg_id(
    __begin: __wrap_iter<*const i8>,
    __end: __wrap_iter<*const i8>,
    __parse_ctx: *mut format_parse_context,
) -> __parse_number_result {
    match *__begin.deref() {
        48 => return __parse_zero(__begin, __end, __parse_ctx),
        // This case is conditionally valid. It's allowed in an arg-id in the
        // replacement-field, but not in the std-format-spec. The caller can
        // provide a better diagnostic, so accept it here unconditionally.
        58 | 125 => return __parse_automatic(__begin, __end, __parse_ctx),
        _ => {}
    }
    if *__begin.deref() < b'0' as i8 || *__begin.deref() > b'9' as i8 {
        __throw_format_error(c"The argument index starts with an invalid character".as_ptr());
    }
    __parse_manual(__begin, __end, __parse_ctx)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterBool {
    pub __parser: __parser_data,
}

impl FormatterBool {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser: __parser_data::new() } }

    #[inline]
    pub unsafe fn parse(this: *mut Self, __ctx: *mut format_parse_context) -> __wrap_iter<*const i8> {
        __formatter_bool_parse(&raw mut (*this).__parser, __ctx)
    }

    #[inline]
    pub unsafe fn format(self, __value: bool, __ctx: *mut format_context) -> back_insert_iterator<__output_buffer> {
        __formatter_bool_format(__value, self.__parser, __ctx)
    }
}

// These functions are separated from formatter<bool> to avoid pulling in a bunch of code from <format> that we aren't
// required to provide in other headers where we need formatter<bool> itself to be complete.

#[inline]
pub unsafe fn __formatter_bool_parse(
    __parser_data: *mut __parser_data,
    __ctx: *mut format_parse_context,
) -> __wrap_iter<*const i8> {
    let mut parser = __parser::from_i8(*__parser_data);
    let result = __parser::__parse(&raw mut parser, __ctx, FIELDS_INTEGRAL);
    __process_parsed_bool(&raw mut parser, c"a bool".as_ptr());
    *__parser_data = parser.base;
    result
}

pub unsafe fn __formatter_bool_format(
    __value: bool,
    __parser_data: __parser_data,
    __ctx: *mut format_context,
) -> back_insert_iterator<__output_buffer> {
    let parser = __parser::from_i8(__parser_data);
    match parser.base.__type {
        __type_::DEFAULT | __type_::STRING => {
            __format_bool(__value, __ctx, parser.__get_parsed_std_specifications(__ctx))
        }
        __type_::BINARY_LOWER_CASE
        | __type_::BINARY_UPPER_CASE
        | __type_::OCTAL
        | __type_::DECIMAL
        | __type_::HEXADECIMAL_LOWER_CASE
        | __type_::HEXADECIMAL_UPPER_CASE => {
            // Promotes bool to an integral type. This reduces the number of
            // instantiations of __format_integer reducing code size.
            __format_integer_with_negative_u32(
                __value as u32,
                __ctx,
                parser.__get_parsed_std_specifications(__ctx),
                false,
            )
        }
        _ => __libcpp_unreachable(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_char {
    pub __parser: __parser,
}

impl __formatter_char {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser: __parser::new() } }

    #[inline]
    pub unsafe fn parse(this: *mut Self, __ctx: *mut format_parse_context) -> __wrap_iter<*const i8> {
        let result = __parser::__parse(&raw mut (*this).__parser, __ctx, FIELDS_INTEGRAL);
        __process_parsed_char(&raw mut (*this).__parser, c"a character".as_ptr());
        result
    }

    #[inline]
    pub unsafe fn format(self, __value: i8, __ctx: *mut format_context) -> back_insert_iterator<__output_buffer> {
        if self.__parser.base.__type == __type_::DEFAULT || self.__parser.base.__type == __type_::CHAR {
            return __format_char_i8(
                __value,
                format_context::out(__ctx),
                self.__parser.__get_parsed_std_specifications(__ctx),
            );
        }
        __format_integer_with_negative_u32(
            __value as u8 as u32,
            __ctx,
            self.__parser.__get_parsed_std_specifications(__ctx),
            false,
        )
    }
}

pub unsafe fn __to_buffer_f64(__first: *mut i8, __last: *mut i8, __value: f64) -> *mut i8 {
    let r = to_chars_f64(__first, __last, __value);
    r.ptr
}

pub unsafe fn __to_buffer_f32(__first: *mut i8, __last: *mut i8, __value: f32) -> *mut i8 {
    let r = to_chars(__first, __last, __value);
    r.ptr
}

pub unsafe fn __to_buffer_rtf80(__first: *mut i8, __last: *mut i8, __value: rt::f80) -> *mut i8 {
    let r = to_chars_rtf80(__first, __last, rt::same_bytes(__value));
    r.ptr
}

pub unsafe fn __to_buffer_with_fmt_f64(
    __first: *mut i8,
    __last: *mut i8,
    __value: f64,
    __fmt: chars_format,
) -> *mut i8 {
    let r = to_chars_f64_with_fmt(__first, __last, __value, __fmt);
    r.ptr
}

pub unsafe fn __to_buffer_with_fmt_f32(
    __first: *mut i8,
    __last: *mut i8,
    __value: f32,
    __fmt: chars_format,
) -> *mut i8 {
    let r = to_chars_with_fmt(__first, __last, __value, __fmt);
    r.ptr
}

pub unsafe fn __to_buffer_with_fmt_rtf80(
    __first: *mut i8,
    __last: *mut i8,
    __value: rt::f80,
    __fmt: chars_format,
) -> *mut i8 {
    let r = to_chars_rtf80_with_fmt(__first, __last, rt::same_bytes(__value), __fmt);
    r.ptr
}

pub unsafe fn __to_buffer_with_fmt_and_precision_f64(
    __first: *mut i8,
    __last: *mut i8,
    __value: f64,
    __fmt: chars_format,
    __precision: i32,
) -> *mut i8 {
    let r = to_chars_f64_with_fmt_and_precision(__first, __last, __value, __fmt, __precision);
    r.ptr
}

pub unsafe fn __to_buffer_with_fmt_and_precision_f32(
    __first: *mut i8,
    __last: *mut i8,
    __value: f32,
    __fmt: chars_format,
    __precision: i32,
) -> *mut i8 {
    let r = to_chars_with_fmt_and_precision(__first, __last, __value, __fmt, __precision);
    r.ptr
}

pub unsafe fn __to_buffer_with_fmt_and_precision_rtf80(
    __first: *mut i8,
    __last: *mut i8,
    __value: rt::f80,
    __fmt: chars_format,
    __precision: i32,
) -> *mut i8 {
    let r = to_chars_rtf80_with_fmt_and_precision(__first, __last, rt::same_bytes(__value), __fmt, __precision);
    r.ptr
}

/// Helper class to store the conversion buffer.
///
/// Depending on the maximum size required for a value, the buffer is allocated
/// on the stack or the heap.
impl rt::Destroy for __float_buffer<f64, 1024> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __float_buffer<f64, 1024>) {
        __float_buffer::<f64, 1024>::destroy::<{ TraitsF64::STACK_BUFFER_SIZE }>(this)
    }
}

impl rt::Destroy for __float_buffer<f32, 256> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __float_buffer<f32, 256>) {
        __float_buffer::<f32, 256>::destroy::<{ TraitsF32::STACK_BUFFER_SIZE }>(this)
    }
}

pub unsafe fn __format_floating_point_non_finite(
    __out_it: back_insert_iterator<__output_buffer>,
    mut __specs: __parsed_specifications,
    __negative: bool,
    __isnan: bool,
) -> back_insert_iterator<__output_buffer> {
    let mut buffer = rt::room!([i8; 4]);
    let mut last = __insert_sign(&raw mut buffer as *mut i8, __negative, __specs.__std.__sign());
    // to_chars can return inf, infinity, nan, and nan(n-char-sequence).
    // The format library requires inf and nan.
    // All in one expression to avoid dangling references.
    let upper_case = __specs.__std.__type == __type_::HEXFLOAT_UPPER_CASE
        || __specs.__std.__type == __type_::SCIENTIFIC_UPPER_CASE
        || __specs.__std.__type == __type_::FIXED_UPPER_CASE
        || __specs.__std.__type == __type_::GENERAL_UPPER_CASE;
    last = rt::memmove_inline(
        last,
        c"infnanINFNAN".as_ptr().offset((6 * upper_case as i32 + 3 * __isnan as i32) as isize),
        3usize,
    )
    .add(3);
    // [format.string.std]/13
    // A zero (0) character preceding the width field pads the field with
    // leading zeros (following any indication of sign or base) to the field
    // width, except when applied to an infinity or NaN.
    if __specs.__alignment() == __alignment_::ZERO_PADDING {
        __specs.set___alignment(__alignment_::RIGHT);
    }
    __write_first_i8(&raw mut buffer as *mut i8, last, __out_it, __specs)
}

/// Writes additional zero's for the precision before the exponent.
/// This is used when the precision requested in the format string is larger
/// than the maximum precision of the floating-point type. These precision
/// digits are always 0.
///
/// \param __exponent           The location of the exponent character.
/// \param __num_trailing_zeros The number of 0's to write before the exponent
///                             character.
pub unsafe fn __write_using_trailing_zeros(
    __first: *const i8,
    __last: *const i8,
    mut __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
    __size: usize,
    __exponent: *const i8,
    __num_trailing_zeros: usize,
) -> back_insert_iterator<__output_buffer> {
    let padding =
        __padding_size(__size.wrapping_add(__num_trailing_zeros), __specs.__width as usize, __specs.__alignment());
    __out_it = __fill_code_point(__out_it, padding.__before, __specs.__fill);
    __out_it = crate::lib::format::__copy::<*const i8>(__first, __exponent, __out_it);
    __out_it = __fill(__out_it, __num_trailing_zeros, b'0' as i8);
    __out_it = crate::lib::format::__copy::<*const i8>(__exponent, __last, __out_it);
    __fill_code_point(__out_it, padding.__after, __specs.__fill)
}

pub unsafe fn __format_floating_point_f64(
    mut __value: f64,
    __ctx: *mut format_context,
    mut __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    let negative = signbit_f64(__value);
    if !isfinite_f64(__value) {
        return __format_floating_point_non_finite(format_context::out(__ctx), __specs, negative, isnan_f64(__value));
    }
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a non negative value.
    // The function @ref __insert_sign will insert a '-' when the value was
    // negative.

    if negative {
        __value = -__value;
    }
    // TODO FMT _Fp should just be _Tp when to_chars has proper long double support.
    // Force the type of the precision to avoid -1 to become an unsigned value.
    rt::object!(__float_buffer<f64, 1024>, buffer = __float_buffer::<f64, 1024>::construct::<{ TraitsF64::MAX_FRACTIONAL }, { TraitsF64::MAX_INTEGRAL }, { TraitsF64::MAX_FRACTIONAL_VALUE }, { TraitsF64::STACK_BUFFER_SIZE }>(__specs.__precision));
    let mut result = __format_buffer::<f64, 1024, f64, { TraitsF64::HEX_PRECISION_DIGITS }>(
        buffer,
        __value,
        negative,
        __specs.__has_precision(),
        __specs.__std.__sign(),
        __specs.__std.__type,
    );
    if __specs.__std.__alternate_form() {
        if result.__radix_point == result.__last {
            let v = result.__last;
            result.__last = v.add(1);
            *v = b'.' as i8;
            // When there is an exponent the point needs to be moved before the
            // exponent. When there's no exponent the rotate does nothing. Since
            // rotate tests whether the operation is a nop, call it unconditionally.
            rotate::<i8>(result.__exponent, result.__last.sub(1), result.__last);
            result.__radix_point = result.__exponent;
            // The radix point is always placed before the exponent.
            // - No exponent needs to point to the new last.
            // - An exponent needs to move one position to the right.
            // So it's safe to increment the value unconditionally.
            result.__exponent = result.__exponent.add(1);
        }
        // [format.string.std]/6
        //   In addition, for g and G conversions, trailing zeros are not removed
        //   from the result.
        //
        // If the type option for a floating-point type is none it may use the
        // general formatting, but it's not a g or G conversion. So in that case
        // the formatting should not append trailing zeros.
        let is_general =
            __specs.__std.__type == __type_::GENERAL_LOWER_CASE || __specs.__std.__type == __type_::GENERAL_UPPER_CASE;
        if is_general {
            // https://en.cppreference.com/w/c/io/fprintf
            // Let P equal the precision if nonzero, 6 if the precision is not
            // specified, or 1 if the precision is 0. Then, if a conversion with
            // style E would have an exponent of X:
            let mut p: i32 = (if __specs.__has_precision() { __specs.__precision } else { 6i32 }).max(1);
            if result.__exponent == result.__last {
                // if P > X >= -4, the conversion is with style f or F and precision P - 1 - X.
                // By including the radix point it calculates P - (1 + X)
                p = p.wrapping_sub(rt::ptr_diff(result.__radix_point, result.__integral) as i32);
            } else {
                // otherwise, the conversion is with style e or E and precision P - 1.
                p = p.wrapping_sub(1);
            }
            let precision: isize = rt::ptr_diff(result.__exponent, result.__radix_point).wrapping_sub(1);
            if precision < p as isize {
                __float_buffer::<f64, 1024>::__add_trailing_zeros(buffer, p.wrapping_sub(precision as i32));
            }
        }
    }
    if __specs.__std.__locale_specific_form() {
        return {
            rt::temp!(t, locale);
            __format_locale_specific_form::<f64, 1024>(
                format_context::out(__ctx),
                buffer,
                &raw const result,
                {
                    format_context::locale(t.p(), __ctx);
                    t.live()
                },
                __specs,
            )
        };
    }
    let size: isize = rt::ptr_diff(result.__last, __float_buffer::<f64, 1024>::begin(buffer));
    let num_trailing_zeros = __float_buffer::<f64, 1024>::__num_trailing_zeros(buffer);
    if size.wrapping_add(num_trailing_zeros as isize) >= __specs.__width as isize {
        if num_trailing_zeros != 0 && result.__exponent != result.__last {
            // Insert trailing zeros before exponent character.
            return crate::lib::format::__copy::<*mut i8>(
                result.__exponent,
                result.__last,
                __fill(
                    crate::lib::format::__copy::<*mut i8>(
                        __float_buffer::<f64, 1024>::begin(buffer),
                        result.__exponent,
                        format_context::out(__ctx),
                    ),
                    num_trailing_zeros as usize,
                    b'0' as i8,
                ),
            );
        }
        return __fill(
            crate::lib::format::__copy::<*mut i8>(
                __float_buffer::<f64, 1024>::begin(buffer),
                result.__last,
                format_context::out(__ctx),
            ),
            num_trailing_zeros as usize,
            b'0' as i8,
        );
    }
    let mut out_it = format_context::out(__ctx);
    let mut first = __float_buffer::<f64, 1024>::begin(buffer);
    if __specs.__alignment() == __alignment_::ZERO_PADDING {
        // When there is a sign output it before the padding. Note the __size
        // doesn't need any adjustment, regardless whether the sign is written
        // here or in __formatter::__write.
        if first != result.__integral {
            back_insert_iterator::<__output_buffer>::assign_copy::<i8>(
                back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                    &raw mut out_it,
                    0,
                )),
                *first,
            );
            first = first.add(1);
        }
        // After the sign is written, zero padding is the same a right alignment
        // with '0'.
        __specs.set___alignment(__alignment_::RIGHT);
        __specs.__fill.__data[0] = b'0' as i8;
    }
    if num_trailing_zeros != 0 {
        return __write_using_trailing_zeros(
            first,
            result.__last,
            out_it,
            __specs,
            size as usize,
            result.__exponent,
            num_trailing_zeros as usize,
        );
    }
    __write_first_with_size_i8(first, result.__last, out_it, __specs, size)
}

pub unsafe fn __format_floating_point_f32(
    mut __value: f32,
    __ctx: *mut format_context,
    mut __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    let negative = signbit(__value);
    if !isfinite(__value) {
        return __format_floating_point_non_finite(format_context::out(__ctx), __specs, negative, isnan(__value));
    }
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a non negative value.
    // The function @ref __insert_sign will insert a '-' when the value was
    // negative.

    if negative {
        __value = -__value;
    }
    // TODO FMT _Fp should just be _Tp when to_chars has proper long double support.
    // Force the type of the precision to avoid -1 to become an unsigned value.
    rt::object!(__float_buffer<f32, 256>, buffer = __float_buffer::<f32, 256>::construct::<{ TraitsF32::MAX_FRACTIONAL }, { TraitsF32::MAX_INTEGRAL }, { TraitsF32::MAX_FRACTIONAL_VALUE }, { TraitsF32::STACK_BUFFER_SIZE }>(__specs.__precision));
    let mut result = __format_buffer::<f32, 256, f32, { TraitsF32::HEX_PRECISION_DIGITS }>(
        buffer,
        __value,
        negative,
        __specs.__has_precision(),
        __specs.__std.__sign(),
        __specs.__std.__type,
    );
    if __specs.__std.__alternate_form() {
        if result.__radix_point == result.__last {
            let v = result.__last;
            result.__last = v.add(1);
            *v = b'.' as i8;
            // When there is an exponent the point needs to be moved before the
            // exponent. When there's no exponent the rotate does nothing. Since
            // rotate tests whether the operation is a nop, call it unconditionally.
            rotate::<i8>(result.__exponent, result.__last.sub(1), result.__last);
            result.__radix_point = result.__exponent;
            // The radix point is always placed before the exponent.
            // - No exponent needs to point to the new last.
            // - An exponent needs to move one position to the right.
            // So it's safe to increment the value unconditionally.
            result.__exponent = result.__exponent.add(1);
        }
        // [format.string.std]/6
        //   In addition, for g and G conversions, trailing zeros are not removed
        //   from the result.
        //
        // If the type option for a floating-point type is none it may use the
        // general formatting, but it's not a g or G conversion. So in that case
        // the formatting should not append trailing zeros.
        let is_general =
            __specs.__std.__type == __type_::GENERAL_LOWER_CASE || __specs.__std.__type == __type_::GENERAL_UPPER_CASE;
        if is_general {
            // https://en.cppreference.com/w/c/io/fprintf
            // Let P equal the precision if nonzero, 6 if the precision is not
            // specified, or 1 if the precision is 0. Then, if a conversion with
            // style E would have an exponent of X:
            let mut p: i32 = (if __specs.__has_precision() { __specs.__precision } else { 6i32 }).max(1);
            if result.__exponent == result.__last {
                // if P > X >= -4, the conversion is with style f or F and precision P - 1 - X.
                // By including the radix point it calculates P - (1 + X)
                p = p.wrapping_sub(rt::ptr_diff(result.__radix_point, result.__integral) as i32);
            } else {
                // otherwise, the conversion is with style e or E and precision P - 1.
                p = p.wrapping_sub(1);
            }
            let precision: isize = rt::ptr_diff(result.__exponent, result.__radix_point).wrapping_sub(1);
            if precision < p as isize {
                __float_buffer::<f32, 256>::__add_trailing_zeros(buffer, p.wrapping_sub(precision as i32));
            }
        }
    }
    if __specs.__std.__locale_specific_form() {
        return {
            rt::temp!(t, locale);
            __format_locale_specific_form::<f32, 256>(
                format_context::out(__ctx),
                buffer,
                &raw const result,
                {
                    format_context::locale(t.p(), __ctx);
                    t.live()
                },
                __specs,
            )
        };
    }
    let size: isize = rt::ptr_diff(result.__last, __float_buffer::<f32, 256>::begin(buffer));
    let num_trailing_zeros = __float_buffer::<f32, 256>::__num_trailing_zeros(buffer);
    if size.wrapping_add(num_trailing_zeros as isize) >= __specs.__width as isize {
        if num_trailing_zeros != 0 && result.__exponent != result.__last {
            // Insert trailing zeros before exponent character.
            return crate::lib::format::__copy::<*mut i8>(
                result.__exponent,
                result.__last,
                __fill(
                    crate::lib::format::__copy::<*mut i8>(
                        __float_buffer::<f32, 256>::begin(buffer),
                        result.__exponent,
                        format_context::out(__ctx),
                    ),
                    num_trailing_zeros as usize,
                    b'0' as i8,
                ),
            );
        }
        return __fill(
            crate::lib::format::__copy::<*mut i8>(
                __float_buffer::<f32, 256>::begin(buffer),
                result.__last,
                format_context::out(__ctx),
            ),
            num_trailing_zeros as usize,
            b'0' as i8,
        );
    }
    let mut out_it = format_context::out(__ctx);
    let mut first = __float_buffer::<f32, 256>::begin(buffer);
    if __specs.__alignment() == __alignment_::ZERO_PADDING {
        // When there is a sign output it before the padding. Note the __size
        // doesn't need any adjustment, regardless whether the sign is written
        // here or in __formatter::__write.
        if first != result.__integral {
            back_insert_iterator::<__output_buffer>::assign_copy::<i8>(
                back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                    &raw mut out_it,
                    0,
                )),
                *first,
            );
            first = first.add(1);
        }
        // After the sign is written, zero padding is the same a right alignment
        // with '0'.
        __specs.set___alignment(__alignment_::RIGHT);
        __specs.__fill.__data[0] = b'0' as i8;
    }
    if num_trailing_zeros != 0 {
        return __write_using_trailing_zeros(
            first,
            result.__last,
            out_it,
            __specs,
            size as usize,
            result.__exponent,
            num_trailing_zeros as usize,
        );
    }
    __write_first_with_size_i8(first, result.__last, out_it, __specs, size)
}

pub unsafe fn __format_floating_point_rtf80(
    mut __value: rt::f80,
    __ctx: *mut format_context,
    mut __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    let negative = math::signbit(__value);
    if !isfinite_rtf80(__value) {
        return __format_floating_point_non_finite(format_context::out(__ctx), __specs, negative, isnan_rtf80(__value));
    }
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a non negative value.
    // The function @ref __insert_sign will insert a '-' when the value was
    // negative.

    if negative {
        __value = rt::f80_neg(__value);
    }
    // TODO FMT _Fp should just be _Tp when to_chars has proper long double support.
    // Force the type of the precision to avoid -1 to become an unsigned value.
    rt::object!(__float_buffer<f64, 1024>, buffer = __float_buffer::<f64, 1024>::construct::<{ TraitsF64::MAX_FRACTIONAL }, { TraitsF64::MAX_INTEGRAL }, { TraitsF64::MAX_FRACTIONAL_VALUE }, { TraitsF64::STACK_BUFFER_SIZE }>(__specs.__precision));
    let mut result = __format_buffer::<f64, 1024, rt::f80, { TraitsF64::HEX_PRECISION_DIGITS }>(
        buffer,
        __value,
        negative,
        __specs.__has_precision(),
        __specs.__std.__sign(),
        __specs.__std.__type,
    );
    if __specs.__std.__alternate_form() {
        if result.__radix_point == result.__last {
            let v = result.__last;
            result.__last = v.add(1);
            *v = b'.' as i8;
            // When there is an exponent the point needs to be moved before the
            // exponent. When there's no exponent the rotate does nothing. Since
            // rotate tests whether the operation is a nop, call it unconditionally.
            rotate::<i8>(result.__exponent, result.__last.sub(1), result.__last);
            result.__radix_point = result.__exponent;
            // The radix point is always placed before the exponent.
            // - No exponent needs to point to the new last.
            // - An exponent needs to move one position to the right.
            // So it's safe to increment the value unconditionally.
            result.__exponent = result.__exponent.add(1);
        }
        // [format.string.std]/6
        //   In addition, for g and G conversions, trailing zeros are not removed
        //   from the result.
        //
        // If the type option for a floating-point type is none it may use the
        // general formatting, but it's not a g or G conversion. So in that case
        // the formatting should not append trailing zeros.
        let is_general =
            __specs.__std.__type == __type_::GENERAL_LOWER_CASE || __specs.__std.__type == __type_::GENERAL_UPPER_CASE;
        if is_general {
            // https://en.cppreference.com/w/c/io/fprintf
            // Let P equal the precision if nonzero, 6 if the precision is not
            // specified, or 1 if the precision is 0. Then, if a conversion with
            // style E would have an exponent of X:
            let mut p: i32 = (if __specs.__has_precision() { __specs.__precision } else { 6i32 }).max(1);
            if result.__exponent == result.__last {
                // if P > X >= -4, the conversion is with style f or F and precision P - 1 - X.
                // By including the radix point it calculates P - (1 + X)
                p = p.wrapping_sub(rt::ptr_diff(result.__radix_point, result.__integral) as i32);
            } else {
                // otherwise, the conversion is with style e or E and precision P - 1.
                p = p.wrapping_sub(1);
            }
            let precision: isize = rt::ptr_diff(result.__exponent, result.__radix_point).wrapping_sub(1);
            if precision < p as isize {
                __float_buffer::<f64, 1024>::__add_trailing_zeros(buffer, p.wrapping_sub(precision as i32));
            }
        }
    }
    if __specs.__std.__locale_specific_form() {
        return {
            rt::temp!(t, locale);
            __format_locale_specific_form::<f64, 1024>(
                format_context::out(__ctx),
                buffer,
                &raw const result,
                {
                    format_context::locale(t.p(), __ctx);
                    t.live()
                },
                __specs,
            )
        };
    }
    let size: isize = rt::ptr_diff(result.__last, __float_buffer::<f64, 1024>::begin(buffer));
    let num_trailing_zeros = __float_buffer::<f64, 1024>::__num_trailing_zeros(buffer);
    if size.wrapping_add(num_trailing_zeros as isize) >= __specs.__width as isize {
        if num_trailing_zeros != 0 && result.__exponent != result.__last {
            // Insert trailing zeros before exponent character.
            return crate::lib::format::__copy::<*mut i8>(
                result.__exponent,
                result.__last,
                __fill(
                    crate::lib::format::__copy::<*mut i8>(
                        __float_buffer::<f64, 1024>::begin(buffer),
                        result.__exponent,
                        format_context::out(__ctx),
                    ),
                    num_trailing_zeros as usize,
                    b'0' as i8,
                ),
            );
        }
        return __fill(
            crate::lib::format::__copy::<*mut i8>(
                __float_buffer::<f64, 1024>::begin(buffer),
                result.__last,
                format_context::out(__ctx),
            ),
            num_trailing_zeros as usize,
            b'0' as i8,
        );
    }
    let mut out_it = format_context::out(__ctx);
    let mut first = __float_buffer::<f64, 1024>::begin(buffer);
    if __specs.__alignment() == __alignment_::ZERO_PADDING {
        // When there is a sign output it before the padding. Note the __size
        // doesn't need any adjustment, regardless whether the sign is written
        // here or in __formatter::__write.
        if first != result.__integral {
            back_insert_iterator::<__output_buffer>::assign_copy::<i8>(
                back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                    &raw mut out_it,
                    0,
                )),
                *first,
            );
            first = first.add(1);
        }
        // After the sign is written, zero padding is the same a right alignment
        // with '0'.
        __specs.set___alignment(__alignment_::RIGHT);
        __specs.__fill.__data[0] = b'0' as i8;
    }
    if num_trailing_zeros != 0 {
        return __write_using_trailing_zeros(
            first,
            result.__last,
            out_it,
            __specs,
            size as usize,
            result.__exponent,
            num_trailing_zeros as usize,
        );
    }
    __write_first_with_size_i8(first, result.__last, out_it, __specs, size)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_floating_point {
    pub __parser: __parser,
}

impl __formatter_floating_point {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser: __parser::new() } }

    #[inline]
    pub unsafe fn parse(this: *mut Self, __ctx: *mut format_parse_context) -> __wrap_iter<*const i8> {
        let result = __parser::__parse(&raw mut (*this).__parser, __ctx, FIELDS_FLOATING_POINT);
        __process_parsed_floating_point(&raw mut (*this).__parser, c"a floating-point".as_ptr());
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterF32 {
    pub base: __formatter_floating_point,
}

impl FormatterF32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_floating_point::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterF64 {
    pub base: __formatter_floating_point,
}

impl FormatterF64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_floating_point::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterRtf80 {
    pub base: __formatter_floating_point,
}

impl FormatterRtf80 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_floating_point::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_integer {
    pub __parser: __parser,
}

impl __formatter_integer {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser: __parser::new() } }

    #[inline]
    pub unsafe fn parse(this: *mut Self, __ctx: *mut format_parse_context) -> __wrap_iter<*const i8> {
        let result = __parser::__parse(&raw mut (*this).__parser, __ctx, FIELDS_INTEGRAL);
        __process_parsed_integer(&raw mut (*this).__parser, c"an integer".as_ptr());
        result
    }

    #[inline]
    pub unsafe fn format_i64(self, __value: i64, __ctx: *mut format_context) -> back_insert_iterator<__output_buffer> {
        let specs = self.__parser.__get_parsed_std_specifications(__ctx);
        if specs.__std.__type == __type_::CHAR {
            return __format_char_i64(__value, format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        __format_integer_isize(__value as isize, __ctx, specs)
    }

    #[inline]
    pub unsafe fn format_u64(self, __value: u64, __ctx: *mut format_context) -> back_insert_iterator<__output_buffer> {
        let specs = self.__parser.__get_parsed_std_specifications(__ctx);
        if specs.__std.__type == __type_::CHAR {
            return __format_char_u64(__value, format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        __format_integer_with_negative_usize(__value as usize, __ctx, specs, false)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterI32 {
    pub base: __formatter_integer,
}

impl FormatterI32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterI64 {
    pub base: __formatter_integer,
}

impl FormatterI64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterI128 {
    pub base: __formatter_integer,
}

impl FormatterI128 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterU32 {
    pub base: __formatter_integer,
}

impl FormatterU32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterU64 {
    pub base: __formatter_integer,
}

impl FormatterU64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterU128 {
    pub base: __formatter_integer,
}

impl FormatterU128 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer::new() } }
}

//
// Generic

#[inline]
pub unsafe fn __insert_sign(mut __buf: *mut i8, __negative: bool, __sign: __sign) -> *mut i8 {
    if __negative {
        let v = __buf;
        __buf = v.add(1);
        *v = b'-' as i8;
    } else {
        match __sign {
            __sign_::DEFAULT | __sign_::MINUS => {
                // No sign added.
            }
            __sign_::PLUS => {
                let v = __buf;
                __buf = v.add(1);
                *v = b'+' as i8;
            }
            __sign_::SPACE => {
                let v = __buf;
                __buf = v.add(1);
                *v = b' ' as i8;
            }
            _ => {}
        }
    }
    __buf
}

#[inline]
pub unsafe fn __insert_sign_wrap_iter(
    mut __buf: __wrap_iter<*mut i8>,
    __negative: bool,
    __sign: __sign,
) -> __wrap_iter<*mut i8> {
    if __negative {
        *__wrap_iter::<*mut i8>::post_inc(&raw mut __buf, 0).deref() = b'-' as i8;
    } else {
        match __sign {
            __sign_::DEFAULT | __sign_::MINUS => {
                // No sign added.
            }
            __sign_::PLUS => {
                *__wrap_iter::<*mut i8>::post_inc(&raw mut __buf, 0).deref() = b'+' as i8;
            }
            __sign_::SPACE => {
                *__wrap_iter::<*mut i8>::post_inc(&raw mut __buf, 0).deref() = b' ' as i8;
            }
            _ => {}
        }
    }
    __buf
}

//
// Char

pub unsafe fn __format_char_i128(
    __value: i128,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // cmp_less and cmp_greater can't be used for character types.
    if __value < i8::MIN as i128 || __value > i8::MAX as i128 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_i8(
    __value: i8,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    let c = __value;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_i32(
    __value: i32,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // cmp_less and cmp_greater can't be used for character types.
    if __value < i8::MIN as i32 || __value > i8::MAX as i32 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_i64(
    __value: i64,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // cmp_less and cmp_greater can't be used for character types.
    if __value < i8::MIN as i64 || __value > i8::MAX as i64 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_u128(
    __value: u128,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // cmp_less and cmp_greater can't be used for character types.
    // _CharT is signed _Tp is unsigned
    if __value > i8::MAX as u8 as u128 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_u32(
    __value: u32,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // cmp_less and cmp_greater can't be used for character types.
    // _CharT is signed _Tp is unsigned
    if __value > i8::MAX as u8 as u32 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_u64(
    __value: u64,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // cmp_less and cmp_greater can't be used for character types.
    // _CharT is signed _Tp is unsigned
    if __value > i8::MAX as u8 as u64 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __write_using_decimal_separators(
    mut __out_it: back_insert_iterator<__output_buffer>,
    __begin: __wrap_iter<*mut i8>,
    mut __first: __wrap_iter<*mut i8>,
    mut __last: __wrap_iter<*mut i8>,
    __grouping: *mut string,
    __sep: i8,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // [sign][prefix]
    // data
    let size = (sub_wrap_iter_ptr_ptr::<i8>(__first, __begin).wrapping_add(sub_wrap_iter_ptr_ptr::<i8>(__last, __first))
        as usize)
        .wrapping_add(string::size(__grouping).wrapping_sub(1)) as i32; // number of separator characters
    let mut padding = __padding_size_result { __before: 0, __after: 0 };
    if __specs.__alignment() == __alignment_::ZERO_PADDING {
        // Write [sign][prefix].
        __out_it = crate::lib::format::__copy::<__wrap_iter<*mut i8>>(__begin, __first, __out_it);
        if __specs.__width > size {
            // Write zero padding.
            padding.__before = __specs.__width.wrapping_sub(size) as usize;
            __out_it = __fill(__out_it, __specs.__width.wrapping_sub(size) as usize, b'0' as i8);
        }
    } else {
        if __specs.__width > size {
            // Determine padding and write padding.
            padding = __padding_size(size as usize, __specs.__width as usize, __specs.__alignment());
            __out_it = __fill_code_point(__out_it, padding.__before, __specs.__fill);
        }
        // Write [sign][prefix].
        __out_it = crate::lib::format::__copy::<__wrap_iter<*mut i8>>(__begin, __first, __out_it);
    }
    let mut r = string::rbegin_mut(__grouping);
    let e = string::rend(__grouping).sub(1);
    // The output is divided in small groups of numbers to write:
    // - A group before the first separator.
    // - A separator and a group, repeated for the number of separators.
    // - A group after the last separator.
    // This loop achieves that process by testing the termination condition
    // midway in the loop.
    //
    // TODO FMT This loop evaluates the loop invariant `__parser.__type !=
    // _Flags::_Type::__hexadecimal_upper_case` for every iteration. (This test
    // happens in the __write call.) Benchmark whether making two loops and
    // hoisting the invariant is worth the effort.
    loop {
        if __specs.__std.__type == __type_::HEXADECIMAL_UPPER_CASE {
            __last = __first.add(*r.deref() as isize);
            __out_it = __transform(__first, __last, __out_it, Some(__hex_to_upper));
            __first = __last;
        } else {
            __out_it = __copy_first_wrap_iter(__first, *r.deref() as usize, __out_it);
            __wrap_iter::<*mut i8>::add_assign(&raw mut __first, *r.deref() as isize);
        }
        if eq_reverse_iterator::<i8>(r, e) {
            break;
        }
        reverse_iterator::<__wrap_iter<*mut i8>>::inc_2(&raw mut r);
        back_insert_iterator::<__output_buffer>::assign_copy::<i8>(
            back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                &raw mut __out_it,
                0,
            )),
            __sep,
        );
    }
    __fill_code_point(__out_it, padding.__after, __specs.__fill)
}

pub unsafe fn __format_integer_with_negative_u128(
    __value: u128,
    __ctx: *mut format_context,
    __specs: __parsed_specifications,
    __negative: bool,
) -> back_insert_iterator<__output_buffer> {
    match __specs.__std.__type {
        __type_::BINARY_LOWER_CASE => {
            rt::local!(array, array<i8, 131>);
            __format_integer::<u128>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 131>::begin_mut(array),
                array::<i8, 131>::end_mut(array),
                c"0b".as_ptr(),
                2,
            )
        }
        __type_::BINARY_UPPER_CASE => {
            rt::local!(array, array<i8, 131>);
            __format_integer::<u128>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 131>::begin_mut(array),
                array::<i8, 131>::end_mut(array),
                c"0B".as_ptr(),
                2,
            )
        }
        __type_::OCTAL => {
            // Octal is special; if __value == 0 there's no prefix.
            rt::local!(array, array<i8, 45>);
            __format_integer::<u128>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 45>::begin_mut(array),
                array::<i8, 45>::end_mut(array),
                if __value != 0 { c"0".as_ptr() } else { std::ptr::null::<i8>() },
                8,
            )
        }
        __type_::DEFAULT | __type_::DECIMAL => {
            rt::local!(array, array<i8, 40>);
            __format_integer::<u128>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 40>::begin_mut(array),
                array::<i8, 40>::end_mut(array),
                std::ptr::null::<i8>(),
                10,
            )
        }
        __type_::HEXADECIMAL_LOWER_CASE => {
            rt::local!(array, array<i8, 35>);
            __format_integer::<u128>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 35>::begin_mut(array),
                array::<i8, 35>::end_mut(array),
                c"0x".as_ptr(),
                16,
            )
        }
        __type_::HEXADECIMAL_UPPER_CASE => {
            rt::local!(array, array<i8, 35>);
            __format_integer::<u128>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 35>::begin_mut(array),
                array::<i8, 35>::end_mut(array),
                c"0X".as_ptr(),
                16,
            )
        }
        _ => __libcpp_unreachable(),
    }
}

pub unsafe fn __format_integer_with_negative_u32(
    __value: u32,
    __ctx: *mut format_context,
    __specs: __parsed_specifications,
    __negative: bool,
) -> back_insert_iterator<__output_buffer> {
    match __specs.__std.__type {
        __type_::BINARY_LOWER_CASE => {
            rt::local!(array, array<i8, 35>);
            __format_integer::<u32>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 35>::begin_mut(array),
                array::<i8, 35>::end_mut(array),
                c"0b".as_ptr(),
                2,
            )
        }
        __type_::BINARY_UPPER_CASE => {
            rt::local!(array, array<i8, 35>);
            __format_integer::<u32>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 35>::begin_mut(array),
                array::<i8, 35>::end_mut(array),
                c"0B".as_ptr(),
                2,
            )
        }
        __type_::OCTAL => {
            // Octal is special; if __value == 0 there's no prefix.
            rt::local!(array, array<i8, 13>);
            __format_integer::<u32>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 13>::begin_mut(array),
                array::<i8, 13>::end_mut(array),
                if __value != 0 { c"0".as_ptr() } else { std::ptr::null::<i8>() },
                8,
            )
        }
        __type_::DEFAULT | __type_::DECIMAL => {
            rt::local!(array, array<i8, 11>);
            __format_integer::<u32>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 11>::begin_mut(array),
                array::<i8, 11>::end_mut(array),
                std::ptr::null::<i8>(),
                10,
            )
        }
        __type_::HEXADECIMAL_LOWER_CASE => {
            rt::local!(array, array<i8, 11>);
            __format_integer::<u32>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 11>::begin_mut(array),
                array::<i8, 11>::end_mut(array),
                c"0x".as_ptr(),
                16,
            )
        }
        __type_::HEXADECIMAL_UPPER_CASE => {
            rt::local!(array, array<i8, 11>);
            __format_integer::<u32>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 11>::begin_mut(array),
                array::<i8, 11>::end_mut(array),
                c"0X".as_ptr(),
                16,
            )
        }
        _ => __libcpp_unreachable(),
    }
}

pub unsafe fn __format_integer_with_negative_usize(
    __value: usize,
    __ctx: *mut format_context,
    __specs: __parsed_specifications,
    __negative: bool,
) -> back_insert_iterator<__output_buffer> {
    match __specs.__std.__type {
        __type_::BINARY_LOWER_CASE => {
            rt::local!(array, array<i8, 67>);
            __format_integer::<usize>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 67>::begin_mut(array),
                array::<i8, 67>::end_mut(array),
                c"0b".as_ptr(),
                2,
            )
        }
        __type_::BINARY_UPPER_CASE => {
            rt::local!(array, array<i8, 67>);
            __format_integer::<usize>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 67>::begin_mut(array),
                array::<i8, 67>::end_mut(array),
                c"0B".as_ptr(),
                2,
            )
        }
        __type_::OCTAL => {
            // Octal is special; if __value == 0 there's no prefix.
            rt::local!(array, array<i8, 24>);
            __format_integer::<usize>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 24>::begin_mut(array),
                array::<i8, 24>::end_mut(array),
                if __value != 0 { c"0".as_ptr() } else { std::ptr::null::<i8>() },
                8,
            )
        }
        __type_::DEFAULT | __type_::DECIMAL => {
            rt::local!(array, array<i8, 21>);
            __format_integer::<usize>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 21>::begin_mut(array),
                array::<i8, 21>::end_mut(array),
                std::ptr::null::<i8>(),
                10,
            )
        }
        __type_::HEXADECIMAL_LOWER_CASE => {
            rt::local!(array, array<i8, 19>);
            __format_integer::<usize>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 19>::begin_mut(array),
                array::<i8, 19>::end_mut(array),
                c"0x".as_ptr(),
                16,
            )
        }
        __type_::HEXADECIMAL_UPPER_CASE => {
            rt::local!(array, array<i8, 19>);
            __format_integer::<usize>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 19>::begin_mut(array),
                array::<i8, 19>::end_mut(array),
                c"0X".as_ptr(),
                16,
            )
        }
        _ => __libcpp_unreachable(),
    }
}

pub unsafe fn __format_integer_i128(
    __value: i128,
    __ctx: *mut format_context,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - alternate form may insert a prefix string.
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a positive unsigned value.
    // The function @ref __insert_sign will a '-' when the value was negative.
    let mut r = __to_unsigned_like(__value);
    let negative = __value < 0;
    if negative {
        r = __complement(r);
    }
    __format_integer_with_negative_u128(r, __ctx, __specs, negative)
}

pub unsafe fn __format_integer_i32(
    __value: i32,
    __ctx: *mut format_context,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - alternate form may insert a prefix string.
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a positive unsigned value.
    // The function @ref __insert_sign will a '-' when the value was negative.
    let mut r = __to_unsigned_like_i32(__value);
    let negative = __value < 0;
    if negative {
        r = charconv::__complement(r);
    }
    __format_integer_with_negative_u32(r, __ctx, __specs, negative)
}

pub unsafe fn __format_integer_isize(
    __value: isize,
    __ctx: *mut format_context,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - alternate form may insert a prefix string.
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a positive unsigned value.
    // The function @ref __insert_sign will a '-' when the value was negative.
    let mut r = type_traits::__to_unsigned_like(__value);
    let negative = __value < 0;
    if negative {
        r = __complement_usize(r);
    }
    __format_integer_with_negative_usize(r, __ctx, __specs, negative)
}

pub unsafe fn __format_bool(
    __value: bool,
    __ctx: *mut format_context,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    if __specs.__std.__locale_specific_form() {
        let np: *const numpunct = {
            rt::temp!(t, locale);
            format_context::locale(t.p(), __ctx);
            use_facet(t.live())
        };
        let mut str_ = rt::room!(string);
        if __value {
            numpunct::truename(&raw mut str_, np);
        } else {
            numpunct::falsename(&raw mut str_, np);
        }
        let _str = rt::guard(&raw mut str_);
        return __write_string_no_precision(
            string::to_string_view(&raw const str_),
            format_context::out(__ctx),
            __specs,
        );
    }
    let mut str_: string_view = if __value { *BOOL_STRINGS_TRUE.p() } else { *BOOL_STRINGS_FALSE.p() };
    crate::lib::format::__write::<*const i8>(str_.begin(), str_.end(), format_context::out(__ctx), __specs)
}

/// Copy wrapper.
///
/// This uses a "mass output function" of __format::__output_buffer when possible.
pub unsafe fn __copy(
    __str: string_view,
    __out_it: back_insert_iterator<__output_buffer>,
) -> back_insert_iterator<__output_buffer> {
    __output_buffer::__copy(__out_it.__get_container(), __str);
    __out_it
}

pub unsafe fn __copy_first(
    __first: *mut i8,
    __n: usize,
    __out_it: back_insert_iterator<__output_buffer>,
) -> back_insert_iterator<__output_buffer> {
    __copy(string_view::with_s(__first, __n), __out_it)
}

pub unsafe fn __copy_first_wrap_iter(
    __first: __wrap_iter<*mut i8>,
    __n: usize,
    __out_it: back_insert_iterator<__output_buffer>,
) -> back_insert_iterator<__output_buffer> {
    __copy(string_view::with_s(to_address::<*mut i8>(__first), __n), __out_it)
}

/// Transform wrapper.
///
/// This uses a "mass output function" of __format::__output_buffer when possible.
pub unsafe fn __transform(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __out_it: back_insert_iterator<__output_buffer>,
    __operation: Option<unsafe fn(i8) -> i8>,
) -> back_insert_iterator<__output_buffer> {
    __output_buffer::__transform(__out_it.__get_container(), __first, __last, __operation);
    __out_it
}

/// Fill wrapper.
///
/// This uses a "mass output function" of __format::__output_buffer when possible.
pub unsafe fn __fill(
    __out_it: back_insert_iterator<__output_buffer>,
    __n: usize,
    __value: i8,
) -> back_insert_iterator<__output_buffer> {
    __output_buffer::__fill(__out_it.__get_container(), __n, __value);
    __out_it
}

pub unsafe fn __fill_code_point(
    mut __out_it: back_insert_iterator<__output_buffer>,
    __n: usize,
    mut __value: __code_point,
) -> back_insert_iterator<__output_buffer> {
    let bytes = countl_one(__value.__data[0] as u8) as usize;
    if bytes == 0 {
        return __fill(__out_it, __n, __value.__data[0]);
    }
    for _ in 0..__n {
        __out_it = crate::lib::format::__copy::<*mut i8>(
            &raw mut __value.__data[0],
            (&raw mut __value.__data[0]).add(bytes),
            __out_it,
        );
    }
    __out_it
}

/// Writes the input to the output with the required padding.
///
/// Since the output column width is specified the function can be used for
/// ASCII and Unicode output.
///
/// \pre \a __size <= \a __width. Using this function when this pre-condition
///      doesn't hold incurs an unwanted overhead.
///
/// \param __str       The string to write.
/// \param __out_it    The output iterator to write to.
/// \param __specs     The parsed formatting specifications.
/// \param __size      The (estimated) output column width. When the elements
///                    to be written are ASCII the following condition holds
///                    \a __size == \a __last - \a __first.
///
/// \returns           An iterator pointing beyond the last element written.
///
/// \note The type of the elements in range [\a __first, \a __last) can differ
/// from the type of \a __specs. Integer output uses \c std::to_chars for its
/// conversion, which means the [\a __first, \a __last) always contains elements
/// of the type \c char.
pub unsafe fn __write(
    __str: string_view,
    mut __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
    __size: isize,
) -> back_insert_iterator<__output_buffer> {
    if __size >= __specs.__width as isize {
        return __copy(__str, __out_it);
    }
    let padding = __padding_size(__size as usize, __specs.__width as usize, __specs.__std.__alignment());
    __out_it = __fill_code_point(__out_it, padding.__before, __specs.__fill);
    __out_it = __copy(__str, __out_it);
    __fill_code_point(__out_it, padding.__after, __specs.__fill)
}

pub unsafe fn __write_first_with_size_i8(
    __first: *mut i8,
    __last: *mut i8,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
    __size: isize,
) -> back_insert_iterator<__output_buffer> {
    rt::check!(
        __first <= __last,
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:233: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write(string_view::with_begin(__first, __last), __out_it, __specs, __size)
}

pub unsafe fn __write_first_with_size_str(
    __first: *const i8,
    __last: *const i8,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
    __size: isize,
) -> back_insert_iterator<__output_buffer> {
    rt::check!(
        __first <= __last,
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:233: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write(string_view::with_begin_str(__first, __last), __out_it, __specs, __size)
}

/// \overload
///
/// Calls the function above where \a __size = \a __last - \a __first.
pub unsafe fn __write_first_i8(
    __first: *mut i8,
    __last: *mut i8,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    rt::check!(
        __first <= __last,
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:246: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_first_with_size_i8(__first, __last, __out_it, __specs, rt::ptr_diff(__last, __first))
}

pub unsafe fn __write_first_str(
    __first: *const i8,
    __last: *const i8,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    rt::check!(
        __first <= __last,
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:246: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_first_with_size_str(__first, __last, __out_it, __specs, rt::ptr_diff(__last, __first))
}

pub unsafe fn __write_transformed(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
    __op: Option<unsafe fn(i8) -> i8>,
) -> back_insert_iterator<__output_buffer> {
    rt::check!(
        le_2(cmp_ptr::<i8>(__first, __last), CmpUnspecifiedParam { _empty: 0 }),
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:260: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    let size = sub_wrap_iter_ptr_ptr::<i8>(__last, __first);
    if size >= __specs.__width as isize {
        return __transform(__first, __last, __out_it, __op);
    }
    let padding = __padding_size(size as usize, __specs.__width as usize, __specs.__alignment());
    __out_it = __fill_code_point(__out_it, padding.__before, __specs.__fill);
    __out_it = __transform(__first, __last, __out_it, __op);
    __fill_code_point(__out_it, padding.__after, __specs.__fill)
}

/// Writes a string using format's width estimation algorithm.
///
/// \pre !__specs.__has_precision()
///
/// \note When \c _LIBCPP_HAS_UNICODE is false the function assumes the input is ASCII.
pub unsafe fn __write_string_no_precision(
    __str: string_view,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // No padding -> copy the string
    if !__specs.__has_width() {
        return __copy(__str, __out_it);
    }
    // Note when the estimated width is larger than size there's no padding. So
    // there's no reason to get the real size when the estimate is larger than or
    // equal to the minimum field width.
    let size = __estimate_column_width(__str, __specs.__width as usize, __column_width_rounding_::UP).__width;
    __write(__str, __out_it, __specs, size as isize)
}

pub unsafe fn __truncate(__str: *mut string_view, __precision: i32) -> i32 {
    let result = __estimate_column_width(*__str, __precision as usize, __column_width_rounding_::DOWN);
    *__str = string_view::with_begin_str_wrap_iter((*__str).begin(), result.__last);
    result.__width as i32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_pointer {
    pub __parser: __parser,
}

impl __formatter_pointer {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser: __parser::new() } }

    #[inline]
    pub unsafe fn parse(this: *mut Self, __ctx: *mut format_parse_context) -> __wrap_iter<*const i8> {
        let result = __parser::__parse(&raw mut (*this).__parser, __ctx, FIELDS_POINTER);
        __process_display_type_pointer((*this).__parser.base.__type, c"a pointer".as_ptr());
        result
    }

    #[inline]
    pub unsafe fn format(
        self,
        __ptr: *const rt::c_void,
        __ctx: *mut format_context,
    ) -> back_insert_iterator<__output_buffer> {
        let mut specs = self.__parser.__get_parsed_std_specifications(__ctx);
        specs.__std.set___alternate_form(true);
        specs.__std.__type = if specs.__std.__type == __type_::POINTER_UPPER_CASE {
            __type_::HEXADECIMAL_UPPER_CASE
        } else {
            __type_::HEXADECIMAL_LOWER_CASE
        };
        __format_integer_with_negative_usize(__ptr as usize, __ctx, specs, false)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterPtrVoid {
    pub base: __formatter_pointer,
}

impl FormatterPtrVoid {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_pointer::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_string {
    pub __parser: __parser,
}

impl __formatter_string {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __parser: __parser::from_i8({
                let mut v = rt::room!(__parser_data);
                v.bits_0 = 0;
                v.set___alignment(__alignment_::LEFT);
                v.__type = __type_::DEFAULT;
                v.bits_2 = 0;
                v.bits_3 = 0;
                v.__width = 0;
                v.__precision = -1;
                v.__fill = __code_point { __data: [b' ' as i8, 0, 0, 0] };
                v
            }),
        }
    }

    #[inline]
    pub unsafe fn parse(this: *mut Self, __ctx: *mut format_parse_context) -> __wrap_iter<*const i8> {
        let result = __parser::__parse(&raw mut (*this).__parser, __ctx, FIELDS_STRING);
        __process_display_type_string((*this).__parser.base.__type);
        result
    }

    #[inline]
    pub unsafe fn format(
        self,
        __str: string_view,
        __ctx: *mut format_context,
    ) -> back_insert_iterator<__output_buffer> {
        __write_string(__str, format_context::out(__ctx), self.__parser.__get_parsed_std_specifications(__ctx))
    }
}

/// Formatter const char*.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterPtrStr {
    pub base: __formatter_string,
}

impl FormatterPtrStr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_string::new() } }

    #[inline]
    pub unsafe fn format(self, __str: *const i8, __ctx: *mut format_context) -> back_insert_iterator<__output_buffer> {
        // Converting the input to a basic_string_view means the data is looped over twice;
        // - once to determine the length, and
        // - once to process the data.
        //
        // This sounds slower than writing the output directly. However internally
        // the output algorithms have optimizations for "bulk" operations, which
        // makes this faster than a single-pass character-by-character output.
        self.base.format(string_view::from_s(__str), __ctx)
    }
}

/// Formatter std::string_view.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterBasicStringView {
    pub base: __formatter_string,
}

impl FormatterBasicStringView {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_string::new() } }

    #[inline]
    pub unsafe fn format(
        self,
        __str: string_view,
        __ctx: *mut format_context,
    ) -> back_insert_iterator<__output_buffer> {
        // Drop _Traits to have one std::basic_string_view formatter.
        self.base.format(string_view::with_s(__str.data(), __str.size()), __ctx)
    }
}

#[inline]
pub unsafe fn __format_spec_parse_arg_id(
    __begin: __wrap_iter<*const i8>,
    __end: __wrap_iter<*const i8>,
    __ctx: *mut format_parse_context,
) -> __parse_number_result {
    // This function is a wrapper to call the real parser. But it does the
    // validation for the pre-conditions and post-conditions.
    if eq_wrap_iter_wrap_iter::<i8>(__begin, __end) {
        __throw_format_error(c"End of input while parsing an argument index".as_ptr());
    }
    let mut r = __parse_arg_id(__begin, __end, __ctx);
    if eq_wrap_iter_wrap_iter::<i8>(r.__last, __end) || *r.__last.deref() as u8 != b'}' {
        __throw_format_error(c"The argument index is invalid".as_ptr());
    }
    __wrap_iter::<*const i8>::inc(&raw mut r.__last);
    r
}

#[inline]
pub unsafe fn __substitute_arg_id(__format_arg: basic_format_arg) -> u32 {
    // [format.string.std]/8
    //   If the corresponding formatting argument is not of integral type...
    // This wording allows char and bool too. LWG-3720 changes the wording to
    //    If the corresponding formatting argument is not of standard signed or
    //    unsigned integer type,
    // This means the 128-bit will not be valid anymore.
    // TODO FMT Verify this resolution is accepted and add a test to verify
    //          128-bit integrals fail and switch to visit_format_arg.
    __visit_format_arg_substitute_arg_id_closure(&mut SubstituteArgIdClosure { _empty: 0 }, __format_arg)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubstituteArgIdClosure {
    pub _empty: u8,
}

impl SubstituteArgIdClosure {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, __arg: i32) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        //
        if __arg < 0 {
            __throw_format_error(c"An argument index may not have a negative value".as_ptr());
        }
        if __arg as u32 > NUMBER_MAX {
            __throw_format_error(c"The value of the argument index exceeds its maximum value".as_ptr());
        }
        __arg as u32
    }

    #[inline]
    pub unsafe fn call_i64(this: *const Self, __arg: i64) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        //
        if __arg < 0 {
            __throw_format_error(c"An argument index may not have a negative value".as_ptr());
        }
        if __arg > NUMBER_MAX as i64 {
            __throw_format_error(c"The value of the argument index exceeds its maximum value".as_ptr());
        }
        __arg as u32
    }

    #[inline]
    pub unsafe fn call_monostate(this: *const Self, __arg: monostate) -> u32 {
        __throw_format_error(c"The argument index value is too large for the number of arguments supplied".as_ptr())
    }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, __arg: u32) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        //
        if __arg > NUMBER_MAX {
            __throw_format_error(c"The value of the argument index exceeds its maximum value".as_ptr());
        }
        __arg
    }

    #[inline]
    pub unsafe fn call_u64(this: *const Self, __arg: u64) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        //
        if __arg > NUMBER_MAX as u64 {
            __throw_format_error(c"The value of the argument index exceeds its maximum value".as_ptr());
        }
        __arg as u32
    }
}

/// Contains the parsed formatting specifications.
///
/// This contains information for both the std-format-spec and the
/// chrono-format-spec. This results in some unused members for both
/// specifications. However these unused members don't increase the size
/// of the structure.
///
/// This struct doesn't cross ABI boundaries so its layout doesn't need to be
/// kept stable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __parsed_specifications {
    pub __std: __std,
    /// The requested width.
    ///
    /// When the format-spec used an arg-id for this field it has already been
    /// replaced with the value of that arg-id.
    pub __width: i32,
    /// The requested precision.
    ///
    /// When the format-spec used an arg-id for this field it has already been
    /// replaced with the value of that arg-id.
    pub __precision: i32,
    pub __fill: __code_point,
}

impl __parsed_specifications {
    /// The field __alignment_ is the first element in __std_ and __chrono_.
    /// This allows the code to always inspect this value regards which member
    /// of the union is the active member [class.union.general]/2.
    ///
    /// This is needed since the generic output routines handle the alignment of
    /// the output.
    #[inline(always)]
    pub unsafe fn __alignment(&self) -> __alignment {
        rt::bits_get_wide((&raw const self.__std).cast(), 0, 3) as __alignment
    }

    #[inline(always)]
    pub unsafe fn set___alignment(&mut self, value: __alignment) {
        rt::bits_set_wide((&raw mut self.__std).cast(), 0, 3, value as u64)
    }

    #[inline(always)]
    pub unsafe fn __chrono(&self) -> *mut __chrono { &raw const self.__std as *mut __chrono }
}

impl __parsed_specifications {
    #[inline]
    pub unsafe fn __has_width(self) -> bool { self.__width > 0 }

    #[inline]
    pub unsafe fn __has_precision(self) -> bool { self.__precision >= 0 }
}

/// The parser for the std-format-spec.
///
/// Note this class is a member of std::formatter specializations. It's
/// expected developers will create their own formatter specializations that
/// inherit from the std::formatter specializations. This means this class
/// must be ABI stable. To aid the stability the unused bits in the class are
/// set to zero. That way they can be repurposed if a future revision of the
/// Standards adds new fields to std-format-spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __parser {
    pub base: __parser_data,
}

impl __parser {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __parser_data::new() } }

    #[inline]
    pub unsafe fn from_i8(__data: __parser_data) -> Self { Self { base: __data } }

    /// Parses the format specification.
    ///
    /// Depending on whether the parsing is done compile-time or run-time
    /// the method slightly differs.
    /// - Only parses a field when it is in the __fields. Accepting all
    ///   fields and then validating the valid ones has a performance impact.
    ///   This is faster but gives slighly worse error messages.
    /// - At compile-time when a field is not accepted the parser will still
    ///   parse it and give an error when it's present. This gives a more
    ///   accurate error.
    /// The idea is that most times the format instead of the vformat
    /// functions are used. In that case the error will be detected during
    /// compilation and there is no need to pay for the run-time overhead.
    #[inline]
    pub unsafe fn __parse(
        this: *mut Self,
        __ctx: *mut format_parse_context,
        __fields: __fields,
    ) -> __wrap_iter<*const i8> {
        let mut begin = format_parse_context::begin(__ctx);
        let end = format_parse_context::end(__ctx);
        if eq_wrap_iter_wrap_iter::<i8>(begin, end)
            || *begin.deref() as u8 == b'}'
            || (__fields.__use_range_fill() != 0 && *begin.deref() as u8 == b':')
        {
            return begin;
        }
        if Self::__parse_fill_align(this, &raw mut begin, end) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
            return begin;
        }
        if __fields.__sign() != 0 {
            if Self::__parse_sign(this, &raw mut begin) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                return begin;
            }
        }
        if __fields.__alternate_form() != 0 {
            if Self::__parse_alternate_form(this, &raw mut begin) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                return begin;
            }
        }
        if __fields.__zero_padding() != 0 {
            if Self::__parse_zero_padding(this, &raw mut begin) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                return begin;
            }
        }
        if Self::__parse_width(this, &raw mut begin, end, __ctx) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
            return begin;
        }
        if __fields.__precision() != 0 {
            if Self::__parse_precision(this, &raw mut begin, end, __ctx) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                return begin;
            }
        }
        if __fields.__locale_specific_form() != 0 {
            if Self::__parse_locale_specific_form(this, &raw mut begin) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                return begin;
            }
        }
        if __fields.__clear_brackets() != 0 {
            if Self::__parse_clear_brackets(this, &raw mut begin) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                return begin;
            }
        }
        if __fields.__type() != 0 {
            Self::__parse_type(this, &raw mut begin);
        }
        if __fields.__consume_all() == 0 {
            return begin;
        }
        if !eq_wrap_iter_wrap_iter::<i8>(begin, end) && *begin.deref() as u8 != b'}' {
            __throw_format_error(c"The format specifier should consume the input or end with a '}'".as_ptr());
        }
        begin
    }

    /// Validates the selected the parsed data.
    ///
    /// The valid fields in the parser may depend on the display type
    /// selected. But the type is the last optional field, so by the time
    /// it's known an option can't be used, it already has been parsed.
    /// This does the validation again.
    ///
    /// For example an integral may have a sign, zero-padding, or alternate
    /// form when the type option is not 'c'. So the generic approach is:
    ///
    /// typename _ParseContext::iterator __result = __parser_.__parse(__ctx, __format_spec::__fields_integral);
    /// if (__parser.__type_ == __format_spec::__type::__char) {
    ///   __parser.__validate((__format_spec::__fields_bool, "an integer");
    ///   ... // more char adjustments
    /// } else {
    ///   ... // validate an integral type.
    /// }
    ///
    /// For some types all valid options need a second validation run, like
    /// boolean types.
    ///
    /// Depending on whether the validation is done at compile-time or
    /// run-time the error differs
    /// - run-time the exception is thrown and contains the type of field
    ///   being validated.
    /// - at compile-time the line with `std::__throw_format_error` is shown
    ///   in the output. In that case it's important for the error to be on one
    ///   line.
    /// Note future versions of C++ may allow better compile-time error
    /// reporting.
    #[inline]
    pub unsafe fn __validate(self, __fields: __fields, __id: *const i8, __type_mask: u32) {
        if __fields.__sign() == 0 && self.base.__sign() != __sign_::DEFAULT {
            __throw_invalid_option_format_error(__id, c"sign".as_ptr());
        }
        if __fields.__alternate_form() == 0 && self.base.__alternate_form() {
            __throw_invalid_option_format_error(__id, c"alternate form".as_ptr());
        }
        if __fields.__zero_padding() == 0 && self.base.__alignment() == __alignment_::ZERO_PADDING {
            __throw_invalid_option_format_error(__id, c"zero-padding".as_ptr());
        }
        if __fields.__precision() == 0 && self.base.__precision != -1 {
            // Works both when the precision has a value or an arg-id.
            __throw_invalid_option_format_error(__id, c"precision".as_ptr());
        }
        if __fields.__locale_specific_form() == 0 && self.base.__locale_specific_form() {
            __throw_invalid_option_format_error(__id, c"locale-specific form".as_ptr());
        }
        if (__create_type_mask(self.base.__type) & __type_mask) == 0 {
            __throw_invalid_type_format_error(__id);
        }
    }

    /// \returns the `__parsed_specifications` with the resolved dynamic sizes..
    #[inline]
    pub unsafe fn __get_parsed_std_specifications(self, __ctx: *mut format_context) -> __parsed_specifications {
        __parsed_specifications {
            __std: {
                let mut v = rt::room!(__std);
                v.bits = 0;
                v.set___alignment(self.base.__alignment());
                v.set___sign(self.base.__sign());
                v.set___alternate_form(self.base.__alternate_form());
                v.set___locale_specific_form(self.base.__locale_specific_form());
                v.__type = self.base.__type;
                v
            },
            __width: self.__get_width(__ctx),
            __precision: self.__get_precision(__ctx),
            __fill: self.base.__fill,
        }
    }

    #[inline]
    pub unsafe fn __parse_alignment(this: *mut Self, __c: i8) -> bool {
        match __c {
            60 => {
                (*this).base.set___alignment(__alignment_::LEFT);
                return true;
            }
            94 => {
                (*this).base.set___alignment(__alignment_::CENTER);
                return true;
            }
            62 => {
                (*this).base.set___alignment(__alignment_::RIGHT);
                return true;
            }
            _ => {}
        }
        false
    }

    #[inline]
    pub unsafe fn __validate_fill_character(this: *mut Self, __fill: i8) {
        // The forbidden fill characters all code points formed from a single code unit, thus the
        // check can be omitted when more code units are used.
        if __fill as u8 == b'{' {
            __throw_format_error(c"The fill option contains an invalid value".as_ptr());
        }
    }

    /// range-fill and tuple-fill are identical
    #[inline]
    pub unsafe fn __parse_fill_align(
        this: *mut Self,
        __begin: *mut __wrap_iter<*const i8>,
        __end: __wrap_iter<*const i8>,
    ) -> bool {
        rt::check!(!eq_wrap_iter_wrap_iter::<i8>(*__begin, __end), __libcpp_verbose_abort(c"%s".as_ptr(), c"parser_std_format_spec.h:521: libc++ Hardening assertion __begin != __end failed: when called with an empty input the function will cause undefined behavior by evaluating data not in the input\n".as_ptr()));
        let mut view = __code_point_view::new(*__begin, __end);
        let consumed = __code_point_view::__consume(&raw mut view);
        if consumed.__status() != __consume_result::OK {
            __throw_format_error(c"The format specifier contains malformed Unicode characters".as_ptr());
        }
        if lt_strong_ordering_2(cmp::<i8>(view.__position(), __end), CmpUnspecifiedParam { _empty: 0 })
            && Self::__parse_alignment(this, *view.__position().deref())
        {
            let code_units = sub_wrap_iter::<i8>(view.__position(), *__begin);
            if code_units == 1 {
                // The forbidden fill characters all are code points encoded
                // in one code unit, thus the check can be omitted when more
                // code units are used.
                Self::__validate_fill_character(this, *(*__begin).deref());
            }
            algorithm::copy_n_str(*__begin, code_units, &raw mut (*this).base.__fill.__data[0]);
            __wrap_iter::<*const i8>::add_assign(__begin, code_units.wrapping_add(1));
            return true;
        }
        if !Self::__parse_alignment(this, *(*__begin).deref()) {
            return false;
        }
        __wrap_iter::<*const i8>::inc(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_sign(this: *mut Self, __begin: *mut __wrap_iter<*const i8>) -> bool {
        match *(*__begin).deref() {
            45 => {
                (*this).base.set___sign(__sign_::MINUS);
            }
            43 => {
                (*this).base.set___sign(__sign_::PLUS);
            }
            32 => {
                (*this).base.set___sign(__sign_::SPACE);
            }
            _ => return false,
        }
        __wrap_iter::<*const i8>::inc(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_alternate_form(this: *mut Self, __begin: *mut __wrap_iter<*const i8>) -> bool {
        if *(*__begin).deref() as u8 != b'#' {
            return false;
        }
        (*this).base.set___alternate_form(true);
        __wrap_iter::<*const i8>::inc(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_zero_padding(this: *mut Self, __begin: *mut __wrap_iter<*const i8>) -> bool {
        if *(*__begin).deref() as u8 != b'0' {
            return false;
        }
        if (*this).base.__alignment() == __alignment_::DEFAULT {
            (*this).base.set___alignment(__alignment_::ZERO_PADDING);
        }
        __wrap_iter::<*const i8>::inc(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_width(
        this: *mut Self,
        __begin: *mut __wrap_iter<*const i8>,
        __end: __wrap_iter<*const i8>,
        __ctx: *mut format_parse_context,
    ) -> bool {
        if *(*__begin).deref() as u8 == b'0' {
            __throw_format_error(c"The width option should not have a leading zero".as_ptr());
        }
        if *(*__begin).deref() as u8 == b'{' {
            let r = __format_spec_parse_arg_id(*__wrap_iter::<*const i8>::inc(__begin), __end, __ctx);
            (*this).base.set___width_as_arg(true);
            (*this).base.__width = r.__value as i32;
            *__begin = r.__last;
            return true;
        }
        if *(*__begin).deref() < b'0' as i8 || *(*__begin).deref() > b'9' as i8 {
            return false;
        }
        let r = __parse_number(*__begin, __end);
        (*this).base.__width = r.__value as i32;
        *__begin = r.__last;
        true
    }

    #[inline]
    pub unsafe fn __parse_precision(
        this: *mut Self,
        __begin: *mut __wrap_iter<*const i8>,
        __end: __wrap_iter<*const i8>,
        __ctx: *mut format_parse_context,
    ) -> bool {
        if *(*__begin).deref() as u8 != b'.' {
            return false;
        }
        __wrap_iter::<*const i8>::inc(__begin);
        if eq_wrap_iter_wrap_iter::<i8>(*__begin, __end) {
            __throw_format_error(c"End of input while parsing format specifier precision".as_ptr());
        }
        if *(*__begin).deref() as u8 == b'{' {
            let arg_id = __format_spec_parse_arg_id(*__wrap_iter::<*const i8>::inc(__begin), __end, __ctx);
            (*this).base.set___precision_as_arg(true);
            (*this).base.__precision = arg_id.__value as i32;
            *__begin = arg_id.__last;
            return true;
        }
        if *(*__begin).deref() < b'0' as i8 || *(*__begin).deref() > b'9' as i8 {
            __throw_format_error(c"The precision option does not contain a value or an argument index".as_ptr());
        }
        let r = __parse_number(*__begin, __end);
        (*this).base.__precision = r.__value as i32;
        (*this).base.set___precision_as_arg(false);
        *__begin = r.__last;
        true
    }

    #[inline]
    pub unsafe fn __parse_locale_specific_form(this: *mut Self, __begin: *mut __wrap_iter<*const i8>) -> bool {
        if *(*__begin).deref() as u8 != b'L' {
            return false;
        }
        (*this).base.set___locale_specific_form(true);
        __wrap_iter::<*const i8>::inc(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_clear_brackets(this: *mut Self, __begin: *mut __wrap_iter<*const i8>) -> bool {
        if *(*__begin).deref() as u8 != b'n' {
            return false;
        }
        (*this).base.set___clear_brackets(true);
        __wrap_iter::<*const i8>::inc(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_type(this: *mut Self, __begin: *mut __wrap_iter<*const i8>) {
        // Determines the type. It does not validate whether the selected type is
        // valid. Most formatters have optional fields that are only allowed for
        // certain types. These parsers need to do validation after the type has
        // been parsed. So its easier to implement the validation for all types in
        // the specific parse function.
        match *(*__begin).deref() as u8 {
            b'A' => {
                (*this).base.__type = __type_::HEXFLOAT_UPPER_CASE;
            }
            b'B' => {
                (*this).base.__type = __type_::BINARY_UPPER_CASE;
            }
            b'E' => {
                (*this).base.__type = __type_::SCIENTIFIC_UPPER_CASE;
            }
            b'F' => {
                (*this).base.__type = __type_::FIXED_UPPER_CASE;
            }
            b'G' => {
                (*this).base.__type = __type_::GENERAL_UPPER_CASE;
            }
            b'X' => {
                (*this).base.__type = __type_::HEXADECIMAL_UPPER_CASE;
            }
            b'a' => {
                (*this).base.__type = __type_::HEXFLOAT_LOWER_CASE;
            }
            b'b' => {
                (*this).base.__type = __type_::BINARY_LOWER_CASE;
            }
            b'c' => {
                (*this).base.__type = __type_::CHAR;
            }
            b'd' => {
                (*this).base.__type = __type_::DECIMAL;
            }
            b'e' => {
                (*this).base.__type = __type_::SCIENTIFIC_LOWER_CASE;
            }
            b'f' => {
                (*this).base.__type = __type_::FIXED_LOWER_CASE;
            }
            b'g' => {
                (*this).base.__type = __type_::GENERAL_LOWER_CASE;
            }
            b'o' => {
                (*this).base.__type = __type_::OCTAL;
            }
            b'p' => {
                (*this).base.__type = __type_::POINTER_LOWER_CASE;
            }
            b'P' => {
                (*this).base.__type = __type_::POINTER_UPPER_CASE;
            }
            b's' => {
                (*this).base.__type = __type_::STRING;
            }
            b'x' => {
                (*this).base.__type = __type_::HEXADECIMAL_LOWER_CASE;
            }
            _ => return,
        }
        __wrap_iter::<*const i8>::inc(__begin);
    }

    #[inline]
    pub unsafe fn __get_width(self, __ctx: *mut format_context) -> i32 {
        if !self.base.__width_as_arg() {
            return self.base.__width;
        }
        __substitute_arg_id(format_context::arg(__ctx, self.base.__width as usize)) as i32
    }

    #[inline]
    pub unsafe fn __get_precision(self, __ctx: *mut format_context) -> i32 {
        if !self.base.__precision_as_arg() {
            return self.base.__precision;
        }
        __substitute_arg_id(format_context::arg(__ctx, self.base.__precision as usize)) as i32
    }
}

#[inline]
pub unsafe fn __process_display_type_bool_string(__parser: *mut __parser, __id: *const i8) {
    (*__parser).__validate(FIELDS_BOOL, __id, u32::MAX);
    if (*__parser).base.__alignment() == __alignment_::DEFAULT {
        (*__parser).base.set___alignment(__alignment_::LEFT);
    }
}

#[inline]
pub unsafe fn __process_display_type_char(__parser: *mut __parser, __id: *const i8) {
    __process_display_type_bool_string(__parser, __id);
}

#[inline]
pub unsafe fn __process_parsed_bool(__parser: *mut __parser, __id: *const i8) {
    match (*__parser).base.__type {
        __type_::DEFAULT | __type_::STRING => {
            __process_display_type_bool_string(__parser, __id);
        }
        __type_::BINARY_LOWER_CASE
        | __type_::BINARY_UPPER_CASE
        | __type_::OCTAL
        | __type_::DECIMAL
        | __type_::HEXADECIMAL_LOWER_CASE
        | __type_::HEXADECIMAL_UPPER_CASE => {}
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[inline]
pub unsafe fn __process_parsed_char(__parser: *mut __parser, __id: *const i8) {
    match (*__parser).base.__type {
        __type_::DEFAULT | __type_::CHAR | __type_::DEBUG => {
            __process_display_type_char(__parser, __id);
        }
        __type_::BINARY_LOWER_CASE
        | __type_::BINARY_UPPER_CASE
        | __type_::OCTAL
        | __type_::DECIMAL
        | __type_::HEXADECIMAL_LOWER_CASE
        | __type_::HEXADECIMAL_UPPER_CASE => {}
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[inline]
pub unsafe fn __process_parsed_integer(__parser: *mut __parser, __id: *const i8) {
    match (*__parser).base.__type {
        __type_::DEFAULT
        | __type_::BINARY_LOWER_CASE
        | __type_::BINARY_UPPER_CASE
        | __type_::OCTAL
        | __type_::DECIMAL
        | __type_::HEXADECIMAL_LOWER_CASE
        | __type_::HEXADECIMAL_UPPER_CASE => {}
        __type_::CHAR => {
            __process_display_type_char(__parser, __id);
        }
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[inline]
pub unsafe fn __process_parsed_floating_point(__parser: *mut __parser, __id: *const i8) {
    match (*__parser).base.__type {
        __type_::DEFAULT | __type_::HEXFLOAT_LOWER_CASE | __type_::HEXFLOAT_UPPER_CASE => {
            // Precision specific behavior will be handled later.
        }
        __type_::SCIENTIFIC_LOWER_CASE
        | __type_::SCIENTIFIC_UPPER_CASE
        | __type_::FIXED_LOWER_CASE
        | __type_::FIXED_UPPER_CASE
        | __type_::GENERAL_LOWER_CASE
        | __type_::GENERAL_UPPER_CASE => {
            if !(*__parser).base.__precision_as_arg() && (*__parser).base.__precision == -1 {
                // Set the default precision for the call to to_chars.
                (*__parser).base.__precision = 6;
            }
        }
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __column_width_result {
    /// The number of output columns.
    pub __width: usize,
    /// One beyond the last code unit used in the estimation.
    ///
    /// This limits the original output to fit in the wanted number of columns.
    pub __last: __wrap_iter<*const i8>,
}

#[inline]
pub unsafe fn __estimate_column_width_grapheme_clustering(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __maximum: usize,
    __rounding: __column_width_rounding,
) -> __column_width_result {
    rt::local!(view = __extended_grapheme_cluster_view::construct(__first, __last));
    let mut result = __column_width_result { __width: 0, __last: __first };
    while !eq_wrap_iter_wrap_iter::<i8>(result.__last, __last) && result.__width <= __maximum {
        let cluster = __extended_grapheme_cluster_view::__consume(view);
        let width = __estimated_width(cluster.__code_point);
        // When the next entry would exceed the maximum width the previous width
        // might be returned. For example when a width of 100 is requested the
        // returned width might be 99, since the next code point has an estimated
        // column width of 2. This depends on the rounding flag.
        // When the maximum is exceeded the loop will abort the next iteration.
        if __rounding == __column_width_rounding_::DOWN && result.__width.wrapping_add(width as usize) > __maximum {
            return result;
        }
        result.__width = result.__width.wrapping_add(width as usize);
        result.__last = cluster.__last;
    }
    result
}

/// Determines the number of output columns needed to render the input.
///
/// \note When the scanner encounters malformed Unicode it acts as-if every
/// code unit is a one column code point. Typically a terminal uses the same
/// strategy and replaces every malformed code unit with a one column
/// replacement character.
///
/// \param __first    Points to the first element of the input range.
/// \param __last     Points beyond the last element of the input range.
/// \param __maximum  The maximum number of output columns. The returned number
///                   of estimated output columns will not exceed this value.
/// \param __rounding Selects the rounding method.
///                   \c __down result.__width_ <= __maximum
///                   \c __up result.__width_ <= __maximum + 1
#[inline]
pub unsafe fn __estimate_column_width(
    __str: string_view,
    mut __maximum: usize,
    __rounding: __column_width_rounding,
) -> __column_width_result {
    // The width estimation is done in two steps:
    // - Quickly process for the ASCII part. ASCII has the following properties
    //   - One code unit is one code point
    //   - Every code point has an estimated width of one
    // - When needed it will a Unicode Grapheme clustering algorithm to find
    //   the proper place for truncation.

    if __str.empty() || __maximum == 0 {
        return __column_width_result { __width: 0, __last: __str.begin() };
    }
    // ASCII has one caveat; when an ASCII character is followed by a non-ASCII
    // character they might be part of an extended grapheme cluster. For example:
    //   an ASCII letter and a COMBINING ACUTE ACCENT
    // The truncate should happen after the COMBINING ACUTE ACCENT. Therefore we
    // need to scan one code unit beyond the requested precision. When this code
    // unit is non-ASCII we omit the current code unit and let the Grapheme
    // clustering algorithm do its work.
    let mut it = __str.begin();
    if __is_ascii(*it.deref() as u32) {
        loop {
            __maximum = __maximum.wrapping_sub(1);
            __wrap_iter::<*const i8>::inc(&raw mut it);
            if eq_wrap_iter_wrap_iter::<i8>(it, __str.end()) {
                return __column_width_result { __width: __str.size(), __last: __str.end() };
            }
            if __maximum == 0 {
                if __is_ascii(*it.deref() as u32) {
                    return __column_width_result {
                        __width: sub_wrap_iter::<i8>(it, __str.begin()) as usize,
                        __last: it,
                    };
                }
                break;
            }
            if !__is_ascii(*it.deref() as u32) {
                break;
            }
        }
        __wrap_iter::<*const i8>::dec(&raw mut it);
        __maximum = __maximum.wrapping_add(1);
    }
    let ascii_size = sub_wrap_iter::<i8>(it, __str.begin());
    let mut result = __estimate_column_width_grapheme_clustering(it, __str.end(), __maximum, __rounding);
    result.__width = result.__width.wrapping_add(ascii_size as usize);
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __parser_data {
    pub bits_0: u8,
    pub __type: __type,
    pub bits_2: u8,
    pub bits_3: u8,
    /// The requested width, either the value or the arg-id.
    pub __width: i32,
    /// The requested precision, either the value or the arg-id.
    pub __precision: i32,
    pub __fill: __code_point,
}

impl __parser_data {
    #[inline(always)]
    pub unsafe fn __alignment(&self) -> __alignment { rt::bits_get(&raw const self.bits_0, 0, 3) as __alignment }

    #[inline(always)]
    pub unsafe fn set___alignment(&mut self, value: __alignment) {
        rt::bits_set(&raw mut self.bits_0, 0, 3, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __sign(&self) -> __sign { rt::bits_get(&raw const self.bits_0, 3, 2) as __sign }

    #[inline(always)]
    pub unsafe fn set___sign(&mut self, value: __sign) { rt::bits_set(&raw mut self.bits_0, 3, 2, value as u8) }

    #[inline(always)]
    pub unsafe fn __alternate_form(&self) -> bool { rt::bits_get(&raw const self.bits_0, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___alternate_form(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 5, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __locale_specific_form(&self) -> bool { rt::bits_get(&raw const self.bits_0, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___locale_specific_form(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_0, 6, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __clear_brackets(&self) -> bool { rt::bits_get(&raw const self.bits_0, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___clear_brackets(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 7, 1, value as u8) }

    /// These flags are only used for formatting chrono. Since the struct has
    /// padding space left it's added to this structure.
    #[inline(always)]
    pub unsafe fn __hour(&self) -> bool { rt::bits_get(&raw const self.bits_2, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___hour(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __weekday_name(&self) -> bool { rt::bits_get(&raw const self.bits_2, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___weekday_name(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 1, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __weekday(&self) -> bool { rt::bits_get(&raw const self.bits_2, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___weekday(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 2, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __day_of_year(&self) -> bool { rt::bits_get(&raw const self.bits_2, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___day_of_year(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 3, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __week_of_year(&self) -> bool { rt::bits_get(&raw const self.bits_2, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___week_of_year(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 4, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __month_name(&self) -> bool { rt::bits_get(&raw const self.bits_2, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___month_name(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 5, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __reserved_0(&self) -> u8 { rt::bits_get(&raw const self.bits_2, 6, 2) as u8 }

    #[inline(always)]
    pub unsafe fn set___reserved_0(&mut self, value: u8) { rt::bits_set(&raw mut self.bits_2, 6, 2, value as u8) }

    #[inline(always)]
    pub unsafe fn __reserved_1(&self) -> u8 { rt::bits_get(&raw const self.bits_3, 0, 6) as u8 }

    #[inline(always)]
    pub unsafe fn set___reserved_1(&mut self, value: u8) { rt::bits_set(&raw mut self.bits_3, 0, 6, value as u8) }

    /// These two flags are only used internally and not part of the
    /// __parsed_specifications. Therefore put them at the end.
    #[inline(always)]
    pub unsafe fn __width_as_arg(&self) -> bool { rt::bits_get(&raw const self.bits_3, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___width_as_arg(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_3, 6, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __precision_as_arg(&self) -> bool { rt::bits_get(&raw const self.bits_3, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___precision_as_arg(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_3, 7, 1, value as u8)
    }
}

impl __parser_data {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bits_0: 0,
            __type: __type_::DEFAULT,
            bits_2: 0,
            bits_3: 0,
            __width: 0,
            __precision: -1,
            __fill: __code_point { __data: [b' ' as i8, 0, 0, 0] },
        }
    }
}

#[inline]
pub unsafe fn __is_continuation(mut __char: __wrap_iter<*const i8>, mut __count: i32) -> bool {
    loop {
        if (*__char.deref() as i32 & 0b1100_0000) != 0b1000_0000 {
            return false;
        }
        __count = __count.wrapping_sub(1);
        __wrap_iter::<*const i8>::inc(&raw mut __char);
        if __count == 0 {
            break;
        }
    }
    true
}

/// Helper class to extract an extended grapheme cluster from a Unicode character range.
///
/// This function is used to determine the column width of an extended grapheme
/// cluster. In order to do that only the first code point is evaluated.
/// Therefore only this code point is extracted.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __extended_grapheme_cluster_view {
    pub __code_point_view: __code_point_view,
    pub __at_break: __extended_grapheme_cluster_break,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __extended_grapheme_cluster_view_cluster {
    /// The first code point of the extended grapheme cluster.
    ///
    /// The first code point is used to estimate the width of the extended
    /// grapheme cluster.
    pub __code_point: u32,
    /// Points one beyond the last code unit in the extended grapheme cluster.
    ///
    /// It's expected the caller has the start position and thus can determine
    /// the code unit range of the extended grapheme cluster.
    pub __last: __wrap_iter<*const i8>,
}

impl __extended_grapheme_cluster_view {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __first: __wrap_iter<*const i8>, __last: __wrap_iter<*const i8>) {
        (*this).__code_point_view = __code_point_view::new(__first, __last);
        let t = __code_point_view::__consume(&raw mut (*this).__code_point_view);
        (*this).__at_break = __extended_grapheme_cluster_break::new(t.__code_point());
    }

    #[inline]
    pub unsafe fn __consume(this: *mut Self) -> __extended_grapheme_cluster_view_cluster {
        let code_point = __extended_grapheme_cluster_break::__current_code_point(&raw const (*this).__at_break);
        let mut position = (*this).__code_point_view.__position();
        while !__code_point_view::__at_end(&raw const (*this).__code_point_view) {
            let t = __code_point_view::__consume(&raw mut (*this).__code_point_view);
            if __extended_grapheme_cluster_break::call(&raw mut (*this).__at_break, t.__code_point()) {
                break;
            }
            position = (*this).__code_point_view.__position();
        }
        __extended_grapheme_cluster_view_cluster { __code_point: code_point, __last: position }
    }
}

/// Writes a string using format's width estimation algorithm.
///
/// \note When \c _LIBCPP_HAS_UNICODE is false the function assumes the input is ASCII.
pub unsafe fn __write_string(
    mut __str: string_view,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    if !__specs.__has_precision() {
        return __write_string_no_precision(__str, __out_it, __specs);
    }
    let size = __truncate(&raw mut __str, __specs.__precision);
    __write_with_size::<*const i8>(__str.begin(), __str.end(), __out_it, __specs, size as isize)
}
