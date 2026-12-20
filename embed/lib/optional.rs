// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/common.h, third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/make_optional.h, third_party/libc++/src/include/__optional/nullopt_t.h, third_party/libc++/src/include/__optional/optional.h, third_party/libc++/src/include/__optional/swap.h
// What libv8.so has in another form than lib/optional.rs, or alone.

use super::*;
#[cfg(feature = "v8")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest;

rt::forward!(*const i32 as gtest::EqWithX<optional<i32>, i32, i32>: eq(__v: Self, __x: *const optional<i32>) -> bool = eq_i32);

impl<_Tp: Copy> __optional_storage_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline]
    pub unsafe fn __assign_from_optional_move_assign_base_2(
        this: *mut Self,
        __opt: *mut __optional_move_assign_base<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
    ) where
        _Tp: v8_maybe::AssignMove<*mut _Tp, (), (), ()>
            + Destroy<(), (), (), 0, 0, 0>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if (*this).base.__engaged == Self::has_value(__opt as *const Self) {
            if (*this).base.__engaged {
                <_Tp as v8_maybe::AssignMove<*mut _Tp, (), (), ()>>::assign_move(
                    &raw mut (*this).base.__val,
                    Self::__get_move(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        } else {
            Self::__construct::<*mut _Tp>(this, Self::__get_move(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __assign_from_optional_move_assign_base(
        this: *mut Self,
        __opt: *mut __optional_move_assign_base<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
    ) where
        _Tp: v8_maybe::AssignMove<*mut _Tp, (), (), ()>
            + NewWithZone<*mut _Tp, (), false, (), (), false>
            + Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).base.__engaged == Self::has_value(__opt as *const Self) {
            if (*this).base.__engaged {
                <_Tp as v8_maybe::AssignMove<*mut _Tp, (), (), ()>>::assign_move(
                    &raw mut (*this).base.__val,
                    Self::__get_move(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        } else {
            Self::__construct_6::<*mut _Tp>(this, Self::__get_move(__opt as *mut Self));
        }
    }
}

impl<_Tp: Copy> __optional_move_assign_base<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __opt: *mut Self) -> *mut Self
    where
        _Tp: v8_maybe::AssignMove<*mut _Tp, (), (), ()>
            + Destroy<(), (), (), 0, 0, 0>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__assign_from_optional_move_assign_base_2(
            &raw mut (*this).base.base.base.base,
            __opt,
        );
        this
    }
}

impl<_Tp: Copy> optional_2<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline]
    pub unsafe fn emplace_move(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        _Tp: Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct::<*mut _Tp>(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}
