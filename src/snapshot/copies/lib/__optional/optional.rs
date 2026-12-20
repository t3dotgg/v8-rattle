//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::src::codegen::code_comments::CodeCommentsIterator;
use crate::src::snapshot::copies::lib::__memory::construct_at::__construct_at_b4f0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_CodeCommentsIterator_1 {
    pub __val_: CodeCommentsIterator,
    pub __engaged_: bool,
}

impl __optional_destruct_base_CodeCommentsIterator_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl __optional_destruct_base_CodeCommentsIterator_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(CodeCommentsIterator), __engaged_: false } }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            (*this).__engaged_ = false;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_CodeCommentsIterator {
    pub base: __optional_destruct_base_CodeCommentsIterator_1,
}

impl __optional_storage_base_CodeCommentsIterator {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_CodeCommentsIterator_1::new() } }

    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }

    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut CodeCommentsIterator { &raw mut (*this).base.__val_ }

    #[inline]
    pub unsafe fn __construct_usize_u32(this: *mut Self, __args: usize, __args_2: u32) {
        __construct_at_b4f0(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_CodeCommentsIterator_1 {
    pub base: __optional_storage_base_CodeCommentsIterator,
}

impl __optional_copy_base_CodeCommentsIterator_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_CodeCommentsIterator::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_CodeCommentsIterator_1 {
    pub base: __optional_copy_base_CodeCommentsIterator_1,
}

impl __optional_move_base_CodeCommentsIterator_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_CodeCommentsIterator_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_CodeCommentsIterator_1 {
    pub base: __optional_move_base_CodeCommentsIterator_1,
}

impl __optional_copy_assign_base_CodeCommentsIterator_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_CodeCommentsIterator_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_CodeCommentsIterator_1 {
    pub base: __optional_copy_assign_base_CodeCommentsIterator_1,
}

impl __optional_move_assign_base_CodeCommentsIterator_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_CodeCommentsIterator_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_CodeCommentsIterator {
    pub base: __optional_move_assign_base_CodeCommentsIterator_1,
}

impl optional_CodeCommentsIterator {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_CodeCommentsIterator_1::new() } }

    #[inline]
    pub unsafe fn emplace_usize_u32_0(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut u32,
    ) -> *mut CodeCommentsIterator {
        __optional_destruct_base_CodeCommentsIterator_1::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_CodeCommentsIterator::__construct_usize_u32(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_CodeCommentsIterator::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut CodeCommentsIterator {
        rt::check!(__optional_storage_base_CodeCommentsIterator::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_CodeCommentsIterator::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_CodeCommentsIterator::has_value(&raw const (*this).base.base.base.base.base)
    }
}
