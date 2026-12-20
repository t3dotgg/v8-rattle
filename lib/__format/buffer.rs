// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/buffer.h

use crate::lib::__algorithm::copy_n::__Cr_copy_n_T_usize_T_85_fb7cf;
use crate::lib::__algorithm::fill_n::fill_n_T_usize_T_67;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__memory::allocate_at_least::__Cr___allocate_at_least_T_usize_45_7b1e9;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::test_::shared::copies::lib::__algorithm::copy_n::copy_n_i8_ptr_usize_i8_ptr_0;
use crate::test_::shared::copies::lib::__algorithm::transform::transform___wrap_iter_i8_ptr_i8_ptr_fn;

/// A helper to limit the total size of code units written.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __max_output_size {
    pub __max_size_: usize,
    /// The code units that would have been written if there was no limit.
    /// format_to_n returns this value.
    pub __code_units_written_: usize,
}

impl __max_output_size {
    /// This function adjusts the size of a (bulk) write operations. It ensures the
    /// number of code units written by a __output_buffer never exceeds
    /// __max_size_ code units.
    #[inline]
    pub unsafe fn __write_request(this: *mut Self, __code_units: usize) -> usize {
        let result: usize = if (*this).__code_units_written_ < (*this).__max_size_ {
            __code_units.min((*this).__max_size_.wrapping_sub((*this).__code_units_written_))
        } else {
            0
        };
        (*this).__code_units_written_ = (*this).__code_units_written_.wrapping_add(__code_units);
        result
    }
}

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
pub struct __output_buffer_i8 {
    pub __ptr_: *mut i8,
    pub __capacity_: usize,
    pub __size_: usize,
    pub __prepare_write_: Option<unsafe fn(*mut __output_buffer_i8, usize)>,
    pub __max_output_size_: *mut __max_output_size,
}

impl __output_buffer_i8 {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut i8,
        __capacity: usize,
        __function: Option<unsafe fn(*mut Self, usize)>,
        __max_output_size: *mut __max_output_size,
    ) -> Self {
        Self {
            __ptr_: __ptr,
            __capacity_: __capacity,
            __size_: 0,
            __prepare_write_: __function,
            __max_output_size_: __max_output_size,
        }
    }

    #[inline]
    pub unsafe fn __buffer_moved(this: *mut Self, __ptr: *mut i8, __capacity: usize) {
        (*this).__ptr_ = __ptr;
        (*this).__capacity_ = __capacity;
    }

    #[inline]
    pub unsafe fn __make_output_iterator(this: *mut Self) -> back_insert_iterator<Self> {
        back_insert_iterator::<Self>::new(this)
    }

    /// Used in std::back_insert_iterator.
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __c: i8) {
        if !(*this).__max_output_size_.is_null()
            && __max_output_size::__write_request((*this).__max_output_size_, 1) == 0
        {
            return;
        }
        *(*this).__ptr_.add({
            let v_1 = (*this).__size_;
            (*this).__size_ = v_1.wrapping_add(1);
            v_1
        }) = __c;
        // Profiling showed flushing after adding is more efficient than flushing
        // when entering the function.
        if (*this).__size_ == (*this).__capacity_ {
            Self::__prepare_write(this, 0);
        }
    }

    /// Copies the input __str to the buffer.
    ///
    /// Since some of the input is generated by std::to_chars, there needs to be a
    /// conversion when _CharT is wchar_t.
    #[inline]
    pub unsafe fn __copy_i8(this: *mut Self, __str: basic_string_view<i8, char_traits_i8>) {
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
        if !(*this).__max_output_size_.is_null() {
            n = __max_output_size::__write_request((*this).__max_output_size_, n);
            if n == 0 {
                return;
            }
        }
        let mut first = __str.data();
        loop {
            Self::__prepare_write(this, n);
            let chunk = n.min(Self::__available(this));
            __Cr_copy_n_T_usize_T_85_fb7cf::<i8>(first, chunk, (*this).__ptr_.add((*this).__size_));
            (*this).__size_ = (*this).__size_.wrapping_add(chunk);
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
    pub unsafe fn __transform___wrap_iter_i8_ptr_fn_i8(
        this: *mut Self,
        mut __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __operation: Option<unsafe fn(i8) -> i8>,
    ) {
        let mut n = __Cr_op_sub_T_T_218_cf9af::<i8>(__last, __first) as usize;
        if !(*this).__max_output_size_.is_null() {
            n = __max_output_size::__write_request((*this).__max_output_size_, n);
            if n == 0 {
                return;
            }
        }
        loop {
            Self::__prepare_write(this, n);
            let chunk = n.min(Self::__available(this));
            transform___wrap_iter_i8_ptr_i8_ptr_fn(
                __first,
                __first.__Cr_op_add_isize_const_972f5(chunk as isize),
                (*this).__ptr_.add((*this).__size_),
                __operation,
            );
            (*this).__size_ = (*this).__size_.wrapping_add(chunk);
            __wrap_iter::<*mut i8>::__Cr_op_add_assign_isize_e160d(&raw mut __first, chunk as isize);
            n = n.wrapping_sub(chunk);
            if n == 0 {
                break;
            }
        }
    }

    /// A \c fill_n wrapper.
    #[inline]
    pub unsafe fn __fill(this: *mut Self, mut __n: usize, __value: i8) {
        if !(*this).__max_output_size_.is_null() {
            __n = __max_output_size::__write_request((*this).__max_output_size_, __n);
            if __n == 0 {
                return;
            }
        }
        loop {
            Self::__prepare_write(this, __n);
            let chunk = __n.min(Self::__available(this));
            fill_n_T_usize_T_67::<i8>((*this).__ptr_.add((*this).__size_), chunk, &raw const __value);
            (*this).__size_ = (*this).__size_.wrapping_add(chunk);
            __n = __n.wrapping_sub(chunk);
            if __n == 0 {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }

    #[inline]
    pub unsafe fn __available(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }

    #[inline]
    pub unsafe fn __prepare_write(this: *mut Self, mut __code_units: usize) {
        // Always have space for one additional code unit. This is a precondition of the push_back function.
        __code_units = __code_units.wrapping_add(1);
        if Self::__available(this) < __code_units {
            rt::known((*this).__prepare_write_)(this, __code_units.wrapping_add(1));
        }
    }
}

/// A dynamically growing buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocating_buffer_i8 {
    pub base: __output_buffer_i8,
    pub __small_buffer_: [i8; 256],
    pub __ptr_: *mut i8,
}

impl rt::Destroy for __allocating_buffer_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocating_buffer_i8) { __allocating_buffer_i8::dtor(this) }
}

