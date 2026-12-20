//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::split_buffer::{SplitBufferSizeLayoutI32VariantAllocator, __split_buffer};
use crate::lib::variant::VariantString;
use crate::lib::vector::{VectorI32VariantAllocator, VectorLayoutI32VariantAllocator};

impl rt::Destroy for VectorI32VariantAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32VariantAllocator) { VectorI32VariantAllocator::destroy_2(this) }
}

impl VectorI32VariantAllocator {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_str(this: *mut Self, __args: *mut *const i8) -> *mut VariantString {
        rt::object!(
            v = __split_buffer::<VariantString>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutI32VariantAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutI32VariantAllocator::end(v as *mut SplitBufferSizeLayoutI32VariantAllocator);
        allocator_traits::<allocator<VariantString>>::construct_i32_variant_str(
            *VectorLayoutI32VariantAllocator::__alloc(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutI32VariantAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutI32VariantAllocator,
            end,
        );
        VectorLayoutI32VariantAllocator::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32_ref(this: *mut Self, __args: *mut i32) -> *mut VariantString {
        rt::object!(
            v = __split_buffer::<VariantString>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutI32VariantAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutI32VariantAllocator::end(v as *mut SplitBufferSizeLayoutI32VariantAllocator);
        allocator_traits::<allocator<VariantString>>::construct_i32_variant_i32(
            *VectorLayoutI32VariantAllocator::__alloc(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutI32VariantAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutI32VariantAllocator,
            end,
        );
        VectorLayoutI32VariantAllocator::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_str(this: *mut Self, __args: *mut *const i8) -> *mut VariantString {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<VariantString>>::construct_i32_variant_str(
                *VectorLayoutI32VariantAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutI32VariantAllocator::__end_ptr(&raw mut (*this).__layout),
                *__args,
            );
            VectorLayoutI32VariantAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_str(this, __args);
        }
        VectorLayoutI32VariantAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_i32_ref(this: *mut Self, __args: *mut i32) -> *mut VariantString {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<VariantString>>::construct_i32_variant_i32(
                *VectorLayoutI32VariantAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutI32VariantAllocator::__end_ptr(&raw mut (*this).__layout),
                *__args,
            );
            VectorLayoutI32VariantAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_i32_ref(this, __args);
        }
        VectorLayoutI32VariantAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}
