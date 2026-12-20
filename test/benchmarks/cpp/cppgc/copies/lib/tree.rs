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

use crate::lib::map::{LazySynthThreeWayComparatorCounterString, LazySynthThreeWayComparatorI8CharTraitsCounter};
use crate::lib::memory::{__static_fancy_pointer_cast, allocator, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tree::{TreeCounter, TreeNodeCounter, __tree_iterator, __tree_node_base, __tree_node_destructor};
use crate::lib::tuple::{tuple_0, tuple_1_2};
use crate::lib::utility::{PairStringValueTypeCounter, pair, piecewise_construct_t};
use crate::opaque::__value_type;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::utility::__try_key_extraction;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;

impl TreeCounter {
    #[inline]
    pub unsafe fn __emplace_unique_string_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeCounter {
        __try_key_extraction(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeCounter {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsCounter, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounter>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut string>, unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>, *mut string>(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCounter, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCounter,
                            __tree_node_destructor<allocator<TreeNodeCounter>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairStringValueTypeCounter::with_u1(
                    __tree_iterator::<__value_type<string, Counter>, *mut TreeNodeCounter>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeCounter {
                rt::scoped!(unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut string>, unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>, *mut string>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, Counter>, LazySynthThreeWayComparatorCounterString, ()>(
                        this,
                        TreeNodeCounter::__get_value(<unique_ptr_2<
                            TreeNodeCounter,
                            __tree_node_destructor<allocator<TreeNodeCounter>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounter>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCounter, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCounter,
                            __tree_node_destructor<allocator<TreeNodeCounter>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairStringValueTypeCounter::with_u1(
                    __tree_iterator::<__value_type<string, Counter>, *mut TreeNodeCounter>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}
