//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_local_handle::Local;
use crate::lib::optional::{
    OptionalContextScope, OptionalCopyAssignBaseTrue, OptionalCopyBaseI8UniqueArray, OptionalDestructBaseTrue,
    OptionalMoveAssignBaseTrue, OptionalMoveBaseI8UniqueArray, OptionalMoveBaseTrue, OptionalStorageBaseI8UniqueArray,
    __optional_copy_assign_base, __optional_copy_base, __optional_destruct_base, __optional_move_assign_base,
    __optional_storage_base, optional, optional_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::src::base::unique_array::UniqueArray;
use crate::src::d8::copies::lib::memory::__construct_at_context;

impl __optional_destruct_base<UniqueArray<i8>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_i8(this: *mut Self, p1: in_place_t, __args: *mut UniqueArray<i8>) {
        <UniqueArray<i8>>::construct(&raw mut (*this).__val, __args);
        (*this).__engaged = true;
    }
}

impl OptionalDestructBaseTrue<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, __args: *const string) -> Self {
        Self { __val: string::to_string_view(__args), __engaged: true }
    }
}

impl __optional_storage_base<string_view, OptionalDestructBaseTrue<string_view>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8_char_traits(p1: in_place_t, p2: *const string) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<string_view>::with_in_place_t_string(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseI8UniqueArray {
    #[inline]
    pub unsafe fn construct_with_in_place_t_i8(this: *mut Self, p1: in_place_t, p2: *mut UniqueArray<i8>) {
        __optional_destruct_base::<UniqueArray<i8>>::construct_with_in_place_t_i8(
            this as *mut __optional_destruct_base<UniqueArray<i8>>,
            p1,
            p2,
        );
    }
}

impl __optional_storage_base<ContextScope, __optional_destruct_base<ContextScope>> {
    #[inline]
    pub unsafe fn __construct_context_scope(this: *mut Self, __args: Local<Context>) {
        __construct_at_context(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_copy_base<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8_2(p1: in_place_t, p2: *const string) -> Self {
        Self { base: __optional_storage_base::<string_view, OptionalDestructBaseTrue<string_view>>::with_in_place_t_and__i8_char_traits(p1, p2) }
    }
}

impl OptionalCopyBaseI8UniqueArray {
    #[inline]
    pub unsafe fn construct_with_in_place_t_i8(this: *mut Self, p1: in_place_t, p2: *mut UniqueArray<i8>) {
        OptionalStorageBaseI8UniqueArray::construct_with_in_place_t_i8(
            this as *mut OptionalStorageBaseI8UniqueArray,
            p1,
            p2,
        );
    }
}

impl OptionalMoveBaseTrue<string_view, __optional_copy_base<string_view>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8_2(p1: in_place_t, p2: *const string) -> Self {
        Self {
            base: __optional_copy_base::<string_view>::with_in_place_t_and__i8_2(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseI8UniqueArray {
    #[inline]
    pub unsafe fn construct_with_in_place_t_i8(this: *mut Self, p1: in_place_t, p2: *mut UniqueArray<i8>) {
        OptionalCopyBaseI8UniqueArray::construct_with_in_place_t_i8(this as *mut OptionalCopyBaseI8UniqueArray, p1, p2);
    }
}

impl OptionalCopyAssignBaseTrue<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8_2(p1: in_place_t, p2: *const string) -> Self {
        Self {
            base: OptionalMoveBaseTrue::<string_view, __optional_copy_base<string_view>>::with_in_place_t_and__i8_2(
                p1, p2,
            ),
        }
    }
}

impl __optional_copy_assign_base<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_i8(this: *mut Self, p1: in_place_t, p2: *mut UniqueArray<i8>) {
        OptionalMoveBaseI8UniqueArray::construct_with_in_place_t_i8(this as *mut OptionalMoveBaseI8UniqueArray, p1, p2);
    }
}

impl OptionalMoveAssignBaseTrue<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8_2(p1: in_place_t, p2: *const string) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<string_view>::with_in_place_t_and__i8_2(p1, p2) }
    }
}

impl __optional_move_assign_base<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_i8(this: *mut Self, p1: in_place_t, p2: *mut UniqueArray<i8>) {
        __optional_copy_assign_base::<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>::construct_with_in_place_t_i8(
            this as *mut __optional_copy_assign_base<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>,
            p1,
            p2,
        );
    }
}

impl optional<string_view> {
    #[inline]
    pub unsafe fn from_v_string(__v: *const string) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<string_view>::with_in_place_t_and__i8_2(IN_PLACE, __v) }
    }
}

impl optional_2<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray> {
    #[inline]
    pub unsafe fn construct_from_v_i8(this: *mut Self, __v: *mut UniqueArray<i8>) {
        __optional_move_assign_base::<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>::construct_with_in_place_t_i8(
            this as *mut __optional_move_assign_base<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>,
            IN_PLACE,
            __v,
        );
    }
}

impl OptionalContextScope {
    #[inline]
    pub unsafe fn emplace_context(this: *mut Self, __args: *mut Local<Context>) -> *mut ContextScope {
        __optional_destruct_base::<ContextScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<ContextScope, __optional_destruct_base<ContextScope>>::__construct_context_scope(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<ContextScope, __optional_destruct_base<ContextScope>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl optional<i32> {
    #[inline]
    pub unsafe fn value_or_move_i32(this: *mut Self, __v: *const i32) -> i32 {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<i32, OptionalDestructBaseTrue<i32>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            )
        } else {
            *__v
        }
    }
}

impl rt::Destroy for OptionalContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalContextScope) { OptionalContextScope::destroy(this) }
}

impl rt::Destroy for optional_2<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>) {
        optional_2::<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>::destroy(this)
    }
}
