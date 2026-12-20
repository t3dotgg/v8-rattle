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

use crate::lib::map::{
    ConstLazySynthThreeWayComparatorCodeEventEntry, LazySynthThreeWayComparatorCcTestString,
    LazySynthThreeWayComparatorCodeEventEntry, LazySynthThreeWayComparatorI8CharTraitsCcTest,
    LazySynthThreeWayComparatorI8CharTraitsSymbolInfo, LazySynthThreeWayComparatorI8CharTraitsUsize,
    LazySynthThreeWayComparatorSymbolInfo, LazySynthThreeWayComparatorUsizeI32,
    LazySynthThreeWayComparatorUsizeI32Pair, LazySynthThreeWayComparatorUsizeString, MapValueCompareCodeEventEntryLess,
};
use crate::lib::memory::{__static_fancy_pointer_cast, allocator, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeCcTest, TreeCodeEventEntry, TreeNodeCcTest, TreeNodeCodeEventEntry, TreeNodeSymbolInfo, TreeNodeUsizeI32,
    TreeNodeUsizeString, TreeSymbolInfo, TreeUsizeI32, TreeUsizeString, __tree_const_iterator, __tree_iterator,
    __tree_node_base, __tree_node_destructor, eq,
};
use crate::lib::utility::{
    PairI32ValueTypeUsize, PairStringValueTypeCcTest, PairStringValueTypeSymbolInfo, PairStringValueTypeUsize,
    PairVoidValueTypeCodeEventEntry, pair,
};
use crate::opaque::__value_type;
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::copies::lib::utility::{
    __try_key_extraction_i32, __try_key_extraction_string, __try_key_extraction_string_basic_string,
    __try_key_extraction_string_pair, __try_key_extraction_void,
};
use crate::test_::cctest::test_disasm_regex_helper::SymbolInfo;
use crate::test_::cctest::test_sampler_api::CodeEventEntry;

