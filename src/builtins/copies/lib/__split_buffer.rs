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

use crate::lib::__type_traits::integral_constant::false_type;
use crate::lib::__utility::swap::swap_usize;
use crate::src::builtins::copies::lib::__memory::allocate_at_least::{
    __allocate_at_least_2051, __allocate_at_least_25a1, __allocate_at_least_42b6, __allocate_at_least_86cd,
};
use crate::src::builtins::copies::lib::__memory::allocator::{
    allocator_CodeAssemblerLabel_ptr, allocator_unique_ptr_Block, allocator_unique_ptr_CodeAssemblerLabel,
    allocator_unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__memory::allocator_traits::{
    allocator_traits_8cad, allocator_traits_allocator_CodeAssemblerLabel_ptr,
    allocator_traits_allocator_unique_ptr_Block, allocator_traits_allocator_unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__memory::pointer_traits::{
    __to_address_CodeAssemblerLabel_ptr, __to_address_unique_ptr_Block, __to_address_unique_ptr_CodeAssemblerLabel,
    __to_address_unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_b0b6, __uninitialized_allocator_relocate_b3b2,
    __uninitialized_allocator_relocate_c012, __uninitialized_allocator_relocate_c58e,
    __uninitialized_allocator_relocate_f513,
};
use crate::src::builtins::copies::lib::__memory::unique_ptr::{
    unique_ptr_Block, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__utility::swap::{
    swap_CodeAssemblerLabel_ptr_ptr, swap_MachineRepresentation_ptr, swap_c79e, swap_unique_ptr_Block_ptr,
    swap_unique_ptr_Handler_ptr,
};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
use crate::src::copies::lib::__memory::allocate_at_least::__allocate_at_least_4d24;
use crate::src::copies::lib::__memory::allocator::allocator_MachineRepresentation;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_MachineRepresentation;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_MachineRepresentation;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_TurbofanCompilationJob;
use crate::src::copies::lib::__split_buffer::{__split_buffer_1a8e, __split_buffer_pointer_layout_2eb2};

impl __split_buffer_pointer_layout_2eb2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut unique_ptr_TurbofanCompilationJob>(),
            __begin_: std::ptr::null_mut::<*mut unique_ptr_TurbofanCompilationJob>(),
            __end_: std::ptr::null_mut::<*mut unique_ptr_TurbofanCompilationJob>(),
            __back_cap_: std::ptr::null_mut::<*mut unique_ptr_TurbofanCompilationJob>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_dc73 {
    pub __front_cap_: *mut unique_ptr_CodeAssemblerLabel,
    pub __begin_: *mut unique_ptr_CodeAssemblerLabel,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_83ff {
    pub __front_cap_: *mut unique_ptr_Block,
    pub __begin_: *mut unique_ptr_Block,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_8604 {
    pub __front_cap_: *mut unique_ptr_Handler,
    pub __begin_: *mut unique_ptr_Handler,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_651d {
    pub __front_cap_: *mut MachineRepresentation,
    pub __begin_: *mut MachineRepresentation,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_e0ff {
    pub __front_cap_: *mut *mut CodeAssemblerLabel,
    pub __begin_: *mut *mut CodeAssemblerLabel,
    pub __size_: usize,
    pub __cap_: usize,
}

impl __split_buffer_size_layout_dc73 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_CodeAssemblerLabel) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_CodeAssemblerLabel>(),
            __begin_: std::ptr::null_mut::<unique_ptr_CodeAssemblerLabel>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_83ff {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Block) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Block>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Block>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_8604 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Handler) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Handler>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Handler>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_651d {
    #[inline]
    pub unsafe fn new(__alloc: allocator_MachineRepresentation) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<MachineRepresentation>(),
            __begin_: std::ptr::null_mut::<MachineRepresentation>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_e0ff {
    #[inline]
    pub unsafe fn new(__alloc: allocator_CodeAssemblerLabel_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut CodeAssemblerLabel>(),
            __begin_: std::ptr::null_mut::<*mut CodeAssemblerLabel>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_dc73 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_CodeAssemblerLabel { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_83ff {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Block { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_8604 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Handler { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_651d {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut MachineRepresentation { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_e0ff {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut CodeAssemblerLabel { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_dc73 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_CodeAssemblerLabel { (*this).__begin_ }
}

impl __split_buffer_size_layout_83ff {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Block { (*this).__begin_ }
}

impl __split_buffer_size_layout_8604 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Handler { (*this).__begin_ }
}

impl __split_buffer_size_layout_651d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut MachineRepresentation { (*this).__begin_ }
}

impl __split_buffer_size_layout_e0ff {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut CodeAssemblerLabel { (*this).__begin_ }
}

impl __split_buffer_size_layout_dc73 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_CodeAssemblerLabel { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_83ff {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Block { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_8604 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Handler { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_651d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut MachineRepresentation { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_e0ff {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut CodeAssemblerLabel { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_dc73 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_83ff {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_8604 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_651d {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_e0ff {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_dc73 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_CodeAssemblerLabel {
        this as *mut allocator_unique_ptr_CodeAssemblerLabel
    }
}

impl __split_buffer_size_layout_83ff {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Block {
        this as *mut allocator_unique_ptr_Block
    }
}

impl __split_buffer_size_layout_8604 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Handler {
        this as *mut allocator_unique_ptr_Handler
    }
}

impl __split_buffer_size_layout_651d {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_MachineRepresentation {
        this as *mut allocator_MachineRepresentation
    }
}

impl __split_buffer_size_layout_e0ff {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_CodeAssemblerLabel_ptr {
        this as *mut allocator_CodeAssemblerLabel_ptr
    }
}

impl __split_buffer_size_layout_dc73 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_CodeAssemblerLabel) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_83ff {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Block) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_8604 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Handler) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_651d {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut MachineRepresentation) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_e0ff {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut CodeAssemblerLabel) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_dc73 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_CodeAssemblerLabel,
        __new_end: *mut unique_ptr_CodeAssemblerLabel,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_83ff {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Block,
        __new_end: *mut unique_ptr_Block,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_8604 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Handler,
        __new_end: *mut unique_ptr_Handler,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_651d {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut MachineRepresentation,
        __new_end: *mut MachineRepresentation,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_e0ff {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut CodeAssemblerLabel,
        __new_end: *mut *mut CodeAssemblerLabel,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_dc73 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_CodeAssemblerLabel) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_83ff {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Block) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_8604 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Handler) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_651d {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut MachineRepresentation) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_e0ff {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut CodeAssemblerLabel) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_dc73 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_83ff {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_8604 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_651d {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_e0ff {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_dc73 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_CodeAssemblerLabel,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_c79e(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_83ff {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Block,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_Block_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_8604 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Handler,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_Handler_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_651d {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut MachineRepresentation,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_MachineRepresentation_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_e0ff {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut CodeAssemblerLabel,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_CodeAssemblerLabel_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_dc73 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_CodeAssemblerLabel,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_CodeAssemblerLabel = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_CodeAssemblerLabel = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c012(
            this as *mut allocator_unique_ptr_CodeAssemblerLabel,
            __to_address_unique_ptr_CodeAssemblerLabel(*__first),
            __to_address_unique_ptr_CodeAssemblerLabel(last),
            __to_address_unique_ptr_CodeAssemblerLabel(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_83ff {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Block,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Block = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Block = (*__first).add(*__n);
        __uninitialized_allocator_relocate_b0b6(
            this as *mut allocator_unique_ptr_Block,
            __to_address_unique_ptr_Block(*__first),
            __to_address_unique_ptr_Block(last),
            __to_address_unique_ptr_Block(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_8604 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Handler,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Handler = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Handler = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c58e(
            this as *mut allocator_unique_ptr_Handler,
            __to_address_unique_ptr_Handler(*__first),
            __to_address_unique_ptr_Handler(last),
            __to_address_unique_ptr_Handler(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_651d {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut MachineRepresentation,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut MachineRepresentation = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut MachineRepresentation = (*__first).add(*__n);
        __uninitialized_allocator_relocate_f513(
            this as *mut allocator_MachineRepresentation,
            __to_address_MachineRepresentation(*__first),
            __to_address_MachineRepresentation(last),
            __to_address_MachineRepresentation(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_e0ff {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut CodeAssemblerLabel,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut CodeAssemblerLabel = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut CodeAssemblerLabel = (*__first).add(*__n);
        __uninitialized_allocator_relocate_b3b2(
            this as *mut allocator_CodeAssemblerLabel_ptr,
            __to_address_CodeAssemblerLabel_ptr(*__first),
            __to_address_CodeAssemblerLabel_ptr(last),
            __to_address_CodeAssemblerLabel_ptr(new_begin),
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
pub struct __split_buffer_92ab {
    pub base: __split_buffer_size_layout_dc73,
}

impl rt::Destroy for __split_buffer_92ab {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_92ab) { __split_buffer_92ab::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_unique_ptr_Block_a84d {
    pub base: __split_buffer_size_layout_83ff,
}

impl rt::Destroy for __split_buffer_unique_ptr_Block_a84d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_unique_ptr_Block_a84d) {
        __split_buffer_unique_ptr_Block_a84d::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_8220 {
    pub base: __split_buffer_size_layout_8604,
}

impl rt::Destroy for __split_buffer_8220 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_8220) { __split_buffer_8220::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_c302 {
    pub base: __split_buffer_size_layout_651d,
}

impl rt::Destroy for __split_buffer_c302 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c302) { __split_buffer_c302::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_0a88 {
    pub base: __split_buffer_size_layout_e0ff,
}

impl rt::Destroy for __split_buffer_0a88 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_0a88) { __split_buffer_0a88::dtor(this) }
}

impl __split_buffer_1a8e {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __split_buffer_pointer_layout_2eb2::new() } }
}

impl __split_buffer_92ab {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_dc73::begin(this as *mut __split_buffer_size_layout_dc73),
        );
    }
}

impl __split_buffer_unique_ptr_Block_a84d {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_83ff::begin(this as *mut __split_buffer_size_layout_83ff),
        );
    }
}

impl __split_buffer_8220 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_8604::begin(this as *mut __split_buffer_size_layout_8604),
        );
    }
}

impl __split_buffer_c302 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_651d::begin(this as *mut __split_buffer_size_layout_651d),
        );
    }
}

impl __split_buffer_0a88 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_e0ff::begin(this as *mut __split_buffer_size_layout_e0ff),
        );
    }
}

impl __split_buffer_92ab {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_CodeAssemblerLabel) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_unique_ptr_Block_a84d {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Block) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_8220 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Handler) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_c302 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut MachineRepresentation) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_0a88 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut CodeAssemblerLabel) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_92ab {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_CodeAssemblerLabel,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_dc73::end(this as *mut __split_buffer_size_layout_dc73);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_8cad::destroy_unique_ptr_CodeAssemblerLabel_0(
                *__split_buffer_size_layout_dc73::__get_allocator(this as *mut __split_buffer_size_layout_dc73),
                __to_address_unique_ptr_CodeAssemblerLabel(end),
            );
        }
        __split_buffer_size_layout_dc73::__set_sentinel(this as *mut __split_buffer_size_layout_dc73, end);
    }
}

impl __split_buffer_unique_ptr_Block_a84d {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut unique_ptr_Block, p2: false_type) {
        let mut end = __split_buffer_size_layout_83ff::end(this as *mut __split_buffer_size_layout_83ff);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_unique_ptr_Block::destroy_unique_ptr_Block_0(
                *__split_buffer_size_layout_83ff::__get_allocator(this as *mut __split_buffer_size_layout_83ff),
                __to_address_unique_ptr_Block(end),
            );
        }
        __split_buffer_size_layout_83ff::__set_sentinel(this as *mut __split_buffer_size_layout_83ff, end);
    }
}

impl __split_buffer_8220 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut unique_ptr_Handler, p2: false_type) {
        let mut end = __split_buffer_size_layout_8604::end(this as *mut __split_buffer_size_layout_8604);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_unique_ptr_Handler::destroy_unique_ptr_Handler_0(
                *__split_buffer_size_layout_8604::__get_allocator(this as *mut __split_buffer_size_layout_8604),
                __to_address_unique_ptr_Handler(end),
            );
        }
        __split_buffer_size_layout_8604::__set_sentinel(this as *mut __split_buffer_size_layout_8604, end);
    }
}

impl __split_buffer_c302 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut MachineRepresentation,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_651d::end(this as *mut __split_buffer_size_layout_651d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_651d::__set_sentinel(this as *mut __split_buffer_size_layout_651d, end);
    }
}

impl __split_buffer_0a88 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut *mut CodeAssemblerLabel,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_e0ff::end(this as *mut __split_buffer_size_layout_e0ff);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_e0ff::__set_sentinel(this as *mut __split_buffer_size_layout_e0ff, end);
    }
}

impl __split_buffer_92ab {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_unique_ptr_CodeAssemblerLabel,
    ) {
        *(this as *mut __split_buffer_size_layout_dc73) = __split_buffer_size_layout_dc73::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_2051(
                __split_buffer_size_layout_dc73::__get_allocator(this as *mut __split_buffer_size_layout_dc73),
                __cap,
            );
            __split_buffer_size_layout_dc73::__set_data(this as *mut __split_buffer_size_layout_dc73, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_CodeAssemblerLabel =
            __split_buffer_size_layout_dc73::__front_cap(this as *mut __split_buffer_size_layout_dc73).add(__start);
        __split_buffer_size_layout_dc73::__set_valid_range(this as *mut __split_buffer_size_layout_dc73, begin, begin);
        __split_buffer_size_layout_dc73::__set_capacity(this as *mut __split_buffer_size_layout_dc73, __cap);
    }
}

impl __split_buffer_unique_ptr_Block_a84d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_Block) {
        *(this as *mut __split_buffer_size_layout_83ff) = __split_buffer_size_layout_83ff::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_42b6(
                __split_buffer_size_layout_83ff::__get_allocator(this as *mut __split_buffer_size_layout_83ff),
                __cap,
            );
            __split_buffer_size_layout_83ff::__set_data(this as *mut __split_buffer_size_layout_83ff, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Block =
            __split_buffer_size_layout_83ff::__front_cap(this as *mut __split_buffer_size_layout_83ff).add(__start);
        __split_buffer_size_layout_83ff::__set_valid_range(this as *mut __split_buffer_size_layout_83ff, begin, begin);
        __split_buffer_size_layout_83ff::__set_capacity(this as *mut __split_buffer_size_layout_83ff, __cap);
    }
}

impl __split_buffer_8220 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_Handler) {
        *(this as *mut __split_buffer_size_layout_8604) = __split_buffer_size_layout_8604::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_86cd(
                __split_buffer_size_layout_8604::__get_allocator(this as *mut __split_buffer_size_layout_8604),
                __cap,
            );
            __split_buffer_size_layout_8604::__set_data(this as *mut __split_buffer_size_layout_8604, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Handler =
            __split_buffer_size_layout_8604::__front_cap(this as *mut __split_buffer_size_layout_8604).add(__start);
        __split_buffer_size_layout_8604::__set_valid_range(this as *mut __split_buffer_size_layout_8604, begin, begin);
        __split_buffer_size_layout_8604::__set_capacity(this as *mut __split_buffer_size_layout_8604, __cap);
    }
}

impl __split_buffer_c302 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_MachineRepresentation) {
        *(this as *mut __split_buffer_size_layout_651d) = __split_buffer_size_layout_651d::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_4d24(
                __split_buffer_size_layout_651d::__get_allocator(this as *mut __split_buffer_size_layout_651d),
                __cap,
            );
            __split_buffer_size_layout_651d::__set_data(this as *mut __split_buffer_size_layout_651d, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut MachineRepresentation =
            __split_buffer_size_layout_651d::__front_cap(this as *mut __split_buffer_size_layout_651d).add(__start);
        __split_buffer_size_layout_651d::__set_valid_range(this as *mut __split_buffer_size_layout_651d, begin, begin);
        __split_buffer_size_layout_651d::__set_capacity(this as *mut __split_buffer_size_layout_651d, __cap);
    }
}

impl __split_buffer_0a88 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_CodeAssemblerLabel_ptr) {
        *(this as *mut __split_buffer_size_layout_e0ff) = __split_buffer_size_layout_e0ff::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_25a1(
                __split_buffer_size_layout_e0ff::__get_allocator(this as *mut __split_buffer_size_layout_e0ff),
                __cap,
            );
            __split_buffer_size_layout_e0ff::__set_data(this as *mut __split_buffer_size_layout_e0ff, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut CodeAssemblerLabel =
            __split_buffer_size_layout_e0ff::__front_cap(this as *mut __split_buffer_size_layout_e0ff).add(__start);
        __split_buffer_size_layout_e0ff::__set_valid_range(this as *mut __split_buffer_size_layout_e0ff, begin, begin);
        __split_buffer_size_layout_e0ff::__set_capacity(this as *mut __split_buffer_size_layout_e0ff, __cap);
    }
}

impl __split_buffer_92ab {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_dc73::__front_cap(this as *mut __split_buffer_size_layout_dc73).is_null() {
            allocator_traits_8cad::deallocate(
                __split_buffer_size_layout_dc73::__get_allocator(this as *mut __split_buffer_size_layout_dc73),
                __split_buffer_size_layout_dc73::__front_cap(this as *mut __split_buffer_size_layout_dc73),
                __split_buffer_size_layout_dc73::capacity(this as *const __split_buffer_size_layout_dc73),
            );
        }
    }
}

impl __split_buffer_unique_ptr_Block_a84d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_83ff::__front_cap(this as *mut __split_buffer_size_layout_83ff).is_null() {
            allocator_traits_allocator_unique_ptr_Block::deallocate(
                __split_buffer_size_layout_83ff::__get_allocator(this as *mut __split_buffer_size_layout_83ff),
                __split_buffer_size_layout_83ff::__front_cap(this as *mut __split_buffer_size_layout_83ff),
                __split_buffer_size_layout_83ff::capacity(this as *const __split_buffer_size_layout_83ff),
            );
        }
    }
}

impl __split_buffer_8220 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_8604::__front_cap(this as *mut __split_buffer_size_layout_8604).is_null() {
            allocator_traits_allocator_unique_ptr_Handler::deallocate(
                __split_buffer_size_layout_8604::__get_allocator(this as *mut __split_buffer_size_layout_8604),
                __split_buffer_size_layout_8604::__front_cap(this as *mut __split_buffer_size_layout_8604),
                __split_buffer_size_layout_8604::capacity(this as *const __split_buffer_size_layout_8604),
            );
        }
    }
}

impl __split_buffer_c302 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_651d::__front_cap(this as *mut __split_buffer_size_layout_651d).is_null() {
            allocator_traits_allocator_MachineRepresentation::deallocate(
                __split_buffer_size_layout_651d::__get_allocator(this as *mut __split_buffer_size_layout_651d),
                __split_buffer_size_layout_651d::__front_cap(this as *mut __split_buffer_size_layout_651d),
                __split_buffer_size_layout_651d::capacity(this as *const __split_buffer_size_layout_651d),
            );
        }
    }
}

impl __split_buffer_0a88 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_e0ff::__front_cap(this as *mut __split_buffer_size_layout_e0ff).is_null() {
            allocator_traits_allocator_CodeAssemblerLabel_ptr::deallocate(
                __split_buffer_size_layout_e0ff::__get_allocator(this as *mut __split_buffer_size_layout_e0ff),
                __split_buffer_size_layout_e0ff::__front_cap(this as *mut __split_buffer_size_layout_e0ff),
                __split_buffer_size_layout_e0ff::capacity(this as *const __split_buffer_size_layout_e0ff),
            );
        }
    }
}
