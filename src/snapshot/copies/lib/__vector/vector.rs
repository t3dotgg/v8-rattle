//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::src::snapshot::copies::lib::__iterator::wrap_iter::__wrap_iter_const_LabelInfo_ptr;
use crate::src::snapshot::copies::lib::__memory::allocator_traits::allocator_traits_allocator_LabelInfo;
use crate::src::snapshot::copies::lib::__memory::pointer_traits::__to_address_LabelInfo;
use crate::src::snapshot::copies::lib::__vector::layout::__vector_layout_LabelInfo_allocator_LabelInfo;
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_LabelInfo {
    pub __layout_: __vector_layout_LabelInfo_allocator_LabelInfo,
}

impl rt::Destroy for vector_LabelInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LabelInfo) { vector_LabelInfo::dtor(this) }
}

impl vector_LabelInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_LabelInfo_allocator_LabelInfo::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_LabelInfo___destroy_vector {
    pub __vec_: *mut vector_LabelInfo,
}

impl vector_LabelInfo___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_LabelInfo) -> Self { Self { __vec_: __vec } }

    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_LabelInfo_allocator_LabelInfo::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_LabelInfo::clear((*this).__vec_);
            allocator_traits_allocator_LabelInfo::deallocate(
                __vector_layout_LabelInfo_allocator_LabelInfo::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_LabelInfo_allocator_LabelInfo::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_LabelInfo::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_LabelInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_LabelInfo___destroy_vector::call(&mut vector_LabelInfo___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_LabelInfo_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_const_LabelInfo_ptr_0(
                __vector_layout_LabelInfo_allocator_LabelInfo::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_LabelInfo_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_const_LabelInfo_ptr_0(
                __vector_layout_LabelInfo_allocator_LabelInfo::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }

    //
    // [vector.capacity], capacity
    //
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_LabelInfo_allocator_LabelInfo::__size(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_LabelInfo_allocator_LabelInfo::__capacity(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_LabelInfo_allocator_LabelInfo::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __make_iter(this: *const Self, __p: *const LabelInfo) -> __wrap_iter_const_LabelInfo_ptr {
        __wrap_iter_const_LabelInfo_ptr::new(__p)
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut LabelInfo) {
        let mut soon_to_be_end = __vector_layout_LabelInfo_allocator_LabelInfo::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_LabelInfo::destroy_LabelInfo_0(
                *__vector_layout_LabelInfo_allocator_LabelInfo::__alloc(&raw mut (*this).__layout_),
                __to_address_LabelInfo(soon_to_be_end),
            );
        }
        __vector_layout_LabelInfo_allocator_LabelInfo::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_const_LabelInfo_ptr_0(__p: *const LabelInfo) -> *const LabelInfo { __p }
}
