// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/string

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143, strong_ordering,
};
use crate::lib::__iterator::distance::{
    __Cr_distance_T_T_73_8171f, __Cr_distance_T_T_73_c1179, __Cr_distance_T_T_73_d2a2d, __Cr_distance_T_T_73_f178b,
};
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_cmp_T_T_200_6820b, __Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_d2053,
    __Cr_op_sub_T_T_218_e6543, __wrap_iter,
};
use crate::lib::__memory::allocate_at_least::__Cr___allocate_at_least_T_usize_45_d375d;
use crate::lib::__memory::allocator::{allocator, op_eq};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::__to_address;
use crate::lib::__string::char_traits::{__char_traits_base, char_traits_i8, char_traits_u16};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions_Lambda_3b5b2, __Cr___exception_guard_noexceptions_Lambda_726c0,
    __Cr___exception_guard_noexceptions_Lambda_c1e83, __Cr___make_exception_guard_T_135_366b1,
    __exception_guard_noexceptions,
};
use crate::lib::__utility::no_destroy::__uninitialized_tag;
use crate::lib::__utility::scope_guard::{__make_scope_guard, __scope_guard};
use crate::lib::stdexcept::{__Cr___throw_length_error_i8_ptr_ab1ed, __Cr___throw_out_of_range_i8_ptr_e8486};
use crate::lib::string::{
    __concatenate_strings_i8_char_traits_i8_allocator_i8, __init_with_sentinel_tag, __uninitialized_size_tag,
    basic_string, basic_string___init_with_sentinel_Lambda, basic_string___long, basic_string___rep,
    basic_string___short, string___init_with_size_cd14_Lambda,
    string___init_with_size_const_u8_ptr_const_u8_ptr_Lambda, string___init_with_size_db41_Lambda, u16string,
    u16string___annotate_new_size, u16string___annotation_guard,
    u16string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda, u16string___init_with_size_u16_ptr_u16_ptr_Lambda,
    u16string___rep,
};
use crate::lib::string_view::{basic_string_view, basic_string_view___assume_valid};
use crate::src::copies::lib::__string::char_traits::{
    __str_find_u16_usize_4540, __str_find_u16_usize_8b8f, __str_rfind_u16_usize_7807,
};
use crate::src::copies::lib::string_view::op_cmp_u16_char_traits_u16;

impl rt::Destroy for u16string {
    #[inline(always)]
    unsafe fn destroy(this: *mut u16string) { u16string::__Cr_dtor_c3130(this) }
}

pub type u16string_Enum = u32;
impl u16string {
    pub const u16string_Enum___min_cap: u16string_Enum =
        if (size_of::<basic_string___long<u16, char_traits_u16>>() - 1) / size_of::<u16>() > 2 {
            ((size_of::<basic_string___long<u16, char_traits_u16>>() - 1) / size_of::<u16>()) as u32
        } else {
            2
        };

    /// Construct a string with the given allocator and enough storage to hold `__size` characters, but
    /// don't initialize the characters. The contents of the string, including the null terminator, must be
    /// initialized separately.
    #[inline]
    pub unsafe fn ctor___uninitialized_size_tag_usize_allocator_u16_re(
        this: *mut Self,
        p1: __uninitialized_size_tag,
        __size: usize,
        __a: allocator<u16>,
    ) {
        Self::__Cr___init_internal_buffer_usize_12c9b(this, __size);
    }

    #[inline]
    pub unsafe fn ctor_u16string_ref(this: *mut Self, __str: *const Self) {
        _ = allocator_traits::<allocator<u16>>::select_on_container_copy_construction(allocator::<u16> {
            _empty: 0,
            _of: std::marker::PhantomData,
        });
        if !Self::__Cr___is_long_const_ec1c7(__str) {
            (*this).__rep_ = (*__str).__rep_;
        } else {
            Self::__init_copy_ctor_external_u16_ptr(
                this,
                Self::__get_long_pointer_const(__str),
                Self::__get_long_size(__str),
            );
        }
    }

    #[inline]
    pub unsafe fn ctor_0_u16_ptr(this: *mut Self, __s: *const u16, __a: allocator<u16>) {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1012: libc++ Hardening assertion __s != nullptr failed: basic_string(const char*, allocator) detected nullptr\n".as_ptr()));
        Self::__init_u16_ptr(this, __s, char_traits_u16::length(__s));
    }

    #[inline]
    pub unsafe fn ctor_u16_ptr(this: *mut Self, __s: *const u16, __n: usize, __a: allocator<u16>) {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1024: libc++ Hardening assertion __n == 0 || __s != nullptr failed: basic_string(const char*, n, allocator) detected nullptr\n".as_ptr()));
        Self::__init_u16_ptr(this, __s, __n);
    }

    #[inline]
    pub unsafe fn ctor_u16string_ref_usize_usize_allocator_u16_ref(
        this: *mut Self,
        __str: *const Self,
        __pos: usize,
        __n: usize,
        __a: allocator<u16>,
    ) {
        let str_sz = Self::__Cr_size_const_46945(__str);
        if __pos > str_sz {
            Self::__Cr___throw_out_of_range_664ef();
        }
        Self::__init_u16_ptr(this, Self::__Cr_data_const_6b763(__str).add(__pos), __n.min(str_sz.wrapping_sub(__pos)));
    }

