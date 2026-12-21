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
    TupleJSAnyIntPtrT, TupleJSAnyRef, TupleObjectRef, __forward_args, __tuple_impl, get_mut_0, get_mut_0_2,
    get_mut_0_4, get_mut_1, get_mut_1_2, get_mut_1_4, get_mut_2_2, get_mut_2_4, tuple_2,
};
use crate::lib::type_traits::TypeListJSAny;
use crate::lib::utility::pair;
use crate::src::codegen::tnode::TNode;
use crate::src::compiler::code_assembler::TypedCodeAssemblerVariable;
use crate::src::copies::lib::tuple::__swallow;
use crate::src::copies::lib::utility::__integer_sequence_3;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::map::Map;
use crate::src::objects::union::JSAny;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __memberwise_forward_assign_object(
    __dest: Ptr<TupleObjectRef>,
    __source: Ptr<TupleJSAnyIntPtrT>,
    p3: TypeListJSAny,
    p4: __integer_sequence_3,
) {
    *get_mut_0_4(__dest).m() = TNode::from_t_node_js_any(*get_mut_0(__source));
    __swallow(
        Ptr::to(&mut 0),
        Ptr::to(&mut {
            *get_mut_1_4(__dest).m() = *get_mut_1(__source);
            0
        }),
        Ptr::to(&mut {
            *get_mut_2_4(__dest).m() = *get_mut_2_2(__source);
            0
        }),
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign_js_any(
    __dest: Ptr<TupleJSAnyRef>,
    __source: Ptr<TupleJSAnyIntPtrT>,
    p3: TypeListJSAny,
    p4: __integer_sequence_3,
) {
    *get_mut_0_4(__dest).m() = *get_mut_0(__source);
    __swallow(
        Ptr::to(&mut 0),
        Ptr::to(&mut {
            *get_mut_1_4(__dest).m() = *get_mut_1(__source);
            0
        }),
        Ptr::to(&mut {
            *get_mut_2_4(__dest).m() = *get_mut_2_2(__source);
            0
        }),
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
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl tuple_2<Ptr<TypedCodeAssemblerVariable<JSArray>>, Ptr<TypedCodeAssemblerVariable<FixedArrayBase>>> {
    #[inline]
    pub unsafe fn assign_pair(&self, __pair: Ptr<pair<TNode<JSArray>, TNode<FixedArrayBase>>>) -> Ptr<Self> {
        get_mut_0_2(self.p()).assign(__pair.first);
        get_mut_1_2(self.p()).assign(__pair.second);
        self.p()
    }
}

// get

#[inline]
pub unsafe fn get_0(__t: Ptr<TupleJSAnyMap>) -> Ptr<TNode<JSAny>> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_1(__t: Ptr<TupleJSAnyMap>) -> Ptr<TNode<Map>> { __t.__base.base___tuple_leaf_.get_mut() }
