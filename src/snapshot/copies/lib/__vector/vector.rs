//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__vector::layout::__Cr___vector_layout_LabelInfo_allocator_LabelInfo_0e6c6;
use crate::lib::__vector::vector::{__Cr_vector_LabelInfo___destroy_vector_95b0b, __Cr_vector_LabelInfo_a1a71};
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;

impl rt::Destroy for __Cr_vector_LabelInfo_a1a71 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_LabelInfo_a1a71) { __Cr_vector_LabelInfo_a1a71::__Cr_dtor_dc870(this) }
}

impl __Cr_vector_LabelInfo___destroy_vector_95b0b {
    #[inline]
    pub unsafe fn __Cr_call_0a314(this: *mut Self) {
        if !__Cr___vector_layout_LabelInfo_allocator_LabelInfo_0e6c6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_LabelInfo_a1a71::__Cr_clear_3deb3((*this).__vec_);
            allocator_traits::<allocator<LabelInfo>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_LabelInfo_allocator_LabelInfo_0e6c6::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_LabelInfo_allocator_LabelInfo_0e6c6::__begin_ptr(
                    &raw mut (*(*this).__vec_).__layout_,
                ),
                __Cr_vector_LabelInfo_a1a71::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_LabelInfo_a1a71 {
    #[inline]
    pub unsafe fn __Cr_dtor_dc870(this: *mut Self) {
        __Cr_vector_LabelInfo___destroy_vector_95b0b::__Cr_call_0a314(
            &mut __Cr_vector_LabelInfo___destroy_vector_95b0b::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_3deb3(this: *mut Self) {
        Self::__base_destruct_at_end_LabelInfo_ptr(
            this,
            __Cr___vector_layout_LabelInfo_allocator_LabelInfo_0e6c6::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_LabelInfo_ptr(this: *mut Self, __new_last: *mut LabelInfo) {
        let mut soon_to_be_end =
            __Cr___vector_layout_LabelInfo_allocator_LabelInfo_0e6c6::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<LabelInfo>>::destroy_LabelInfo_0(
                *__Cr___vector_layout_LabelInfo_allocator_LabelInfo_0e6c6::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_LabelInfo_allocator_LabelInfo_0e6c6::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }
}
