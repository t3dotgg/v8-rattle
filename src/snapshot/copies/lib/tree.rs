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
    LazySynthThreeWayComparatorI32String, LazySynthThreeWayComparatorI8CharTraitsI32,
    LazySynthThreeWayComparatorRootIndexPair,
};
use crate::lib::memory::{UniquePtrU32ValueType, __static_fancy_pointer_cast, allocator, allocator_traits, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeDeleterRootIndex, TreeI32String, TreeNodeI32String, TreeRootIndex, __tree_end_node, __tree_iterator,
    __tree_node, __tree_node_base, __tree_node_destructor,
};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::utility::{
    PairStringValueTypeI32, PairU32ConstRootIndex, PairU32ValueTypeRootIndex, pair, piecewise_construct_t,
};
use crate::opaque::{ValueTypeRootIndex, __value_type};
use crate::src::snapshot::copies::lib::memory::__construct_at_string_value_type;
use crate::src::snapshot::copies::lib::utility::{
    __try_key_extraction_piecewise_construct_t, __try_key_extraction_str_pair, __try_key_extraction_str_ref,
};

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
                __tree_node::<ValueTypeRootIndex, PairU32ConstRootIndex>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>>::deallocate::<
                __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>,
            >((*this).__na, __p, 1);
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
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>>::destroy_u32(
            *(*this).__alloc,
            __tree_node::<ValueTypeRootIndex, PairU32ConstRootIndex>::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>>::deallocate::<
            __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>,
        >((*this).__alloc, __ptr, 1);
        Self::call_root_index(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>(
                right,
            ),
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
    pub unsafe fn __emplace_unique_u32_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const u32>,
        __args_3: *mut tuple_0,
    ) -> PairU32ValueTypeRootIndex {
        __try_key_extraction_piecewise_construct_t(
            move |__key: *const u32,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const u32>,
                  __args2_3: *mut tuple_0|
                  -> PairU32ValueTypeRootIndex {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<u32>(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrU32ValueType,
                        h = Self::__construct_node_tuple_tuple_4(this, __args2, __args2_2, __args2_3)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>,
                            __tree_node_base,
                        >(UniquePtrU32ValueType::get(&raw const h)),
                    );
                    r = UniquePtrU32ValueType::release(&raw mut h);
                    inserted = true;
                }
                PairU32ValueTypeRootIndex::with_u1(__tree_iterator::<ValueTypeRootIndex, *mut __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>::with_p(r), inserted)
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const u32>,
                  __args2_3: *mut tuple_0|
                  -> PairU32ValueTypeRootIndex {
                rt::scoped!(
                    UniquePtrU32ValueType,
                    h = Self::__construct_node_tuple_tuple_4(this, __args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<PairU32ConstRootIndex, LazySynthThreeWayComparatorRootIndexPair, ()>(
                        this,
                        __tree_node::<ValueTypeRootIndex, PairU32ConstRootIndex>::__get_value(
                            UniquePtrU32ValueType::arrow(&raw const h),
                        ),
                    );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>,
                            __tree_node_base,
                        >(UniquePtrU32ValueType::get(&raw const h)),
                    );
                    r = UniquePtrU32ValueType::release(&raw mut h);
                    inserted = true;
                }
                PairU32ValueTypeRootIndex::with_u1(__tree_iterator::<ValueTypeRootIndex, *mut __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>::with_p(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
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
    pub unsafe fn __emplace_unique_i32_i8(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut i32,
    ) -> PairStringValueTypeI32 {
        __try_key_extraction_str_ref(
            move |__key: *const string, __args2: *mut *const i8, __args2_2: *mut i32| -> PairStringValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsI32, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32String>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, h = Self::__construct_node_move::<*const i8, *mut *const i8>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32String, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32String,
                            __tree_node_destructor<allocator<TreeNodeI32String>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<string, i32>, *mut TreeNodeI32String>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut *const i8, __args2_2: *mut i32| -> PairStringValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, h = Self::__construct_node_move::<*const i8, *mut *const i8>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, i32>, LazySynthThreeWayComparatorI32String, ()>(
                        this,
                        TreeNodeI32String::__get_value(<unique_ptr_2<
                            TreeNodeI32String,
                            __tree_node_destructor<allocator<TreeNodeI32String>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32String>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32String, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32String,
                            __tree_node_destructor<allocator<TreeNodeI32String>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<string, i32>, *mut TreeNodeI32String>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_value_type_i32_str(
        this: *mut Self,
        __args: *mut pair<*const i8, i32>,
    ) -> PairStringValueTypeI32 {
        __try_key_extraction_str_pair(
            move |__key: *const string, __args2: *mut pair<*const i8, i32>| -> PairStringValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsI32, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32String>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, h = Self::__construct_node_string_value_type_i32_str(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32String, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32String,
                            __tree_node_destructor<allocator<TreeNodeI32String>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<string, i32>, *mut TreeNodeI32String>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut pair<*const i8, i32>| -> PairStringValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, h = Self::__construct_node_string_value_type_i32_str(this, __args2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, i32>, LazySynthThreeWayComparatorI32String, ()>(
                        this,
                        TreeNodeI32String::__get_value(<unique_ptr_2<
                            TreeNodeI32String,
                            __tree_node_destructor<allocator<TreeNodeI32String>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32String>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32String, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32String,
                            __tree_node_destructor<allocator<TreeNodeI32String>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<string, i32>, *mut TreeNodeI32String>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_string_value_type_i32_str(
        this: *mut Self,
        __args: *mut pair<*const i8, i32>,
    ) -> unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeI32String>>(this);
        let mut h =
            <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::with_p_move(
                allocator_traits::<allocator<TreeNodeI32String>>::allocate::<TreeNodeI32String>(na, 1),
                __tree_node_destructor::<allocator<TreeNodeI32String>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_value_type(
            <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::deref(
                &raw const h,
            ),
            *na,
            __args,
        );
        (*<unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