impl __allocating_buffer_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Self::ctor___max_output_size_ptr(this, std::ptr::null_mut::<__max_output_size>());
    }

    #[inline]
    pub unsafe fn ctor___max_output_size_ptr(this: *mut Self, __max_output_size: *mut __max_output_size) {
        *(this as *mut __output_buffer_i8) = __output_buffer_i8::new(
            &raw mut (*this).__small_buffer_ as *mut i8,
            256,
            Some(Self::__prepare_write___output_buffer_i8_ref),
            __max_output_size,
        );
        (*this).__ptr_ = &raw mut (*this).__small_buffer_ as *mut i8;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__ptr_ != &raw mut (*this).__small_buffer_ as *mut i8 {
            allocator::<i8>::__Cr_deallocate_T_usize_9d1a1(
                &mut rt::zeroed!(allocator<i8>),
                (*this).__ptr_,
                __output_buffer_i8::__capacity(this as *const __output_buffer_i8),
            );
        }
    }

    #[inline]
    pub unsafe fn __view(this: *mut Self) -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8>::new_T(
            (*this).__ptr_,
            __output_buffer_i8::__size(this as *const __output_buffer_i8),
        )
    }

    #[inline]
    pub unsafe fn __grow_buffer(this: *mut Self, __capacity: usize) {
        if __capacity < 256 {
            return;
        }
        // _CharT is an implicit lifetime type so can be used without explicit
        // construction or destruction.
        let mut alloc_ = rt::room!(allocator<i8>);
        let result = __Cr___allocate_at_least_T_usize_45_7b1e9::<i8>(&raw mut alloc_, __capacity);
        copy_n_i8_ptr_usize_i8_ptr_0(
            (*this).__ptr_,
            __output_buffer_i8::__size(this as *const __output_buffer_i8),
            result.ptr,
        );
        if (*this).__ptr_ != &raw mut (*this).__small_buffer_ as *mut i8 {
            allocator::<i8>::__Cr_deallocate_T_usize_9d1a1(
                &raw mut alloc_,
                (*this).__ptr_,
                __output_buffer_i8::__capacity(this as *const __output_buffer_i8),
            );
        }
        (*this).__ptr_ = result.ptr;
        __output_buffer_i8::__buffer_moved(this as *mut __output_buffer_i8, (*this).__ptr_, result.count);
    }

    #[inline]
    pub unsafe fn __prepare_write(this: *mut Self, __size_hint: usize) {
        Self::__grow_buffer(
            this,
            __output_buffer_i8::__capacity(this as *const __output_buffer_i8)
                .wrapping_add(__size_hint)
                .max(rt::f64_to_usize(__output_buffer_i8::__capacity(this as *const __output_buffer_i8) as f64 * 1.6)),
        );
    }

    #[inline]
    pub unsafe fn __prepare_write___output_buffer_i8_ref(__buffer: *mut __output_buffer_i8, __size_hint: usize) {
        Self::__prepare_write(__buffer as *mut Self, __size_hint);
    }
}
