// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::lib::tuple::{
    TupleJSAnyIntPtrT, TupleJSAnyRef, TupleObjectRef, __forward_args, __tuple_impl, __tuple_leaf, get_mut_0,
    get_mut_0_4, get_mut_0_5, get_mut_1, get_mut_1_4, get_mut_1_5, get_mut_2_2, get_mut_2_3, tuple_2,
};
use crate::lib::type_traits::TypeListJSAny;
use crate::lib::utility::pair;
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::compiler::code_assembler::TypedCodeAssemblerVariable;
use crate::src::copies::lib::tuple::__swallow;
use crate::src::copies::lib::utility::__integer_sequence_3;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::union::JSAny;

#[inline]
pub unsafe fn __memberwise_forward_assign_object(
    __dest: *mut TupleObjectRef,
    __source: *mut TupleJSAnyIntPtrT,
    p3: TypeListJSAny,
    p4: __integer_sequence_3,
) {
    *get_mut_0_4::<*mut TNode<Object>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(__dest) =
        TNode::<Object>::from_t_node_js_any(*get_mut_0::<TNode<JSAny>, TNode<IntPtrT>, TNode<IntPtrT>>(__source));
    __swallow(
        &mut 0,
        &mut {
            *get_mut_1_4::<*mut TNode<Object>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(__dest) =
                *get_mut_1::<TNode<JSAny>, TNode<IntPtrT>, TNode<IntPtrT>>(__source);
            0
        },
        &mut {
            *get_mut_2_3::<*mut TNode<Object>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(__dest) =
                *get_mut_2_2::<TNode<JSAny>, TNode<IntPtrT>, TNode<IntPtrT>>(__source);
            0
        },
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign_js_any(
    __dest: *mut TupleJSAnyRef,
    __source: *mut TupleJSAnyIntPtrT,
    p3: TypeListJSAny,
    p4: __integer_sequence_3,
) {
    *get_mut_0_4::<*mut TNode<JSAny>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(__dest) =
        *get_mut_0::<TNode<JSAny>, TNode<IntPtrT>, TNode<IntPtrT>>(__source);
    __swallow(
        &mut 0,
        &mut {
            *get_mut_1_4::<*mut TNode<JSAny>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(__dest) =
                *get_mut_1::<TNode<JSAny>, TNode<IntPtrT>, TNode<IntPtrT>>(__source);
            0
        },
        &mut {
            *get_mut_2_3::<*mut TNode<JSAny>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(__dest) =
                *get_mut_2_2::<TNode<JSAny>, TNode<IntPtrT>, TNode<IntPtrT>>(__source);
            0
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleJSAnyMap {
    pub __base: __tuple_impl<TNode<JSAny>, TNode<Map>>,
}

impl TupleJSAnyMap {
    #[inline]
    pub unsafe fn new(__u: TNode<JSAny>, __u_2: TNode<Map>) -> Self {
        Self {
            __base: __tuple_impl::<TNode<JSAny>, TNode<Map>>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl tuple_2<*mut TypedCodeAssemblerVariable<JSArray>, *mut TypedCodeAssemblerVariable<FixedArrayBase>> {
    #[inline]
    pub unsafe fn assign_pair(this: *mut Self, __pair: *mut pair<TNode<JSArray>, TNode<FixedArrayBase>>) -> *mut Self {
        TypedCodeAssemblerVariable::<JSArray>::assign(
            get_mut_0_5::<TypedCodeAssemblerVariable<JSArray>, TypedCodeAssemblerVariable<FixedArrayBase>>(this),
            (*__pair).first,
        );
        TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
            get_mut_1_5::<TypedCodeAssemblerVariable<JSArray>, TypedCodeAssemblerVariable<FixedArrayBase>>(this),
            (*__pair).second,
        );
        this
    }
}

// get

#[inline]
pub unsafe fn get_0(__t: *mut TupleJSAnyMap) -> *mut TNode<JSAny> {
    __tuple_leaf::<0, TNode<JSAny>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_1(__t: *mut TupleJSAnyMap) -> *mut TNode<Map> {
    __tuple_leaf::<1, TNode<Map>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}