    #[inline]
    pub unsafe fn ctor_u16_ptr_0(this: *mut Self, __first: *mut u16, __last: *mut u16, __a: allocator<u16>) {
        Self::__init_u16_ptr_0(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor_const_i8_ptr_0_allocator_u16_ref(
        this: *mut Self,
        __first: *const i8,
        __last: *const i8,
        __a: allocator<u16>,
    ) {
        Self::__Cr___init_const_i8_ptr_0_i8_ptr_i8_ptr_2633_322a3(this, __first, __last);
    }

    /// TODO(boomanaiden154): Once we mark this in destructors as dead on return,
    /// we can use a normal call to __reset_internal_buffer and remove the extra
    /// __rep constructor.
    #[inline]
    pub unsafe fn __Cr_dtor_c3130(this: *mut Self) {
        Self::__Cr___reset_internal_buffer___rep_b3452(
            this,
            u16string___rep::new___uninitialized_tag(rt::zeroed!(__uninitialized_tag)),
        );
    }

    #[inline]
    pub unsafe fn to_u16string_view(this: *const Self) -> basic_string_view<u16, char_traits_u16> {
        basic_string_view::<u16, char_traits_u16>::new___assume_valid(
            rt::zeroed!(basic_string_view___assume_valid<u16, char_traits_u16>),
            Self::__Cr_data_const_6b763(this),
            Self::__Cr_size_const_46945(this),
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_u16string_ref_b3287(this: *mut Self, __str: *mut Self) -> *mut Self {
        Self::__move_assign_u16string_ref(this, __str, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __Cr_begin_const_e3908(this: *const Self) -> __wrap_iter<*const u16> {
        Self::__make_const_iterator(this, Self::__Cr___get_pointer_const_d8fdf(this))
    }

    #[inline]
    pub unsafe fn __Cr_end_const_1b7c5(this: *const Self) -> __wrap_iter<*const u16> {
        Self::__make_const_iterator(
            this,
            Self::__Cr___get_pointer_const_d8fdf(this).add(Self::__Cr_size_const_46945(this)),
        )
    }

    #[inline]
    pub unsafe fn __Cr_max_size_const_02857(this: *const Self) -> usize {
        let m = allocator_traits::<allocator<u16>>::max_size::<allocator<u16>, u16>(allocator::<u16> {
            _empty: 0,
            _of: std::marker::PhantomData,
        });
        if m <= usize::MAX / 2 {
            let res = m.wrapping_sub(16);
            // When the __endian_factor == 2, our string representation assumes that the capacity
            // (including the null terminator) is always even, so we have to make sure the lowest bit isn't set when the
            // string grows to max_size()
            // We have to allocate space for the null terminator, but max_size() doesn't include it.
            res.wrapping_sub(1)
        } else {
            let uses_lsb = false;
            if uses_lsb { m.wrapping_sub(16).wrapping_sub(1) } else { (m / 2).wrapping_sub(16).wrapping_sub(1) }
        }
    }

    #[inline]
    pub unsafe fn op_add_assign_u16string_ref(this: *mut Self, __str: *const Self) -> *mut Self {
        Self::append_u16string_ref(this, __str)
    }

    #[inline]
    pub unsafe fn append_u16string_ref(this: *mut Self, __str: *const Self) -> *mut Self {
        Self::append_u16_ptr_usize(this, Self::__Cr_data_const_6b763(__str), Self::__Cr_size_const_46945(__str))
    }

    #[inline]
    pub unsafe fn __Cr_substr_usize_usize_const_e358e(ret: *mut Self, this: *const Self, __pos: usize, __n: usize) {
        Self::ctor_u16string_ref_usize_usize_allocator_u16_ref(ret, this, __pos, __n, rt::zeroed!(allocator<u16>));
    }

    // find

    #[inline]
    pub unsafe fn find_u16string_ref(this: *const Self, __str: *const Self, __pos: usize) -> usize {
        Self::find_u16_ptr(this, Self::__Cr_data_const_6b763(__str), __pos, Self::__Cr_size_const_46945(__str))
    }

    #[inline]
    pub unsafe fn find_u16_ptr(this: *const Self, __s: *const u16, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1758: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find(): received nullptr\n".as_ptr()));
        __str_find_u16_usize_8b8f(Self::__Cr_data_const_6b763(this), Self::__Cr_size_const_46945(this), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn find_u16(this: *const Self, __c: u16, __pos: usize) -> usize {
        __str_find_u16_usize_4540(Self::__Cr_data_const_6b763(this), Self::__Cr_size_const_46945(this), __c, __pos)
    }

    // rfind

    #[inline]
    pub unsafe fn rfind_u16string_ref(this: *const Self, __str: *const Self, __pos: usize) -> usize {
        Self::rfind_u16_ptr(this, Self::__Cr_data_const_6b763(__str), __pos, Self::__Cr_size_const_46945(__str))
    }

    #[inline]
    pub unsafe fn rfind_u16_ptr(this: *const Self, __s: *const u16, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1789: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::rfind(): received nullptr\n".as_ptr()));
        __str_rfind_u16_usize_7807(
            Self::__Cr_data_const_6b763(this),
            Self::__Cr_size_const_46945(this),
            __s,
            __pos,
            __n,
        )
    }

    /// Copy [__first, __last) into [__dest, __dest + (__last - __first)). Assumes that the ranges don't overlap.
    #[inline]
    pub unsafe fn __copy_non_overlapping_range_u16_ptr_u16_ptr(
        __first: *mut u16,
        __last: *mut u16,
        __dest: *mut u16,
    ) -> *mut u16 {
        __char_traits_base::<u16, u16>::copy(__dest, __first, rt::ptr_diff(__last, __first) as usize);
        __dest.offset(rt::ptr_diff(__last, __first))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_const_i8_ptr_const_i8_ptr_u16_ptr(
        mut __first: *const i8,
        __last: *const i8,
        mut __dest: *mut u16,
    ) -> *mut u16 {
        while __first != __last {
            __char_traits_base::<u16, u16>::assign(__dest, *__first as u16);
            __dest = __dest.add(1);
            __first = __first.add(1);
        }
        __dest
    }

    // Internal buffer management
    // --------------------------
    //
    // These functions are only responsible for managing the buffer itself, not the value inside the buffer. As such,
    // none of these facilities ensure that there is a null terminator at `data()[size()]`.

    /// Allocate a buffer of __capacity size with __alloc and return it
    #[inline]
    pub unsafe fn __allocate_long_buffer_allocator_u16_ref_usize_usize(
        __alloc: *mut allocator<u16>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string___long<u16, char_traits_u16> {
        let buffer = __Cr___allocate_at_least_T_usize_45_d375d::<u16>(
            __alloc,
            Self::__Cr___align_allocation_size_usize_3b981(__min_capacity),
        );
        basic_string___long::<u16, char_traits_u16>::new(buffer, __size)
    }

    #[inline]
    pub unsafe fn __allocate_long_buffer_allocator_u16_ref_usize(
        __alloc: *mut allocator<u16>,
        __size: usize,
    ) -> basic_string___long<u16, char_traits_u16> {
        Self::__allocate_long_buffer_allocator_u16_ref_usize_usize(__alloc, __size, __size)
    }

    /// Replace the current buffer with __new_rep. Deallocate the old long buffer if it exists.
    #[inline]
    pub unsafe fn __Cr___reset_internal_buffer___rep_b3452(this: *mut Self, __new_rep: u16string___rep) {
        if Self::__Cr___is_long_const_ec1c7(this) {
            allocator_traits::<allocator<u16>>::__Cr_deallocate_T_T_usize_3a201(
                this as *mut allocator<u16>,
                Self::__get_long_pointer(this),
                Self::__get_long_cap(this),
            );
        }
        (*this).__rep_ = __new_rep;
    }

    /// Initialize the internal buffer to hold __size elements
    /// The elements and null terminator have to be set by the caller
    #[inline]
    pub unsafe fn __Cr___init_internal_buffer_usize_12c9b(this: *mut Self, __size: usize) -> *mut u16 {
        if __size > Self::__Cr_max_size_const_02857(this) {
            Self::__Cr___throw_length_error_0ba36();
        }
        if Self::__fits_in_sso::<{ Self::u16string_Enum___min_cap }>(__size) {
            Self::__Cr___set_short_size_usize_43827(this, __size);
            Self::__Cr___get_short_pointer_51b9d(this)
        } else {
            (*this).__rep_.__l =
                Self::__allocate_long_buffer_allocator_u16_ref_usize(this as *mut allocator<u16>, __size);
            Self::__get_long_pointer(this)
        }
    }

    /// This makes sure that we're using a capacity with some extra alignment, since allocators almost always over-align
    /// the allocations anyways, improving memory usage. More importantly, this ensures that the lowest bit is never set
    /// if __endian_factor == 2, allowing us to store whether we're in the long string inside the lowest bit.
    #[inline]
    pub unsafe fn __Cr___align_allocation_size_usize_3b981(__size: usize) -> usize {
        let mut guess = Self::__align_it::<8>(__size.wrapping_add(1));
        if guess == (Self::u16string_Enum___min_cap as i32 + 1) as usize {
            guess = guess.wrapping_add(1);
        }
        guess
    }

    #[inline]
    pub unsafe fn __Cr___get_amortized_growth_capacity_usize_cdf64(
        this: *mut Self,
        __required_capacity: usize,
    ) -> usize {
        let max_size = Self::__Cr_max_size_const_02857(this);
        if __required_capacity > max_size {
            Self::__Cr___throw_length_error_0ba36();
        }
        let current_cap = Self::__Cr_capacity_const_d7b89::<{ Self::u16string_Enum___min_cap }>(this);
        if current_cap > (max_size / 2).wrapping_sub(16) {
            return max_size;
        }
        __required_capacity.max(2usize.wrapping_mul(current_cap))
    }

    #[inline]
    pub unsafe fn __Cr___throw_length_error_0ba36() -> ! {
        __Cr___throw_length_error_i8_ptr_ab1ed(c"basic_string".as_ptr())
    }

    #[inline]
    pub unsafe fn __Cr___throw_out_of_range_664ef() -> ! {
        __Cr___throw_out_of_range_i8_ptr_e8486(c"basic_string".as_ptr())
    }

    #[inline]
    pub unsafe fn __init_u16_ptr(this: *mut Self, __s: *const u16, __sz: usize) {
        let p = Self::__Cr___init_internal_buffer_usize_12c9b(this, __sz);
        __char_traits_base::<u16, u16>::copy(p, __s, __sz);
        __char_traits_base::<u16, u16>::assign(p.add(__sz), 0);
    }

    /// Slow path for the (inlined) copy constructor for 'long' strings.
    /// Always externally instantiated and not inlined.
    /// Requires that __s is zero terminated.
    /// The main reason for this function to exist is because for unstable, we
    /// want to allow inlining of the copy constructor. However, we don't want
    /// to call the __init() functions as those are marked as inline which may
    /// result in over-aggressive inlining by the compiler, where our aim is
    /// to only inline the fast path code directly in the ctor.
    #[inline(never)]
    pub unsafe fn __init_copy_ctor_external_u16_ptr(this: *mut Self, __s: *const u16, __sz: usize) {
        let p = Self::__Cr___init_internal_buffer_usize_12c9b(this, __sz);
        __char_traits_base::<u16, u16>::copy(p, __s, __sz.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn __init_u16_ptr_0(this: *mut Self, __first: *mut u16, __last: *mut u16) {
        let sz = __Cr_distance_T_T_73_f178b::<u16>(__first, __last) as usize;
        Self::__init_with_size_u16_ptr_u16_ptr(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __Cr___init_const_i8_ptr_0_i8_ptr_i8_ptr_2633_322a3(
        this: *mut Self,
        __first: *const i8,
        __last: *const i8,
    ) {
        let sz = __Cr_distance_T_T_73_8171f::<i8>(__first, __last) as usize;
        Self::__Cr___init_with_size_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_usize_2641_0063d(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __init_with_size_u16_ptr_u16_ptr(this: *mut Self, __first: *mut u16, __last: *mut u16, __sz: usize) {
        let p = Self::__Cr___init_internal_buffer_usize_12c9b(this, __sz);
        let mut guard = rt::room!(__exception_guard_noexceptions<u16string___init_with_size_u16_ptr_u16_ptr_Lambda>);
        __Cr___make_exception_guard_T_135_366b1::<u16string___init_with_size_u16_ptr_u16_ptr_Lambda>(
            &raw mut guard,
            u16string___init_with_size_u16_ptr_u16_ptr_Lambda { this_: this, _of: std::marker::PhantomData },
        );
        let end = Self::__copy_non_overlapping_range_u16_ptr_u16_ptr(__first, __last, p);
        __char_traits_base::<u16, u16>::assign(end, 0);
        __exception_guard_noexceptions::<u16string___init_with_size_u16_ptr_u16_ptr_Lambda>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___init_with_size_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_usize_2641_0063d(
        this: *mut Self,
        __first: *const i8,
        __last: *const i8,
        __sz: usize,
    ) {
        let p = Self::__Cr___init_internal_buffer_usize_12c9b(this, __sz);
        let mut guard =
            rt::room!(__exception_guard_noexceptions<u16string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda>);
        __Cr___make_exception_guard_T_135_366b1::<u16string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda>(
            &raw mut guard,
            u16string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda { this_: this, _of: std::marker::PhantomData },
        );
        let end = Self::__copy_non_overlapping_range_const_i8_ptr_const_i8_ptr_u16_ptr(__first, __last, p);
        __char_traits_base::<u16, u16>::assign(end, 0);
        __exception_guard_noexceptions::<u16string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __grow_by_and_replace_u16_ptr(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: *const u16,
    ) {
        let mut buffer = Self::__allocate_long_buffer_allocator_u16_ref_usize_usize(
            this as *mut allocator<u16>,
            0,
            Self::__Cr___get_amortized_growth_capacity_usize_cdf64(this, __old_cap.wrapping_add(__delta_cap)),
        );
        let old_p = Self::__Cr___data_e9f93(this);
        let mut guard = rt::room!(__scope_guard<u16string___annotate_new_size>);
        __make_scope_guard::<u16string___annotate_new_size>(&raw mut guard, u16string___annotate_new_size::new(this));
        if __n_copy != 0 {
            __char_traits_base::<u16, u16>::copy(buffer.__data_, old_p, __n_copy);
        }
        if __n_add != 0 {
            __char_traits_base::<u16, u16>::copy(buffer.__data_.add(__n_copy), __p_new_stuff, __n_add);
        }
        let sec_cp_sz = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            __char_traits_base::<u16, u16>::copy(
                buffer.__data_.add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        buffer.__size_ = __n_copy.wrapping_add(__n_add).wrapping_add(sec_cp_sz);
        __char_traits_base::<u16, u16>::assign(buffer.__data_.add(buffer.__size_), 0);
        Self::__Cr___reset_internal_buffer___rep_b3452(this, u16string___rep::new(buffer));
    }

    /// __grow_by is deprecated because it does not set the size. It may not update the size when the size is changed, and it
    /// may also not set the size at all when the string was short initially. This leads to unpredictable size value. It is
    /// not removed or changed to avoid breaking the ABI.
    #[inline]
    pub unsafe fn __Cr___grow_by_usize_usize_usize_usize_usize_usize_59504(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut buffer = Self::__allocate_long_buffer_allocator_u16_ref_usize_usize(
            this as *mut allocator<u16>,
            0,
            Self::__Cr___get_amortized_growth_capacity_usize_cdf64(this, __old_cap.wrapping_add(__delta_cap)),
        );
        let old_p = Self::__Cr___data_e9f93(this);
        if __n_copy != 0 {
            __char_traits_base::<u16, u16>::copy(buffer.__data_, old_p, __n_copy);
        }
        let sec_cp_sz = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            __char_traits_base::<u16, u16>::copy(
                buffer.__data_.add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        // This is -1 to make sure the caller sets the size properly, since old versions of this function didn't set the size
        // at all.
        buffer.__size_ = usize::MAX;
        Self::__Cr___reset_internal_buffer___rep_b3452(this, u16string___rep::new(buffer));
    }

    #[inline]
    pub unsafe fn __Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_172ca(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut guard = rt::room!(__scope_guard<u16string___annotate_new_size>);
        __make_scope_guard::<u16string___annotate_new_size>(&raw mut guard, u16string___annotate_new_size::new(this));
        Self::__Cr___grow_by_usize_usize_usize_usize_usize_usize_59504(
            this,
            __old_cap,
            __delta_cap,
            __old_sz,
            __n_copy,
            __n_del,
            __n_add,
        );
        // Due to the ABI of __grow_by we have to set the size after calling it.
        Self::__set_long_size(this, __old_sz.wrapping_sub(__n_del).wrapping_add(__n_add));
    }

    /// __assign_no_alias is invoked for assignment operations where we
    /// have proof that the input does not alias the current instance.
    /// For example, operator=(basic_string) performs a 'self' check.
    #[inline(never)]
    pub unsafe fn __assign_no_alias_0_u16_ptr(this: *mut Self, __s: *const u16, __n: usize) -> *mut Self {
        let cap = Self::__get_long_cap(this);
        let size = Self::__get_long_size(this);
        if __n >= cap {
            Self::__grow_by_and_replace_u16_ptr(
                this,
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return this;
        }
        let mut guard = rt::room!(__scope_guard<u16string___annotate_new_size>);
        __make_scope_guard::<u16string___annotate_new_size>(&raw mut guard, u16string___annotate_new_size::new(this));
        let p = Self::__get_long_pointer(this);
        Self::__set_long_size(this, __n);
        __char_traits_base::<u16, u16>::copy(p, __s, __n);
        __char_traits_base::<u16, u16>::assign(p.add(__n), 0);
        this
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_1_u16_ptr(this: *mut Self, __s: *const u16, __n: usize) -> *mut Self {
        let cap: usize = 11;
        let size = Self::__Cr___get_short_size_const_f29b9(this);
        if __n >= cap {
            Self::__grow_by_and_replace_u16_ptr(
                this,
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return this;
        }
        let mut guard = rt::room!(__scope_guard<u16string___annotate_new_size>);
        __make_scope_guard::<u16string___annotate_new_size>(&raw mut guard, u16string___annotate_new_size::new(this));
        let p = Self::__Cr___get_short_pointer_51b9d(this);
        Self::__Cr___set_short_size_usize_43827(this, __n);
        __char_traits_base::<u16, u16>::copy(p, __s, __n);
        __char_traits_base::<u16, u16>::assign(p.add(__n), 0);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_u16string_ref_4dff5(this: *mut Self, __str: *const Self) -> *mut Self {
        if this as *const Self == __str {
            return this;
        }
        if Self::__Cr___is_long_const_ec1c7(this) {
            return Self::__assign_no_alias_0_u16_ptr(
                this,
                Self::__Cr_data_const_6b763(__str),
                Self::__Cr_size_const_46945(__str),
            );
        }
        if Self::__Cr___is_long_const_ec1c7(__str) {
            return Self::__assign_no_alias_1_u16_ptr(
                this,
                Self::__Cr_data_const_6b763(__str),
                Self::__Cr_size_const_46945(__str),
            );
        }
        let mut guard = rt::room!(__scope_guard<u16string___annotate_new_size>);
        __make_scope_guard::<u16string___annotate_new_size>(&raw mut guard, u16string___annotate_new_size::new(this));
        (*this).__rep_ = (*__str).__rep_;
        this
    }

    #[inline]
    pub unsafe fn __move_assign_u16string_ref(this: *mut Self, __str: *mut Self, p2: integral_constant<bool>) {
        if Self::__Cr___is_long_const_ec1c7(this) {
            Self::__Cr___reset_internal_buffer___rep_b3452(
                this,
                u16string___rep::new___short(rt::zeroed!(basic_string___short<u16, char_traits_u16>)),
            );
        }
        let str_was_short = !Self::__Cr___is_long_const_ec1c7(__str);
        Self::__move_assign_alloc(this, __str);
        (*this).__rep_ = (*__str).__rep_;
        Self::__Cr___set_short_size_usize_43827(__str, 0);
        __char_traits_base::<u16, u16>::assign(Self::__Cr___get_short_pointer_51b9d(__str).add(0), 0);
        if !(str_was_short && this != __str) {
            // ASan annotations: was long, so object memory is unpoisoned as new.
            // Or is same as *this, and __annotate_delete() was called.
        }
        // ASan annotations: Guard against `std::string s; s = std::move(s);`
        // You can find more here: https://en.cppreference.com/w/cpp/utility/move
        // Quote: "Unless otherwise specified, all standard library objects that have been moved
        // from are placed in a "valid but unspecified state", meaning the object's class
        // invariants hold (so functions without preconditions, such as the assignment operator,
        // can be safely used on the object after it was moved from):"
        // Quote: "v = std::move(v); // the value of v is unspecified"
        if !Self::__Cr___is_long_const_ec1c7(this) && __str != this {
            // If it is long string, delete was never called on original __str's buffer.
        }
    }

    // append

    #[inline]
    pub unsafe fn append_u16_ptr_usize(this: *mut Self, __s: *const u16, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:2965: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::append received nullptr\n".as_ptr()));
        let cap = Self::__Cr_capacity_const_d7b89::<{ Self::u16string_Enum___min_cap }>(this);
        let mut sz = Self::__Cr_size_const_46945(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_and_replace_u16_ptr(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, __n, __s);
            return this;
        }
        if __n == 0 {
            return this;
        }
        let p = Self::__Cr___data_e9f93(this);
        __char_traits_base::<u16, u16>::copy(p.add(sz), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_7658d(this, sz);
        __char_traits_base::<u16, u16>::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn push_back_u16(this: *mut Self, __c: u16) {
        let mut is_short = !Self::__Cr___is_long_const_ec1c7(this);
        let cap: usize;
        let sz: usize;
        if is_short {
            cap = (Self::u16string_Enum___min_cap as i32 - 1) as usize;
            sz = Self::__Cr___get_short_size_const_f29b9(this);
        } else {
            cap = Self::__get_long_cap(this).wrapping_sub(1);
            sz = Self::__get_long_size(this);
        }
        if sz == cap {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_172ca(this, cap, 1, sz, sz, 0, 0);
            is_short = false; // the string is always long after __grow_by
        }
        let mut p: *mut u16;
        if is_short {
            p = Self::__Cr___get_short_pointer_51b9d(this).add(sz);
            Self::__Cr___set_short_size_usize_43827(this, sz.wrapping_add(1));
        } else {
            p = Self::__get_long_pointer(this).add(sz);
            Self::__set_long_size(this, sz.wrapping_add(1));
        }
        __char_traits_base::<u16, u16>::assign(p, __c);
        p = p.add(1);
        __char_traits_base::<u16, u16>::assign(p, 0);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_9c51a(this: *mut Self, __requested_capacity: usize) {
        if __requested_capacity > Self::__Cr_max_size_const_02857(this) {
            Self::__Cr___throw_length_error_0ba36();
        }
        // Make sure reserve(n) never shrinks. This is technically only required in C++20
        // and later (since P0966R1), however we provide consistent behavior in all Standard
        // modes because this function is instantiated in the shared library.
        if __requested_capacity <= Self::__Cr_capacity_const_d7b89::<{ Self::u16string_Enum___min_cap }>(this) {
            return;
        }
        rt::local!(g, u16string___annotation_guard);
        u16string___annotation_guard::ctor(g, this);
        let _g = rt::guard(g);
        let buffer = Self::__allocate_long_buffer_allocator_u16_ref_usize_usize(
            this as *mut allocator<u16>,
            Self::__Cr_size_const_46945(this),
            __requested_capacity,
        );
        __char_traits_base::<u16, u16>::copy(
            buffer.__data_,
            Self::__Cr_data_74563(this),
            buffer.__size_.wrapping_add(1),
        );
        Self::__Cr___reset_internal_buffer___rep_b3452(this, u16string___rep::new(buffer));
    }
}

impl basic_string<i8> {
    #[inline]
    pub unsafe fn ctor_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        p1: __init_with_sentinel_tag,
        __first: *const i8,
        __last: *const i8,
        __a: allocator<i8>,
    ) {
        Self::__init_with_sentinel_const_i8_ptr_const_i8_ptr(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor_548c(
        this: *mut Self,
        p1: __init_with_sentinel_tag,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __a: allocator<i8>,
    ) {
        Self::__init_with_sentinel_31e3(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor_f202(
        this: *mut Self,
        p1: __init_with_sentinel_tag,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __a: allocator<i8>,
    ) {
        Self::__init_with_sentinel_e99f(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor_ac78(
        this: *mut Self,
        p1: __init_with_sentinel_tag,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
        __a: allocator<i8>,
    ) {
        Self::__init_with_sentinel_43d2(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor_string_ref_allocator_i8_ref(this: *mut Self, __str: *mut Self, __a: allocator<i8>) {
        // copy, not move
        if Self::__Cr___is_long_const_a7063(__str)
            && !op_eq::<i8>(__a, allocator::<i8> { _empty: 0, _of: std::marker::PhantomData })
        {
            Self::__init_i8_ptr(this, Self::__get_long_pointer(__str), Self::__get_long_size(__str));
        } else {
            if !Self::__Cr___is_long_const_a7063(__str) {}
            (*this).__rep_ = (*__str).__rep_;
            (*__str).__rep_ = rt::zeroed!(basic_string___rep<i8>);
            if !Self::__Cr___is_long_const_a7063(this) && this != __str {}
        }
    }

    #[inline]
    pub unsafe fn ctor_i8_ptr(this: *mut Self, __s: *const i8, __n: usize, __a: allocator<i8>) {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1024: libc++ Hardening assertion __n == 0 || __s != nullptr failed: basic_string(const char*, n, allocator) detected nullptr\n".as_ptr()));
        Self::__init_i8_ptr(this, __s, __n);
    }

    #[inline]
    pub unsafe fn ctor_const_u8_ptr_0(this: *mut Self, __first: *const u8, __last: *const u8, __a: allocator<i8>) {
        Self::__init_const_u8_ptr_0(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_const_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __a: allocator<i8>,
    ) {
        Self::__init___wrap_iter_const_i8_ptr_0(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_const_u8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
        __a: allocator<i8>,
    ) {
        Self::__init___wrap_iter_const_u8_ptr_0(this, __first, __last);
    }

    #[inline]
    pub unsafe fn op_assign_string_view_0(this: *mut Self, __t: basic_string_view<i8, char_traits_i8>) -> *mut Self {
        let sv = __t;
        Self::assign_string_view_0(this, sv)
    }

    #[inline]
    pub unsafe fn op_add_assign_string_view_0(
        this: *mut Self,
        __t: basic_string_view<i8, char_traits_i8>,
    ) -> *mut Self {
        let sv = __t;
        Self::append_string_view_0(this, sv)
    }

    #[inline]
    pub unsafe fn append_string_view_0(this: *mut Self, __t: basic_string_view<i8, char_traits_i8>) -> *mut Self {
        let sv = __t;
        Self::append_i8_ptr_usize(this, sv.data(), sv.size())
    }

    #[inline]
    pub unsafe fn append___wrap_iter_const_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> *mut Self {
        let sz = Self::__Cr_size_const_a6eef(this);
        let cap = Self::__Cr_capacity_const_ace72(this);
        let n = __Cr_distance_T_T_73_c1179::<i8>(__first, __last) as usize;
        if n == 0 {
            return this;
        }
        if !Self::__addr_in_range_i8(this, __first.op_deref()) {
            if cap.wrapping_sub(sz) < n {
                Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                    this,
                    cap,
                    sz.wrapping_add(n).wrapping_sub(cap),
                    sz,
                    sz,
                    0,
                    0,
                );
            }
            let end = Self::__copy_non_overlapping_range_514b(__first, __last, Self::__Cr___data_f7e7a(this).add(sz));
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(end, 0);
            Self::__Cr___set_size_usize_3258d(this, sz.wrapping_add(n));
            this
        } else {
            rt::local!(temp, Self);
            Self::ctor___wrap_iter_const_i8_ptr_0(
                temp,
                __first,
                __last,
                allocator::<i8> { _empty: 0, _of: std::marker::PhantomData },
            );
            let _temp = rt::guard(temp);
            Self::append_i8_ptr_usize(this, Self::__Cr_data_const_40dc9(temp), Self::__Cr_size_const_a6eef(temp))
        }
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut i8 {
        rt::check!(
            !Self::__Cr_empty_const_672c8(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1400: libc++ Hardening assertion !empty() failed: string::front(): string is empty\n".as_ptr()
            )
        );
        Self::__Cr___get_pointer_61263(this)
    }

    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const i8 {
        rt::check!(
            !Self::__Cr_empty_const_672c8(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1415: libc++ Hardening assertion !empty() failed: string::back(): string is empty\n".as_ptr()
            )
        );
        Self::__Cr_data_const_40dc9(this).add(Self::__Cr_size_const_a6eef(this)).sub(1)
    }

    #[inline]
    pub unsafe fn assign_string_view_0(this: *mut Self, __t: basic_string_view<i8, char_traits_i8>) -> *mut Self {
        let sv = __t;
        Self::assign_i8_ptr_usize(this, sv.data(), sv.size())
    }

    #[inline]
    pub unsafe fn assign_string_ref(this: *mut Self, __str: *const Self) -> *mut Self {
        Self::__Cr_op_assign_string_ref_d0e05(this, __str)
    }

    #[inline]
    pub unsafe fn insert_usize_string_ref(this: *mut Self, __pos1: usize, __str: *const Self) -> *mut Self {
        Self::insert_usize_i8_ptr_usize(
            this,
            __pos1,
            Self::__Cr_data_const_40dc9(__str),
            Self::__Cr_size_const_a6eef(__str),
        )
    }

    #[inline]
    pub unsafe fn insert_const_i8_ptr_0(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: *const i8,
        __last: *const i8,
    ) -> __wrap_iter<*mut i8> {
        let n = __Cr_distance_T_T_73_8171f::<i8>(__first, __last) as usize;
        Self::__insert_with_size_const_i8_ptr_const_i8_ptr(this, __pos, __first, __last, n)
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_i8_ptr_0(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
    ) -> __wrap_iter<*mut i8> {
        let n = __Cr_distance_T_T_73_d2a2d::<i8>(__first, __last) as usize;
        Self::__insert_with_size_b2bb(this, __pos, __first, __last, n)
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_i8_ptr_0(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*mut i8> {
        let n = __Cr_distance_T_T_73_c1179::<i8>(__first, __last) as usize;
        Self::__insert_with_size_433e(this, __pos, __first, __last, n)
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_u8_ptr_0(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
    ) -> __wrap_iter<*mut i8> {
        let n = __Cr_distance_T_T_73_c1179::<u8>(__first, __last) as usize;
        Self::__insert_with_size_4ae7(this, __pos, __first, __last, n)
    }

    #[inline]
    pub unsafe fn find_string_view_0(
        this: *const Self,
        __t: basic_string_view<i8, char_traits_i8>,
        __pos: usize,
    ) -> usize {
        let sv = __t;
        Self::find_i8_ptr_usize_usize_const(this, sv.data(), __pos, sv.size())
    }

    #[inline]
    pub unsafe fn rfind_string_ref(this: *const Self, __str: *const Self, __pos: usize) -> usize {
        Self::rfind_i8_ptr_usize_usize_const(
            this,
            Self::__Cr_data_const_40dc9(__str),
            __pos,
            Self::__Cr_size_const_a6eef(__str),
        )
    }

    #[inline]
    pub unsafe fn find_last_of(this: *const Self, __c: i8, __pos: usize) -> usize { Self::rfind(this, __c, __pos) }

    // compare

    #[inline]
    pub unsafe fn compare_string_ref(this: *const Self, __str: *const Self) -> i32 {
        Self::compare_string_view_0(this, Self::to_string_view(__str))
    }

    #[inline]
    pub unsafe fn compare_string_view_0(this: *const Self, __t: basic_string_view<i8, char_traits_i8>) -> i32 {
        let sv = __t;
        let lhs_sz = Self::__Cr_size_const_a6eef(this);
        let rhs_sz = sv.size();
        let result = char_traits_i8::__Cr_compare_i8_ptr_i8_ptr_usize_8b086(
            Self::__Cr_data_const_40dc9(this),
            sv.data(),
            lhs_sz.min(rhs_sz),
        );
        if result != 0 {
            return result;
        }
        if lhs_sz < rhs_sz {
            return -1;
        }
        if lhs_sz > rhs_sz {
            return 1;
        }
        0
    }

    // ends_with

    #[inline]
    pub unsafe fn ends_with_string_view(this: *const Self, __sv: basic_string_view<i8, char_traits_i8>) -> bool {
        basic_string_view::<i8, char_traits_i8>::new___assume_valid(
            rt::zeroed!(basic_string_view___assume_valid<i8>),
            Self::__Cr_data_const_40dc9(this),
            Self::__Cr_size_const_a6eef(this),
        )
        .ends_with_string_view(__sv)
    }

    #[inline]
    pub unsafe fn ends_with(this: *const Self, __s: *const i8) -> bool {
        Self::ends_with_string_view(this, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(__s))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_const_u8_ptr_const_u8_ptr(
        mut __first: *const u8,
        __last: *const u8,
        mut __dest: *mut i8,
    ) -> *mut i8 {
        while __first != __last {
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(__dest, *__first as i8);
            __dest = __dest.add(1);
            __first = __first.add(1);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_514b(
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __dest: *mut i8,
    ) -> *mut i8 {
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_78697(
            __dest,
            __to_address::<*const i8>(__first),
            __Cr_op_sub_T_T_218_d2053::<i8>(__last, __first) as usize,
        );
        __dest.offset(__Cr_op_sub_T_T_218_d2053::<i8>(__last, __first))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_6d52(
        mut __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
        mut __dest: *mut i8,
    ) -> *mut i8 {
        while !__Cr_op_eq_T_T_1f82b::<u8>(__first, __last) {
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(__dest, *__first.op_deref() as i8);
            __dest = __dest.add(1);
            __wrap_iter::<*const u8>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __insert_from_safe_copy_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        __n: usize,
        __ip: usize,
        __first: *const i8,
        __last: *const i8,
    ) -> __wrap_iter<*mut i8> {
        let mut sz = Self::__Cr_size_const_a6eef(this);
        let cap = Self::__Cr_capacity_const_ace72(this);
        let p: *mut i8;
        if cap.wrapping_sub(sz) >= __n {
            p = Self::__Cr___data_f7e7a(this);
            let n_move = sz.wrapping_sub(__ip);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_1df7a(p.add(__ip).add(__n), p.add(__ip), n_move);
            }
        } else {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                this,
                cap,
                sz.wrapping_add(__n).wrapping_sub(cap),
                sz,
                __ip,
                0,
                __n,
            );
            p = Self::__get_long_pointer(this);
        }
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_3258d(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p.add(sz), 0);
        Self::__copy_non_overlapping_range_const_i8_ptr_const_i8_ptr(__first, __last, p.add(__ip));
        Self::__Cr_begin_97e26(this).__Cr_op_add_isize_const_972f5(__ip as isize)
    }

    #[inline]
    pub unsafe fn __insert_from_safe_copy_2793(
        this: *mut Self,
        __n: usize,
        __ip: usize,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
    ) -> __wrap_iter<*mut i8> {
        let mut sz = Self::__Cr_size_const_a6eef(this);
        let cap = Self::__Cr_capacity_const_ace72(this);
        let p: *mut i8;
        if cap.wrapping_sub(sz) >= __n {
            p = Self::__Cr___data_f7e7a(this);
            let n_move = sz.wrapping_sub(__ip);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_1df7a(p.add(__ip).add(__n), p.add(__ip), n_move);
            }
        } else {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                this,
                cap,
                sz.wrapping_add(__n).wrapping_sub(cap),
                sz,
                __ip,
                0,
                __n,
            );
            p = Self::__get_long_pointer(this);
        }
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_3258d(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p.add(sz), 0);
        Self::__copy_non_overlapping_range_ba2e(__first, __last, p.add(__ip));
        Self::__Cr_begin_97e26(this).__Cr_op_add_isize_const_972f5(__ip as isize)
    }

    #[inline]
    pub unsafe fn __insert_from_safe_copy_d3da(
        this: *mut Self,
        __n: usize,
        __ip: usize,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*mut i8> {
        let mut sz = Self::__Cr_size_const_a6eef(this);
        let cap = Self::__Cr_capacity_const_ace72(this);
        let p: *mut i8;
        if cap.wrapping_sub(sz) >= __n {
            p = Self::__Cr___data_f7e7a(this);
            let n_move = sz.wrapping_sub(__ip);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_1df7a(p.add(__ip).add(__n), p.add(__ip), n_move);
            }
        } else {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                this,
                cap,
                sz.wrapping_add(__n).wrapping_sub(cap),
                sz,
                __ip,
                0,
                __n,
            );
            p = Self::__get_long_pointer(this);
        }
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_3258d(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p.add(sz), 0);
        Self::__copy_non_overlapping_range_514b(__first, __last, p.add(__ip));
        Self::__Cr_begin_97e26(this).__Cr_op_add_isize_const_972f5(__ip as isize)
    }

    #[inline]
    pub unsafe fn __insert_from_safe_copy_e0f0(
        this: *mut Self,
        __n: usize,
        __ip: usize,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
    ) -> __wrap_iter<*mut i8> {
        let mut sz = Self::__Cr_size_const_a6eef(this);
        let cap = Self::__Cr_capacity_const_ace72(this);
        let p: *mut i8;
        if cap.wrapping_sub(sz) >= __n {
            p = Self::__Cr___data_f7e7a(this);
            let n_move = sz.wrapping_sub(__ip);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_1df7a(p.add(__ip).add(__n), p.add(__ip), n_move);
            }
        } else {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                this,
                cap,
                sz.wrapping_add(__n).wrapping_sub(cap),
                sz,
                __ip,
                0,
                __n,
            );
            p = Self::__get_long_pointer(this);
        }
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_3258d(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p.add(sz), 0);
        Self::__copy_non_overlapping_range_6d52(__first, __last, p.add(__ip));
        Self::__Cr_begin_97e26(this).__Cr_op_add_isize_const_972f5(__ip as isize)
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) {
        (*this).__rep_ = rt::zeroed!(basic_string___rep<i8>);
        let mut guard = rt::room!(__exception_guard_noexceptions<basic_string___init_with_sentinel_Lambda<*const i8>>);
        __Cr___make_exception_guard_T_135_366b1::<basic_string___init_with_sentinel_Lambda<*const i8>>(
            &raw mut guard,
            basic_string___init_with_sentinel_Lambda::<*const i8> { this_: this, _of: std::marker::PhantomData },
        );
        while __first != __last {
            Self::push_back(this, *__first);
            __first = __first.add(1);
        }
        __exception_guard_noexceptions::<basic_string___init_with_sentinel_Lambda<*const i8>>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_31e3(
        this: *mut Self,
        mut __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
    ) {
        (*this).__rep_ = rt::zeroed!(basic_string___rep<i8>);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_3b5b2);
        __Cr___make_exception_guard_T_135_366b1::<basic_string___init_with_sentinel_Lambda<__wrap_iter<*mut i8>>>(
            &raw mut guard,
            basic_string___init_with_sentinel_Lambda::<__wrap_iter<*mut i8>> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        while !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
            Self::push_back(this, *__first.op_deref());
            __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
        }
        __Cr___exception_guard_noexceptions_Lambda_3b5b2::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_e99f(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) {
        (*this).__rep_ = rt::zeroed!(basic_string___rep<i8>);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_726c0);
        __Cr___make_exception_guard_T_135_366b1::<basic_string___init_with_sentinel_Lambda<__wrap_iter<*const i8>>>(
            &raw mut guard,
            basic_string___init_with_sentinel_Lambda::<__wrap_iter<*const i8>> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            Self::push_back(this, *__first.op_deref());
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
        __Cr___exception_guard_noexceptions_Lambda_726c0::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_43d2(
        this: *mut Self,
        mut __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
    ) {
        (*this).__rep_ = rt::zeroed!(basic_string___rep<i8>);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_c1e83);
        __Cr___make_exception_guard_T_135_366b1::<basic_string___init_with_sentinel_Lambda<__wrap_iter<*const u8>>>(
            &raw mut guard,
            basic_string___init_with_sentinel_Lambda::<__wrap_iter<*const u8>> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        while !__Cr_op_eq_T_T_1f82b::<u8>(__first, __last) {
            Self::push_back(this, *__first.op_deref() as i8);
            __wrap_iter::<*const u8>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
        __Cr___exception_guard_noexceptions_Lambda_c1e83::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_const_u8_ptr_0(this: *mut Self, __first: *const u8, __last: *const u8) {
        let sz = __Cr_distance_T_T_73_8171f::<u8>(__first, __last) as usize;
        Self::__init_with_size_const_u8_ptr_const_u8_ptr(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __init___wrap_iter_const_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) {
        let sz = __Cr_distance_T_T_73_c1179::<i8>(__first, __last) as usize;
        Self::__init_with_size_db41(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __init___wrap_iter_const_u8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
    ) {
        let sz = __Cr_distance_T_T_73_c1179::<u8>(__first, __last) as usize;
        Self::__init_with_size_cd14(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __init_with_size_const_u8_ptr_const_u8_ptr(
        this: *mut Self,
        __first: *const u8,
        __last: *const u8,
        __sz: usize,
    ) {
        let p = Self::__Cr___init_internal_buffer_usize_9b7fd(this, __sz);
        let mut guard =
            rt::room!(__exception_guard_noexceptions<string___init_with_size_const_u8_ptr_const_u8_ptr_Lambda>);
        __Cr___make_exception_guard_T_135_366b1::<string___init_with_size_const_u8_ptr_const_u8_ptr_Lambda>(
            &raw mut guard,
            string___init_with_size_const_u8_ptr_const_u8_ptr_Lambda { this_: this, _of: std::marker::PhantomData },
        );
        let end = Self::__copy_non_overlapping_range_const_u8_ptr_const_u8_ptr(__first, __last, p);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(end, 0);
        __exception_guard_noexceptions::<string___init_with_size_const_u8_ptr_const_u8_ptr_Lambda>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_db41(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __sz: usize,
    ) {
        let p = Self::__Cr___init_internal_buffer_usize_9b7fd(this, __sz);
        let mut guard = rt::room!(__exception_guard_noexceptions<string___init_with_size_db41_Lambda>);
        __Cr___make_exception_guard_T_135_366b1::<string___init_with_size_db41_Lambda>(
            &raw mut guard,
            string___init_with_size_db41_Lambda { this_: this, _of: std::marker::PhantomData },
        );
        let end = Self::__copy_non_overlapping_range_514b(__first, __last, p);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(end, 0);
        __exception_guard_noexceptions::<string___init_with_size_db41_Lambda>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_cd14(
        this: *mut Self,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
        __sz: usize,
    ) {
        let p = Self::__Cr___init_internal_buffer_usize_9b7fd(this, __sz);
        let mut guard = rt::room!(__exception_guard_noexceptions<string___init_with_size_cd14_Lambda>);
        __Cr___make_exception_guard_T_135_366b1::<string___init_with_size_cd14_Lambda>(
            &raw mut guard,
            string___init_with_size_cd14_Lambda { this_: this, _of: std::marker::PhantomData },
        );
        let end = Self::__copy_non_overlapping_range_6d52(__first, __last, p);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(end, 0);
        __exception_guard_noexceptions::<string___init_with_size_cd14_Lambda>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __insert_with_size_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: *const i8,
        __last: *const i8,
        __n: usize,
    ) -> __wrap_iter<*mut i8> {
        let ip = __Cr_op_sub_T_T_218_e6543::<i8>(__pos, Self::__Cr_begin_97e26(this)) as usize;
        if __n == 0 {
            return Self::__Cr_begin_97e26(this).__Cr_op_add_isize_const_972f5(ip as isize);
        }
        if !Self::__addr_in_range_i8(this, __first) {
            Self::__insert_from_safe_copy_const_i8_ptr_const_i8_ptr(this, __n, ip, __first, __last)
        } else {
            rt::local!(temp, Self);
            Self::ctor_const_i8_ptr_const_i8_ptr(
                temp,
                rt::zeroed!(__init_with_sentinel_tag),
                __first,
                __last,
                allocator::<i8> { _empty: 0, _of: std::marker::PhantomData },
            );
            let _temp = rt::guard(temp);
            Self::__insert_from_safe_copy_d3da(
                this,
                __n,
                ip,
                Self::__Cr_begin_const_a7072(temp),
                Self::__Cr_end_const_83253(temp),
            )
        }
    }

    #[inline]
    pub unsafe fn __insert_with_size_b2bb(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __n: usize,
    ) -> __wrap_iter<*mut i8> {
        let ip = __Cr_op_sub_T_T_218_e6543::<i8>(__pos, Self::__Cr_begin_97e26(this)) as usize;
        if __n == 0 {
            return Self::__Cr_begin_97e26(this).__Cr_op_add_isize_const_972f5(ip as isize);
        }
        if !Self::__addr_in_range_i8(this, __first.op_deref()) {
            Self::__insert_from_safe_copy_2793(this, __n, ip, __first, __last)
        } else {
            rt::local!(temp, Self);
            Self::ctor_548c(
                temp,
                rt::zeroed!(__init_with_sentinel_tag),
                __first,
                __last,
                allocator::<i8> { _empty: 0, _of: std::marker::PhantomData },
            );
            let _temp = rt::guard(temp);
            Self::__insert_from_safe_copy_d3da(
                this,
                __n,
                ip,
                Self::__Cr_begin_const_a7072(temp),
                Self::__Cr_end_const_83253(temp),
            )
        }
    }

    #[inline]
    pub unsafe fn __insert_with_size_433e(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __n: usize,
    ) -> __wrap_iter<*mut i8> {
        let ip = __Cr_op_sub_T_T_218_e6543::<i8>(__pos, Self::__Cr_begin_97e26(this)) as usize;
        if __n == 0 {
            return Self::__Cr_begin_97e26(this).__Cr_op_add_isize_const_972f5(ip as isize);
        }
        if !Self::__addr_in_range_i8(this, __first.op_deref()) {
            Self::__insert_from_safe_copy_d3da(this, __n, ip, __first, __last)
        } else {
            rt::local!(temp, Self);
            Self::ctor_f202(
                temp,
                rt::zeroed!(__init_with_sentinel_tag),
                __first,
                __last,
                allocator::<i8> { _empty: 0, _of: std::marker::PhantomData },
            );
            let _temp = rt::guard(temp);
            Self::__insert_from_safe_copy_d3da(
                this,
                __n,
                ip,
                Self::__Cr_begin_const_a7072(temp),
                Self::__Cr_end_const_83253(temp),
            )
        }
    }

    #[inline]
    pub unsafe fn __insert_with_size_4ae7(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
        __n: usize,
    ) -> __wrap_iter<*mut i8> {
        let ip = __Cr_op_sub_T_T_218_e6543::<i8>(__pos, Self::__Cr_begin_97e26(this)) as usize;
        if __n == 0 {
            return Self::__Cr_begin_97e26(this).__Cr_op_add_isize_const_972f5(ip as isize);
        }
        if !Self::__addr_in_range::<u8>(this, __first.op_deref()) {
            Self::__insert_from_safe_copy_e0f0(this, __n, ip, __first, __last)
        } else {
            rt::local!(temp, Self);
            Self::ctor_ac78(
                temp,
                rt::zeroed!(__init_with_sentinel_tag),
                __first,
                __last,
                allocator::<i8> { _empty: 0, _of: std::marker::PhantomData },
            );
            let _temp = rt::guard(temp);
            Self::__insert_from_safe_copy_d3da(
                this,
                __n,
                ip,
                Self::__Cr_begin_const_a7072(temp),
                Self::__Cr_end_const_83253(temp),
            )
        }
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_i8_ptr(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*mut i8> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<i8>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3312: libc++ Hardening assertion __first <= __last failed: string::erase(first, last) called with invalid range\n".as_ptr()));
        let b = Self::__Cr_begin_97e26(this);
        let r = __Cr_op_sub_T_T_218_e6543::<i8>(__first, b) as usize;
        Self::erase_usize(this, r, __Cr_op_sub_T_T_218_d2053::<i8>(__last, __first) as usize);
        b.__Cr_op_add_isize_const_972f5(r as isize)
    }
}

// operator==

#[inline]
pub unsafe fn op_eq_u16_780d(__lhs: *const u16string, __rhs: *const u16string) -> bool {
    let lhs_sz = u16string::__Cr_size_const_46945(__lhs);
    lhs_sz == u16string::__Cr_size_const_46945(__rhs)
        && char_traits_u16::compare(
            u16string::__Cr_data_const_6b763(__lhs),
            u16string::__Cr_data_const_6b763(__rhs),
            lhs_sz,
        ) == 0
}

#[inline]
pub unsafe fn op_cmp_u16_93a8(__lhs: *const u16string, __rhs: *const u16string) -> strong_ordering {
    op_cmp_u16_char_traits_u16(u16string::to_u16string_view(__lhs), u16string::to_u16string_view(__rhs))
}

// basic_string

// operator +

#[inline]
pub unsafe fn __concatenate_strings_u16_2845(
    ret: *mut u16string,
    __alloc: allocator<u16>,
    __str1: basic_string_view<u16, char_traits_u16>,
    __str2: basic_string_view<u16, char_traits_u16>,
) {
    u16string::ctor___uninitialized_size_tag_usize_allocator_u16_re(
        ret,
        rt::zeroed!(__uninitialized_size_tag),
        __str1.size().wrapping_add(__str2.size()),
        allocator_traits::<allocator<u16>>::select_on_container_copy_construction(__alloc),
    );
    let _r = rt::guard(ret);
    let ptr = u16string::__Cr___data_e9f93(ret);
    __char_traits_base::<u16, u16>::copy(ptr, __str1.data(), __str1.size());
    __char_traits_base::<u16, u16>::copy(ptr.add(__str1.size()), __str2.data(), __str2.size());
    __char_traits_base::<u16, u16>::assign(ptr.add(__str1.size().wrapping_add(__str2.size())), 0);
    core::mem::forget(_r);
}

#[inline]
pub unsafe fn op_add_u16_6043(ret: *mut u16string, __lhs: *const u16string, __rhs: *const u16string) {
    __concatenate_strings_u16_2845(
        ret,
        u16string::get_allocator(__lhs),
        u16string::to_u16string_view(__lhs),
        u16string::to_u16string_view(__rhs),
    );
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8(
    ret: *mut basic_string<i8>,
    __lhs: *const basic_string<i8>,
    __rhs: i8,
) {
    __concatenate_strings_i8_char_traits_i8_allocator_i8(
        ret,
        <basic_string<i8>>::get_allocator(__lhs),
        <basic_string<i8>>::to_string_view(__lhs),
        basic_string_view::<i8, char_traits_i8>::new_T(&raw const __rhs, 1),
    );
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_string_ref(
    ret: *mut basic_string<i8>,
    __lhs: *const basic_string<i8>,
    __rhs: *mut basic_string<i8>,
) {
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, <basic_string<i8>>::insert_usize_string_ref(__rhs, 0, __lhs));
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_3759(
    ret: *mut basic_string<i8>,
    __lhs: *mut basic_string<i8>,
    __rhs: i8,
) {
    <basic_string<i8>>::push_back(__lhs, __rhs);
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, __lhs);
}
