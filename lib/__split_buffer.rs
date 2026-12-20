// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_921f, __uninitialized_allocator_relocate_9fb1,
    __uninitialized_allocator_relocate_allocator_usize_usize_ptr,
};
use crate::lib::__memory::allocate_at_least::{
    __allocate_at_least_1194, __allocate_at_least_ab09, __allocate_at_least_allocator_usize_0813,
};
use crate::lib::__memory::allocator::{
    allocator_MemoryRegion, allocator_SharedLibraryAddress, allocator_pair_string_string, allocator_string,
    allocator_string_ptr, allocator_usize,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_allocator_MemoryRegion, allocator_traits_allocator_SharedLibraryAddress,
    allocator_traits_allocator_pair_string_string, allocator_traits_allocator_string,
    allocator_traits_allocator_string_ptr, allocator_traits_allocator_usize,
};
use crate::lib::__memory::pointer_traits::{
    __to_address_MemoryRegion, __to_address_SharedLibraryAddress, __to_address_pair_string_string, __to_address_string,
    __to_address_usize,
};
use crate::lib::__type_traits::integral_constant::false_type;
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__utility::swap::{swap_MemoryRegion_ptr, swap_SharedLibraryAddress_ptr, swap_usize, swap_usize_ptr};
use crate::lib::string::string;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_pointer_layout_1e63 {
    pub __front_cap_: *mut *mut string,
    pub __begin_: *mut *mut string,
    pub __end_: *mut *mut string,
    pub __back_cap_: *mut *mut string,
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___front_cap_9cbf0(this: *mut Self) -> *mut *mut string { (*this).__front_cap_ }

    #[inline]
    pub unsafe fn __Cr_begin_bc6c6(this: *mut Self) -> *mut *mut string { (*this).__begin_ }

    #[inline]
    pub unsafe fn __Cr_end_e8361(this: *mut Self) -> *mut *mut string { (*this).__end_ }

    #[inline]
    pub unsafe fn __Cr_capacity_const_e39ed(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__front_cap_) as usize
    }

    #[inline]
    pub unsafe fn __Cr___get_allocator_69745(this: *mut Self) -> *mut allocator_string_ptr {
        this as *mut allocator_string_ptr
    }

    #[inline]
    pub unsafe fn __Cr___set_sentinel_string_ptr_ptr_d2287(this: *mut Self, __new_end: *mut *mut string) {
        (*this).__end_ = __new_end;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_a64d {
    pub __front_cap_: *mut pair_string_string,
    pub __begin_: *mut pair_string_string,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_fe78 {
    pub __front_cap_: *mut string,
    pub __begin_: *mut string,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_9e88 {
    pub __front_cap_: *mut usize,
    pub __begin_: *mut usize,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_1e79 {
    pub __front_cap_: *mut MemoryRegion,
    pub __begin_: *mut MemoryRegion,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_4cbd {
    pub __front_cap_: *mut OS_SharedLibraryAddress,
    pub __begin_: *mut OS_SharedLibraryAddress,
    pub __size_: usize,
    pub __cap_: usize,
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr_new_allocator_usize_ref_b093f(__alloc: allocator_usize) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<usize>(),
            __begin_: std::ptr::null_mut::<usize>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_1e79 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_MemoryRegion) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<MemoryRegion>(),
            __begin_: std::ptr::null_mut::<MemoryRegion>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_4cbd {
    #[inline]
    pub unsafe fn new(__alloc: allocator_SharedLibraryAddress) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<OS_SharedLibraryAddress>(),
            __begin_: std::ptr::null_mut::<OS_SharedLibraryAddress>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_a64d {
    #[inline]
    pub unsafe fn __Cr___front_cap_0a6c2(this: *mut Self) -> *mut pair_string_string { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___front_cap_b38a6(this: *mut Self) -> *mut string { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr___front_cap_916f2(this: *mut Self) -> *mut usize { (*this).__front_cap_ }

    #[inline]
    pub unsafe fn __Cr___front_cap_ce422(this: *mut Self) -> *mut usize { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_1e79 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut MemoryRegion { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_4cbd {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut OS_SharedLibraryAddress { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_a64d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_string_string { (*this).__begin_ }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr_begin_0ad0e(this: *mut Self) -> *mut string { (*this).__begin_ }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr_begin_12566(this: *mut Self) -> *mut usize { (*this).__begin_ }
}

impl __split_buffer_size_layout_1e79 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut MemoryRegion { (*this).__begin_ }
}

impl __split_buffer_size_layout_4cbd {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut OS_SharedLibraryAddress { (*this).__begin_ }
}

impl __split_buffer_size_layout_a64d {
    #[inline]
    pub unsafe fn __Cr_end_17b4a(this: *mut Self) -> *mut pair_string_string { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr_end_7bf85(this: *mut Self) -> *mut string { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr_end_cda6b(this: *mut Self) -> *mut usize { (*this).__begin_.add((*this).__size_) }

    #[inline]
    pub unsafe fn __Cr_end_33f47(this: *mut Self) -> *mut usize { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_1e79 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut MemoryRegion { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_4cbd {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut OS_SharedLibraryAddress { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_a64d {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr_capacity_const_387f4(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr_capacity_const_14e8d(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_1e79 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_4cbd {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_a64d {
    #[inline]
    pub unsafe fn __Cr___get_allocator_e1a21(this: *mut Self) -> *mut allocator_pair_string_string {
        this as *mut allocator_pair_string_string
    }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___get_allocator_7a28c(this: *mut Self) -> *mut allocator_string { this as *mut allocator_string }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr___get_allocator_399b7(this: *mut Self) -> *mut allocator_usize { this as *mut allocator_usize }

    #[inline]
    pub unsafe fn __Cr___get_allocator_6bdbd(this: *mut Self) -> *mut allocator_usize { this as *mut allocator_usize }
}

impl __split_buffer_size_layout_1e79 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_MemoryRegion {
        this as *mut allocator_MemoryRegion
    }
}

impl __split_buffer_size_layout_4cbd {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_SharedLibraryAddress {
        this as *mut allocator_SharedLibraryAddress
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr___set_data_usize_ptr_db93d(this: *mut Self, __new_first: *mut usize) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_1e79 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut MemoryRegion) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_4cbd {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut OS_SharedLibraryAddress) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr___set_valid_range_usize_ptr_usize_ptr_b356a(
        this: *mut Self,
        __new_begin: *mut usize,
        __new_end: *mut usize,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__Cr___set_sentinel_usize_ptr_9525f(this, __new_end);
    }
}

impl __split_buffer_size_layout_1e79 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut MemoryRegion, __new_end: *mut MemoryRegion) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_4cbd {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut OS_SharedLibraryAddress,
        __new_end: *mut OS_SharedLibraryAddress,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_a64d {
    #[inline]
    pub unsafe fn __Cr___set_sentinel_pair_string_string_ptr_661e8(
        this: *mut Self,
        __new_end: *mut pair_string_string,
    ) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___set_sentinel_string_ptr_773ac(this: *mut Self, __new_end: *mut string) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr___set_sentinel_usize_ptr_9525f(this: *mut Self, __new_end: *mut usize) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }

    #[inline]
    pub unsafe fn __Cr___set_sentinel_usize_ptr_6479e(this: *mut Self, __new_end: *mut usize) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_1e79 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut MemoryRegion) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_4cbd {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut OS_SharedLibraryAddress) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr___set_capacity_usize_c1060(this: *mut Self, __new_capacity: usize) {
        (*this).__cap_ = __new_capacity;
    }
}

impl __split_buffer_size_layout_1e79 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_4cbd {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr___swap_layouts_usize_ptr_ref_usize_ref_usize_ref_334c5(
        this: *mut Self,
        __begin: *mut *mut usize,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_usize_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_1e79 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut MemoryRegion,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_MemoryRegion_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_4cbd {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut OS_SharedLibraryAddress,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_SharedLibraryAddress_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr___relocate_usize_ptr_ref_usize_ref_usize_ref_e082c(
        this: *mut Self,
        __first: *mut *mut usize,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut usize = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut usize = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_usize_usize_ptr(
            this as *mut allocator_usize,
            __to_address_usize(*__first),
            __to_address_usize(last),
            __to_address_usize(new_begin),
        );
        Self::__Cr___set_valid_range_usize_ptr_usize_ptr_b356a(this, new_begin, Self::__Cr_end_33f47(this));
        *__n = 0;
        Self::__Cr___swap_layouts_usize_ptr_ref_usize_ref_usize_ref_334c5(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_1e79 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut MemoryRegion,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut MemoryRegion = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut MemoryRegion = (*__first).add(*__n);
        __uninitialized_allocator_relocate_9fb1(
            this as *mut allocator_MemoryRegion,
            __to_address_MemoryRegion(*__first),
            __to_address_MemoryRegion(last),
            __to_address_MemoryRegion(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4cbd {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut OS_SharedLibraryAddress,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut OS_SharedLibraryAddress = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut OS_SharedLibraryAddress = (*__first).add(*__n);
        __uninitialized_allocator_relocate_921f(
            this as *mut allocator_SharedLibraryAddress,
            __to_address_SharedLibraryAddress(*__first),
            __to_address_SharedLibraryAddress(last),
            __to_address_SharedLibraryAddress(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
// relocating its contents until it runs out of room. This characteristic sets it apart from
// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
// for implementing both `std::vector` and `std::deque`.
//
// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
// uninitialized memory and `x` denotes a valid object):
//
//     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
//      ^                  ^                                    ^                       ^
//  __front_cap_        __begin_                              __end_               __back_cap_
//
// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
//
// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
// `_Layout` allows the above pointers to be stored as different representations, such as integer
// offsets. A layout class template must provide the following interface:
//
//    template<class _Tp, class _Allocator, class _Layout>
//    class __layout {
//    protected:
//      using value_type                     = _Tp;
//      using allocator_type                 = _Allocator;
//      using __alloc_traits                 = allocator_traits<allocator_type>;
//      using reference                      = value_type&;
//      using const_reference                = const value_type&;
//      using size_type                      = typename __alloc_traits::size_type;
//      using difference_type                = typename __alloc_traits::difference_type;
//      using pointer                        = typename __alloc_traits::pointer;
//      using const_pointer                  = typename __alloc_traits::const_pointer;
//      using iterator                       = pointer;
//      using const_iterator                 = const_pointer;
//      using __sentinel_type                = /* type that represents the layout's sentinel */;
//
//    public:
//      __layout() = default;
//      explicit __layout(const allocator_type&);
//
//      pointer __front_cap();
//      const_pointer __front_cap() const;
//
//      pointer begin();
//      const_pointer begin() const;
//
//      pointer end();
//      pointer end() const;
//
//      size_type size() const;
//      bool empty() const;
//      size_type capacity() const;
//
//      allocator_type& __get_allocator();
//      allocator_type const& __get_allocator() const;
//
//      __sentinel_type __raw_sentinel() const;
//      __sentinel_type __raw_capacity() const;
//
//      void __set_data(pointer);
//      void __set_valid_range(pointer __begin, pointer __end);
//      void __set_valid_range(pointer __begin, size_type __size);
//      void __set_sentinel(pointer __end);
//      void __set_sentinel(size_type __size);
//
//      void __set_capacity(size_type __capacity);
//      void __set_capacity(pointer __capacity);
//
//      size_type __front_spare() const;
//      size_type __back_spare() const;
//
//      reference back();
//      const_reference back() const;
//
//      template<class _OtherLayout>
//      void __swap_without_allocator(_OtherLayout&);
//      void swap(__layout&);
//
//      void __reset();
//      void __copy_without_alloc(__layout const&);
//    };
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_511f {
    pub base: __split_buffer_size_layout_a64d,
}

impl rt::Destroy for __split_buffer_511f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_511f) { __split_buffer_511f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_string_ptr_3201 {
    pub base: __split_buffer_pointer_layout_1e63,
}

impl rt::Destroy for __split_buffer_string_ptr_3201 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_string_ptr_3201) {
        __split_buffer_string_ptr_3201::__Cr_dtor_7c424(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_string_a8b6 {
    pub base: __split_buffer_size_layout_fe78,
}

impl rt::Destroy for __split_buffer_string_a8b6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_string_a8b6) { __split_buffer_string_a8b6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_usize_3b9e {
    pub base: __split_buffer_size_layout_9e88,
}

impl rt::Destroy for __split_buffer_usize_3b9e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_usize_3b9e) { __split_buffer_usize_3b9e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_MemoryRegion_1d53 {
    pub base: __split_buffer_size_layout_1e79,
}

impl rt::Destroy for __split_buffer_MemoryRegion_1d53 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_MemoryRegion_1d53) { __split_buffer_MemoryRegion_1d53::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_42a4 {
    pub base: __split_buffer_size_layout_4cbd,
}

impl rt::Destroy for __split_buffer_42a4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_42a4) { __split_buffer_42a4::dtor(this) }
}

impl __split_buffer_511f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_a64d::begin(this as *mut __split_buffer_size_layout_a64d),
        );
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_clear_e1c52(this: *mut Self) {
        Self::__Cr___destruct_at_end_string_ptr_ptr_1006d(
            this,
            __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(this as *mut __split_buffer_pointer_layout_1e63),
        );
    }
}

impl __split_buffer_string_a8b6 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_fe78::__Cr_begin_0ad0e(this as *mut __split_buffer_size_layout_fe78),
        );
    }
}

impl __split_buffer_usize_3b9e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_9e88::__Cr_begin_12566(this as *mut __split_buffer_size_layout_9e88),
        );
    }
}

impl __split_buffer_MemoryRegion_1d53 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_1e79::begin(this as *mut __split_buffer_size_layout_1e79),
        );
    }
}

impl __split_buffer_42a4 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_4cbd::begin(this as *mut __split_buffer_size_layout_4cbd),
        );
    }
}

impl __split_buffer_511f {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_string_string) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr___destruct_at_end_string_ptr_ptr_1006d(this: *mut Self, __new_last: *mut *mut string) {
        Self::__Cr___destruct_at_end_string_ptr_ptr_false_type_d8a42(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_string_a8b6 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut string) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_usize_3b9e {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut usize) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_MemoryRegion_1d53 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut MemoryRegion) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_42a4 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut OS_SharedLibraryAddress) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_string_ptr_3201__ConstructTransaction {
    pub __pos_: *mut *mut string,
    pub __end_: *mut *mut string,
    pub __parent_: *mut __split_buffer_string_ptr_3201,
}

impl rt::Destroy for __split_buffer_string_ptr_3201__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_string_ptr_3201__ConstructTransaction) {
        __split_buffer_string_ptr_3201__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_string_a8b6__ConstructTransaction {
    pub __pos_: *mut string,
    pub __end_: *mut string,
    pub __parent_: *mut __split_buffer_string_a8b6,
}

impl rt::Destroy for __split_buffer_string_a8b6__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_string_a8b6__ConstructTransaction) {
        __split_buffer_string_a8b6__ConstructTransaction::dtor(this)
    }
}

impl __split_buffer_string_ptr_3201__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_pointer_layout_1e63::__Cr___set_sentinel_string_ptr_ptr_d2287(
            (*this).__parent_ as *mut __split_buffer_pointer_layout_1e63,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_string_a8b6__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_fe78::__Cr___set_sentinel_string_ptr_773ac(
            (*this).__parent_ as *mut __split_buffer_size_layout_fe78,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_511f {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut pair_string_string, p2: false_type) {
        let mut end = __split_buffer_size_layout_a64d::__Cr_end_17b4a(this as *mut __split_buffer_size_layout_a64d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_pair_string_string::__Cr_destroy_pair_string_string_0_allocator_pair_string_string_ref_pair_string_st_360b4(*__split_buffer_size_layout_a64d::__Cr___get_allocator_e1a21(this as *mut __split_buffer_size_layout_a64d), __to_address_pair_string_string(end));
        }
        __split_buffer_size_layout_a64d::__Cr___set_sentinel_pair_string_string_ptr_661e8(
            this as *mut __split_buffer_size_layout_a64d,
            end,
        );
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr___destruct_at_end_string_ptr_ptr_false_type_d8a42(
        this: *mut Self,
        __new_last: *mut *mut string,
        p2: false_type,
    ) {
        let mut end =
            __split_buffer_pointer_layout_1e63::__Cr_end_e8361(this as *mut __split_buffer_pointer_layout_1e63);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_pointer_layout_1e63::__Cr___set_sentinel_string_ptr_ptr_d2287(
            this as *mut __split_buffer_pointer_layout_1e63,
            end,
        );
    }
}

impl __split_buffer_string_a8b6 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut string, p2: false_type) {
        let mut end = __split_buffer_size_layout_fe78::__Cr_end_7bf85(this as *mut __split_buffer_size_layout_fe78);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_string::__Cr_destroy_string_0_allocator_string_ref_string_ptr_372_d37c8(
                *__split_buffer_size_layout_fe78::__Cr___get_allocator_7a28c(
                    this as *mut __split_buffer_size_layout_fe78,
                ),
                __to_address_string(end),
            );
        }
        __split_buffer_size_layout_fe78::__Cr___set_sentinel_string_ptr_773ac(
            this as *mut __split_buffer_size_layout_fe78,
            end,
        );
    }
}

impl __split_buffer_usize_3b9e {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut usize, p2: false_type) {
        let mut end = __split_buffer_size_layout_9e88::__Cr_end_cda6b(this as *mut __split_buffer_size_layout_9e88);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_9e88::__Cr___set_sentinel_usize_ptr_6479e(
            this as *mut __split_buffer_size_layout_9e88,
            end,
        );
    }
}

impl __split_buffer_MemoryRegion_1d53 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut MemoryRegion, p2: false_type) {
        let mut end = __split_buffer_size_layout_1e79::end(this as *mut __split_buffer_size_layout_1e79);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_1e79::__set_sentinel(this as *mut __split_buffer_size_layout_1e79, end);
    }
}

impl __split_buffer_42a4 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut OS_SharedLibraryAddress,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_4cbd::end(this as *mut __split_buffer_size_layout_4cbd);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_SharedLibraryAddress::destroy_SharedLibraryAddress_0(
                *__split_buffer_size_layout_4cbd::__get_allocator(this as *mut __split_buffer_size_layout_4cbd),
                __to_address_SharedLibraryAddress(end),
            );
        }
        __split_buffer_size_layout_4cbd::__set_sentinel(this as *mut __split_buffer_size_layout_4cbd, end);
    }
}

impl __split_buffer_usize_3b9e {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_usize_allocator_usize_ref_0f961(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_usize,
    ) {
        *(this as *mut __split_buffer_size_layout_9e88) =
            __split_buffer_size_layout_9e88::__Cr_new_allocator_usize_ref_b093f(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_usize_0813(
                __split_buffer_size_layout_9e88::__Cr___get_allocator_6bdbd(
                    this as *mut __split_buffer_size_layout_9e88,
                ),
                __cap,
            );
            __split_buffer_size_layout_9e88::__Cr___set_data_usize_ptr_db93d(
                this as *mut __split_buffer_size_layout_9e88,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut usize =
            __split_buffer_size_layout_9e88::__Cr___front_cap_ce422(this as *mut __split_buffer_size_layout_9e88)
                .add(__start);
        __split_buffer_size_layout_9e88::__Cr___set_valid_range_usize_ptr_usize_ptr_b356a(
            this as *mut __split_buffer_size_layout_9e88,
            begin,
            begin,
        );
        __split_buffer_size_layout_9e88::__Cr___set_capacity_usize_c1060(
            this as *mut __split_buffer_size_layout_9e88,
            __cap,
        );
    }
}

impl __split_buffer_MemoryRegion_1d53 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_MemoryRegion) {
        *(this as *mut __split_buffer_size_layout_1e79) = __split_buffer_size_layout_1e79::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ab09(
                __split_buffer_size_layout_1e79::__get_allocator(this as *mut __split_buffer_size_layout_1e79),
                __cap,
            );
            __split_buffer_size_layout_1e79::__set_data(this as *mut __split_buffer_size_layout_1e79, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut MemoryRegion =
            __split_buffer_size_layout_1e79::__front_cap(this as *mut __split_buffer_size_layout_1e79).add(__start);
        __split_buffer_size_layout_1e79::__set_valid_range(this as *mut __split_buffer_size_layout_1e79, begin, begin);
        __split_buffer_size_layout_1e79::__set_capacity(this as *mut __split_buffer_size_layout_1e79, __cap);
    }
}

impl __split_buffer_42a4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_SharedLibraryAddress) {
        *(this as *mut __split_buffer_size_layout_4cbd) = __split_buffer_size_layout_4cbd::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_1194(
                __split_buffer_size_layout_4cbd::__get_allocator(this as *mut __split_buffer_size_layout_4cbd),
                __cap,
            );
            __split_buffer_size_layout_4cbd::__set_data(this as *mut __split_buffer_size_layout_4cbd, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut OS_SharedLibraryAddress =
            __split_buffer_size_layout_4cbd::__front_cap(this as *mut __split_buffer_size_layout_4cbd).add(__start);
        __split_buffer_size_layout_4cbd::__set_valid_range(this as *mut __split_buffer_size_layout_4cbd, begin, begin);
        __split_buffer_size_layout_4cbd::__set_capacity(this as *mut __split_buffer_size_layout_4cbd, __cap);
    }
}

impl __split_buffer_511f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_a64d::__Cr___front_cap_0a6c2(this as *mut __split_buffer_size_layout_a64d)
            .is_null()
        {
            allocator_traits_allocator_pair_string_string::__Cr_deallocate_allocator_pair_string_string_ref_pair_string_st_bac65(__split_buffer_size_layout_a64d::__Cr___get_allocator_e1a21(this as *mut __split_buffer_size_layout_a64d), __split_buffer_size_layout_a64d::__Cr___front_cap_0a6c2(this as *mut __split_buffer_size_layout_a64d), __split_buffer_size_layout_a64d::capacity(this as *const __split_buffer_size_layout_a64d));
        }
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_dtor_7c424(this: *mut Self) {
        Self::__Cr_clear_e1c52(this);
        if !__split_buffer_pointer_layout_1e63::__Cr___front_cap_9cbf0(this as *mut __split_buffer_pointer_layout_1e63)
            .is_null()
        {
            allocator_traits_allocator_string_ptr::__Cr_deallocate_allocator_string_ptr_ref_string_ptr_ptr_usize_7605b(
                __split_buffer_pointer_layout_1e63::__Cr___get_allocator_69745(
                    this as *mut __split_buffer_pointer_layout_1e63,
                ),
                __split_buffer_pointer_layout_1e63::__Cr___front_cap_9cbf0(
                    this as *mut __split_buffer_pointer_layout_1e63,
                ),
                __split_buffer_pointer_layout_1e63::__Cr_capacity_const_e39ed(
                    this as *const __split_buffer_pointer_layout_1e63,
                ),
            );
        }
    }
}

impl __split_buffer_string_a8b6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_fe78::__Cr___front_cap_b38a6(this as *mut __split_buffer_size_layout_fe78)
            .is_null()
        {
            allocator_traits_allocator_string::__Cr_deallocate_allocator_string_ref_string_ptr_usize_77d68(
                __split_buffer_size_layout_fe78::__Cr___get_allocator_7a28c(
                    this as *mut __split_buffer_size_layout_fe78,
                ),
                __split_buffer_size_layout_fe78::__Cr___front_cap_b38a6(this as *mut __split_buffer_size_layout_fe78),
                __split_buffer_size_layout_fe78::__Cr_capacity_const_387f4(
                    this as *const __split_buffer_size_layout_fe78,
                ),
            );
        }
    }
}

impl __split_buffer_usize_3b9e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_9e88::__Cr___front_cap_916f2(this as *mut __split_buffer_size_layout_9e88)
            .is_null()
        {
            allocator_traits_allocator_usize::__Cr_deallocate_allocator_usize_ref_usize_ptr_usize_8cbd5(
                __split_buffer_size_layout_9e88::__Cr___get_allocator_399b7(
                    this as *mut __split_buffer_size_layout_9e88,
                ),
                __split_buffer_size_layout_9e88::__Cr___front_cap_916f2(this as *mut __split_buffer_size_layout_9e88),
                __split_buffer_size_layout_9e88::__Cr_capacity_const_14e8d(
                    this as *const __split_buffer_size_layout_9e88,
                ),
            );
        }
    }
}

impl __split_buffer_MemoryRegion_1d53 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_1e79::__front_cap(this as *mut __split_buffer_size_layout_1e79).is_null() {
            allocator_traits_allocator_MemoryRegion::deallocate(
                __split_buffer_size_layout_1e79::__get_allocator(this as *mut __split_buffer_size_layout_1e79),
                __split_buffer_size_layout_1e79::__front_cap(this as *mut __split_buffer_size_layout_1e79),
                __split_buffer_size_layout_1e79::capacity(this as *const __split_buffer_size_layout_1e79),
            );
        }
    }
}

impl __split_buffer_42a4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_4cbd::__front_cap(this as *mut __split_buffer_size_layout_4cbd).is_null() {
            allocator_traits_allocator_SharedLibraryAddress::deallocate(
                __split_buffer_size_layout_4cbd::__get_allocator(this as *mut __split_buffer_size_layout_4cbd),
                __split_buffer_size_layout_4cbd::__front_cap(this as *mut __split_buffer_size_layout_4cbd),
                __split_buffer_size_layout_4cbd::capacity(this as *const __split_buffer_size_layout_4cbd),
            );
        }
    }
}