impl TreeCodeEventEntry {
    #[inline]
    pub unsafe fn __emplace_unique_void_value_type_code_event_entry(
        this: *mut Self,
        __args: *mut pair<*const rt::c_void, CodeEventEntry>,
    ) -> PairVoidValueTypeCodeEventEntry {
        __try_key_extraction_void(
            move |__key: *const *const rt::c_void,
                  __args2: *mut pair<*const rt::c_void, CodeEventEntry>|
                  -> PairVoidValueTypeCodeEventEntry {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *const rt::c_void,
                    MapValueCompareCodeEventEntryLess,
                    *const rt::c_void,
                    LazySynthThreeWayComparatorCodeEventEntry,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCodeEventEntry>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>>, h = Self::__construct_node_ptr_move(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCodeEventEntry, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCodeEventEntry,
                            __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairVoidValueTypeCodeEventEntry::with_u1(__tree_iterator::<__value_type<*const rt::c_void, CodeEventEntry>, *mut TreeNodeCodeEventEntry>::with_p(r), inserted)
            },
            move |__args2: *mut pair<*const rt::c_void, CodeEventEntry>| -> PairVoidValueTypeCodeEventEntry {
                rt::scoped!(unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>>, h = Self::__construct_node_ptr_move(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    pair<*const rt::c_void, CodeEventEntry>,
                    MapValueCompareCodeEventEntryLess,
                    *const rt::c_void,
                    ConstLazySynthThreeWayComparatorCodeEventEntry,
                >(
                    this,
                    TreeNodeCodeEventEntry::__get_value(<unique_ptr_2<
                        TreeNodeCodeEventEntry,
                        __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCodeEventEntry>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCodeEventEntry, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCodeEventEntry,
                            __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairVoidValueTypeCodeEventEntry::with_u1(__tree_iterator::<__value_type<*const rt::c_void, CodeEventEntry>, *mut TreeNodeCodeEventEntry>::with_p(r), inserted)
            },
            __args,
        )
    }

    pub unsafe fn __erase_unique_void(this: *mut Self, __k: *const *const rt::c_void) -> usize {
        let i = Self::find_mut_2::<
            *const rt::c_void,
            MapValueCompareCodeEventEntryLess,
            LazySynthThreeWayComparatorCodeEventEntry,
        >(this, __k);
        if eq::<__value_type<*const rt::c_void, CodeEventEntry>, TreeNodeCodeEventEntry>(
            i,
            Self::end_mut::<TreeNodeCodeEventEntry>(this),
        ) {
            return 0;
        }
        Self::erase_tree_const_iterator(this, __tree_const_iterator::<__value_type<*const rt::c_void, CodeEventEntry>, *mut TreeNodeCodeEventEntry>::from___tree_iterator(i));
        1
    }
}

impl TreeUsizeI32 {
    #[inline]
    pub unsafe fn __emplace_unique_i32_value_type(
        this: *mut Self,
        __args: *mut pair<i32, usize>,
    ) -> PairI32ValueTypeUsize {
        __try_key_extraction_i32(
            move |__key: *const i32, __args2: *mut pair<i32, usize>| -> PairI32ValueTypeUsize {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<i32, LazySynthThreeWayComparatorUsizeI32>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeUsizeI32>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeUsizeI32, __tree_node_destructor<allocator<TreeNodeUsizeI32>>>, h = Self::__construct_node_pair_move::<pair<i32, usize>>(this, *__args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeUsizeI32, __tree_node_base>(<unique_ptr_2<
                            TreeNodeUsizeI32,
                            __tree_node_destructor<allocator<TreeNodeUsizeI32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeUsizeI32, __tree_node_destructor<allocator<TreeNodeUsizeI32>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeUsize::with_u1(
                    __tree_iterator::<__value_type<i32, usize>, *mut TreeNodeUsizeI32>::with_p(r),
                    inserted,
                )
            },
            move |__args2: pair<i32, usize>| -> PairI32ValueTypeUsize {
                rt::scoped!(unique_ptr_2<TreeNodeUsizeI32, __tree_node_destructor<allocator<TreeNodeUsizeI32>>>, h = Self::__construct_node_pair_move::<pair<i32, usize>>(this, __args2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<pair<i32, usize>, LazySynthThreeWayComparatorUsizeI32Pair>(
                        this,
                        TreeNodeUsizeI32::__get_value(<unique_ptr_2<
                            TreeNodeUsizeI32,
                            __tree_node_destructor<allocator<TreeNodeUsizeI32>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeUsizeI32>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeUsizeI32, __tree_node_base>(<unique_ptr_2<
                            TreeNodeUsizeI32,
                            __tree_node_destructor<allocator<TreeNodeUsizeI32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeUsizeI32, __tree_node_destructor<allocator<TreeNodeUsizeI32>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeUsize::with_u1(
                    __tree_iterator::<__value_type<i32, usize>, *mut TreeNodeUsizeI32>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

impl TreeCcTest {
    #[inline]
    pub unsafe fn __emplace_unique_cc_test(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut *mut CcTest,
    ) -> PairStringValueTypeCcTest {
        __try_key_extraction_string_basic_string(
            move |__key: *const string,
                  __args2: *mut string,
                  __args2_2: *mut *mut CcTest|
                  -> PairStringValueTypeCcTest {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsCcTest, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCcTest>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeCcTest, __tree_node_destructor<allocator<TreeNodeCcTest>>>, h = Self::__construct_node_2::<*mut string, *mut *mut CcTest, unique_ptr_2<TreeNodeCcTest, __tree_node_destructor<allocator<TreeNodeCcTest>>>, TreeNodeCcTest, string, *mut CcTest>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCcTest, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCcTest,
                            __tree_node_destructor<allocator<TreeNodeCcTest>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeCcTest, __tree_node_destructor<allocator<TreeNodeCcTest>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairStringValueTypeCcTest::with_u1(
                    __tree_iterator::<__value_type<string, *mut CcTest>, *mut TreeNodeCcTest>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut string, __args2_2: *mut *mut CcTest| -> PairStringValueTypeCcTest {
                rt::scoped!(unique_ptr_2<TreeNodeCcTest, __tree_node_destructor<allocator<TreeNodeCcTest>>>, h = Self::__construct_node_2::<*mut string, *mut *mut CcTest, unique_ptr_2<TreeNodeCcTest, __tree_node_destructor<allocator<TreeNodeCcTest>>>, TreeNodeCcTest, string, *mut CcTest>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, *mut CcTest>, LazySynthThreeWayComparatorCcTestString, ()>(
                        this,
                        TreeNodeCcTest::__get_value(<unique_ptr_2<
                            TreeNodeCcTest,
                            __tree_node_destructor<allocator<TreeNodeCcTest>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCcTest>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCcTest, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCcTest,
                            __tree_node_destructor<allocator<TreeNodeCcTest>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeCcTest, __tree_node_destructor<allocator<TreeNodeCcTest>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairStringValueTypeCcTest::with_u1(
                    __tree_iterator::<__value_type<string, *mut CcTest>, *mut TreeNodeCcTest>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }
}

impl TreeUsizeString {
    #[inline]
    pub unsafe fn __emplace_unique_string_value_type_usize(
        this: *mut Self,
        __args: *mut pair<string, usize>,
    ) -> PairStringValueTypeUsize {
        __try_key_extraction_string_pair(
            move |__key: *const string, __args2: *mut pair<string, usize>| -> PairStringValueTypeUsize {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsUsize, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeUsizeString>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeUsizeString, __tree_node_destructor<allocator<TreeNodeUsizeString>>>, h = Self::__construct_node_string_pair_move_3(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeUsizeString, __tree_node_base>(<unique_ptr_2<
                            TreeNodeUsizeString,
                            __tree_node_destructor<allocator<TreeNodeUsizeString>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeUsizeString, __tree_node_destructor<allocator<TreeNodeUsizeString>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeUsize::with_u1(
                    __tree_iterator::<__value_type<string, usize>, *mut TreeNodeUsizeString>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut pair<string, usize>| -> PairStringValueTypeUsize {
                rt::scoped!(unique_ptr_2<TreeNodeUsizeString, __tree_node_destructor<allocator<TreeNodeUsizeString>>>, h = Self::__construct_node_string_pair_move_3(this, __args2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, usize>, LazySynthThreeWayComparatorUsizeString, ()>(
                        this,
                        TreeNodeUsizeString::__get_value(<unique_ptr_2<
                            TreeNodeUsizeString,
                            __tree_node_destructor<allocator<TreeNodeUsizeString>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeUsizeString>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeUsizeString, __tree_node_base>(<unique_ptr_2<
                            TreeNodeUsizeString,
                            __tree_node_destructor<allocator<TreeNodeUsizeString>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeUsizeString, __tree_node_destructor<allocator<TreeNodeUsizeString>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeUsize::with_u1(
                    __tree_iterator::<__value_type<string, usize>, *mut TreeNodeUsizeString>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

impl TreeSymbolInfo {
    #[inline]
    pub unsafe fn __emplace_unique_symbol_info(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut SymbolInfo,
    ) -> PairStringValueTypeSymbolInfo {
        __try_key_extraction_string(
            move |__key: *const string,
                  __args2: *const string,
                  __args2_2: *mut SymbolInfo|
                  -> PairStringValueTypeSymbolInfo {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsSymbolInfo, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSymbolInfo>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>>, h = Self::__construct_node_2::<*const string, *mut SymbolInfo, unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>>, TreeNodeSymbolInfo, *const string, SymbolInfo>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeSymbolInfo, __tree_node_base>(<unique_ptr_2<
                            TreeNodeSymbolInfo,
                            __tree_node_destructor<allocator<TreeNodeSymbolInfo>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeSymbolInfo::with_u1(
                    __tree_iterator::<__value_type<string, SymbolInfo>, *mut TreeNodeSymbolInfo>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const string, __args2_2: *mut SymbolInfo| -> PairStringValueTypeSymbolInfo {
                rt::scoped!(unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>>, h = Self::__construct_node_2::<*const string, *mut SymbolInfo, unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>>, TreeNodeSymbolInfo, *const string, SymbolInfo>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, SymbolInfo>, LazySynthThreeWayComparatorSymbolInfo, ()>(
                        this,
                        TreeNodeSymbolInfo::__get_value(<unique_ptr_2<
                            TreeNodeSymbolInfo,
                            __tree_node_destructor<allocator<TreeNodeSymbolInfo>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSymbolInfo>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeSymbolInfo, __tree_node_base>(<unique_ptr_2<
                            TreeNodeSymbolInfo,
                            __tree_node_destructor<allocator<TreeNodeSymbolInfo>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeSymbolInfo::with_u1(
                    __tree_iterator::<__value_type<string, SymbolInfo>, *mut TreeNodeSymbolInfo>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }
}
