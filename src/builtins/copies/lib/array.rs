// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::src::codegen::tnode::TNode_Object;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::copies::lib::array::array_Register_1;
use crate::src::handles::handles::Handle_Code;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_1024 {
    pub __elems_: [i8; 1024],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Handle_Code_2537 {
    pub __elems_: [Handle_Code; 2537],
}

impl array_Handle_Code_2537 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).__elems_ as *mut Handle_Code, 2537usize, |e_1| *e_1 = Handle_Code::new());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TNode_Object_4 {
    pub __elems_: [TNode_Object; 4],
}

impl array_TNode_Object_4 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([TNode_Object; 4]);
                rt::construct_array(&raw mut v_1 as *mut TNode_Object, 4usize, |e_2| *e_2 = TNode_Object::new());
                v_1
            },
        }
    }
}

impl array_Handle_Code_2537 {
    // element access:
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Handle_Code {
        rt::check!(
            __n < 2537,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Handle_Code).add(__n)
    }
}

impl array_TNode_Object_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut TNode_Object {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut TNode_Object).add(__n)
    }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const TNode_Object {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const TNode_Object).add(__n)
    }
}

impl array_i8_1024 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

#[inline]
pub unsafe fn get_0_Register_1(__a: *mut array_Register_1) -> *mut Register { &raw mut (*__a).__elems_[0] }
