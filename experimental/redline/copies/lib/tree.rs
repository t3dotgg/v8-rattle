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

use crate::experimental::redline::copies::lib::memory::{__construct_at_string_tree_node, __construct_at_string_value_type};
use crate::experimental::redline::copies::lib::utility::{
    __try_key_extraction_closure_string, __try_key_extraction_closure_u32,
    __try_key_extraction_selector_registry_entry, __try_key_extraction_selector_registry_entry_2,
    __try_key_extraction_selector_registry_entry_3, __try_key_extraction_string_move,
    __try_key_extraction_string_tuple, __try_key_extraction_string_tuple_2, __try_key_extraction_string_view,
    __try_key_extraction_usize_move, __try_key_extraction_usize_tuple,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::SelectorRegistryEntry;
use crate::experimental::redline::engine::fuzzer::SignatureInfo;
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::functional::LessVoid;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{
    LazySynthThreeWayComparatorHit, LazySynthThreeWayComparatorI32StringView,
    LazySynthThreeWayComparatorI8CharTraitsHit, LazySynthThreeWayComparatorI8CharTraitsSelectorRegistryEntry,
    LazySynthThreeWayComparatorI8CharTraitsSelectorRegistryEntry_2,
    LazySynthThreeWayComparatorI8CharTraitsSelectorRegistryEntry_3,
    LazySynthThreeWayComparatorI8CharTraitsStringBasicString, LazySynthThreeWayComparatorI8CharTraitsStringMapUsize,
    LazySynthThreeWayComparatorSelectorRegistryEntry, LazySynthThreeWayComparatorSelectorRegistryEntry_2,
    LazySynthThreeWayComparatorSelectorRegistryEntry_3, LazySynthThreeWayComparatorSignatureInfoPair,
    LazySynthThreeWayComparatorStringConst, LazySynthThreeWayComparatorStringMap,
    LazySynthThreeWayComparatorUsizeVectorPair, MapUsizeString, MapValueCompareI8CharTraitsStringConst,
};
use crate::lib::memory::{
    UniquePtrStringTreeNode, UniquePtrStringValueTypeHit, UniquePtrStringValueTypeString,
    UniquePtrU32TreeNodeAllocator, UniquePtrUsizeValueTypeUsize, __static_fancy_pointer_cast,
    __static_fancy_pointer_cast_2, allocator, allocator_traits, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    TreeDeleterHit, TreeDeleterStringMapUsize, TreeHit, TreeI32StringView, TreeIteratorSelectorRegistryEntry,
    TreeIteratorSelectorRegistryEntry_2, TreeIteratorSelectorRegistryEntry_3, TreeNodeI32StringView,
    TreeNodeSelectorRegistryEntry, TreeNodeSelectorRegistryEntry_2, TreeNodeSelectorRegistryEntry_3,
    TreeNodeSignatureInfo, TreeNodeStringConst, TreeNodeStringMapUsize, TreeSelectorRegistryEntry,
    TreeSelectorRegistryEntry_2, TreeSelectorRegistryEntry_3, TreeSignatureInfo, TreeStringConst, TreeStringMapUsize,
    TreeU32U32Allocator, TreeUsizeVector, __tree, __tree_end_node, __tree_iterator, __tree_max, __tree_node,
    __tree_node_2, __tree_node_base, __tree_node_destructor,
};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{
    PairStringBasicStringHit, PairStringTreeIterator, PairStringValueTypeHit, PairStringValueTypeStringBasicString,
    PairStringValueTypeStringMapUsize, PairStringViewValueType, PairUsizeConstUsize, PairUsizeValueTypeSignatureInfo,
    PairUsizeValueTypeUsizeVector, pair, piecewise_construct_t,
};
use crate::opaque::{ValueTypeHit, ValueTypeUsize, __value_type};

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
        allocator_traits::<allocator<Self>>::construct_allocator_string::<MapUsizeString>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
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
        allocator_traits::<allocator<Self>>::construct_ref_tuple_4::<allocator<Self>, string_view>(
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
        allocator_traits::<allocator<__tree_node<string, string>>>::construct_string_allocator_ref(
            __na,
            Self::__get_value(this),
            __args,
        );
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
            allocator_traits::<allocator<TreeNodeStringMapUsize>>::deallocate::<TreeNodeStringMapUsize>(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node<ValueTypeHit, PairStringBasicStringHit>>> {
    #[inline]
    pub unsafe fn call_hit(this: *mut Self, __p: *mut __tree_node<ValueTypeHit, PairStringBasicStringHit>) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<ValueTypeHit, PairStringBasicStringHit>>>::destroy_string_value_type(*(*this).__na, __tree_node::<ValueTypeHit, PairStringBasicStringHit>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node<ValueTypeHit, PairStringBasicStringHit>>>::deallocate::<
                __tree_node<ValueTypeHit, PairStringBasicStringHit>,
            >((*this).__na, __p, 1);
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
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringMapUsize>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<TreeNodeStringMapUsize>>::destroy_string_value_type(
            *(*this).__alloc,
            TreeNodeStringMapUsize::__get_value(__ptr),
        );
        allocator_traits::<allocator<TreeNodeStringMapUsize>>::deallocate::<TreeNodeStringMapUsize>(
            (*this).__alloc,
            __ptr,
            1,
        );
        Self::call_string(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringMapUsize>(right));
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
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeHit, PairStringBasicStringHit>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<ValueTypeHit, PairStringBasicStringHit>>>::destroy_string_value_type(
            *(*this).__alloc,
            __tree_node::<ValueTypeHit, PairStringBasicStringHit>::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node<ValueTypeHit, PairStringBasicStringHit>>>::deallocate::<
            __tree_node<ValueTypeHit, PairStringBasicStringHit>,
        >((*this).__alloc, __ptr, 1);
        Self::call_hit(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeHit, PairStringBasicStringHit>>(right),
        );
    }
}

impl TreeStringMapUsize {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        Self::destroy_with_nd_string(this, Self::__root::<TreeNodeStringMapUsize>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_tuple_string_map(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeStringMapUsize {
        __try_key_extraction_string_tuple(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeStringMapUsize {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsStringMapUsize, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringMapUsize>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>>, h = Self::__construct_node_string_tuple(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeStringMapUsize, __tree_node_base>(<unique_ptr_2<
                            TreeNodeStringMapUsize,
                            __tree_node_destructor<allocator<TreeNodeStringMapUsize>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeStringMapUsize::with_u1(
                    __tree_iterator::<__value_type<string, MapUsizeString>, *mut TreeNodeStringMapUsize>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeStringMapUsize {
                rt::scoped!(unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>>, h = Self::__construct_node_string_tuple(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, MapUsizeString>, LazySynthThreeWayComparatorStringMap, ()>(
                        this,
                        TreeNodeStringMapUsize::__get_value(<unique_ptr_2<
                            TreeNodeStringMapUsize,
                            __tree_node_destructor<allocator<TreeNodeStringMapUsize>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringMapUsize>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeStringMapUsize, __tree_node_base>(<unique_ptr_2<
                            TreeNodeStringMapUsize,
                            __tree_node_destructor<allocator<TreeNodeStringMapUsize>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeStringMapUsize::with_u1(
                    __tree_iterator::<__value_type<string, MapUsizeString>, *mut TreeNodeStringMapUsize>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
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
        let mut h = <unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>>>::with_p_move(allocator_traits::<allocator<TreeNodeStringMapUsize>>::allocate::<TreeNodeStringMapUsize>(na, 1), __tree_node_destructor::<allocator<TreeNodeStringMapUsize>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_string_value_type(
            <unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>>>::deref(
                &raw const h,
            ),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>>>::get_deleter(&raw mut h)).__value_constructed = true;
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
    pub unsafe fn __emplace_unique_string_tuple_hit(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeHit {
        __try_key_extraction_string_tuple_2(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeHit {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsHit, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeHit, PairStringBasicStringHit>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrStringValueTypeHit,
                        h = Self::__construct_node_tuple_tuple_2::<
                            tuple_1<*const string>,
                            UniquePtrStringValueTypeHit,
                            (),
                        >(this, __args2, __args2_2, __args2_3)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeHit, PairStringBasicStringHit>,
                            __tree_node_base,
                        >(UniquePtrStringValueTypeHit::get(&raw const h)),
                    );
                    r = UniquePtrStringValueTypeHit::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeHit::with_u1(
                    __tree_iterator::<ValueTypeHit, *mut __tree_node<ValueTypeHit, PairStringBasicStringHit>>::with_p(
                        r,
                    ),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeHit {
                rt::scoped!(
                    UniquePtrStringValueTypeHit,
                    h = Self::__construct_node_tuple_tuple_2::<tuple_1<*const string>, UniquePtrStringValueTypeHit, ()>(
                        this, __args2, __args2_2, __args2_3
                    )
                );
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<PairStringBasicStringHit, LazySynthThreeWayComparatorHit, ()>(
                        this,
                        __tree_node::<ValueTypeHit, PairStringBasicStringHit>::__get_value(
                            UniquePtrStringValueTypeHit::arrow(&raw const h),
                        ),
                    );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeHit, PairStringBasicStringHit>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeHit, PairStringBasicStringHit>,
                            __tree_node_base,
                        >(UniquePtrStringValueTypeHit::get(&raw const h)),
                    );
                    r = UniquePtrStringValueTypeHit::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeHit::with_u1(
                    __tree_iterator::<ValueTypeHit, *mut __tree_node<ValueTypeHit, PairStringBasicStringHit>>::with_p(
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

impl TreeSelectorRegistryEntry {
    #[inline]
    pub unsafe fn __emplace_unique_selector_registry_entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistryEntry<Program>,
    ) -> pair<TreeIteratorSelectorRegistryEntry, bool> {
        __try_key_extraction_selector_registry_entry(
            move |__key: *const string,
                  __args2: *mut string,
                  __args2_2: *mut SelectorRegistryEntry<Program>|
                  -> pair<TreeIteratorSelectorRegistryEntry, bool> {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsSelectorRegistryEntry, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSelectorRegistryEntry>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeSelectorRegistryEntry, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>>, h = Self::__construct_node_2::<*mut string, *mut SelectorRegistryEntry<Program>, unique_ptr_2<TreeNodeSelectorRegistryEntry, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>>, TreeNodeSelectorRegistryEntry, *mut string, SelectorRegistryEntry<Program>>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeSelectorRegistryEntry, __tree_node_base>(<unique_ptr_2<
                            TreeNodeSelectorRegistryEntry,
                            __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeSelectorRegistryEntry,
                        __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorSelectorRegistryEntry, bool>::with_u1(
                    TreeIteratorSelectorRegistryEntry::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut string,
                  __args2_2: *mut SelectorRegistryEntry<Program>|
                  -> pair<TreeIteratorSelectorRegistryEntry, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeSelectorRegistryEntry, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>>, h = Self::__construct_node_2::<*mut string, *mut SelectorRegistryEntry<Program>, unique_ptr_2<TreeNodeSelectorRegistryEntry, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>>, TreeNodeSelectorRegistryEntry, *mut string, SelectorRegistryEntry<Program>>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<string, SelectorRegistryEntry<Program>>,
                    LazySynthThreeWayComparatorSelectorRegistryEntry,
                    (),
                >(
                    this,
                    TreeNodeSelectorRegistryEntry::__get_value(<unique_ptr_2<
                        TreeNodeSelectorRegistryEntry,
                        __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSelectorRegistryEntry>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeSelectorRegistryEntry, __tree_node_base>(<unique_ptr_2<
                            TreeNodeSelectorRegistryEntry,
                            __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeSelectorRegistryEntry,
                        __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorSelectorRegistryEntry, bool>::with_u1(
                    TreeIteratorSelectorRegistryEntry::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }
}

impl TreeSelectorRegistryEntry_2 {
    #[inline]
    pub unsafe fn __emplace_unique_selector_registry_entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistryEntry<Generator>,
    ) -> pair<TreeIteratorSelectorRegistryEntry_2, bool> {
        __try_key_extraction_selector_registry_entry_2(
            move |__key: *const string,
                  __args2: *mut string,
                  __args2_2: *mut SelectorRegistryEntry<Generator>|
                  -> pair<TreeIteratorSelectorRegistryEntry_2, bool> {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    string,
                    LazySynthThreeWayComparatorI8CharTraitsSelectorRegistryEntry_2,
                    (),
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSelectorRegistryEntry_2>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeSelectorRegistryEntry_2, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_2>>>, h = Self::__construct_node_2::<*mut string, *mut SelectorRegistryEntry<Generator>, unique_ptr_2<TreeNodeSelectorRegistryEntry_2, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_2>>>, TreeNodeSelectorRegistryEntry_2, *mut string, SelectorRegistryEntry<Generator>>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeSelectorRegistryEntry_2, __tree_node_base>(
                            <unique_ptr_2<
                                TreeNodeSelectorRegistryEntry_2,
                                __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_2>>,
                            >>::get(&raw const h),
                        ),
                    );
                    r = <unique_ptr_2<
                        TreeNodeSelectorRegistryEntry_2,
                        __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_2>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorSelectorRegistryEntry_2, bool>::with_u1(
                    TreeIteratorSelectorRegistryEntry_2::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut string,
                  __args2_2: *mut SelectorRegistryEntry<Generator>|
                  -> pair<TreeIteratorSelectorRegistryEntry_2, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeSelectorRegistryEntry_2, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_2>>>, h = Self::__construct_node_2::<*mut string, *mut SelectorRegistryEntry<Generator>, unique_ptr_2<TreeNodeSelectorRegistryEntry_2, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_2>>>, TreeNodeSelectorRegistryEntry_2, *mut string, SelectorRegistryEntry<Generator>>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<string, SelectorRegistryEntry<Generator>>,
                    LazySynthThreeWayComparatorSelectorRegistryEntry_2,
                    (),
                >(
                    this,
                    TreeNodeSelectorRegistryEntry_2::__get_value(<unique_ptr_2<
                        TreeNodeSelectorRegistryEntry_2,
                        __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_2>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSelectorRegistryEntry_2>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeSelectorRegistryEntry_2, __tree_node_base>(
                            <unique_ptr_2<
                                TreeNodeSelectorRegistryEntry_2,
                                __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_2>>,
                            >>::get(&raw const h),
                        ),
                    );
                    r = <unique_ptr_2<
                        TreeNodeSelectorRegistryEntry_2,
                        __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_2>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorSelectorRegistryEntry_2, bool>::with_u1(
                    TreeIteratorSelectorRegistryEntry_2::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }
}

impl TreeSelectorRegistryEntry_3 {
    #[inline]
    pub unsafe fn __emplace_unique_selector_registry_entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistryEntry<Mutator>,
    ) -> pair<TreeIteratorSelectorRegistryEntry_3, bool> {
        __try_key_extraction_selector_registry_entry_3(
            move |__key: *const string,
                  __args2: *mut string,
                  __args2_2: *mut SelectorRegistryEntry<Mutator>|
                  -> pair<TreeIteratorSelectorRegistryEntry_3, bool> {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    string,
                    LazySynthThreeWayComparatorI8CharTraitsSelectorRegistryEntry_3,
                    (),
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSelectorRegistryEntry_3>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeSelectorRegistryEntry_3, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_3>>>, h = Self::__construct_node_2::<*mut string, *mut SelectorRegistryEntry<Mutator>, unique_ptr_2<TreeNodeSelectorRegistryEntry_3, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_3>>>, TreeNodeSelectorRegistryEntry_3, *mut string, SelectorRegistryEntry<Mutator>>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeSelectorRegistryEntry_3, __tree_node_base>(
                            <unique_ptr_2<
                                TreeNodeSelectorRegistryEntry_3,
                                __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_3>>,
                            >>::get(&raw const h),
                        ),
                    );
                    r = <unique_ptr_2<
                        TreeNodeSelectorRegistryEntry_3,
                        __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_3>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorSelectorRegistryEntry_3, bool>::with_u1(
                    TreeIteratorSelectorRegistryEntry_3::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut string,
                  __args2_2: *mut SelectorRegistryEntry<Mutator>|
                  -> pair<TreeIteratorSelectorRegistryEntry_3, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeSelectorRegistryEntry_3, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_3>>>, h = Self::__construct_node_2::<*mut string, *mut SelectorRegistryEntry<Mutator>, unique_ptr_2<TreeNodeSelectorRegistryEntry_3, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_3>>>, TreeNodeSelectorRegistryEntry_3, *mut string, SelectorRegistryEntry<Mutator>>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<string, SelectorRegistryEntry<Mutator>>,
                    LazySynthThreeWayComparatorSelectorRegistryEntry_3,
                    (),
                >(
                    this,
                    TreeNodeSelectorRegistryEntry_3::__get_value(<unique_ptr_2<
                        TreeNodeSelectorRegistryEntry_3,
                        __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_3>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSelectorRegistryEntry_3>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeSelectorRegistryEntry_3, __tree_node_base>(
                            <unique_ptr_2<
                                TreeNodeSelectorRegistryEntry_3,
                                __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_3>>,
                            >>::get(&raw const h),
                        ),
                    );
                    r = <unique_ptr_2<
                        TreeNodeSelectorRegistryEntry_3,
                        __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_3>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorSelectorRegistryEntry_3, bool>::with_u1(
                    TreeIteratorSelectorRegistryEntry_3::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }
}

impl TreeStringConst {
    #[inline]
    pub unsafe fn __emplace_unique_string_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeStringBasicString {
        __try_key_extraction_string_move(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeStringBasicString {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    string,
                    LazySynthThreeWayComparatorI8CharTraitsStringBasicString,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringConst>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrStringValueTypeString,
                        h = Self::__construct_node_tuple_tuple_2::<
                            tuple_1_2<*mut string>,
                            UniquePtrStringValueTypeString,
                            *mut string,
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
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeStringBasicString {
                rt::scoped!(
                    UniquePtrStringValueTypeString,
                    h = Self::__construct_node_tuple_tuple_2::<
                        tuple_1_2<*mut string>,
                        UniquePtrStringValueTypeString,
                        *mut string,
                    >(this, __args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, string>, LazySynthThreeWayComparatorStringConst>(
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

    pub unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: false_type) {
        Self::destroy_with_nd_value_type(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringConst>((*Self::__end_node_mut(this)).__left),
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
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node_mut(this));
            (*__t).__begin_node = Self::__end_node_mut(__t);
            (*Self::__end_node_mut(__t)).__left = std::ptr::null_mut::<__tree_node_base>();
            (*__t).__size = 0;
        }
    }
}

impl TreeI32StringView {
    #[inline]
    pub unsafe fn __emplace_unique_string_view(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1<*const string_view>,
        __args_3: tuple_0,
    ) -> PairStringViewValueType {
        __try_key_extraction_string_view(
            move |__key: *const string_view,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string_view>,
                  __args2_3: tuple_0|
                  -> PairStringViewValueType {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<string_view>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32StringView>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32StringView, __tree_node_destructor<allocator<TreeNodeI32StringView>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const string_view>, TreeNodeI32StringView>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32StringView, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32StringView,
                            __tree_node_destructor<allocator<TreeNodeI32StringView>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32StringView, __tree_node_destructor<allocator<TreeNodeI32StringView>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringViewValueType::with_u1(
                    __tree_iterator::<__value_type<string_view, i32>, *mut TreeNodeI32StringView>::with_p(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<*const string_view>,
                  __args2_3: tuple_0|
                  -> PairStringViewValueType {
                rt::scoped!(unique_ptr_2<TreeNodeI32StringView, __tree_node_destructor<allocator<TreeNodeI32StringView>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const string_view>, TreeNodeI32StringView>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string_view, i32>, LazySynthThreeWayComparatorI32StringView, ()>(
                        this,
                        TreeNodeI32StringView::__get_value(<unique_ptr_2<
                            TreeNodeI32StringView,
                            __tree_node_destructor<allocator<TreeNodeI32StringView>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32StringView>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32StringView, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32StringView,
                            __tree_node_destructor<allocator<TreeNodeI32StringView>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32StringView, __tree_node_destructor<allocator<TreeNodeI32StringView>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringViewValueType::with_u1(
                    __tree_iterator::<__value_type<string_view, i32>, *mut TreeNodeI32StringView>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeSignatureInfo {
    #[inline]
    pub unsafe fn __emplace_unique_usize_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const usize>,
        __args_3: *mut tuple_0,
    ) -> PairUsizeValueTypeSignatureInfo {
        __try_key_extraction_usize_tuple(
            move |__key: *const usize,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const usize>,
                  __args2_3: *mut tuple_0|
                  -> PairUsizeValueTypeSignatureInfo {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<usize>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSignatureInfo>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeSignatureInfo, __tree_node_destructor<allocator<TreeNodeSignatureInfo>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1<*const usize>, unique_ptr_2<TreeNodeSignatureInfo, __tree_node_destructor<allocator<TreeNodeSignatureInfo>>>, ()>(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeSignatureInfo, __tree_node_base>(<unique_ptr_2<
                            TreeNodeSignatureInfo,
                            __tree_node_destructor<allocator<TreeNodeSignatureInfo>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeSignatureInfo, __tree_node_destructor<allocator<TreeNodeSignatureInfo>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairUsizeValueTypeSignatureInfo::with_u1(
                    __tree_iterator::<__value_type<usize, SignatureInfo>, *mut TreeNodeSignatureInfo>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const usize>,
                  __args2_3: *mut tuple_0|
                  -> PairUsizeValueTypeSignatureInfo {
                rt::scoped!(unique_ptr_2<TreeNodeSignatureInfo, __tree_node_destructor<allocator<TreeNodeSignatureInfo>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1<*const usize>, unique_ptr_2<TreeNodeSignatureInfo, __tree_node_destructor<allocator<TreeNodeSignatureInfo>>>, ()>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<usize, SignatureInfo>,
                    LazySynthThreeWayComparatorSignatureInfoPair,
                    (),
                >(
                    this,
                    TreeNodeSignatureInfo::__get_value(<unique_ptr_2<
                        TreeNodeSignatureInfo,
                        __tree_node_destructor<allocator<TreeNodeSignatureInfo>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSignatureInfo>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeSignatureInfo, __tree_node_base>(<unique_ptr_2<
                            TreeNodeSignatureInfo,
                            __tree_node_destructor<allocator<TreeNodeSignatureInfo>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeSignatureInfo, __tree_node_destructor<allocator<TreeNodeSignatureInfo>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairUsizeValueTypeSignatureInfo::with_u1(
                    __tree_iterator::<__value_type<usize, SignatureInfo>, *mut TreeNodeSignatureInfo>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeUsizeVector {
    #[inline]
    pub unsafe fn __emplace_unique_usize_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut usize>,
        __args_3: *mut tuple_0,
    ) -> PairUsizeValueTypeUsizeVector {
        __try_key_extraction_usize_move(
            move |__key: *const usize,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut usize>,
                  __args2_3: *mut tuple_0|
                  -> PairUsizeValueTypeUsizeVector {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<usize>(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeUsize, PairUsizeConstUsize>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrUsizeValueTypeUsize,
                        h = Self::__construct_node_tuple_tuple_2::<
                            tuple_1_2<*mut usize>,
                            UniquePtrUsizeValueTypeUsize,
                            (),
                        >(this, __args2, __args2_2, __args2_3)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<ValueTypeUsize, PairUsizeConstUsize>, __tree_node_base>(
                            UniquePtrUsizeValueTypeUsize::get(&raw const h),
                        ),
                    );
                    r = UniquePtrUsizeValueTypeUsize::release(&raw mut h);
                    inserted = true;
                }
                PairUsizeValueTypeUsizeVector::with_u1(
                    __tree_iterator::<ValueTypeUsize, *mut __tree_node<ValueTypeUsize, PairUsizeConstUsize>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut usize>,
                  __args2_3: *mut tuple_0|
                  -> PairUsizeValueTypeUsizeVector {
                rt::scoped!(
                    UniquePtrUsizeValueTypeUsize,
                    h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut usize>, UniquePtrUsizeValueTypeUsize, ()>(
                        this, __args2, __args2_2, __args2_3
                    )
                );
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<PairUsizeConstUsize, LazySynthThreeWayComparatorUsizeVectorPair, ()>(
                        this,
                        __tree_node::<ValueTypeUsize, PairUsizeConstUsize>::__get_value(
                            UniquePtrUsizeValueTypeUsize::arrow(&raw const h),
                        ),
                    );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeUsize, PairUsizeConstUsize>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<ValueTypeUsize, PairUsizeConstUsize>, __tree_node_base>(
                            UniquePtrUsizeValueTypeUsize::get(&raw const h),
                        ),
                    );
                    r = UniquePtrUsizeValueTypeUsize::release(&raw mut h);
                    inserted = true;
                }
                PairUsizeValueTypeUsizeVector::with_u1(
                    __tree_iterator::<ValueTypeUsize, *mut __tree_node<ValueTypeUsize, PairUsizeConstUsize>>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree<string, LessVoid, allocator<string>> {
    #[inline]
    pub unsafe fn __emplace_unique_string_basic_string_void(
        this: *mut Self,
        __args: *mut string_view,
    ) -> PairStringTreeIterator {
        __try_key_extraction_closure_string(
            move |__key: *const string, __args2: *mut string_view| -> PairStringTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_string(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(UniquePtrStringTreeNode, h = Self::__construct_node_string_basic_string(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                            UniquePtrStringTreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrStringTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairStringTreeIterator::with_u1(
                    __tree_iterator::<string, *mut __tree_node<string, string>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut string_view| -> PairStringTreeIterator {
                rt::scoped!(UniquePtrStringTreeNode, h = Self::__construct_node_string_basic_string(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_string(
                    this,
                    __tree_node::<string, string>::__get_value(UniquePtrStringTreeNode::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                            UniquePtrStringTreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrStringTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairStringTreeIterator::with_u1(
                    __tree_iterator::<string, *mut __tree_node<string, string>>::with_p(r),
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
        let mut h = UniquePtrStringTreeNode::with_p_move(
            allocator_traits::<allocator<__tree_node<string, string>>>::allocate::<__tree_node<string, string>>(na, 1),
            __tree_node_destructor::<allocator<__tree_node<string, string>>>::new(na, false),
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
        if eq_wrap_iter::<u32>(__first, __last) {
            return;
        }
        if Self::__root::<__tree_node_2<u32>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_node_base>(
                    UniquePtrU32TreeNodeAllocator::release(
                        &mut rt::scoped(Self::__construct_node::<__tree_node_2<u32>, *mut u32>(this, *__first.deref()))
                            .0,
                    ),
                ),
            );
            __wrap_iter::<*mut u32>::inc(&raw mut __first);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<u32>>(__tree_max(
            __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_node_base>(Self::__root::<__tree_node_2<u32>>(
                this,
            )),
        ));
        while !eq_wrap_iter::<u32>(__first, __last) {
            __try_key_extraction_closure_u32(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const u32, __val: *mut u32| {
                        if (*Self::value_comp_mut(this)).call(*<__tree_node_2<u32>>::__get_value(*max_node), *__key) {
                            // __key > __max_node
                            rt::scoped!(
                                UniquePtrU32TreeNodeAllocator,
                                nd = Self::__construct_node::<__tree_node_2<u32>, *mut u32>(this, *__val)
                            );
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_node_base>(
                                    UniquePtrU32TreeNodeAllocator::get(&raw const nd),
                                ),
                            );
                            *max_node = UniquePtrU32TreeNodeAllocator::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(
                                    UniquePtrU32TreeNodeAllocator,
                                    nd = Self::__construct_node::<__tree_node_2<u32>, *mut u32>(this, *__val)
                                );
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_node_base>(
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
                            nd = Self::__construct_node::<__tree_node_2<u32>, *mut u32>(this, __val)
                        );
                        if (*Self::value_comp_mut(this)).call(
                            *<__tree_node_2<u32>>::__get_value(*max_node),
                            *<__tree_node_2<u32>>::__get_value(UniquePtrU32TreeNodeAllocator::arrow(&raw const nd)),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_node_base>(
                                    UniquePtrU32TreeNodeAllocator::get(&raw const nd),
                                ),
                            );
                            *max_node = UniquePtrU32TreeNodeAllocator::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut(
                                this,
                                <__tree_node_2<u32>>::__get_value(UniquePtrU32TreeNodeAllocator::arrow(&raw const nd)),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_node_base>(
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
