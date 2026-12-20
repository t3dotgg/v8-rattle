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
    distance___wrap_iter_const_i8_ptr, distance___wrap_iter_const_u8_ptr, distance___wrap_iter_i8_ptr,
    distance_const_i8_ptr, distance_const_u8_ptr, distance_u16_ptr,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr, op_eq___wrap_iter_const_i8_ptr_ref};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::pointer_traits::__to_address___wrap_iter_const_i8_ptr_0;
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::__utility::no_destroy::__uninitialized_tag;
use crate::lib::stdexcept::{__Cr___throw_length_error_i8_ptr_ab1ed, __Cr___throw_out_of_range_i8_ptr_e8486};
use crate::lib::string::{
    __concatenate_strings_i8_char_traits_i8_allocator_i8, __init_with_sentinel_tag, __uninitialized_size_tag, string,
    string___rep,
};
use crate::lib::string_view::{string_view, string_view___assume_valid};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b5047, __wrap_iter_const_u8_ptr, op_cmp_const_i8_ptr,
    op_eq___wrap_iter_const_u8_ptr_ref, op_eq___wrap_iter_i8_ptr_ref, op_sub_const_i8_ptr,
    op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref,
};
use crate::src::copies::lib::__memory::allocate_at_least::{
    __Cr___allocation_result_u16_ptr_2841c, __allocate_at_least_allocator_u16_189d,
};
use crate::src::copies::lib::__memory::allocator::{__Cr_allocator_u16_bd7c8, op_eq_i8_i8};
use crate::src::copies::lib::__memory::allocator_traits::__Cr_allocator_traits_allocator_u16_64007;
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_const_u16_u16_ptr_141_9444a, __Cr___to_address_i8_i8_ptr_141_45058,
    __Cr___to_address_u16_u16_ptr_141_9f086, pointer_traits_const_u16_ptr, pointer_traits_u16_ptr,
};
use crate::src::copies::lib::__string::char_traits::{
    __char_traits_base_u16_u16_65535, __str_find_u16_usize_4540, __str_find_u16_usize_8b8f, __str_rfind_u16_usize_7807,
};
use crate::src::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions_Lambda_3b5b2, __Cr___exception_guard_noexceptions_Lambda_60878,
    __Cr___exception_guard_noexceptions_Lambda_726c0, __Cr___exception_guard_noexceptions_Lambda_7f7e2,
    __Cr___exception_guard_noexceptions_Lambda_86a94, __Cr___exception_guard_noexceptions_Lambda_8de3d,
    __Cr___exception_guard_noexceptions_Lambda_92412, __Cr___exception_guard_noexceptions_Lambda_c1e83,
    __Cr___exception_guard_noexceptions_Lambda_f9268, __Cr___make_exception_guard_Lambda_Lambda_135_0bd6b,
    __Cr___make_exception_guard_Lambda_Lambda_135_14875, __Cr___make_exception_guard_Lambda_Lambda_135_1b1b9,
    __Cr___make_exception_guard_Lambda_Lambda_135_4e858, __Cr___make_exception_guard_Lambda_Lambda_135_506f1,
    __Cr___make_exception_guard_Lambda_Lambda_135_6a157, __Cr___make_exception_guard_Lambda_Lambda_135_6c3bf,
    __Cr___make_exception_guard_Lambda_Lambda_135_c23cf, __Cr___make_exception_guard_Lambda_Lambda_135_ceada,
};
use crate::src::copies::lib::__utility::is_pointer_in_range::__is_pointer_in_range_i8_u8_0;
use crate::src::copies::lib::__utility::scope_guard::{
    __make_scope_guard___annotate_new_size, __scope_guard___annotate_new_size,
};
use crate::src::copies::lib::string_view::{op_cmp_u16_char_traits_u16, u16string_view, u16string_view___assume_valid};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __padding_1 {
    pub __padding_: [i8; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct u16string {
    pub __rep_: u16string___rep,
}

impl rt::Destroy for u16string {
    #[inline(always)]
    unsafe fn destroy(this: *mut u16string) { u16string::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct u16string___long {
    pub __data_: *mut u16,
    pub __size_: usize,
    pub bits: u64,
}

impl u16string___long {
    #[inline(always)]
    pub unsafe fn __cap_(&self) -> usize { rt::bits_get(&raw const self.bits, 0, 63) as usize }

    #[inline(always)]
    pub unsafe fn set___cap_(&mut self, value: usize) { rt::bits_set(&raw mut self.bits, 0, 63, value as u64) }

    #[inline(always)]
    pub unsafe fn __is_long_(&self) -> usize { rt::bits_get(&raw const self.bits, 63, 1) as usize }

    #[inline(always)]
    pub unsafe fn set___is_long_(&mut self, value: usize) { rt::bits_set(&raw mut self.bits, 63, 1, value as u64) }
}

impl u16string___long {
    #[inline]
    pub unsafe fn new(__alloc: __Cr___allocation_result_u16_ptr_2841c, __size: usize) -> Self {
        let mut this = Self { __data_: __alloc.ptr, __size_: __size, bits: 0 };
        this.set___cap_(__alloc.count);
        this.set___is_long_(true as usize);
        this
    }
}

pub type u16string_Enum = u32;
impl u16string {
    pub const __min_cap: u16string_Enum = if (size_of::<u16string___long>() - 1) / size_of::<u16>() > 2 {
        ((size_of::<u16string___long>() - 1) / size_of::<u16>()) as u32
    } else {
        2
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct u16string___short {
    pub __data_: [u16; 11],
    pub __padding_: __padding_1,
    pub bits: u8,
}

impl u16string___short {
    #[inline(always)]
    pub unsafe fn __size_(&self) -> u8 { rt::bits_get(&raw const self.bits, 0, 7) as u8 }

    #[inline(always)]
    pub unsafe fn set___size_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits, 0, 7, value as u8) }

    #[inline(always)]
    pub unsafe fn __is_long_(&self) -> u8 { rt::bits_get(&raw const self.bits, 7, 1) as u8 }

    #[inline(always)]
    pub unsafe fn set___is_long_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits, 7, 1, value as u8) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct u16string___rep {
    pub __l: u16string___long,
}

impl u16string___rep {
    #[inline(always)]
    pub unsafe fn __s(&self) -> *mut u16string___short { &raw const *self as *mut u16string___short }
}

impl u16string___rep {
    #[inline]
    pub unsafe fn new___short(__r: u16string___short) -> Self {
        let mut this = Self { __l: rt::room!(u16string___long) };
        *this.__s() = __r;
        this
    }

    #[inline]
    pub unsafe fn new(__r: u16string___long) -> Self { Self { __l: __r } }

    #[inline]
    pub unsafe fn new___uninitialized_tag(p1: __uninitialized_tag) -> Self { Self { __l: rt::room!(u16string___long) } }
}

// annotate the string with its size() at scope exit. The string has to be in a valid state at that point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct u16string___annotate_new_size {
    pub __str_: *mut u16string,
}

impl u16string___annotate_new_size {
    #[inline]
    pub unsafe fn new(__str: *mut u16string) -> Self { Self { __str_: __str } }

    #[inline]
    pub unsafe fn call(this: *mut Self) { u16string::__annotate_new((*this).__str_, u16string::size((*this).__str_)); }
}

impl u16string {
    #[inline]
    pub unsafe fn ctor___uninitialized_size_tag(
        this: *mut Self,
        p1: __uninitialized_size_tag,
        __size: usize,
        __a: __Cr_allocator_u16_bd7c8,
    ) {
        Self::__init_internal_buffer(this, __size);
    }
}

impl string {
    #[inline]
    pub unsafe fn ctor_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        p1: __init_with_sentinel_tag,
        __first: *const i8,
        __last: *const i8,
        __a: allocator_i8,
    ) {
        Self::__init_with_sentinel_const_i8_ptr_const_i8_ptr(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor_548c(
        this: *mut Self,
        p1: __init_with_sentinel_tag,
        __first: __wrap_iter_i8_ptr,
        __last: __wrap_iter_i8_ptr,
        __a: allocator_i8,
    ) {
        Self::__init_with_sentinel_31e3(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor_f202(
        this: *mut Self,
        p1: __init_with_sentinel_tag,
        __first: __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
        __a: allocator_i8,
    ) {
        Self::__init_with_sentinel_e99f(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor_ac78(
        this: *mut Self,
        p1: __init_with_sentinel_tag,
        __first: __wrap_iter_const_u8_ptr,
        __last: __wrap_iter_const_u8_ptr,
        __a: allocator_i8,
    ) {
        Self::__init_with_sentinel_43d2(this, __first, __last);
    }
}

impl u16string {
    #[inline]
    pub unsafe fn __make_const_iterator(this: *const Self, __p: *const u16) -> __Cr___wrap_iter_const_u16_ptr_b5047 {
        __Cr___wrap_iter_const_u16_ptr_b5047::new(__p)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__rep_ = rt::zeroed!(u16string___rep);
        Self::__annotate_new(this, 0);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_u16string_ref_91281(this: *mut Self, __str: *const Self) {
        _ = __Cr_allocator_traits_allocator_u16_64007::select_on_container_copy_construction_allocator_u16_0(
            *(__str as *const __Cr_allocator_u16_bd7c8),
        );
        if !Self::__is_long(__str) {
            (*this).__rep_ = (*__str).__rep_;
            Self::__annotate_new(this, Self::__get_short_size(this));
        } else {
            Self::__init_copy_ctor_external(
                this,
                __Cr___to_address_const_u16_u16_ptr_141_9444a(Self::__get_long_pointer_const(__str)),
                Self::__get_long_size(__str),
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_u16string_ref_71e14(this: *mut Self, __str: *mut Self) {
        (*this).__rep_ = (*__str).__rep_;
        (*__str).__rep_ = rt::zeroed!(u16string___rep);
        Self::__annotate_new(__str, 0);
        if !Self::__is_long(this) {
            Self::__annotate_new(this, Self::size(this));
        }
    }
}

impl string {
    #[inline]
    pub unsafe fn ctor_string_ref_allocator_i8_ref(this: *mut Self, __str: *mut Self, __a: *const allocator_i8) {
        if Self::__is_long(__str) && !op_eq_i8_i8(*__a, *(__str as *mut allocator_i8)) {
            Self::__init_i8_ptr(
                this,
                __Cr___to_address_i8_i8_ptr_141_45058(Self::__get_long_pointer(__str)),
                Self::__get_long_size(__str),
            );
        } else {
            if !Self::__is_long(__str) {
                Self::__annotate_delete(__str);
            }
            (*this).__rep_ = (*__str).__rep_;
            (*__str).__rep_ = rt::zeroed!(string___rep);
            Self::__annotate_new(__str, 0);
            if !Self::__is_long(this) && this != __str {
                Self::__annotate_new(this, Self::size(this));
            }
        }
    }
}

impl u16string {
    #[inline]
    pub unsafe fn ctor_0(this: *mut Self, __s: *const u16, __a: __Cr_allocator_u16_bd7c8) {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1012: libc++ Hardening assertion __s != nullptr failed: basic_string(const char*, allocator) detected nullptr\n".as_ptr()));
        Self::__init(this, __s, char_traits_u16::length(__s));
    }
}

impl string {
    #[inline]
    pub unsafe fn ctor_i8_ptr(this: *mut Self, __s: *const i8, __n: usize, __a: allocator_i8) {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1024: libc++ Hardening assertion __n == 0 || __s != nullptr failed: basic_string(const char*, n, allocator) detected nullptr\n".as_ptr()));
        Self::__init_i8_ptr(this, __s, __n);
    }
}

impl u16string {
    #[inline]
    pub unsafe fn ctor_u16_ptr(this: *mut Self, __s: *const u16, __n: usize, __a: __Cr_allocator_u16_bd7c8) {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1024: libc++ Hardening assertion __n == 0 || __s != nullptr failed: basic_string(const char*, n, allocator) detected nullptr\n".as_ptr()));
        Self::__init(this, __s, __n);
    }

    #[inline]
    pub unsafe fn ctor_u16string_ref_usize_usize_allocator_u16_ref(
        this: *mut Self,
        __str: *const Self,
        __pos: usize,
        __n: usize,
        __a: __Cr_allocator_u16_bd7c8,
    ) {
        let str_sz = Self::size(__str);
        if __pos > str_sz {
            Self::__throw_out_of_range();
        }
        Self::__init(this, Self::data_const(__str).add(__pos), __n.min(str_sz.wrapping_sub(__pos)));
    }
}

impl string {
    #[inline]
    pub unsafe fn ctor_const_u8_ptr_0(this: *mut Self, __first: *const u8, __last: *const u8, __a: allocator_i8) {
        Self::__init_const_u8_ptr_0(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_const_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
        __a: allocator_i8,
    ) {
        Self::__init___wrap_iter_const_i8_ptr_0(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_const_u8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter_const_u8_ptr,
        __last: __wrap_iter_const_u8_ptr,
        __a: allocator_i8,
    ) {
        Self::__init___wrap_iter_const_u8_ptr_0(this, __first, __last);
    }
}

impl u16string {
    #[inline]
    pub unsafe fn ctor_u16_ptr_0(this: *mut Self, __first: *mut u16, __last: *mut u16, __a: __Cr_allocator_u16_bd7c8) {
        Self::__init_u16_ptr_0(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor_const_i8_ptr_0(
        this: *mut Self,
        __first: *const i8,
        __last: *const i8,
        __a: __Cr_allocator_u16_bd7c8,
    ) {
        Self::__init_const_i8_ptr_0(this, __first, __last);
    }

    // TODO(boomanaiden154): Once we mark this in destructors as dead on return,
    // we can use a normal call to __reset_internal_buffer and remove the extra
    // __rep constructor.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__reset_internal_buffer(this, u16string___rep::new___uninitialized_tag(rt::zeroed!(__uninitialized_tag)));
    }

    #[inline]
    pub unsafe fn to_u16string_view(this: *const Self) -> u16string_view {
        u16string_view::new___assume_valid(
            rt::zeroed!(u16string_view___assume_valid),
            Self::data_const(this),
            Self::size(this),
        )
    }
}

impl string {
    #[inline]
    pub unsafe fn op_assign_string_view_0(this: *mut Self, __t: string_view) -> *mut Self {
        let sv = __t;
        Self::assign_string_view_0(this, sv)
    }
}

impl u16string {
    #[inline]
    pub unsafe fn __Cr_op_assign_u16string_ref_b3287(this: *mut Self, __str: *mut Self) -> *mut Self {
        Self::__move_assign(this, __str, rt::zeroed!(true_type));
        this
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr___wrap_iter_const_u16_ptr_b5047 {
        Self::__make_const_iterator(this, Self::__get_pointer_const(this))
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr___wrap_iter_const_u16_ptr_b5047 {
        Self::__make_const_iterator(this, Self::__get_pointer_const(this).add(Self::size(this)))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::__is_long(this) { Self::__get_long_size(this) } else { Self::__get_short_size(this) }
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { Self::size(this) }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        let m = __Cr_allocator_traits_allocator_u16_64007::max_size_allocator_u16_0(
            *(this as *const __Cr_allocator_u16_bd7c8),
        );
        if m <= usize::MAX / 2 {
            let res: usize = m.wrapping_sub(16);
            // When the __endian_factor == 2, our string representation assumes that the capacity
            // (including the null terminator) is always even, so we have to make sure the lowest bit isn't set when the
            // string grows to max_size()
            // We have to allocate space for the null terminator, but max_size() doesn't include it.
            res.wrapping_sub(1)
        } else {
            let uses_lsb: bool = false;
            if uses_lsb { m.wrapping_sub(16).wrapping_sub(1) } else { (m / 2).wrapping_sub(16).wrapping_sub(1) }
        }
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        (if Self::__is_long(this) { Self::__get_long_cap(this) } else { Self::__min_cap as usize }).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __pos: usize) -> *const u16 {
        rt::check!(
            __pos <= Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1268: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n"
                    .as_ptr()
            )
        );
        Self::data_const(this).add(__pos)
    }

    #[inline]
    pub unsafe fn op_add_assign_u16string_ref(this: *mut Self, __str: *const Self) -> *mut Self {
        Self::append_u16string_ref(this, __str)
    }
}

impl string {
    #[inline]
    pub unsafe fn op_add_assign_string_view_0(this: *mut Self, __t: string_view) -> *mut Self {
        let sv = __t;
        Self::append_string_view_0(this, sv)
    }
}

impl u16string {
    #[inline]
    pub unsafe fn append_u16string_ref(this: *mut Self, __str: *const Self) -> *mut Self {
        Self::append_usize(this, Self::data_const(__str), Self::size(__str))
    }
}

impl string {
    #[inline]
    pub unsafe fn append_string_view_0(this: *mut Self, __t: string_view) -> *mut Self {
        let sv = __t;
        Self::append_i8_ptr_usize(this, sv.__Cr_data_const_6cc5d(), sv.__Cr_size_const_ed89c())
    }

    #[inline]
    pub unsafe fn append___wrap_iter_const_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
    ) -> *mut Self {
        let sz = Self::size(this);
        let cap = Self::capacity(this);
        let n = distance___wrap_iter_const_i8_ptr(__first, __last) as usize;
        if n == 0 {
            return this;
        }
        if !Self::__addr_in_range_i8(this, __first.__Cr_op_deref_const_ec9da()) {
            if cap.wrapping_sub(sz) < n {
                Self::__grow_by_without_replace(this, cap, sz.wrapping_add(n).wrapping_sub(cap), sz, sz, 0, 0);
            }
            Self::__annotate_increase(this, n);
            let end = Self::__copy_non_overlapping_range_514b(__first, __last, Self::__data(this).add(sz));
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(end, 0);
            Self::__set_size(this, sz.wrapping_add(n));
            this
        } else {
            let mut temp = rt::room!(Self);
            Self::ctor___wrap_iter_const_i8_ptr_0(&raw mut temp, __first, __last, *(this as *mut allocator_i8));
            let ___temp = rt::guard(&raw mut temp);
            Self::append_i8_ptr_usize(this, Self::data_const(&raw const temp), Self::size(&raw const temp))
        }
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut i8 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1400: libc++ Hardening assertion !empty() failed: string::front(): string is empty\n".as_ptr()
            )
        );
        Self::__get_pointer(this)
    }

    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const i8 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1415: libc++ Hardening assertion !empty() failed: string::back(): string is empty\n".as_ptr()
            )
        );
        Self::data_const(this).add(Self::size(this)).sub(1)
    }

    #[inline]
    pub unsafe fn assign_string_view_0(this: *mut Self, __t: string_view) -> *mut Self {
        let sv = __t;
        Self::assign_i8_ptr_usize(this, sv.__Cr_data_const_6cc5d(), sv.__Cr_size_const_ed89c())
    }

    #[inline]
    pub unsafe fn assign_string_ref(this: *mut Self, __str: *const Self) -> *mut Self {
        Self::__Cr_op_assign_string_ref_d0e05(this, __str)
    }

    #[inline]
    pub unsafe fn insert_usize_string_ref(this: *mut Self, __pos1: usize, __str: *const Self) -> *mut Self {
        Self::insert_usize_i8_ptr_usize(this, __pos1, Self::data_const(__str), Self::size(__str))
    }

    #[inline]
    pub unsafe fn insert_const_i8_ptr_0(
        this: *mut Self,
        __pos: __wrap_iter_const_i8_ptr,
        __first: *const i8,
        __last: *const i8,
    ) -> __wrap_iter_i8_ptr {
        let n = distance_const_i8_ptr(__first, __last) as usize;
        Self::__insert_with_size_const_i8_ptr_const_i8_ptr(this, __pos, __first, __last, n)
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_i8_ptr_0(
        this: *mut Self,
        __pos: __wrap_iter_const_i8_ptr,
        __first: __wrap_iter_i8_ptr,
        __last: __wrap_iter_i8_ptr,
    ) -> __wrap_iter_i8_ptr {
        let n = distance___wrap_iter_i8_ptr(__first, __last) as usize;
        Self::__insert_with_size_b2bb(this, __pos, __first, __last, n)
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_i8_ptr_0(
        this: *mut Self,
        __pos: __wrap_iter_const_i8_ptr,
        __first: __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
    ) -> __wrap_iter_i8_ptr {
        let n = distance___wrap_iter_const_i8_ptr(__first, __last) as usize;
        Self::__insert_with_size_433e(this, __pos, __first, __last, n)
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_u8_ptr_0(
        this: *mut Self,
        __pos: __wrap_iter_const_i8_ptr,
        __first: __wrap_iter_const_u8_ptr,
        __last: __wrap_iter_const_u8_ptr,
    ) -> __wrap_iter_i8_ptr {
        let n = distance___wrap_iter_const_u8_ptr(__first, __last) as usize;
        Self::__insert_with_size_4ae7(this, __pos, __first, __last, n)
    }
}

impl u16string {
    #[inline]
    pub unsafe fn substr(ret: *mut Self, this: *const Self, __pos: usize, __n: usize) {
        Self::ctor_u16string_ref_usize_usize_allocator_u16_ref(
            ret,
            this,
            __pos,
            __n,
            rt::zeroed!(__Cr_allocator_u16_bd7c8),
        );
    }

    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const u16 { Self::data_const(this) }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const u16 {
        __Cr___to_address_const_u16_u16_ptr_141_9444a(Self::__get_pointer_const(this))
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u16 {
        __Cr___to_address_u16_u16_ptr_141_9f086(Self::__get_pointer(this))
    }

    #[inline]
    pub unsafe fn __data(this: *mut Self) -> *mut u16 {
        __Cr___to_address_u16_u16_ptr_141_9f086(Self::__get_pointer(this))
    }

    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> __Cr_allocator_u16_bd7c8 {
        *(this as *const __Cr_allocator_u16_bd7c8)
    }

    #[inline]
    pub unsafe fn find_u16string_ref(this: *const Self, __str: *const Self, __pos: usize) -> usize {
        Self::find_u16_ptr(this, Self::data_const(__str), __pos, Self::size(__str))
    }
}

impl string {
    #[inline]
    pub unsafe fn find_string_view_0(this: *const Self, __t: string_view, __pos: usize) -> usize {
        let sv = __t;
        Self::find_i8_ptr_usize_usize_const(this, sv.__Cr_data_const_6cc5d(), __pos, sv.__Cr_size_const_ed89c())
    }
}

impl u16string {
    #[inline]
    pub unsafe fn find_u16_ptr(this: *const Self, __s: *const u16, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1758: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find(): received nullptr\n".as_ptr()));
        __str_find_u16_usize_8b8f(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn find(this: *const Self, __c: u16, __pos: usize) -> usize {
        __str_find_u16_usize_4540(Self::data_const(this), Self::size(this), __c, __pos)
    }
}

impl string {
    #[inline]
    pub unsafe fn rfind_string_ref(this: *const Self, __str: *const Self, __pos: usize) -> usize {
        Self::rfind_i8_ptr_usize_usize_const(this, Self::data_const(__str), __pos, Self::size(__str))
    }
}

impl u16string {
    #[inline]
    pub unsafe fn rfind(this: *const Self, __str: *const Self, __pos: usize) -> usize {
        Self::rfind_u16_ptr(this, Self::data_const(__str), __pos, Self::size(__str))
    }

    #[inline]
    pub unsafe fn rfind_u16_ptr(this: *const Self, __s: *const u16, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1789: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::rfind(): received nullptr\n".as_ptr()));
        __str_rfind_u16_usize_7807(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }
}

impl string {
    #[inline]
    pub unsafe fn find_last_of(this: *const Self, __c: i8, __pos: usize) -> usize { Self::rfind(this, __c, __pos) }

    #[inline]
    pub unsafe fn compare_string_ref(this: *const Self, __str: *const Self) -> i32 {
        Self::compare_string_view_0(this, Self::to_string_view(__str))
    }

    #[inline]
    pub unsafe fn compare_string_view_0(this: *const Self, __t: string_view) -> i32 {
        let sv = __t;
        let lhs_sz = Self::size(this);
        let rhs_sz: usize = sv.__Cr_size_const_ed89c();
        let result = char_traits_i8::__Cr_compare_i8_ptr_i8_ptr_usize_8b086(
            Self::data_const(this),
            sv.__Cr_data_const_6cc5d(),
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

    #[inline]
    pub unsafe fn ends_with_string_view(this: *const Self, __sv: string_view) -> bool {
        string_view::__Cr_new___assume_valid_i8_ptr_usize_3fdec(
            rt::zeroed!(string_view___assume_valid),
            Self::data_const(this),
            Self::size(this),
        )
        .ends_with_string_view(__sv)
    }

    #[inline]
    pub unsafe fn ends_with(this: *const Self, __s: *const i8) -> bool {
        Self::ends_with_string_view(this, string_view::__Cr_new_i8_ptr_1bb49(__s))
    }
}

impl u16string {
    #[inline]
    pub unsafe fn __is_long(this: *const Self) -> bool {
        let o_1 = (*this).__rep_.__s();
        (*o_1).__is_long_() != 0
    }

    #[inline]
    pub unsafe fn __fits_in_sso(__sz: usize) -> bool { __sz < Self::__min_cap as usize }
}

impl string {
    // Copy [__first, __last) into [__dest, __dest + (__last - __first)). Assumes that the ranges don't overlap.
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
        __first: __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
        __dest: *mut i8,
    ) -> *mut i8 {
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_78697(
            __dest,
            __to_address___wrap_iter_const_i8_ptr_0(__first),
            op_sub_const_i8_ptr(__last, __first) as usize,
        );
        __dest.offset(op_sub_const_i8_ptr(__last, __first))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_6d52(
        mut __first: __wrap_iter_const_u8_ptr,
        __last: __wrap_iter_const_u8_ptr,
        mut __dest: *mut i8,
    ) -> *mut i8 {
        while !op_eq___wrap_iter_const_u8_ptr_ref(__first, __last) {
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(__dest, *__first.op_deref() as i8);
            __dest = __dest.add(1);
            __wrap_iter_const_u8_ptr::op_inc(&raw mut __first);
        }
        __dest
    }
}

impl u16string {
    #[inline]
    pub unsafe fn __copy_non_overlapping_range_u16_ptr_u16_ptr(
        __first: *mut u16,
        __last: *mut u16,
        __dest: *mut u16,
    ) -> *mut u16 {
        __char_traits_base_u16_u16_65535::copy(
            __dest,
            __Cr___to_address_u16_u16_ptr_141_9f086(__first),
            rt::ptr_diff(__last, __first) as usize,
        );
        __dest.offset(rt::ptr_diff(__last, __first))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_const_i8_ptr_const_i8_ptr(
        mut __first: *const i8,
        __last: *const i8,
        mut __dest: *mut u16,
    ) -> *mut u16 {
        while __first != __last {
            __char_traits_base_u16_u16_65535::assign(__dest, *__first as u16);
            __dest = __dest.add(1);
            __first = __first.add(1);
        }
        __dest
    }
}

impl string {
    #[inline]
    pub unsafe fn __insert_from_safe_copy_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        __n: usize,
        __ip: usize,
        __first: *const i8,
        __last: *const i8,
    ) -> __wrap_iter_i8_ptr {
        let mut sz = Self::size(this);
        let cap = Self::capacity(this);
        let mut p = std::ptr::null_mut::<i8>();
        if cap.wrapping_sub(sz) >= __n {
            Self::__annotate_increase(this, __n);
            p = Self::__data(this);
            let n_move: usize = sz.wrapping_sub(__ip);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_1df7a(p.add(__ip).add(__n), p.add(__ip), n_move);
            }
        } else {
            Self::__grow_by_without_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __ip, 0, __n);
            p = __Cr___to_address_i8_i8_ptr_141_45058(Self::__get_long_pointer(this));
        }
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p.add(sz), 0);
        Self::__copy_non_overlapping_range_const_i8_ptr_const_i8_ptr(__first, __last, p.add(__ip));
        Self::begin(this).__Cr_op_add_isize_const_25494(__ip as isize)
    }

    #[inline]
    pub unsafe fn __insert_from_safe_copy_2793(
        this: *mut Self,
        __n: usize,
        __ip: usize,
        __first: __wrap_iter_i8_ptr,
        __last: __wrap_iter_i8_ptr,
    ) -> __wrap_iter_i8_ptr {
        let mut sz = Self::size(this);
        let cap = Self::capacity(this);
        let mut p = std::ptr::null_mut::<i8>();
        if cap.wrapping_sub(sz) >= __n {
            Self::__annotate_increase(this, __n);
            p = Self::__data(this);
            let n_move: usize = sz.wrapping_sub(__ip);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_1df7a(p.add(__ip).add(__n), p.add(__ip), n_move);
            }
        } else {
            Self::__grow_by_without_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __ip, 0, __n);
            p = __Cr___to_address_i8_i8_ptr_141_45058(Self::__get_long_pointer(this));
        }
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p.add(sz), 0);
        Self::__copy_non_overlapping_range_ba2e(__first, __last, p.add(__ip));
        Self::begin(this).__Cr_op_add_isize_const_25494(__ip as isize)
    }

    #[inline]
    pub unsafe fn __insert_from_safe_copy_d3da(
        this: *mut Self,
        __n: usize,
        __ip: usize,
        __first: __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
    ) -> __wrap_iter_i8_ptr {
        let mut sz = Self::size(this);
        let cap = Self::capacity(this);
        let mut p = std::ptr::null_mut::<i8>();
        if cap.wrapping_sub(sz) >= __n {
            Self::__annotate_increase(this, __n);
            p = Self::__data(this);
            let n_move: usize = sz.wrapping_sub(__ip);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_1df7a(p.add(__ip).add(__n), p.add(__ip), n_move);
            }
        } else {
            Self::__grow_by_without_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __ip, 0, __n);
            p = __Cr___to_address_i8_i8_ptr_141_45058(Self::__get_long_pointer(this));
        }
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p.add(sz), 0);
        Self::__copy_non_overlapping_range_514b(__first, __last, p.add(__ip));
        Self::begin(this).__Cr_op_add_isize_const_25494(__ip as isize)
    }

    #[inline]
    pub unsafe fn __insert_from_safe_copy_e0f0(
        this: *mut Self,
        __n: usize,
        __ip: usize,
        __first: __wrap_iter_const_u8_ptr,
        __last: __wrap_iter_const_u8_ptr,
    ) -> __wrap_iter_i8_ptr {
        let mut sz = Self::size(this);
        let cap = Self::capacity(this);
        let mut p = std::ptr::null_mut::<i8>();
        if cap.wrapping_sub(sz) >= __n {
            Self::__annotate_increase(this, __n);
            p = Self::__data(this);
            let n_move: usize = sz.wrapping_sub(__ip);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_1df7a(p.add(__ip).add(__n), p.add(__ip), n_move);
            }
        } else {
            Self::__grow_by_without_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __ip, 0, __n);
            p = __Cr___to_address_i8_i8_ptr_141_45058(Self::__get_long_pointer(this));
        }
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p.add(sz), 0);
        Self::__copy_non_overlapping_range_6d52(__first, __last, p.add(__ip));
        Self::begin(this).__Cr_op_add_isize_const_25494(__ip as isize)
    }
}

impl u16string {
    #[inline]
    pub unsafe fn __set_short_size(this: *mut Self, __s: usize) {
        let o_1 = (*this).__rep_.__s();
        (*o_1).set___size_(__s as u8);
        let o_2 = (*this).__rep_.__s();
        (*o_2).set___is_long_(false as u8);
    }

    #[inline]
    pub unsafe fn __get_short_size(this: *const Self) -> usize {
        let o_1 = (*this).__rep_.__s();
        (*o_1).__size_() as usize
    }

    #[inline]
    pub unsafe fn __set_long_size(this: *mut Self, __s: usize) { (*this).__rep_.__l.__size_ = __s; }

    #[inline]
    pub unsafe fn __get_long_size(this: *const Self) -> usize { (*this).__rep_.__l.__size_ }

    #[inline]
    pub unsafe fn __set_size(this: *mut Self, __s: usize) {
        if Self::__is_long(this) {
            Self::__set_long_size(this, __s);
        } else {
            Self::__set_short_size(this, __s);
        }
    }

    #[inline]
    pub unsafe fn __get_long_cap(this: *const Self) -> usize { (*this).__rep_.__l.__cap_() }

    #[inline]
    pub unsafe fn __get_long_pointer(this: *mut Self) -> *mut u16 { (*this).__rep_.__l.__data_ }

    #[inline]
    pub unsafe fn __get_long_pointer_const(this: *const Self) -> *const u16 { (*this).__rep_.__l.__data_ }

    #[inline]
    pub unsafe fn __get_short_pointer(this: *mut Self) -> *mut u16 {
        pointer_traits_u16_ptr::pointer_to(&raw mut (*(*this).__rep_.__s()).__data_[0])
    }

    #[inline]
    pub unsafe fn __get_short_pointer_const(this: *const Self) -> *const u16 {
        pointer_traits_const_u16_ptr::pointer_to(&raw const (*(*this).__rep_.__s()).__data_[0])
    }

    #[inline]
    pub unsafe fn __get_pointer(this: *mut Self) -> *mut u16 {
        if Self::__is_long(this) { Self::__get_long_pointer(this) } else { Self::__get_short_pointer(this) }
    }

    #[inline]
    pub unsafe fn __get_pointer_const(this: *const Self) -> *const u16 {
        if Self::__is_long(this) { Self::__get_long_pointer_const(this) } else { Self::__get_short_pointer_const(this) }
    }

    #[inline]
    pub unsafe fn __allocate_long_buffer_usize(
        __alloc: *mut __Cr_allocator_u16_bd7c8,
        __size: usize,
        __min_capacity: usize,
    ) -> u16string___long {
        let buffer = __allocate_at_least_allocator_u16_189d(__alloc, Self::__align_allocation_size(__min_capacity));
        u16string___long::new(buffer, __size)
    }

    #[inline]
    pub unsafe fn __allocate_long_buffer(__alloc: *mut __Cr_allocator_u16_bd7c8, __size: usize) -> u16string___long {
        Self::__allocate_long_buffer_usize(__alloc, __size, __size)
    }

    #[inline]
    pub unsafe fn __reset_internal_buffer(this: *mut Self, __new_rep: u16string___rep) {
        Self::__annotate_delete(this);
        if Self::__is_long(this) {
            __Cr_allocator_traits_allocator_u16_64007::deallocate(
                this as *mut __Cr_allocator_u16_bd7c8,
                Self::__get_long_pointer(this),
                Self::__get_long_cap(this),
            );
        }
        (*this).__rep_ = __new_rep;
    }

    #[inline]
    pub unsafe fn __init_internal_buffer(this: *mut Self, __size: usize) -> *mut u16 {
        if __size > Self::max_size(this) {
            Self::__throw_length_error();
        }
        if Self::__fits_in_sso(__size) {
            Self::__set_short_size(this, __size);
            Self::__annotate_new(this, __size);
            Self::__get_short_pointer(this)
        } else {
            (*this).__rep_.__l = Self::__allocate_long_buffer(this as *mut __Cr_allocator_u16_bd7c8, __size);
            Self::__annotate_new(this, __size);
            Self::__get_long_pointer(this)
        }
    }

    #[inline]
    pub unsafe fn __annotate_contiguous_container(
        this: *const Self,
        __old_mid: *const rt::c_void,
        __new_mid: *const rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn __annotate_new(this: *const Self, __current_size: usize) {
        Self::__annotate_contiguous_container(
            this,
            Self::data_const(this).add(Self::capacity(this)).add(1) as *const rt::c_void,
            Self::data_const(this).add(__current_size).add(1) as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn __annotate_delete(this: *const Self) {
        Self::__annotate_contiguous_container(
            this,
            Self::data_const(this).add(Self::size(this)).add(1) as *const rt::c_void,
            Self::data_const(this).add(Self::capacity(this)).add(1) as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn __annotate_increase(this: *const Self, __n: usize) {
        Self::__annotate_contiguous_container(
            this,
            Self::data_const(this).add(Self::size(this)).add(1) as *const rt::c_void,
            Self::data_const(this).add(Self::size(this)).add(1).add(__n) as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn __annotate_shrink(this: *const Self, __old_size: usize) {
        Self::__annotate_contiguous_container(
            this,
            Self::data_const(this).add(__old_size).add(1) as *const rt::c_void,
            Self::data_const(this).add(Self::size(this)).add(1) as *const rt::c_void,
        );
    }
}

// Disable ASan annotations and enable them again when going out of scope. It is assumed that the string is in a valid
// state at that point, so `size()` can be called safely.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct u16string___annotation_guard {
    pub __str_: *mut u16string,
}

impl rt::Destroy for u16string___annotation_guard {
    #[inline(always)]
    unsafe fn destroy(this: *mut u16string___annotation_guard) { u16string___annotation_guard::dtor(this) }
}

impl u16string___annotation_guard {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __str: *mut u16string) {
        (*this).__str_ = __str;
        u16string::__annotate_delete((*this).__str_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { u16string::__annotate_new((*this).__str_, u16string::size((*this).__str_)); }
}

impl u16string {
    #[inline]
    pub unsafe fn __align_it_8(__s: usize) -> usize { __s.wrapping_add(8 - 1) & !(8 - 1) }

    #[inline]
    pub unsafe fn __align_allocation_size(__size: usize) -> usize {
        let mut guess = Self::__align_it_8(__size.wrapping_add(1));
        if guess == (Self::__min_cap as i32 + 1) as usize {
            guess = guess.wrapping_add(1);
        }
        guess
    }

    #[inline]
    pub unsafe fn __get_amortized_growth_capacity(this: *mut Self, __required_capacity: usize) -> usize {
        let max_size = Self::max_size(this);
        if __required_capacity > max_size {
            Self::__throw_length_error();
        }
        let current_cap = Self::capacity(this);
        if current_cap > (max_size / 2).wrapping_sub(16) {
            return max_size;
        }
        __required_capacity.max(2usize.wrapping_mul(current_cap))
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __str: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __str, rt::zeroed!(true_type));
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: true_type) {}
}

impl string {
    #[inline]
    pub unsafe fn __addr_in_range_u8(this: *const Self, __v: *const u8) -> bool {
        __is_pointer_in_range_i8_u8_0(Self::data_const(this), Self::data_const(this).add(Self::size(this)).add(1), __v)
    }
}

impl u16string {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"basic_string".as_ptr()) }

    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! { __Cr___throw_out_of_range_i8_ptr_e8486(c"basic_string".as_ptr()) }

    #[inline]
    pub unsafe fn __init(this: *mut Self, __s: *const u16, __sz: usize) {
        let p = Self::__init_internal_buffer(this, __sz);
        __char_traits_base_u16_u16_65535::copy(__Cr___to_address_u16_u16_ptr_141_9f086(p), __s, __sz);
        __char_traits_base_u16_u16_65535::assign(p.add(__sz), 0);
    }

    #[inline(never)]
    pub unsafe fn __init_copy_ctor_external(this: *mut Self, __s: *const u16, __sz: usize) {
        let p = Self::__init_internal_buffer(this, __sz);
        __char_traits_base_u16_u16_65535::copy(__Cr___to_address_u16_u16_ptr_141_9f086(p), __s, __sz.wrapping_add(1));
    }
}

impl string {
    #[inline]
    pub unsafe fn __init_with_sentinel_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) {
        (*this).__rep_ = rt::zeroed!(string___rep);
        Self::__annotate_new(this, 0);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_60878);
        __Cr___make_exception_guard_Lambda_Lambda_135_1b1b9(
            &raw mut guard,
            string___init_with_sentinel_const_i8_ptr_const_i8_ptr_Lambda { this_: this },
        );
        while __first != __last {
            Self::push_back(this, *__first);
            __first = __first.add(1);
        }
        __Cr___exception_guard_noexceptions_Lambda_60878::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_31e3(
        this: *mut Self,
        mut __first: __wrap_iter_i8_ptr,
        __last: __wrap_iter_i8_ptr,
    ) {
        (*this).__rep_ = rt::zeroed!(string___rep);
        Self::__annotate_new(this, 0);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_3b5b2);
        __Cr___make_exception_guard_Lambda_Lambda_135_14875(
            &raw mut guard,
            string___init_with_sentinel_31e3_Lambda { this_: this },
        );
        while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
            Self::push_back(this, *__first.__Cr_op_deref_const_31ed8());
            __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
        }
        __Cr___exception_guard_noexceptions_Lambda_3b5b2::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_e99f(
        this: *mut Self,
        mut __first: __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
    ) {
        (*this).__rep_ = rt::zeroed!(string___rep);
        Self::__annotate_new(this, 0);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_726c0);
        __Cr___make_exception_guard_Lambda_Lambda_135_c23cf(
            &raw mut guard,
            string___init_with_sentinel_e99f_Lambda { this_: this },
        );
        while !op_eq___wrap_iter_const_i8_ptr_ref(__first, __last) {
            Self::push_back(this, *__first.__Cr_op_deref_const_ec9da());
            __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __first);
        }
        __Cr___exception_guard_noexceptions_Lambda_726c0::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_43d2(
        this: *mut Self,
        mut __first: __wrap_iter_const_u8_ptr,
        __last: __wrap_iter_const_u8_ptr,
    ) {
        (*this).__rep_ = rt::zeroed!(string___rep);
        Self::__annotate_new(this, 0);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_c1e83);
        __Cr___make_exception_guard_Lambda_Lambda_135_506f1(
            &raw mut guard,
            string___init_with_sentinel_43d2_Lambda { this_: this },
        );
        while !op_eq___wrap_iter_const_u8_ptr_ref(__first, __last) {
            Self::push_back(this, *__first.op_deref() as i8);
            __wrap_iter_const_u8_ptr::op_inc(&raw mut __first);
        }
        __Cr___exception_guard_noexceptions_Lambda_c1e83::__complete(&raw mut guard);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___init_with_sentinel_31e3_Lambda {
    pub this_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___init_with_sentinel_e99f_Lambda {
    pub this_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___init_with_sentinel_const_i8_ptr_const_i8_ptr_Lambda {
    pub this_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___init_with_sentinel_43d2_Lambda {
    pub this_: *mut string,
}

impl string {
    #[inline]
    pub unsafe fn __init_const_u8_ptr_0(this: *mut Self, __first: *const u8, __last: *const u8) {
        let sz = distance_const_u8_ptr(__first, __last) as usize;
        Self::__init_with_size_const_u8_ptr_const_u8_ptr(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __init___wrap_iter_const_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
    ) {
        let sz = distance___wrap_iter_const_i8_ptr(__first, __last) as usize;
        Self::__init_with_size_db41(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __init___wrap_iter_const_u8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter_const_u8_ptr,
        __last: __wrap_iter_const_u8_ptr,
    ) {
        let sz = distance___wrap_iter_const_u8_ptr(__first, __last) as usize;
        Self::__init_with_size_cd14(this, __first, __last, sz);
    }
}

impl u16string {
    #[inline]
    pub unsafe fn __init_u16_ptr_0(this: *mut Self, __first: *mut u16, __last: *mut u16) {
        let sz = distance_u16_ptr(__first, __last) as usize;
        Self::__init_with_size_u16_ptr_u16_ptr(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __init_const_i8_ptr_0(this: *mut Self, __first: *const i8, __last: *const i8) {
        let sz = distance_const_i8_ptr(__first, __last) as usize;
        Self::__init_with_size_const_i8_ptr_const_i8_ptr(this, __first, __last, sz);
    }
}

impl string {
    #[inline]
    pub unsafe fn __init_with_size_const_u8_ptr_const_u8_ptr(
        this: *mut Self,
        __first: *const u8,
        __last: *const u8,
        __sz: usize,
    ) {
        let p = Self::__init_internal_buffer(this, __sz);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_7f7e2);
        __Cr___make_exception_guard_Lambda_Lambda_135_6a157(
            &raw mut guard,
            string___init_with_size_const_u8_ptr_const_u8_ptr_Lambda { this_: this },
        );
        let end = Self::__copy_non_overlapping_range_const_u8_ptr_const_u8_ptr(
            __first,
            __last,
            __Cr___to_address_i8_i8_ptr_141_45058(p),
        );
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(end, 0);
        __Cr___exception_guard_noexceptions_Lambda_7f7e2::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_db41(
        this: *mut Self,
        __first: __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
        __sz: usize,
    ) {
        let p = Self::__init_internal_buffer(this, __sz);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_8de3d);
        __Cr___make_exception_guard_Lambda_Lambda_135_4e858(
            &raw mut guard,
            string___init_with_size_db41_Lambda { this_: this },
        );
        let end = Self::__copy_non_overlapping_range_514b(__first, __last, __Cr___to_address_i8_i8_ptr_141_45058(p));
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(end, 0);
        __Cr___exception_guard_noexceptions_Lambda_8de3d::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_cd14(
        this: *mut Self,
        __first: __wrap_iter_const_u8_ptr,
        __last: __wrap_iter_const_u8_ptr,
        __sz: usize,
    ) {
        let p = Self::__init_internal_buffer(this, __sz);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_f9268);
        __Cr___make_exception_guard_Lambda_Lambda_135_6c3bf(
            &raw mut guard,
            string___init_with_size_cd14_Lambda { this_: this },
        );
        let end = Self::__copy_non_overlapping_range_6d52(__first, __last, __Cr___to_address_i8_i8_ptr_141_45058(p));
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(end, 0);
        __Cr___exception_guard_noexceptions_Lambda_f9268::__complete(&raw mut guard);
    }
}

impl u16string {
    #[inline]
    pub unsafe fn __init_with_size_u16_ptr_u16_ptr(this: *mut Self, __first: *mut u16, __last: *mut u16, __sz: usize) {
        let p = Self::__init_internal_buffer(this, __sz);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_86a94);
        __Cr___make_exception_guard_Lambda_Lambda_135_0bd6b(
            &raw mut guard,
            u16string___init_with_size_u16_ptr_u16_ptr_Lambda { this_: this },
        );
        let end = Self::__copy_non_overlapping_range_u16_ptr_u16_ptr(
            __first,
            __last,
            __Cr___to_address_u16_u16_ptr_141_9f086(p),
        );
        __char_traits_base_u16_u16_65535::assign(end, 0);
        __Cr___exception_guard_noexceptions_Lambda_86a94::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        __first: *const i8,
        __last: *const i8,
        __sz: usize,
    ) {
        let p = Self::__init_internal_buffer(this, __sz);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_92412);
        __Cr___make_exception_guard_Lambda_Lambda_135_ceada(
            &raw mut guard,
            u16string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda { this_: this },
        );
        let end = Self::__copy_non_overlapping_range_const_i8_ptr_const_i8_ptr(
            __first,
            __last,
            __Cr___to_address_u16_u16_ptr_141_9f086(p),
        );
        __char_traits_base_u16_u16_65535::assign(end, 0);
        __Cr___exception_guard_noexceptions_Lambda_92412::__complete(&raw mut guard);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___init_with_size_const_u8_ptr_const_u8_ptr_Lambda {
    pub this_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___init_with_size_db41_Lambda {
    pub this_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___init_with_size_cd14_Lambda {
    pub this_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct u16string___init_with_size_u16_ptr_u16_ptr_Lambda {
    pub this_: *mut u16string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct u16string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda {
    pub this_: *mut u16string,
}

impl u16string {
    #[inline]
    pub unsafe fn __grow_by_and_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: *const u16,
    ) {
        let mut buffer = Self::__allocate_long_buffer_usize(
            this as *mut __Cr_allocator_u16_bd7c8,
            0,
            Self::__get_amortized_growth_capacity(this, __old_cap.wrapping_add(__delta_cap)),
        );
        let old_p = Self::__data(this);
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__scope_guard___annotate_new_size);
        __make_scope_guard___annotate_new_size(&raw mut guard, u16string___annotate_new_size::new(this));
        let ___guard = rt::guard(&raw mut guard);
        if __n_copy != 0 {
            __char_traits_base_u16_u16_65535::copy(
                __Cr___to_address_u16_u16_ptr_141_9f086(buffer.__data_),
                old_p,
                __n_copy,
            );
        }
        if __n_add != 0 {
            __char_traits_base_u16_u16_65535::copy(
                __Cr___to_address_u16_u16_ptr_141_9f086(buffer.__data_).add(__n_copy),
                __p_new_stuff,
                __n_add,
            );
        }
        let sec_cp_sz: usize = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            __char_traits_base_u16_u16_65535::copy(
                __Cr___to_address_u16_u16_ptr_141_9f086(buffer.__data_).add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        buffer.__size_ = __n_copy.wrapping_add(__n_add).wrapping_add(sec_cp_sz);
        __char_traits_base_u16_u16_65535::assign(buffer.__data_.add(buffer.__size_), 0);
        Self::__reset_internal_buffer(this, u16string___rep::new(buffer));
    }

    // __grow_by is deprecated because it does not set the size. It may not update the size when the size is changed, and it
    // may also not set the size at all when the string was short initially. This leads to unpredictable size value. It is
    // not removed or changed to avoid breaking the ABI.
    #[inline]
    pub unsafe fn __grow_by(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut buffer = Self::__allocate_long_buffer_usize(
            this as *mut __Cr_allocator_u16_bd7c8,
            0,
            Self::__get_amortized_growth_capacity(this, __old_cap.wrapping_add(__delta_cap)),
        );
        let old_p = Self::__data(this);
        if __n_copy != 0 {
            __char_traits_base_u16_u16_65535::copy(
                __Cr___to_address_u16_u16_ptr_141_9f086(buffer.__data_),
                old_p,
                __n_copy,
            );
        }
        let sec_cp_sz: usize = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            __char_traits_base_u16_u16_65535::copy(
                __Cr___to_address_u16_u16_ptr_141_9f086(buffer.__data_).add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        // This is -1 to make sure the caller sets the size properly, since old versions of this function didn't set the size
        // at all.
        buffer.__size_ = usize::MAX;
        Self::__reset_internal_buffer(this, u16string___rep::new(buffer));
    }

    #[inline]
    pub unsafe fn __grow_by_without_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__scope_guard___annotate_new_size);
        __make_scope_guard___annotate_new_size(&raw mut guard, u16string___annotate_new_size::new(this));
        let ___guard = rt::guard(&raw mut guard);
        Self::__grow_by(this, __old_cap, __delta_cap, __old_sz, __n_copy, __n_del, __n_add);
        // Due to the ABI of __grow_by we have to set the size after calling it.
        Self::__set_long_size(this, __old_sz.wrapping_sub(__n_del).wrapping_add(__n_add));
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_0(this: *mut Self, __s: *const u16, __n: usize) -> *mut Self {
        let cap = Self::__get_long_cap(this);
        let size = Self::__get_long_size(this);
        if __n >= cap {
            Self::__grow_by_and_replace(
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
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__scope_guard___annotate_new_size);
        __make_scope_guard___annotate_new_size(&raw mut guard, u16string___annotate_new_size::new(this));
        let ___guard = rt::guard(&raw mut guard);
        let p: *mut u16 = Self::__get_long_pointer(this);
        Self::__set_long_size(this, __n);
        __char_traits_base_u16_u16_65535::copy(__Cr___to_address_u16_u16_ptr_141_9f086(p), __s, __n);
        __char_traits_base_u16_u16_65535::assign(p.add(__n), 0);
        this
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_1(this: *mut Self, __s: *const u16, __n: usize) -> *mut Self {
        let cap: usize = 11;
        let size = Self::__get_short_size(this);
        if __n >= cap {
            Self::__grow_by_and_replace(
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
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__scope_guard___annotate_new_size);
        __make_scope_guard___annotate_new_size(&raw mut guard, u16string___annotate_new_size::new(this));
        let ___guard = rt::guard(&raw mut guard);
        let p: *mut u16 = Self::__get_short_pointer(this);
        Self::__set_short_size(this, __n);
        __char_traits_base_u16_u16_65535::copy(__Cr___to_address_u16_u16_ptr_141_9f086(p), __s, __n);
        __char_traits_base_u16_u16_65535::assign(p.add(__n), 0);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_u16string_ref_4dff5(this: *mut Self, __str: *const Self) -> *mut Self {
        if this as *const Self == __str {
            return this;
        }
        if Self::__is_long(this) {
            return Self::__assign_no_alias_0(this, Self::data_const(__str), Self::size(__str));
        }
        if Self::__is_long(__str) {
            return Self::__assign_no_alias_1(this, Self::data_const(__str), Self::size(__str));
        }
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__scope_guard___annotate_new_size);
        __make_scope_guard___annotate_new_size(&raw mut guard, u16string___annotate_new_size::new(this));
        let ___guard = rt::guard(&raw mut guard);
        (*this).__rep_ = (*__str).__rep_;
        this
    }

    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __str: *mut Self, p2: true_type) {
        Self::__annotate_delete(this);
        if Self::__is_long(this) {
            Self::__reset_internal_buffer(this, u16string___rep::new___short(rt::zeroed!(u16string___short)));
        }
        let str_old_size = Self::size(__str);
        let str_was_short: bool = !Self::__is_long(__str);
        Self::__move_assign_alloc(this, __str);
        (*this).__rep_ = (*__str).__rep_;
        Self::__set_short_size(__str, 0);
        __char_traits_base_u16_u16_65535::assign(Self::__get_short_pointer(__str).add(0), 0);
        if str_was_short && this != __str {
            Self::__annotate_shrink(__str, str_old_size);
        } else {
            // ASan annotations: was long, so object memory is unpoisoned as new.
            // Or is same as *this, and __annotate_delete() was called.
            Self::__annotate_new(__str, 0);
        }
        // ASan annotations: Guard against `std::string s; s = std::move(s);`
        // You can find more here: https://en.cppreference.com/w/cpp/utility/move
        // Quote: "Unless otherwise specified, all standard library objects that have been moved
        // from are placed in a "valid but unspecified state", meaning the object's class
        // invariants hold (so functions without preconditions, such as the assignment operator,
        // can be safely used on the object after it was moved from):"
        // Quote: "v = std::move(v); // the value of v is unspecified"
        if !Self::__is_long(this) && __str != this {
            // If it is long string, delete was never called on original __str's buffer.
            Self::__annotate_new(this, Self::__get_short_size(this));
        }
    }

    #[inline]
    pub unsafe fn append_usize(this: *mut Self, __s: *const u16, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:2965: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::append received nullptr\n".as_ptr()));
        let cap = Self::capacity(this);
        let mut sz = Self::size(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_and_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, __n, __s);
            return this;
        }
        if __n == 0 {
            return this;
        }
        Self::__annotate_increase(this, __n);
        let p = Self::__data(this);
        __char_traits_base_u16_u16_65535::copy(p.add(sz), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        __char_traits_base_u16_u16_65535::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, __c: u16) {
        let mut is_short: bool = !Self::__is_long(this);
        let mut cap: usize = 0;
        let mut sz: usize = 0;
        if is_short {
            cap = (Self::__min_cap as i32 - 1) as usize;
            sz = Self::__get_short_size(this);
        } else {
            cap = Self::__get_long_cap(this).wrapping_sub(1);
            sz = Self::__get_long_size(this);
        }
        if sz == cap {
            Self::__grow_by_without_replace(this, cap, 1, sz, sz, 0, 0);
            is_short = false;
        }
        Self::__annotate_increase(this, 1);
        let mut p = std::ptr::null_mut::<u16>();
        if is_short {
            p = Self::__get_short_pointer(this).add(sz);
            Self::__set_short_size(this, sz.wrapping_add(1));
        } else {
            p = Self::__get_long_pointer(this).add(sz);
            Self::__set_long_size(this, sz.wrapping_add(1));
        }
        __char_traits_base_u16_u16_65535::assign(p, __c);
        p = p.add(1);
        __char_traits_base_u16_u16_65535::assign(p, 0);
    }
}

impl string {
    #[inline]
    pub unsafe fn __insert_with_size_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        __pos: __wrap_iter_const_i8_ptr,
        __first: *const i8,
        __last: *const i8,
        __n: usize,
    ) -> __wrap_iter_i8_ptr {
        let a_2 = Self::begin(this);
        let ip = op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref(__pos, a_2) as usize;
        if __n == 0 {
            return Self::begin(this).__Cr_op_add_isize_const_25494(ip as isize);
        }
        if !Self::__addr_in_range_i8(this, __first) {
            Self::__insert_from_safe_copy_const_i8_ptr_const_i8_ptr(this, __n, ip, __first, __last)
        } else {
            let mut temp = rt::room!(Self);
            Self::ctor_const_i8_ptr_const_i8_ptr(
                &raw mut temp,
                rt::zeroed!(__init_with_sentinel_tag),
                __first,
                __last,
                *(this as *mut allocator_i8),
            );
            let ___temp = rt::guard(&raw mut temp);
            Self::__insert_from_safe_copy_d3da(
                this,
                __n,
                ip,
                Self::begin_const(&raw const temp),
                Self::end_const(&raw const temp),
            )
        }
    }

    #[inline]
    pub unsafe fn __insert_with_size_b2bb(
        this: *mut Self,
        __pos: __wrap_iter_const_i8_ptr,
        __first: __wrap_iter_i8_ptr,
        __last: __wrap_iter_i8_ptr,
        __n: usize,
    ) -> __wrap_iter_i8_ptr {
        let a_2 = Self::begin(this);
        let ip = op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref(__pos, a_2) as usize;
        if __n == 0 {
            return Self::begin(this).__Cr_op_add_isize_const_25494(ip as isize);
        }
        if !Self::__addr_in_range_i8(this, __first.__Cr_op_deref_const_31ed8()) {
            Self::__insert_from_safe_copy_2793(this, __n, ip, __first, __last)
        } else {
            let mut temp = rt::room!(Self);
            Self::ctor_548c(
                &raw mut temp,
                rt::zeroed!(__init_with_sentinel_tag),
                __first,
                __last,
                *(this as *mut allocator_i8),
            );
            let ___temp = rt::guard(&raw mut temp);
            Self::__insert_from_safe_copy_d3da(
                this,
                __n,
                ip,
                Self::begin_const(&raw const temp),
                Self::end_const(&raw const temp),
            )
        }
    }

    #[inline]
    pub unsafe fn __insert_with_size_433e(
        this: *mut Self,
        __pos: __wrap_iter_const_i8_ptr,
        __first: __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
        __n: usize,
    ) -> __wrap_iter_i8_ptr {
        let a_2 = Self::begin(this);
        let ip = op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref(__pos, a_2) as usize;
        if __n == 0 {
            return Self::begin(this).__Cr_op_add_isize_const_25494(ip as isize);
        }
        if !Self::__addr_in_range_i8(this, __first.__Cr_op_deref_const_ec9da()) {
            Self::__insert_from_safe_copy_d3da(this, __n, ip, __first, __last)
        } else {
            let mut temp = rt::room!(Self);
            Self::ctor_f202(
                &raw mut temp,
                rt::zeroed!(__init_with_sentinel_tag),
                __first,
                __last,
                *(this as *mut allocator_i8),
            );
            let ___temp = rt::guard(&raw mut temp);
            Self::__insert_from_safe_copy_d3da(
                this,
                __n,
                ip,
                Self::begin_const(&raw const temp),
                Self::end_const(&raw const temp),
            )
        }
    }

    #[inline]
    pub unsafe fn __insert_with_size_4ae7(
        this: *mut Self,
        __pos: __wrap_iter_const_i8_ptr,
        __first: __wrap_iter_const_u8_ptr,
        __last: __wrap_iter_const_u8_ptr,
        __n: usize,
    ) -> __wrap_iter_i8_ptr {
        let a_2 = Self::begin(this);
        let ip = op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref(__pos, a_2) as usize;
        if __n == 0 {
            return Self::begin(this).__Cr_op_add_isize_const_25494(ip as isize);
        }
        if !Self::__addr_in_range_u8(this, __first.op_deref()) {
            Self::__insert_from_safe_copy_e0f0(this, __n, ip, __first, __last)
        } else {
            let mut temp = rt::room!(Self);
            Self::ctor_ac78(
                &raw mut temp,
                rt::zeroed!(__init_with_sentinel_tag),
                __first,
                __last,
                *(this as *mut allocator_i8),
            );
            let ___temp = rt::guard(&raw mut temp);
            Self::__insert_from_safe_copy_d3da(
                this,
                __n,
                ip,
                Self::begin_const(&raw const temp),
                Self::end_const(&raw const temp),
            )
        }
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_i8_ptr(
        this: *mut Self,
        __first: __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
    ) -> __wrap_iter_i8_ptr {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(op_cmp_const_i8_ptr(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3312: libc++ Hardening assertion __first <= __last failed: string::erase(first, last) called with invalid range\n".as_ptr()));
        let b = Self::begin(this);
        let r = op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref(__first, b) as usize;
        Self::erase_usize(this, r, op_sub_const_i8_ptr(__last, __first) as usize);
        b.__Cr_op_add_isize_const_25494(r as isize)
    }
}

impl u16string {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __requested_capacity: usize) {
        if __requested_capacity > Self::max_size(this) {
            Self::__throw_length_error();
        }
        // Make sure reserve(n) never shrinks. This is technically only required in C++20
        // and later (since P0966R1), however we provide consistent behavior in all Standard
        // modes because this function is instantiated in the shared library.
        if __requested_capacity <= Self::capacity(this) {
            return;
        }
        let mut g = rt::room!(u16string___annotation_guard);
        u16string___annotation_guard::ctor(&raw mut g, this);
        let ___g = rt::guard(&raw mut g);
        let buffer = Self::__allocate_long_buffer_usize(
            this as *mut __Cr_allocator_u16_bd7c8,
            Self::size(this),
            __requested_capacity,
        );
        __char_traits_base_u16_u16_65535::copy(
            __Cr___to_address_u16_u16_ptr_141_9f086(buffer.__data_),
            Self::data(this),
            buffer.__size_.wrapping_add(1),
        );
        Self::__reset_internal_buffer(this, u16string___rep::new(buffer));
    }
}

#[inline]
pub unsafe fn op_eq_u16_780d(__lhs: *const u16string, __rhs: *const u16string) -> bool {
    let lhs_sz = u16string::size(__lhs);
    lhs_sz == u16string::size(__rhs)
        && char_traits_u16::compare(u16string::data_const(__lhs), u16string::data_const(__rhs), lhs_sz) == 0
}

#[inline]
pub unsafe fn op_cmp_u16_93a8(__lhs: *const u16string, __rhs: *const u16string) -> strong_ordering {
    op_cmp_u16_char_traits_u16(u16string::to_u16string_view(__lhs), u16string::to_u16string_view(__rhs))
}

#[inline]
pub unsafe fn __concatenate_strings_u16_2845(
    ret: *mut u16string,
    __alloc: __Cr_allocator_u16_bd7c8,
    __str1: u16string_view,
    __str2: u16string_view,
) {
    u16string::ctor___uninitialized_size_tag(
        ret,
        rt::zeroed!(__uninitialized_size_tag),
        __str1.size().wrapping_add(__str2.size()),
        __Cr_allocator_traits_allocator_u16_64007::select_on_container_copy_construction_allocator_u16_0(__alloc),
    );
    let ___r = rt::guard(ret);
    let ptr = u16string::__data(ret);
    __char_traits_base_u16_u16_65535::copy(ptr, __str1.data(), __str1.size());
    __char_traits_base_u16_u16_65535::copy(ptr.add(__str1.size()), __str2.data(), __str2.size());
    __char_traits_base_u16_u16_65535::assign(ptr.add(__str1.size().wrapping_add(__str2.size())), 0);
    ___r.forget();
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
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8(ret: *mut string, __lhs: *const string, __rhs: i8) {
    __concatenate_strings_i8_char_traits_i8_allocator_i8(
        ret,
        string::get_allocator(__lhs),
        string::to_string_view(__lhs),
        string_view::new_i8_ptr_usize(&raw const __rhs, 1),
    );
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_string_ref(
    ret: *mut string,
    __lhs: *const string,
    __rhs: *mut string,
) {
    string::__Cr_ctor_string_ref_c350e(ret, string::insert_usize_string_ref(__rhs, 0, __lhs));
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_3759(ret: *mut string, __lhs: *mut string, __rhs: i8) {
    string::push_back(__lhs, __rhs);
    string::__Cr_ctor_string_ref_c350e(ret, __lhs);
}
