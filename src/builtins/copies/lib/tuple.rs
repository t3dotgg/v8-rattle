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
    TupleFixedArrayBaseTypedCodeAssemblerVariableRef, TupleIntPtrTTNode, TupleIntPtrTTNodeRefJSAny,
    TupleIntPtrTTNodeRefObject, TupleMapTNode, TupleMapTNodeRef, __swallow, get_0_3, get_0_4, get_0_tuple_ref,
    get_0_tuple_ref_2, get_1_2, get_1_3, get_1_tuple_ref, get_1_tuple_ref_2, get_2_2, get_2_3,
};
use crate::lib::type_traits::{TypeListIntPtrT, TypeListMap};
use crate::lib::utility::{IntegerSequence0_1, PairJSArrayTNode};
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::compiler::code_assembler::TypedCodeAssemblerVariable;
use crate::src::copies::lib::tuple::__swallow_i32;
use crate::src::copies::lib::utility::IntegerSequence0_1_2;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::union::UnionHeapNumberBigInt;

#[inline]
pub unsafe fn __memberwise_forward_assign_object(
    __dest: *mut TupleIntPtrTTNodeRefObject,
    __source: *mut TupleIntPtrTTNode,
    p3: TypeListIntPtrT,
    p4: IntegerSequence0_1_2,
) {
    *get_0_4::<*mut TNode<Object>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(__dest) =
        TNode::<Object>::from_t_node_js_any(*get_0_3::<TNode<UnionHeapNumberBigInt>, TNode<IntPtrT>, TNode<IntPtrT>>(
            __source,
        ));
    __swallow_i32(
        &mut 0,
        &mut {
            *get_1_3::<*mut TNode<Object>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(__dest) =
                *get_1_2::<TNode<UnionHeapNumberBigInt>, TNode<IntPtrT>, TNode<IntPtrT>>(__source);
            0
        },
        &mut {
            *get_2_3::<*mut TNode<Object>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(__dest) =
                *get_2_2::<TNode<UnionHeapNumberBigInt>, TNode<IntPtrT>, TNode<IntPtrT>>(__source);
            0
        },
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign_js_any_t_node_ref_tuple_ref(
    __dest: *mut TupleIntPtrTTNodeRefJSAny,
    __source: *mut TupleIntPtrTTNode,
    p3: TypeListIntPtrT,
    p4: IntegerSequence0_1_2,
) {
    *get_0_4::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(__dest) =
        *get_0_3::<TNode<UnionHeapNumberBigInt>, TNode<IntPtrT>, TNode<IntPtrT>>(__source);
    __swallow_i32(
        &mut 0,
        &mut {
            *get_1_3::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(__dest) =
                *get_1_2::<TNode<UnionHeapNumberBigInt>, TNode<IntPtrT>, TNode<IntPtrT>>(__source);
            0
        },
        &mut {
            *get_2_3::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(__dest) =
                *get_2_2::<TNode<UnionHeapNumberBigInt>, TNode<IntPtrT>, TNode<IntPtrT>>(__source);
            0
        },
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign_js_any_t_node_type_list(
    __dest: *mut TupleMapTNodeRef,
    __source: *mut TupleMapTNode,
    p3: TypeListMap,
    p4: IntegerSequence0_1,
) {
    *get_0_tuple_ref_2::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<Map>>(__dest) =
        *get_0_tuple_ref::<TNode<UnionHeapNumberBigInt>, TNode<Map>>(__source);
    __swallow(&mut 0, &mut {
        *get_1_tuple_ref_2::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<Map>>(__dest) =
            *get_1_tuple_ref::<TNode<UnionHeapNumberBigInt>, TNode<Map>>(__source);
        0
    });
}

impl TupleFixedArrayBaseTypedCodeAssemblerVariableRef {
    #[inline]
    pub unsafe fn assign_pair_js_array(this: *mut Self, __pair: *mut PairJSArrayTNode) -> *mut Self {
        TypedCodeAssemblerVariable::<JSArray>::assign(
            get_0_tuple_ref_2::<
                *mut TypedCodeAssemblerVariable<JSArray>,
                *mut TypedCodeAssemblerVariable<FixedArrayBase>,
            >(this),
            (*__pair).first,
        );
        TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
            get_1_tuple_ref_2::<
                *mut TypedCodeAssemblerVariable<JSArray>,
                *mut TypedCodeAssemblerVariable<FixedArrayBase>,
            >(this),
            (*__pair).second,
        );
        this
    }
}
