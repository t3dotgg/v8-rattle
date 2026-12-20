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

use crate::lib::array::array_TNode_Object_4;
use crate::src::codegen::tnode::TNode;
use crate::src::objects::objects::Object;

impl array_TNode_Object_4 {
    #[inline]
    pub unsafe fn __Cr_new_f118c() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([TNode<Object>; 4]);
                rt::construct_array(&raw mut v_1 as *mut TNode<Object>, rt::len(&raw const v_1), |e_2| {
                    *e_2 = TNode::<Object>::new()
                });
                v_1
            },
        }
    }
}
