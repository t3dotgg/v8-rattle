// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-known-node-aspects.cc, src/maglev/maglev-known-node-aspects.h
// What libv8.so has in another form than src/maglev/maglev_known_node_aspects.rs, or alone.

use super::*;
use crate::lib::tuple::__tuple_leaf;

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn find_expression_ref<NodeT: Copy, Args1: Copy, T: Copy, U: Copy, const N: u16, const M: u16, V: Copy>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 1>,
        args: *mut T,
        args_2: *mut U,
    ) -> *mut NodeT
    where
        *const V: Eq<T, U>,
        NodeT: Options<V>,
        *mut T: ForwardAsTuple<
                *mut U,
                tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
                *mut T,
                Args1,
            >,
    {
        let it = KnaMap::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::end(&raw const (*this).available_expressions),
        ) {
            return ptr::null_mut();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return ptr::null_mut();
        }
        let sanity_check =
            NodeBase::is::<N>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(Opcode::from_raw(M))
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if <*const V as Eq<T, U>>::eq(
                &<NodeT as Options<V>>::options(candidate as *const NodeT),
                &<*mut T as ForwardAsTuple<
                    *mut U,
                    tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
                    *mut T,
                    Args1,
                >>::forward_as_tuple(args, args_2),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(array::begin_mut(inputs).__i, array::end_mut(inputs).__i) {
                    if ValueNode::unwrap_identities_mut(*inp)
                        != ValueNode::unwrap_identities_mut(NodeBase::input_mut(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        ptr::null_mut()
    }
}

pub trait Eq<_Tp0, _Tp1>: Sized {
    unsafe fn eq(
        __x: Self,
        __y: *const tuple_2<*mut _Tp0, *mut _Tp1, __tuple_leaf<0, *mut _Tp0>, __tuple_leaf<1, *mut _Tp1>>,
    ) -> bool;
}
