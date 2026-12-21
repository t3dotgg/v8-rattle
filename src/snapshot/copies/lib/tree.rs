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

use crate::lib::memory::{__static_fancy_pointer_cast, allocator, allocator_traits, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeI32String, TreeNodeI32String, __tree_iterator, __tree_node, __tree_node_base, __tree_node_destructor,
};
use crate::lib::utility::{PairStringValueTypeI32, PairU32ConstRootIndex, __try_key_extraction_closure_2, pair};
use crate::opaque::{ValueTypeRootIndex, __value_type};
use crate::src::snapshot::copies::lib::memory::__construct_at_string;
use rt::{Place as _, Ptr, Text as _};

impl TreeNodeI32String {
    #[inline]
    pub unsafe fn construct_string_value_type_i32_str(&self, __na: allocator<Self>, __args: Ptr<pair<Ptr<i8>, i32>>) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::construct_pair_allocator_string(__na, self.__get_value(), __args);
    }
}

rt::leads!(__tree_iterator<ValueTypeRootIndex, Ptr<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>> => PairU32ConstRootIndex, |this| this.arrow());

impl TreeI32String {
    #[inline]
    pub unsafe fn __emplace_unique_i32(&self, __args: Ptr<Ptr<i8>>, __args_2: Ptr<i32>) -> PairStringValueTypeI32 {
        __try_key_extraction_closure_2::<string, Ptr<i8>, i32, i32, TreeNodeI32String, _, _>(
            move |__key: Ptr<string>, __args2: Ptr<Ptr<i8>>, __args2_2: Ptr<i32>| -> PairStringValueTypeI32 {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_4::<_, ()>(__key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32String>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, h = self.__construct_node_move::<Ptr<Ptr<i8>>, _>(__args2, __args2_2));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<string, i32>, Ptr<TreeNodeI32String>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: Ptr<Ptr<i8>>, __args2_2: Ptr<i32>| -> PairStringValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, h = self.__construct_node_move::<Ptr<Ptr<i8>>, _>(__args2, __args2_2));
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32String>(*__child);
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
                PairStringValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<string, i32>, Ptr<TreeNodeI32String>>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_string_value_type_i32_str(
        &self,
        __args: Ptr<pair<Ptr<i8>, i32>>,
    ) -> unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>> {
        let na = self.__node_alloc_mut::<allocator<TreeNodeI32String>>();
        let mut h =
            <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::with_ptr_move(
                allocator_traits::<allocator<TreeNodeI32String>>::allocate(na, 1),
                __tree_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_string(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
