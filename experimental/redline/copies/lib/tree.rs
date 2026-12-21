// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::experimental::redline::engine::fuzzer::SignatureInfo;
use crate::lib::functional::LessVoid;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::MapUsizeString;
use crate::lib::memory::{
    UniquePtrStringTreeNode, UniquePtrStringValueTypeString, UniquePtrU32TreeNodeAllocator, __construct_at_with_2_args,
    __construct_at_with_4_args, __static_fancy_pointer_cast, allocator, allocator_traits,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    TreeNodeI32StringView, TreeNodeSignatureInfo, TreeNodeStringConst, TreeNodeStringMapUsize, TreeStringConst,
    TreeU32U32Allocator, __tree, __tree_end_node, __tree_iterator, __tree_max, __tree_node, __tree_node_2,
    __tree_node_base, __tree_node_destructor,
};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::utility::{
    PairStringBasicStringHit, PairStringTreeIterator, PairUsizeConstUsize, __try_key_extraction_closure_closure,
    __try_key_extraction_closure_closure_3, pair, piecewise_construct_t,
};
use crate::opaque::{ValueTypeHit, ValueTypeUsize, __value_type};
use rt::{Place as _, Ptr, Text as _};

rt::leads!(__tree_iterator<__value_type<string, MapUsizeString>, Ptr<TreeNodeStringMapUsize>> => pair<string, MapUsizeString>, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeHit, Ptr<__tree_node<ValueTypeHit, PairStringBasicStringHit>>> => PairStringBasicStringHit, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<string_view, i32>, Ptr<TreeNodeI32StringView>> => pair<string_view, i32>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<usize, SignatureInfo>, Ptr<TreeNodeSignatureInfo>> => pair<usize, SignatureInfo>, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeUsize, Ptr<__tree_node<ValueTypeUsize, PairUsizeConstUsize>>> => PairUsizeConstUsize, |this| this.arrow());

impl __tree<string, LessVoid, allocator<string>> {
    #[inline]
    pub unsafe fn __emplace_unique_string_basic_string(&self, __args: Ptr<string_view>) -> PairStringTreeIterator {
        __try_key_extraction_closure_closure_3::<_, string, string>(
            move |__key: Ptr<string>, __args2: Ptr<string_view>| -> PairStringTreeIterator {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_string(__key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(UniquePtrStringTreeNode, h = self.__construct_node_string_basic_string(__args2));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringTreeIterator::with_u1(
                    __tree_iterator::<string, Ptr<__tree_node<string, string>>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: Ptr<string_view>| -> PairStringTreeIterator {
                rt::scoped!(UniquePtrStringTreeNode, h = self.__construct_node_string_basic_string(__args2));
                let pair { first: __parent, second: __child } = self.__find_equal_mut_string(h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringTreeIterator::with_u1(
                    __tree_iterator::<string, Ptr<__tree_node<string, string>>>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_string_basic_string(&self, __args: Ptr<string_view>) -> UniquePtrStringTreeNode {
        let na = self.__node_alloc_mut::<allocator<__tree_node<string, string>>>();
        let mut h = UniquePtrStringTreeNode::with_ptr_move(
            allocator_traits::<allocator<__tree_node<string, string>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_2_args::<_, _, _, allocator<__tree_node<string, string>>, Ptr<string_view>>(
            h.deref(),
            *na,
            *__args,
        );
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeU32U32Allocator {
    #[inline]
    pub unsafe fn __insert_range_unique_u32(&self, __first: __wrap_iter<Ptr<u32>>, __last: __wrap_iter<Ptr<u32>>) {
        if eq_wrap_iter(__first, __last) {
            return;
        }
        if self.__root::<__tree_node_2<u32>>().is_null() {
            self.__insert_node_at(
                self.__end_node_mut(),
                self.__end_node_mut().__left.p(),
                __static_fancy_pointer_cast::<_, __tree_node_base>(
                    Ptr::to(
                        &mut rt::scoped(
                            self.__construct_node::<Ptr<u32>, _, __tree_node_2<u32>, allocator<__tree_node_2<u32>>>(
                                *__first.deref(),
                            ),
                        )
                        .0,
                    )
                    .release(),
                ),
            );
            __first.inc();
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, __tree_node_2<u32>>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(
                self.__root::<__tree_node_2<u32>>()
            )));
        while !eq_wrap_iter(__first, __last) {
            __try_key_extraction_closure_closure::<_, u32>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<u32>, __val: Ptr<u32>| {
                        if self.value_comp_mut().call(*(*max_node).__get_value(), *__key) {
                            // __key > __max_node
                            rt::scoped!(
                                UniquePtrU32TreeNodeAllocator,
                                nd = self
                                    .__construct_node::<Ptr<u32>, _, __tree_node_2<u32>, allocator<__tree_node_2<u32>>>(
                                        *__val
                                    )
                            );
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut_3(__key);
                            if (*__child).is_null() {
                                rt::scoped!(UniquePtrU32TreeNodeAllocator, nd = self.__construct_node::<Ptr<u32>, _, __tree_node_2<u32>, allocator<__tree_node_2<u32>>>(*__val));
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: u32| {
                        rt::scoped!(
                            UniquePtrU32TreeNodeAllocator,
                            nd = self
                                .__construct_node::<Ptr<u32>, _, __tree_node_2<u32>, allocator<__tree_node_2<u32>>>(
                                    __val
                                )
                        );
                        if self.value_comp_mut().call(*(*max_node).__get_value(), *nd.arrow().__get_value()) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut_3(nd.arrow().__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first.deref(),
            );
            __first.inc();
        }
    }
}

impl TreeStringConst {
    pub unsafe fn __construct_node_string_move(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> UniquePtrStringValueTypeString {
        let na = self.__node_alloc_mut::<allocator<TreeNodeStringConst>>();
        let mut h = UniquePtrStringValueTypeString::new(
            allocator_traits::<allocator<TreeNodeStringConst>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_4_args::<
            TreeNodeStringConst,
            allocator<TreeNodeStringConst>,
            piecewise_construct_t,
            tuple_1<Ptr<string>>,
            tuple_0,
            allocator<TreeNodeStringConst>,
            (),
            (),
        >(h.deref(), *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
