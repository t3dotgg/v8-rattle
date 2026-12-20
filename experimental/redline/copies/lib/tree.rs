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

use std::ptr;
use crate::experimental::redline::copies::lib::memory::{__construct_at_string_tree_node, __construct_at_string_value_type};
use crate::lib::functional::LessVoid;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::MapValueCompareI8CharTraitsStringConst;
use crate::lib::memory::{
    UniquePtrStringTreeNode, UniquePtrU32TreeNodeAllocator, __static_fancy_pointer_cast, __static_fancy_pointer_cast_2,
    allocator, allocator_traits, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    TreeDeleterHit, TreeDeleterStringMapUsize, TreeHit, TreeNodeI32StringView, TreeNodeStringConst,
    TreeNodeStringMapUsize, TreeStringConst, TreeStringMapUsize, TreeU32U32Allocator, __tree, __tree_end_node,
    __tree_iterator, __tree_max, __tree_node, __tree_node_2, __tree_node_base, __tree_node_destructor,
};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{
    PairStringBasicStringHit, PairStringTreeIterator, __try_key_extraction_closure_3, __try_key_extraction_closure_4,
    pair, piecewise_construct_t,
};
use crate::opaque::ValueTypeHit;

impl TreeNodeStringMapUsize {
    #[inline]
    pub unsafe fn construct_string_tuple_string(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::construct_allocator_string(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl TreeNodeI32StringView {
    #[inline]
    pub unsafe fn construct_string_view(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string_view>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_ref_tuple_4(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __tree_node<string, string> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __na: allocator<__tree_node<string, string>>, __args: string_view) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::construct_with_arg_string_allocator_ref(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_destructor<allocator<TreeNodeStringMapUsize>> {
    #[inline]
    pub unsafe fn call_string_2(this: *mut Self, __p: *mut TreeNodeStringMapUsize) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<TreeNodeStringMapUsize>>::destroy_string_value_type(
                *(*this).__na,
                TreeNodeStringMapUsize::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node<ValueTypeHit, PairStringBasicStringHit>>> {
    #[inline]
    pub unsafe fn call_hit(this: *mut Self, __p: *mut __tree_node<ValueTypeHit, PairStringBasicStringHit>) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<ValueTypeHit, PairStringBasicStringHit>>>::destroy_string_value_type(*(*this).__na, __tree_node::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl TreeDeleterStringMapUsize {
    #[inline]
    pub unsafe fn call_string(this: *mut Self, __ptr: *mut TreeNodeStringMapUsize) {
        if __ptr.is_null() {
            return;
        }
        Self::call_string(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeStringMapUsize>((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<TreeNodeStringMapUsize>>::destroy_string_value_type(
            *(*this).__alloc,
            TreeNodeStringMapUsize::__get_value(__ptr),
        );
        allocator_traits::deallocate((*this).__alloc, __ptr, 1);
        Self::call_string(this, __static_fancy_pointer_cast::<_, TreeNodeStringMapUsize>(right));
    }
}

impl TreeDeleterHit {
    #[inline]
    pub unsafe fn call_hit(this: *mut Self, __ptr: *mut __tree_node<ValueTypeHit, PairStringBasicStringHit>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_hit(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeHit, PairStringBasicStringHit>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<ValueTypeHit, PairStringBasicStringHit>>>::destroy_string_value_type(
            *(*this).__alloc,
            __tree_node::__get_value(__ptr),
        );
        allocator_traits::deallocate((*this).__alloc, __ptr, 1);
        Self::call_hit(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeHit, PairStringBasicStringHit>>(right),
        );
    }
}

impl TreeStringMapUsize {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        Self::destroy_with_nd_string(this, Self::__root::<TreeNodeStringMapUsize>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_string(this: *mut Self, __nd: *mut TreeNodeStringMapUsize) {
        TreeDeleterStringMapUsize::call_string(
            &mut TreeDeleterStringMapUsize::new(
                &raw mut (*this).__begin_node as *mut allocator<TreeNodeStringMapUsize>,
            ),
            __nd,
        );
    }

    pub unsafe fn __construct_node_string_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeStringMapUsize>>(this);
        let mut h = <unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>>>::with_ptr_move(allocator_traits::allocate::<TreeNodeStringMapUsize>(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_string_value_type(unique_ptr_2::deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeHit {
    #[inline]
    pub unsafe fn destroy_hit(this: *mut Self) {
        Self::destroy_with_nd_hit(this, Self::__root::<__tree_node<ValueTypeHit, PairStringBasicStringHit>>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_hit(this: *mut Self, __nd: *mut __tree_node<ValueTypeHit, PairStringBasicStringHit>) {
        TreeDeleterHit::call_hit(
            &mut TreeDeleterHit::new(
                &raw mut (*this).__begin_node as *mut allocator<__tree_node<ValueTypeHit, PairStringBasicStringHit>>,
            ),
            __nd,
        );
    }
}

impl __tree<string, LessVoid, allocator<string>> {
    #[inline]
    pub unsafe fn __emplace_unique_string_basic_string(
        this: *mut Self,
        __args: *mut string_view,
    ) -> PairStringTreeIterator {
        __try_key_extraction_closure_4::<*mut string_view, _, string, string>(
            move |__key: *const string, __args2: *mut string_view| -> PairStringTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_string(this, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(UniquePtrStringTreeNode, h = Self::__construct_node_string_basic_string(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrStringTreeNode::get(&raw const h)),
                    );
                    r = UniquePtrStringTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairStringTreeIterator::with_u1(
                    __tree_iterator::<string, *mut __tree_node<string, string>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: *mut string_view| -> PairStringTreeIterator {
                rt::scoped!(UniquePtrStringTreeNode, h = Self::__construct_node_string_basic_string(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_string(
                    this,
                    __tree_node::__get_value(UniquePtrStringTreeNode::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrStringTreeNode::get(&raw const h)),
                    );
                    r = UniquePtrStringTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairStringTreeIterator::with_u1(
                    __tree_iterator::<string, *mut __tree_node<string, string>>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_string_basic_string(
        this: *mut Self,
        __args: *mut string_view,
    ) -> UniquePtrStringTreeNode {
        let na = Self::__node_alloc_mut::<allocator<__tree_node<string, string>>>(this);
        let mut h = UniquePtrStringTreeNode::with_ptr_move(
            allocator_traits::allocate::<__tree_node<string, string>>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_tree_node(UniquePtrStringTreeNode::deref(&raw const h), *na, *__args);
        (*UniquePtrStringTreeNode::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeU32U32Allocator {
    #[inline]
    pub unsafe fn __insert_range_unique_u32(
        this: *mut Self,
        mut __first: __wrap_iter<*mut u32>,
        __last: __wrap_iter<*mut u32>,
    ) {
        if eq_wrap_iter(__first, __last) {
            return;
        }
        if Self::__root::<__tree_node_2<u32>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrU32TreeNodeAllocator::release(
                    &mut rt::scoped(Self::__construct_node::<*mut u32, __tree_node_2<u32>>(this, *__first.deref())).0,
                )),
            );
            __wrap_iter::<*mut u32>::inc(&raw mut __first);
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, __tree_node_2<u32>>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(Self::__root::<
                __tree_node_2<u32>,
            >(this))));
        while !eq_wrap_iter(__first, __last) {
            __try_key_extraction_closure_3::<u32, _, _>(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const u32, __val: *mut u32| {
                        if (*Self::value_comp_mut(this)).call_u32(*__tree_node_2::__get_value(*max_node), *__key) {
                            // __key > __max_node
                            rt::scoped!(
                                UniquePtrU32TreeNodeAllocator,
                                nd = Self::__construct_node::<*mut u32, __tree_node_2<u32>>(this, *__val)
                            );
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrU32TreeNodeAllocator::get(
                                    &raw const nd,
                                )),
                            );
                            *max_node = UniquePtrU32TreeNodeAllocator::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(
                                    UniquePtrU32TreeNodeAllocator,
                                    nd = Self::__construct_node::<*mut u32, __tree_node_2<u32>>(this, *__val)
                                );
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(
                                        UniquePtrU32TreeNodeAllocator::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: u32| {
                        rt::scoped!(
                            UniquePtrU32TreeNodeAllocator,
                            nd = Self::__construct_node::<*mut u32, __tree_node_2<u32>>(this, __val)
                        );
                        if (*Self::value_comp_mut(this)).call_u32(
                            *__tree_node_2::__get_value(*max_node),
                            *__tree_node_2::__get_value(UniquePtrU32TreeNodeAllocator::arrow(&raw const nd)),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrU32TreeNodeAllocator::get(
                                    &raw const nd,
                                )),
                            );
                            *max_node = UniquePtrU32TreeNodeAllocator::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut(
                                this,
                                __tree_node_2::__get_value(UniquePtrU32TreeNodeAllocator::arrow(&raw const nd)),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(
                                        UniquePtrU32TreeNodeAllocator::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                __first.deref(),
            );
            __wrap_iter::<*mut u32>::inc(&raw mut __first);
        }
    }
}

impl TreeStringConst {
    pub unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: false_type) {
        Self::destroy_with_nd_value_type(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeStringConst>((*Self::__end_node_mut(this)).__left),
        );
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        Self::__move_assign_alloc(this, __t);
        (*this).__size = (*__t).__size;
        MapValueCompareI8CharTraitsStringConst::assign_move(
            &raw mut (*this).__begin_node as *mut MapValueCompareI8CharTraitsStringConst,
            &raw mut (*__t).__begin_node as *mut MapValueCompareI8CharTraitsStringConst,
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent =
                __static_fancy_pointer_cast_2(Self::__end_node_mut(this));
            (*__t).__begin_node = Self::__end_node_mut(__t);
            (*Self::__end_node_mut(__t)).__left = ptr::null_mut();
            (*__t).__size = 0;
        }
    }
}
