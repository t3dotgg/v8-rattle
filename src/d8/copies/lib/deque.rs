// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/deque

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__memory::allocator::allocator_AsyncContext;
use crate::src::d8::copies::lib::__memory::allocator_destructor::__allocator_destructor_allocator_AsyncContext;
use crate::src::d8::copies::lib::__memory::allocator_traits::allocator_traits_allocator_AsyncContext;
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_AsyncContext_ptr_54d2;
use crate::src::d8::copies::lib::__split_buffer::{
    __split_buffer_AsyncContext_ptr_ba26, __split_buffer_pointer_layout_69b3,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_AsyncContext_363c {
    pub __m_iter_: *const *mut AsyncContext,
    pub __ptr_: *mut AsyncContext,
}

impl __deque_iterator_AsyncContext_363c {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut AsyncContext { self.__ptr_ }

    #[inline]
    pub unsafe fn new(__m: *const *mut AsyncContext, __p: *mut AsyncContext) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_AsyncContext {
    pub __map_: __split_buffer_AsyncContext_ptr_ba26,
    pub __start_: usize,
    pub __size_: usize,
}

impl deque_AsyncContext {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __map_: __split_buffer_AsyncContext_ptr_ba26::new(), __start_: 0, __size_: 0 }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_69b3::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_69b3::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_AsyncContext::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_AsyncContext_ptr_ba26::dtor(&raw mut (*this).__map_);
    }

    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_AsyncContext { this as *mut allocator_AsyncContext }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_AsyncContext_363c {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut AsyncContext =
            __split_buffer_pointer_layout_69b3::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_AsyncContext_363c::new(
            mp,
            if __split_buffer_pointer_layout_69b3::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<AsyncContext>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }

    // capacity:
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }

    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }

    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_69b3::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_69b3::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }

    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }

    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 32 }

    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_allocator_AsyncContext::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_69b3::back(&raw mut (*this).__map_.base),
                32,
            );
            __split_buffer_AsyncContext_ptr_ba26::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn back(this: *const Self) -> *const AsyncContext {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1589: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_69b3::begin_const(&raw const (*this).__map_.base).add(p / 32)).add(p % 32)
    }

    pub unsafe fn push_back(this: *mut Self, __v: *const AsyncContext) {
        let a: *mut allocator_AsyncContext = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_AsyncContext::construct_AsyncContext_AsyncContext_ref_0(
            *a,
            Self::end(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    // Create back capacity for one block of elements.
    // Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_AsyncContext = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_AsyncContext_ptr_ba26::front(&raw mut (*this).__map_);
            __split_buffer_AsyncContext_ptr_ba26::pop_front(&raw mut (*this).__map_);
            __split_buffer_AsyncContext_ptr_ba26::emplace_back_AsyncContext_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_69b3::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_69b3::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_69b3::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_AsyncContext_ptr_ba26::emplace_back_AsyncContext_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_AsyncContext::allocate(a, 32),
                );
            } else {
                __split_buffer_AsyncContext_ptr_ba26::emplace_front_AsyncContext_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_AsyncContext::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_AsyncContext_ptr_ba26::front(&raw mut (*this).__map_);
                __split_buffer_AsyncContext_ptr_ba26::pop_front(&raw mut (*this).__map_);
                __split_buffer_AsyncContext_ptr_ba26::emplace_back_AsyncContext_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_AsyncContext_ptr_ba26);
            __split_buffer_AsyncContext_ptr_ba26::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_69b3::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_69b3::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_69b3::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_AsyncContext_ptr_54d2::new_d89c(
                allocator_traits_allocator_AsyncContext::allocate(a, 32),
                __allocator_destructor_allocator_AsyncContext::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_AsyncContext_ptr_ba26::emplace_back_AsyncContext_ptr(
                &raw mut buf,
                &mut unique_ptr_AsyncContext_ptr_54d2::get(&raw const hold),
            );
            unique_ptr_AsyncContext_ptr_54d2::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_69b3::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_69b3::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_AsyncContext_ptr_ba26::emplace_front_AsyncContext_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_AsyncContext_ptr_ba26::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }

    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_AsyncContext = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_AsyncContext = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_69b3::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_AsyncContext::deallocate(
                a,
                *__split_buffer_AsyncContext_ptr_ba26::front(&raw mut (*this).__map_),
                32,
            );
            __split_buffer_AsyncContext_ptr_ba26::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_69b3::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}
