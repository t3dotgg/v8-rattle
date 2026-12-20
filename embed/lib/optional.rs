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
use crate::lib::functional::{__policy_func_18, __policy_func_19};

pub type OptionalStorageBaseFnFunction_2 =
    __optional_storage_base<function<__policy_func_18>, __optional_destruct_base<function<__policy_func_18>>>;

pub type OptionalStorageBaseFnFunction_3 =
    __optional_storage_base<function<__policy_func_19>, __optional_destruct_base<function<__policy_func_19>>>;

pub type OptionalStorageBaseFnFunction_5 = __optional_storage_base<
    function<__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)>>,
    __optional_destruct_base<function<__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)>>>,
>;

pub type OptionalStorageBaseFnFunction_6 = __optional_storage_base<
    function<__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)>>,
    __optional_destruct_base<function<__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)>>>,
>;

pub type OptionalStorageBaseFnFunction_7 = __optional_storage_base<
    function<__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)>>,
    __optional_destruct_base<function<__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)>>>,
>;

pub type OptionalStorageBaseFnFunction_21 = __optional_storage_base<
    function<__policy_func<unsafe fn(*const __policy_storage, *mut Node)>>,
    __optional_destruct_base<function<__policy_func<unsafe fn(*const __policy_storage, *mut Node)>>>,
>;

pub type OptionalCopyBaseFnFunction_2 =
    OptionalCopyBaseFalse<function<__policy_func_18>, __optional_destruct_base<function<__policy_func_18>>>;

pub type OptionalCopyBaseFnFunction_3 =
    OptionalCopyBaseFalse<function<__policy_func_19>, __optional_destruct_base<function<__policy_func_19>>>;

pub type OptionalCopyBaseFnFunction_5 = OptionalCopyBaseFalse<
    function<__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)>>,
    __optional_destruct_base<function<__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)>>>,
>;

pub type OptionalCopyBaseFnFunction_6 = OptionalCopyBaseFalse<
    function<__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)>>,
    __optional_destruct_base<function<__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)>>>,
>;

pub type OptionalCopyBaseFnFunction_7 = OptionalCopyBaseFalse<
    function<__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)>>,
    __optional_destruct_base<function<__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)>>>,
>;

pub type OptionalCopyBaseFnFunction_21 = OptionalCopyBaseFalse<
    function<__policy_func<unsafe fn(*const __policy_storage, *mut Node)>>,
    __optional_destruct_base<function<__policy_func<unsafe fn(*const __policy_storage, *mut Node)>>>,
>;

pub type OptionalMoveBaseFnFunction_2 =
    __optional_move_base<function<__policy_func_18>, __optional_destruct_base<function<__policy_func_18>>>;

pub type OptionalMoveBaseFnFunction_3 =
    __optional_move_base<function<__policy_func_19>, __optional_destruct_base<function<__policy_func_19>>>;

pub type OptionalMoveBaseFnFunction_5 = __optional_move_base<
    function<__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)>>,
    __optional_destruct_base<function<__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)>>>,
>;

pub type OptionalMoveBaseFnFunction_6 = __optional_move_base<
    function<__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)>>,
    __optional_destruct_base<function<__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)>>>,
>;

pub type OptionalMoveBaseFnFunction_7 = __optional_move_base<
    function<__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)>>,
    __optional_destruct_base<function<__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)>>>,
>;

pub type OptionalMoveBaseFnFunction_21 = __optional_move_base<
    function<__policy_func<unsafe fn(*const __policy_storage, *mut Node)>>,
    __optional_destruct_base<function<__policy_func<unsafe fn(*const __policy_storage, *mut Node)>>>,
>;

pub type OptionalCopyAssignBaseFnFunction_2 = OptionalCopyAssignBaseFalse<
    function<__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)>>,
    OptionalMoveBaseFnFunction_5,
>;

pub type OptionalCopyAssignBaseFnFunction_3 = OptionalCopyAssignBaseFalse<
    function<__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)>>,
    OptionalMoveBaseFnFunction_6,
>;

pub type OptionalCopyAssignBaseFnFunction_4_2 = OptionalCopyAssignBaseFalse<
    function<__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)>>,
    OptionalMoveBaseFnFunction_7,
>;

pub type OptionalCopyAssignBaseFnFunction_18 = OptionalCopyAssignBaseFalse<
    function<__policy_func<unsafe fn(*const __policy_storage, *mut Node)>>,
    OptionalMoveBaseFnFunction_21,
>;

pub type OptionalMoveAssignBaseFnFunction_2 = OptionalMoveAssignBaseFalse<
    function<__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)>>,
    OptionalMoveBaseFnFunction_5,
>;

pub type OptionalMoveAssignBaseFnFunction_3 = OptionalMoveAssignBaseFalse<
    function<__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)>>,
    OptionalMoveBaseFnFunction_6,
>;

pub type OptionalMoveAssignBaseFnFunction_4_2 = OptionalMoveAssignBaseFalse<
    function<__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)>>,
    OptionalMoveBaseFnFunction_7,
>;

pub type OptionalMoveAssignBaseFnFunction_18 = OptionalMoveAssignBaseFalse<
    function<__policy_func<unsafe fn(*const __policy_storage, *mut Node)>>,
    OptionalMoveBaseFnFunction_21,
>;

pub type OptionalFnFunction_2 = optional_2<
    function<__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)>>,
    OptionalMoveBaseFnFunction_5,
>;

pub type OptionalFnFunction_3 = optional_2<
    function<__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)>>,
    OptionalMoveBaseFnFunction_6,
>;

pub type OptionalFnFunction_4_2 = optional_2<
    function<__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)>>,
    OptionalMoveBaseFnFunction_7,
>;

pub type OptionalFnFunction_18 =
    optional_2<function<__policy_func<unsafe fn(*const __policy_storage, *mut Node)>>, OptionalMoveBaseFnFunction_21>;

impl<T: Copy>
    Ctor<
        *mut optional_2<
            function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
            __optional_move_base<
                function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
                __optional_destruct_base<
                    function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
                >,
            >,
        >,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    >
    for optional_2<
        function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
        __optional_move_base<
            function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
            __optional_destruct_base<
                function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
            >,
        >,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
{
    #[inline(always)]
    unsafe fn ctor(this: *mut Self, other: *mut Self) {
        optional_2::<
            function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
            __optional_move_base<
                function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
                __optional_destruct_base<
                    function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
                >,
            >,
        >::construct_move(this, other)
    }
}
