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
use crate::lib::tree::{TreeCounter, TreeNodeCounter, __tree_iterator, __tree_node_base, __tree_node_destructor};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::utility::{PairStringValueTypeCounter, __try_key_extraction_tuple, pair, piecewise_construct_t};
use crate::opaque::__value_type;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::memory::__construct_at_value_type;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use rt::{Place as _, Ptr, Text as _};

impl TreeNodeCounter {
    #[inline]
    pub unsafe fn construct_string_move(
        &self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<string>>,
        __args_3: tuple_0,
    ) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_allocator(
            __na,
            self.__get_value(),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl TreeCounter {
    #[inline]
    pub unsafe fn __emplace_unique_string_move(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> PairStringValueTypeCounter {
        __try_key_extraction_tuple::<
            _,
            _,
            _,
            Counter,
            TreeNodeCounter,
            Ptr<piecewise_construct_t>,
            Ptr<tuple_1<Ptr<string>>>,
            Ptr<tuple_0>,
        >(
            move |__key: Ptr<string>,
                  __args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<string>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> PairStringValueTypeCounter {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_4::<_, ()>(__key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeCounter>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>, h = self.__construct_node_string_move(__args2, __args2_2, __args2_3));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringValueTypeCounter::with_u1(
                    __tree_iterator::<__value_type<string, Counter>, Ptr<TreeNodeCounter>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<string>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> PairStringValueTypeCounter {
                rt::scoped!(unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>, h = self.__construct_node_string_move(__args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeCounter>(*__child);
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
                PairStringValueTypeCounter::with_u1(
                    __tree_iterator::<__value_type<string, Counter>, Ptr<TreeNodeCounter>>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_string_move(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>> {
        let na = self.__node_alloc_mut::<allocator<TreeNodeCounter>>();
        let mut h = <unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>::with_ptr_move(
            allocator_traits::<allocator<TreeNodeCounter>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_value_type(h.deref(), *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
