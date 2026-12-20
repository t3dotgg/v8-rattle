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

use crate::include::v8_persistent_handle::Global;
use crate::include::v8_template::ObjectTemplate;
use crate::lib::map::{
    LazySynthThreeWayComparatorCounterStat, LazySynthThreeWayComparatorCounterString,
    LazySynthThreeWayComparatorI8CharTraitsCounter, LazySynthThreeWayComparatorI8CharTraitsCounterStat,
    LazySynthThreeWayComparatorI8CharTraitsStringBasicString, LazySynthThreeWayComparatorObjectTemplate,
    LazySynthThreeWayComparatorObjectTemplatePair, LazySynthThreeWayComparatorPerFamilyRunReportsPair,
    LazySynthThreeWayComparatorStringConst, MapValueCompareI8CharTraitsCounterString,
    MapValueCompareObjectTemplateVoid,
};
use crate::lib::memory::{
    UniquePtrStringValueTypeString, __static_fancy_pointer_cast, __static_fancy_pointer_cast_2, allocator, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeCounter, TreeCounterStat, TreeDeleterCounter, TreeIteratorObjectTemplate, TreeNodeCounter, TreeNodeCounterStat,
    TreeNodeObjectTemplate, TreeNodePerFamilyRunReports, TreeNodeStringConst, TreeObjectTemplate,
    TreePerFamilyRunReports, TreeStringBasicStringString, __tree_end_node, __tree_iterator, __tree_min,
    __tree_node_base, __tree_node_destructor,
};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{
    PairI32ValueTypePerFamilyRunReports, PairStringValueTypeCounter, PairStringValueTypeCounterStat,
    PairStringValueTypeStringBasicString, pair, piecewise_construct_t,
};
use crate::opaque::__value_type;
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::test_::benchmarks::cpp::copies::lib::utility::{
    __try_key_extraction_counter_stat, __try_key_extraction_i32, __try_key_extraction_object_template,
    __try_key_extraction_string, __try_key_extraction_string_basic_string, __try_key_extraction_string_tuple,
    __try_key_extraction_string_tuple_2,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::PerFamilyRunReports;
use crate::third_party::google_benchmark_chrome::src::src::statistics::CounterStat;

impl TreeObjectTemplate {
    #[inline]
    pub unsafe fn __emplace_unique_object_template(
        this: *mut Self,
        __args: *mut *mut WrapperTypeInfo,
        __args_2: *mut Global<ObjectTemplate>,
    ) -> pair<TreeIteratorObjectTemplate, bool> {
        __try_key_extraction_object_template(
            move |__key: *const *mut WrapperTypeInfo,
                  __args2: *mut *mut WrapperTypeInfo,
                  __args2_2: *mut Global<ObjectTemplate>|
                  -> pair<TreeIteratorObjectTemplate, bool> {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *mut WrapperTypeInfo,
                    MapValueCompareObjectTemplateVoid,
                    *mut WrapperTypeInfo,
                    LazySynthThreeWayComparatorObjectTemplate,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeObjectTemplate>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeObjectTemplate, __tree_node_destructor<allocator<TreeNodeObjectTemplate>>>, h = Self::__construct_node_move::<*mut WrapperTypeInfo, *mut WrapperTypeInfo>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeObjectTemplate, __tree_node_base>(<unique_ptr_2<
                            TreeNodeObjectTemplate,
                            __tree_node_destructor<allocator<TreeNodeObjectTemplate>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeObjectTemplate, __tree_node_destructor<allocator<TreeNodeObjectTemplate>>>>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorObjectTemplate, bool>::with_u1(TreeIteratorObjectTemplate::with_p(r), inserted)
            },
            move |__args2: *mut *mut WrapperTypeInfo,
                  __args2_2: *mut Global<ObjectTemplate>|
                  -> pair<TreeIteratorObjectTemplate, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeObjectTemplate, __tree_node_destructor<allocator<TreeNodeObjectTemplate>>>, h = Self::__construct_node_move::<*mut WrapperTypeInfo, *mut WrapperTypeInfo>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    pair<*mut WrapperTypeInfo, Global<ObjectTemplate>>,
                    MapValueCompareObjectTemplateVoid,
                    *mut WrapperTypeInfo,
                    LazySynthThreeWayComparatorObjectTemplatePair,
                >(
                    this,
                    TreeNodeObjectTemplate::__get_value(<unique_ptr_2<
                        TreeNodeObjectTemplate,
                        __tree_node_destructor<allocator<TreeNodeObjectTemplate>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeObjectTemplate>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeObjectTemplate, __tree_node_base>(<unique_ptr_2<
                            TreeNodeObjectTemplate,
                            __tree_node_destructor<allocator<TreeNodeObjectTemplate>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeObjectTemplate, __tree_node_destructor<allocator<TreeNodeObjectTemplate>>>>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorObjectTemplate, bool>::with_u1(TreeIteratorObjectTemplate::with_p(r), inserted)
            },
            __args,
            __args_2,
        )
    }
}

impl TreePerFamilyRunReports {
    #[inline]
    pub unsafe fn __emplace_unique_i32_move_per_family_run_reports(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut i32>,
        __args_3: *mut tuple_0,
    ) -> PairI32ValueTypePerFamilyRunReports {
        __try_key_extraction_i32(
            move |__key: *const i32,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut i32>,
                  __args2_3: *mut tuple_0|
                  -> PairI32ValueTypePerFamilyRunReports {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<i32>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodePerFamilyRunReports>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodePerFamilyRunReports, __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut i32>, unique_ptr_2<TreeNodePerFamilyRunReports, __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>>, ()>(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodePerFamilyRunReports, __tree_node_base>(<unique_ptr_2<
                            TreeNodePerFamilyRunReports,
                            __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodePerFamilyRunReports,
                        __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypePerFamilyRunReports::with_u1(
                    __tree_iterator::<__value_type<i32, PerFamilyRunReports>, *mut TreeNodePerFamilyRunReports>::with_p(
                        r,
                    ),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut i32>,
                  __args2_3: *mut tuple_0|
                  -> PairI32ValueTypePerFamilyRunReports {
                rt::scoped!(unique_ptr_2<TreeNodePerFamilyRunReports, __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut i32>, unique_ptr_2<TreeNodePerFamilyRunReports, __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>>, ()>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<i32, PerFamilyRunReports>,
                    LazySynthThreeWayComparatorPerFamilyRunReportsPair,
                    (),
                >(
                    this,
                    TreeNodePerFamilyRunReports::__get_value(<unique_ptr_2<
                        TreeNodePerFamilyRunReports,
                        __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodePerFamilyRunReports>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodePerFamilyRunReports, __tree_node_base>(<unique_ptr_2<
                            TreeNodePerFamilyRunReports,
                            __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodePerFamilyRunReports,
                        __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypePerFamilyRunReports::with_u1(
                    __tree_iterator::<__value_type<i32, PerFamilyRunReports>, *mut TreeNodePerFamilyRunReports>::with_p(
                        r,
                    ),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeCounterStat {
    #[inline]
    pub unsafe fn __emplace_unique_string_tuple_counter_stat(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeCounterStat {
        __try_key_extraction_string_tuple_2(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeCounterStat {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsCounterStat, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounterStat>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1<*const string>, unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>, ()>(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCounterStat, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCounterStat,
                            __tree_node_destructor<allocator<TreeNodeCounterStat>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeCounterStat::with_u1(
                    __tree_iterator::<__value_type<string, CounterStat>, *mut TreeNodeCounterStat>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeCounterStat {
                rt::scoped!(unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1<*const string>, unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>, ()>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, CounterStat>, LazySynthThreeWayComparatorCounterStat, ()>(
                        this,
                        TreeNodeCounterStat::__get_value(<unique_ptr_2<
                            TreeNodeCounterStat,
                            __tree_node_destructor<allocator<TreeNodeCounterStat>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounterStat>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCounterStat, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCounterStat,
                            __tree_node_destructor<allocator<TreeNodeCounterStat>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeCounterStat::with_u1(
                    __tree_iterator::<__value_type<string, CounterStat>, *mut TreeNodeCounterStat>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_counter_stat(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut CounterStat,
    ) -> PairStringValueTypeCounterStat {
        __try_key_extraction_counter_stat(
            move |__key: *const string,
                  __args2: *const string,
                  __args2_2: *mut CounterStat|
                  -> PairStringValueTypeCounterStat {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsCounterStat, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounterStat>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>, h = Self::__construct_node_2::<*const string, *mut CounterStat, unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>, TreeNodeCounterStat, *const string, CounterStat>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCounterStat, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCounterStat,
                            __tree_node_destructor<allocator<TreeNodeCounterStat>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeCounterStat::with_u1(
                    __tree_iterator::<__value_type<string, CounterStat>, *mut TreeNodeCounterStat>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const string, __args2_2: *mut CounterStat| -> PairStringValueTypeCounterStat {
                rt::scoped!(unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>, h = Self::__construct_node_2::<*const string, *mut CounterStat, unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>, TreeNodeCounterStat, *const string, CounterStat>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, CounterStat>, LazySynthThreeWayComparatorCounterStat, ()>(
                        this,
                        TreeNodeCounterStat::__get_value(<unique_ptr_2<
                            TreeNodeCounterStat,
                            __tree_node_destructor<allocator<TreeNodeCounterStat>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounterStat>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCounterStat, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCounterStat,
                            __tree_node_destructor<allocator<TreeNodeCounterStat>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeCounterStat::with_u1(
                    __tree_iterator::<__value_type<string, CounterStat>, *mut TreeNodeCounterStat>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }
}

impl TreeCounter {
    #[inline]
    pub unsafe fn __emplace_unique_string_tuple_counter(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeCounter {
        __try_key_extraction_string_tuple(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeCounter {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsCounter, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounter>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1<*const string>, unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>, *const string>(this, __args2, __args2_2, __args2_3));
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
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeCounter {
                rt::scoped!(unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1<*const string>, unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>, *const string>(this, __args2, __args2_2, __args2_3));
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

    #[inline]
    pub unsafe fn __assign_value(__lhs: *mut pair<string, Counter>, __rhs: *const pair<string, Counter>) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        string::assign_str_str_2(&raw mut (*__lhs).first, &raw const (*__rhs).first);
        (*__lhs).second = (*__rhs).second;
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_string_map_value_compare(
        this: *mut Self,
        __src: *mut TreeNodeCounter,
        __construct: impl Fn(
            *const pair<string, Counter>,
        ) -> unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>
        + Copy,
    ) -> *mut TreeNodeCounter {
        if __src.is_null() {
            return std::ptr::null_mut::<TreeNodeCounter>();
        }
        rt::scoped!(unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>, new_node = __construct(TreeNodeCounter::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeCounter, TreeDeleterCounter>, left = <unique_ptr_2<TreeNodeCounter, TreeDeleterCounter>>::with_p_move(Self::__construct_from_tree_string_map_value_compare(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounter>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterCounter::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeCounter>)));
        let right = Self::__construct_from_tree_string_map_value_compare(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounter>(
                (*(__src as *mut __tree_node_base)).__right,
            ),
            __construct,
        );
        let new_node_ptr = <unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>::release(
            &raw mut new_node,
        );
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<TreeNodeCounter, __tree_node_base>(<unique_ptr_2<
                TreeNodeCounter,
                TreeDeleterCounter,
            >>::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right =
            __static_fancy_pointer_cast::<TreeNodeCounter, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<TreeNodeCounter, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<TreeNodeCounter, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree_counter(this: *mut Self, __src: *mut TreeNodeCounter) -> *mut TreeNodeCounter {
        Self::__construct_from_tree_string_map_value_compare(this, __src, move |__val: *const pair<string, Counter>| {
            Self::__construct_node_5::<*const pair<string, Counter>>(this, __val)
        })
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeCounter,
        __src: *mut TreeNodeCounter,
        __assign: impl Fn(*mut pair<string, Counter>, *const pair<string, Counter>) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeCounter) -> *mut TreeNodeCounter + Copy,
    ) -> *mut TreeNodeCounter {
        if __src.is_null() {
            Self::destroy_with_nd_value_type_2(this, __dest);
            return std::ptr::null_mut::<TreeNodeCounter>();
        }
        __assign(TreeNodeCounter::__get_value(__dest), TreeNodeCounter::__get_value(__src));
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<TreeNodeCounter, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounter>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounter>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeCounter =
                __construct_subtree(__static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounter>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<TreeNodeCounter, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<TreeNodeCounter, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<TreeNodeCounter, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounter>(
                        (*(__dest as *mut __tree_node_base)).__right,
                    ),
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounter>(
                        (*(__src as *mut __tree_node_base)).__right,
                    ),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right: *mut TreeNodeCounter =
                __construct_subtree(__static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounter>(
                    (*(__src as *mut __tree_node_base)).__right,
                ));
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<TreeNodeCounter, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<TreeNodeCounter, __tree_end_node>(__dest);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut TreeNodeCounter,
        __src: *mut TreeNodeCounter,
    ) -> *mut TreeNodeCounter {
        Self::__assign_from_tree(
            this,
            __dest,
            __src,
            |__lhs: *mut pair<string, Counter>, __rhs: *const pair<string, Counter>| {
                Self::__assign_value(__lhs, __rhs);
            },
            move |__nd: *mut TreeNodeCounter| Self::__copy_construct_tree_counter(this, __nd),
        )
    }

    pub unsafe fn assign(this: *mut Self, __t: *const Self) -> *mut Self {
        if this as *const Self == __t {
            return this;
        }
        MapValueCompareI8CharTraitsCounterString::assign(Self::value_comp_mut(this), Self::value_comp(__t));
        if (*this).__size != 0 {
            *Self::__root_ptr(this) =
                __static_fancy_pointer_cast::<TreeNodeCounter, __tree_node_base>(Self::__copy_assign_tree(
                    this,
                    Self::__root::<TreeNodeCounter>(this),
                    Self::__root::<TreeNodeCounter>(__t),
                ));
        } else {
            *Self::__root_ptr(this) = __static_fancy_pointer_cast::<TreeNodeCounter, __tree_node_base>(
                Self::__copy_construct_tree_counter(this, Self::__root::<TreeNodeCounter>(__t)),
            );
            if !Self::__root::<TreeNodeCounter>(this).is_null() {
                (*(Self::__root::<TreeNodeCounter>(this) as *mut __tree_node_base)).__parent =
                    Self::__end_node_mut(this);
            }
        }
        (*this).__begin_node = if !(*Self::__end_node_mut(this)).__left.is_null() {
            __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(
                (*Self::__end_node_mut(this)).__left,
            ))
        } else {
            Self::__end_node_mut(this)
        };
        (*this).__size = Self::size(__t);
        this
    }

    pub unsafe fn __move_assign_string_value_type(this: *mut Self, __t: *mut Self, p2: false_type) {
        Self::destroy_with_nd_value_type_2(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCounter>((*Self::__end_node_mut(this)).__left),
        );
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        Self::__move_assign_alloc(this, __t);
        (*this).__size = (*__t).__size;
        MapValueCompareI8CharTraitsCounterString::assign_move(
            &raw mut (*this).__begin_node as *mut MapValueCompareI8CharTraitsCounterString,
            &raw mut (*__t).__begin_node as *mut MapValueCompareI8CharTraitsCounterString,
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node_mut(this));
            (*__t).__begin_node = Self::__end_node_mut(__t);
            (*Self::__end_node_mut(__t)).__left = std::ptr::null_mut::<__tree_node_base>();
            (*__t).__size = 0;
        }
    }
}

impl TreeStringBasicStringString {
    #[inline]
    pub unsafe fn __emplace_unique_string(
        this: *mut Self,
        __args: *const string,
        __args_2: *const string,
    ) -> PairStringValueTypeStringBasicString {
        __try_key_extraction_string(
            move |__key: *const string,
                  __args2: *const string,
                  __args2_2: *const string|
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
                        h = Self::__construct_node_2::<
                            *const string,
                            *const string,
                            UniquePtrStringValueTypeString,
                            TreeNodeStringConst,
                            *const string,
                            *const string,
                        >(this, __args2, __args2_2)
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
            move |__args2: *const string, __args2_2: *const string| -> PairStringValueTypeStringBasicString {
                rt::scoped!(
                    UniquePtrStringValueTypeString,
                    h = Self::__construct_node_2::<
                        *const string,
                        *const string,
                        UniquePtrStringValueTypeString,
                        TreeNodeStringConst,
                        *const string,
                        *const string,
                    >(this, __args2, __args2_2)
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
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_basic_string_string_value_type(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut string,
    ) -> PairStringValueTypeStringBasicString {
        __try_key_extraction_string_basic_string(
            move |__key: *const string,
                  __args2: *mut string,
                  __args2_2: *mut string|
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
                        h = Self::__construct_node_2::<
                            *mut string,
                            *mut string,
                            UniquePtrStringValueTypeString,
                            TreeNodeStringConst,
                            string,
                            string,
                        >(this, __args2, __args2_2)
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
            move |__args2: *mut string, __args2_2: *mut string| -> PairStringValueTypeStringBasicString {
                rt::scoped!(
                    UniquePtrStringValueTypeString,
                    h = Self::__construct_node_2::<
                        *mut string,
                        *mut string,
                        UniquePtrStringValueTypeString,
                        TreeNodeStringConst,
                        string,
                        string,
                    >(this, __args2, __args2_2)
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
        )
    }
}
