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

use crate::lib::map::{LazySynthThreeWayComparatorI8CharTraitsStringBasicString, LazySynthThreeWayComparatorStringConst};
use crate::lib::memory::{UniquePtrStringValueTypeString, __static_fancy_pointer_cast};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeStringConst, TreeStringBasicStringString, __tree_iterator, __tree_node_base};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::utility::{PairStringValueTypeStringBasicString, pair, piecewise_construct_t};
use crate::opaque::__value_type;
use crate::samples::copies::lib::utility::__try_key_extraction;

impl TreeStringBasicStringString {
    #[inline]
    pub unsafe fn __emplace_unique_string_tuple_string_basic_string(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeStringBasicString {
        __try_key_extraction(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeStringBasicString {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsStringBasicString, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringConst>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrStringValueTypeString,
                        h = Self::__construct_node_tuple_tuple_2::<
                            tuple_1<*const string>,
                            UniquePtrStringValueTypeString,
                            *const string,
                        >(this, __args2, __args2_2, __args2_3)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeStringConst, __tree_node_base>(
                            UniquePtrStringValueTypeString::get(&raw const h),
                        ),
                    );
                    r = UniquePtrStringValueTypeString::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeStringBasicString::with_u1(
                    __tree_iterator::<__value_type<string, string>, *mut TreeNodeStringConst>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeStringBasicString {
                rt::scoped!(
                    UniquePtrStringValueTypeString,
                    h = Self::__construct_node_tuple_tuple_2::<
                        tuple_1<*const string>,
                        UniquePtrStringValueTypeString,
                        *const string,
                    >(this, __args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, string>, LazySynthThreeWayComparatorStringConst, ()>(
                        this,
                        TreeNodeStringConst::__get_value(UniquePtrStringValueTypeString::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringConst>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeStringConst, __tree_node_base>(
                            UniquePtrStringValueTypeString::get(&raw const h),
                        ),
                    );
                    r = UniquePtrStringValueTypeString::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeStringBasicString::with_u1(
                    __tree_iterator::<__value_type<string, string>, *mut TreeNodeStringConst>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}
