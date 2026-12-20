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

use crate::lib::map::{LazySynthThreeWayComparatorI32String, LazySynthThreeWayComparatorI8CharTraitsI32};
use crate::lib::memory::{__static_fancy_pointer_cast, allocator, allocator_traits, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeDeleterRootIndex, TreeI32String, TreeNodeI32String, TreeRootIndex, __tree_end_node, __tree_iterator,
    __tree_node, __tree_node_base, __tree_node_destructor,
};
use crate::lib::utility::{PairStringValueTypeI32, PairU32ConstRootIndex, __try_key_extraction_closure_2, pair};
use crate::opaque::{ValueTypeRootIndex, __value_type};
use crate::src::snapshot::copies::lib::memory::__construct_at_string_value_type;

impl TreeNodeI32String {
    #[inline]
    pub unsafe fn construct_string_value_type_i32_str(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut pair<*const i8, i32>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_value_type_i32(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_destructor<allocator<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>>::destroy_u32(
                *(*this).__na,
                __tree_node::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl TreeDeleterRootIndex {
    #[inline]
    pub unsafe fn call_root_index(this: *mut Self, __ptr: *mut __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_root_index(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>>::destroy_u32(
            *(*this).__alloc,
            __tree_node::__get_value(__ptr),
        );
        allocator_traits::deallocate((*this).__alloc, __ptr, 1);
        Self::call_root_index(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>(right),
        );
    }
}

impl TreeRootIndex {
    #[inline]
    pub unsafe fn destroy_root_index(this: *mut Self) {
        Self::destroy_with_nd_root_index(
            this,
            Self::__root::<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_root_index(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>,
    ) {
        TreeDeleterRootIndex::call_root_index(
            &mut TreeDeleterRootIndex::new(
                &raw mut (*this).__begin_node as *mut allocator<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>,
            ),
            __nd,
        );
    }
}

impl TreeI32String {
    #[inline]
    pub unsafe fn __emplace_unique_i32(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut i32,
    ) -> PairStringValueTypeI32 {
        __try_key_extraction_closure_2::<string, *mut *const i8, i32, *const i8, i32, i32, TreeNodeI32String, _, _>(
            move |__key: *const string, __args2: *mut *const i8, __args2_2: *mut i32| -> PairStringValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<_, LazySynthThreeWayComparatorI8CharTraitsI32, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32String>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, h = Self::__construct_node_move::<*mut *const i8, *const i8>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<string, i32>, *mut TreeNodeI32String>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: *mut *const i8, __args2_2: *mut i32| -> PairStringValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, h = Self::__construct_node_move::<*mut *const i8, *const i8>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<_, LazySynthThreeWayComparatorI32String, ()>(
                        this,
                        TreeNodeI32String::__get_value(unique_ptr_2::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32String>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<string, i32>, *mut TreeNodeI32String>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_string_value_type_i32_str(
        this: *mut Self,
        __args: *mut pair<*const i8, i32>,
    ) -> unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeI32String>>(this);
        let mut h =
            <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::with_ptr_move(
                allocator_traits::allocate::<TreeNodeI32String>(na, 1),
                __tree_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_value_type(unique_ptr_2::deref(&raw const h), *na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
