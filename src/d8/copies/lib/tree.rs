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

use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::ScriptType;
use crate::lib::compare::strong_ordering;
use crate::lib::functional::LessVoid;
use crate::lib::map::{
    LazySynthThreeWayComparatorContextPair, LazySynthThreeWayComparatorFunction,
    LazySynthThreeWayComparatorFunctionPair, LazySynthThreeWayComparatorI8CharTraitsTimeTicks,
    LazySynthThreeWayComparatorMapValueComparePair, LazySynthThreeWayComparatorModuleTypeVoidModule,
    LazySynthThreeWayComparatorModuleTypeVoidObject, LazySynthThreeWayComparatorScriptType,
    LazySynthThreeWayComparatorTimeTicks, LazySynthThreeWayComparatorU32U32Pair, LazySynthThreeWayComparatorU32U32Void,
    MapValueCompareModuleTypeStringModule, MapValueCompareModuleTypeStringObject, MapValueCompareModuleTypeVoidModule,
    MapValueCompareModuleTypeVoidObject, MapValueCompareScriptTypeString, MapValueCompareScriptTypeVoid,
    MapValueCompareWorker, __map_value_compare,
};
use crate::lib::memory::{
    UniquePtrIsolateValueType, UniquePtrStringPairValueTypeCachedData, UniquePtrStringPairValueTypeModule,
    UniquePtrStringPairValueTypeObject, UniquePtrWorkerTreeNode, UniquePtrWorkerValueType, __construct_at_ref_3,
    __static_fancy_pointer_cast, allocator, allocator_traits, shared_ptr, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeConstIteratorWorker, TreeDeleterCachedData, TreeDeleterContextPair, TreeDeleterFunction, TreeFunction,
    TreeIteratorWorker, TreeNodeTimeTicks, TreeNodeU32U32, TreeTimeTicks, TreeU32U32Pair, TreeWorker, __tree,
    __tree_const_iterator, __tree_end_node, __tree_iterator, __tree_node, __tree_node_base, __tree_node_destructor, eq,
};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::utility::{
    LazySynthThreeWayComparatorStringVoidModuleType, LazySynthThreeWayComparatorStringVoidScriptType,
    PairIsolateConstFunction, PairIsolateTreeIteratorFunction, PairStringPairConstCachedData,
    PairStringPairConstModule, PairStringPairConstObject, PairStringPairValueTypeCachedData,
    PairStringPairValueTypeModule, PairStringPairValueTypeObject, PairStringValueTypeTimeTicks, PairU32ValueTypeU32,
    PairWorkerConst, PairWorkerValueType, pair, piecewise_construct_t,
};
use crate::opaque::{
    ValueTypeCachedData, ValueTypeContext, ValueTypeFunction, ValueTypeModuleString, ValueTypeObject, __value_type,
};
use crate::src::base::platform::time::TimeTicks;
use crate::src::d8::copies::lib::utility::{
    __try_key_extraction_closure_string, __try_key_extraction_closure_string_2, __try_key_extraction_closure_worker,
    __try_key_extraction_context, __try_key_extraction_isolate, __try_key_extraction_string_pair,
    __try_key_extraction_string_tuple, __try_key_extraction_u32,
};
use crate::src::d8::d8::{ModuleType, Worker};

impl TreeNodeU32U32 {
    #[inline]
    pub unsafe fn construct_u32_move(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut u32>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_ref_tuple::<allocator<Self>, u32>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __tree_node<ValueTypeFunction, PairIsolateConstFunction> {
    #[inline]
    pub unsafe fn construct_isolate(
        this: *mut Self,
        __na: allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const *mut Isolate>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>::construct_isolate(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __tree_node_destructor<allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>>::destroy_string_pair_value_type(*(*this).__na, __tree_node::<ValueTypeCachedData, PairStringPairConstCachedData>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>>::deallocate::<
                __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
            >((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node<ValueTypeContext, PairWorkerConst>) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>::destroy_worker(
                *(*this).__na,
                __tree_node::<ValueTypeContext, PairWorkerConst>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>::deallocate::<
                __tree_node<ValueTypeContext, PairWorkerConst>,
            >((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>::destroy_isolate(
                *(*this).__na,
                __tree_node::<ValueTypeFunction, PairIsolateConstFunction>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>::deallocate::<
                __tree_node<ValueTypeFunction, PairIsolateConstFunction>,
            >((*this).__na, __p, 1);
        }
    }
}

impl TreeDeleterCachedData {
    #[inline]
    pub unsafe fn call_cached_data(
        this: *mut Self,
        __ptr: *mut __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_cached_data(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>>::destroy_string_pair_value_type(*(*this).__alloc, __tree_node::<ValueTypeCachedData, PairStringPairConstCachedData>::__get_value(__ptr));
        allocator_traits::<allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>>::deallocate::<
            __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
        >((*this).__alloc, __ptr, 1);
        Self::call_cached_data(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
            >(right),
        );
    }
}

impl TreeDeleterContextPair {
    #[inline]
    pub unsafe fn call_context(this: *mut Self, __ptr: *mut __tree_node<ValueTypeContext, PairWorkerConst>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_context(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeContext, PairWorkerConst>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>::destroy_worker(
            *(*this).__alloc,
            __tree_node::<ValueTypeContext, PairWorkerConst>::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>::deallocate::<
            __tree_node<ValueTypeContext, PairWorkerConst>,
        >((*this).__alloc, __ptr, 1);
        Self::call_context(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeContext, PairWorkerConst>>(right),
        );
    }
}

impl TreeDeleterFunction {
    #[inline]
    pub unsafe fn call_function(this: *mut Self, __ptr: *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_function(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeFunction, PairIsolateConstFunction>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>::destroy_isolate(
            *(*this).__alloc,
            __tree_node::<ValueTypeFunction, PairIsolateConstFunction>::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>::deallocate::<
            __tree_node<ValueTypeFunction, PairIsolateConstFunction>,
        >((*this).__alloc, __ptr, 1);
        Self::call_function(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeFunction, PairIsolateConstFunction>>(
                right,
            ),
        );
    }
}

impl __tree<ValueTypeCachedData, MapValueCompareScriptTypeString, allocator<PairStringPairConstCachedData>> {
    #[inline]
    pub unsafe fn destroy_cached_data(this: *mut Self) {
        Self::destroy_with_nd_cached_data(
            this,
            Self::__root::<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_pair_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const pair<string, ScriptType>>,
        __args_3: *mut tuple_0,
    ) -> PairStringPairValueTypeCachedData {
        __try_key_extraction_string_pair(
            move |__key: *const pair<string, ScriptType>,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const pair<string, ScriptType>>,
                  __args2_3: *mut tuple_0|
                  -> PairStringPairValueTypeCachedData {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<string, ScriptType>,
                    LazySynthThreeWayComparatorScriptType,
                    strong_ordering,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrStringPairValueTypeCachedData,
                        h = Self::__construct_node_tuple_tuple_2::<
                            tuple_1<*const pair<string, ScriptType>>,
                            UniquePtrStringPairValueTypeCachedData,
                            *const pair<string, ScriptType>,
                        >(this, __args2, __args2_2, __args2_3)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
                            __tree_node_base,
                        >(UniquePtrStringPairValueTypeCachedData::get(&raw const h)),
                    );
                    r = UniquePtrStringPairValueTypeCachedData::release(&raw mut h);
                    inserted = true;
                }
                PairStringPairValueTypeCachedData::with_u1(
                    __tree_iterator::<
                        ValueTypeCachedData,
                        *mut __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const pair<string, ScriptType>>,
                  __args2_3: *mut tuple_0|
                  -> PairStringPairValueTypeCachedData {
                rt::scoped!(
                    UniquePtrStringPairValueTypeCachedData,
                    h = Self::__construct_node_tuple_tuple_2::<
                        tuple_1<*const pair<string, ScriptType>>,
                        UniquePtrStringPairValueTypeCachedData,
                        *const pair<string, ScriptType>,
                    >(this, __args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    PairStringPairConstCachedData,
                    LazySynthThreeWayComparatorMapValueComparePair<
                        MapValueCompareScriptTypeVoid,
                        PairStringPairConstCachedData,
                        LazySynthThreeWayComparatorStringVoidScriptType,
                    >,
                    (),
                >(
                    this,
                    __tree_node::<ValueTypeCachedData, PairStringPairConstCachedData>::__get_value(
                        UniquePtrStringPairValueTypeCachedData::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
                            __tree_node_base,
                        >(UniquePtrStringPairValueTypeCachedData::get(&raw const h)),
                    );
                    r = UniquePtrStringPairValueTypeCachedData::release(&raw mut h);
                    inserted = true;
                }
                PairStringPairValueTypeCachedData::with_u1(
                    __tree_iterator::<
                        ValueTypeCachedData,
                        *mut __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
                    >::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy_with_nd_cached_data(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
    ) {
        TreeDeleterCachedData::call_cached_data(
            &mut TreeDeleterCachedData::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>,
            ),
            __nd,
        );
    }

    pub unsafe fn clear_string(this: *mut Self) {
        Self::destroy_with_nd_cached_data(
            this,
            Self::__root::<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>(this),
        );
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node_mut(this);
        (*Self::__end_node_mut(this)).__left = std::ptr::null_mut::<__tree_node_base>();
    }
}

impl __tree<ValueTypeContext, MapValueCompareWorker, allocator<PairWorkerConst>> {
    #[inline]
    pub unsafe fn destroy_context(this: *mut Self) {
        Self::destroy_with_nd_context(this, Self::__root::<__tree_node<ValueTypeContext, PairWorkerConst>>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_context(
        this: *mut Self,
        __args: *const shared_ptr<Worker>,
        __args_2: *mut pair<Global<Context>, Global<Function>>,
    ) -> PairWorkerValueType {
        __try_key_extraction_context(
            move |__key: *const shared_ptr<Worker>,
                  __args2: *const shared_ptr<Worker>,
                  __args2_2: *mut pair<Global<Context>, Global<Function>>|
                  -> PairWorkerValueType {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_6::<shared_ptr<Worker>>(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeContext, PairWorkerConst>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(UniquePtrWorkerValueType, h = Self::__construct_node_context(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<ValueTypeContext, PairWorkerConst>, __tree_node_base>(
                            UniquePtrWorkerValueType::get(&raw const h),
                        ),
                    );
                    r = UniquePtrWorkerValueType::release(&raw mut h);
                    inserted = true;
                }
                PairWorkerValueType::with_u1(
                    __tree_iterator::<ValueTypeContext, *mut __tree_node<ValueTypeContext, PairWorkerConst>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const shared_ptr<Worker>,
                  __args2_2: *mut pair<Global<Context>, Global<Function>>|
                  -> PairWorkerValueType {
                rt::scoped!(UniquePtrWorkerValueType, h = Self::__construct_node_context(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<PairWorkerConst, LazySynthThreeWayComparatorContextPair, ()>(
                        this,
                        __tree_node::<ValueTypeContext, PairWorkerConst>::__get_value(UniquePtrWorkerValueType::arrow(
                            &raw const h,
                        )),
                    );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeContext, PairWorkerConst>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<ValueTypeContext, PairWorkerConst>, __tree_node_base>(
                            UniquePtrWorkerValueType::get(&raw const h),
                        ),
                    );
                    r = UniquePtrWorkerValueType::release(&raw mut h);
                    inserted = true;
                }
                PairWorkerValueType::with_u1(
                    __tree_iterator::<ValueTypeContext, *mut __tree_node<ValueTypeContext, PairWorkerConst>>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn destroy_with_nd_context(this: *mut Self, __nd: *mut __tree_node<ValueTypeContext, PairWorkerConst>) {
        TreeDeleterContextPair::call_context(
            &mut TreeDeleterContextPair::new(
                &raw mut (*this).__begin_node as *mut allocator<__tree_node<ValueTypeContext, PairWorkerConst>>,
            ),
            __nd,
        );
    }

    pub unsafe fn __construct_node_context(
        this: *mut Self,
        __args: *const shared_ptr<Worker>,
        __args_2: *mut pair<Global<Context>, Global<Function>>,
    ) -> UniquePtrWorkerValueType {
        let na = Self::__node_alloc_mut::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>(this);
        let mut h = UniquePtrWorkerValueType::with_p_move(
            allocator_traits::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>::allocate::<
                __tree_node<ValueTypeContext, PairWorkerConst>,
            >(na, 1),
            __tree_node_destructor::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<
            __tree_node<ValueTypeContext, PairWorkerConst>,
            allocator<__tree_node<ValueTypeContext, PairWorkerConst>>,
            shared_ptr<Worker>,
            *mut pair<Global<Context>, Global<Function>>,
            allocator<__tree_node<ValueTypeContext, PairWorkerConst>>,
            *const shared_ptr<Worker>,
            pair<Global<Context>, Global<Function>>,
        >(UniquePtrWorkerValueType::deref(&raw const h), *na, *__args, __args_2);
        (*UniquePtrWorkerValueType::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase_worker(
        this: *mut Self,
        __p: __tree_const_iterator<ValueTypeContext, *mut __tree_node<ValueTypeContext, PairWorkerConst>>,
    ) -> __tree_iterator<ValueTypeContext, *mut __tree_node<ValueTypeContext, PairWorkerConst>> {
        let np =
            __tree_const_iterator::<ValueTypeContext, *mut __tree_node<ValueTypeContext, PairWorkerConst>>::__get_np(
                &raw const __p,
            );
        let r = Self::__remove_node_pointer::<__tree_node<ValueTypeContext, PairWorkerConst>>(this, np);
        let na = Self::__node_alloc_mut::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>(this);
        allocator_traits::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>::destroy_worker(
            *na,
            __tree_const_iterator::<ValueTypeContext, *mut __tree_node<ValueTypeContext, PairWorkerConst>>::deref::<
                PairWorkerConst,
            >(&raw const __p) as *mut PairWorkerConst,
        );
        allocator_traits::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>::deallocate::<
            __tree_node<ValueTypeContext, PairWorkerConst>,
        >(na, np, 1);
        r
    }

    pub unsafe fn __erase_unique_worker_value_type(this: *mut Self, __k: *const shared_ptr<Worker>) -> usize {
        let i = Self::find_mut_3::<shared_ptr<Worker>>(this, __k);
        if eq::<ValueTypeContext, __tree_node<ValueTypeContext, PairWorkerConst>>(
            i,
            Self::end_mut::<__tree_node<ValueTypeContext, PairWorkerConst>>(this),
        ) {
            return 0;
        }
        Self::erase_worker(this, __tree_const_iterator::<ValueTypeContext, *mut __tree_node<ValueTypeContext, PairWorkerConst>>::from___tree_iterator(i));
        1
    }
}

impl TreeFunction {
    #[inline]
    pub unsafe fn destroy_function(this: *mut Self) {
        Self::destroy_with_nd_function(
            this,
            Self::__root::<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_isolate_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const *mut Isolate>,
        __args_3: *mut tuple_0,
    ) -> PairIsolateTreeIteratorFunction {
        __try_key_extraction_isolate(
            move |__key: *const *mut Isolate,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const *mut Isolate>,
                  __args2_3: *mut tuple_0|
                  -> PairIsolateTreeIteratorFunction {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *mut Isolate,
                    __map_value_compare<*mut Isolate, PairIsolateConstFunction, LessVoid>,
                    *mut Isolate,
                    LazySynthThreeWayComparatorFunction,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeFunction, PairIsolateConstFunction>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrIsolateValueType,
                        h = Self::__construct_node_tuple_tuple_2::<
                            tuple_1<*const *mut Isolate>,
                            UniquePtrIsolateValueType,
                            (),
                        >(this, __args2, __args2_2, __args2_3)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeFunction, PairIsolateConstFunction>,
                            __tree_node_base,
                        >(UniquePtrIsolateValueType::get(&raw const h)),
                    );
                    r = UniquePtrIsolateValueType::release(&raw mut h);
                    inserted = true;
                }
                PairIsolateTreeIteratorFunction::with_u1(__tree_iterator::<ValueTypeFunction, *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>>::with_p(r), inserted)
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const *mut Isolate>,
                  __args2_3: *mut tuple_0|
                  -> PairIsolateTreeIteratorFunction {
                rt::scoped!(
                    UniquePtrIsolateValueType,
                    h = Self::__construct_node_tuple_tuple_2::<
                        tuple_1<*const *mut Isolate>,
                        UniquePtrIsolateValueType,
                        (),
                    >(this, __args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    PairIsolateConstFunction,
                    __map_value_compare<*mut Isolate, PairIsolateConstFunction, LessVoid>,
                    *mut Isolate,
                    LazySynthThreeWayComparatorFunctionPair,
                >(
                    this,
                    __tree_node::<ValueTypeFunction, PairIsolateConstFunction>::__get_value(
                        UniquePtrIsolateValueType::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeFunction, PairIsolateConstFunction>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeFunction, PairIsolateConstFunction>,
                            __tree_node_base,
                        >(UniquePtrIsolateValueType::get(&raw const h)),
                    );
                    r = UniquePtrIsolateValueType::release(&raw mut h);
                    inserted = true;
                }
                PairIsolateTreeIteratorFunction::with_u1(__tree_iterator::<ValueTypeFunction, *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>>::with_p(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy_with_nd_function(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>,
    ) {
        TreeDeleterFunction::call_function(
            &mut TreeDeleterFunction::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>,
            ),
            __nd,
        );
    }

    pub unsafe fn erase_isolate(
        this: *mut Self,
        __p: __tree_const_iterator<ValueTypeFunction, *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>>,
    ) -> __tree_iterator<ValueTypeFunction, *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>> {
        let np = __tree_const_iterator::<
            ValueTypeFunction,
            *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>,
        >::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer::<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>(this, np);
        let na = Self::__node_alloc_mut::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>(this);
        allocator_traits::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>::destroy_isolate(*na, __tree_const_iterator::<ValueTypeFunction, *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>>::deref::<PairIsolateConstFunction>(&raw const __p) as *mut PairIsolateConstFunction);
        allocator_traits::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>::deallocate::<
            __tree_node<ValueTypeFunction, PairIsolateConstFunction>,
        >(na, np, 1);
        r
    }

    pub unsafe fn __erase_unique_isolate(this: *mut Self, __k: *const *mut Isolate) -> usize {
        let i = Self::find_mut_2::<
            *mut Isolate,
            __map_value_compare<*mut Isolate, PairIsolateConstFunction, LessVoid>,
            LazySynthThreeWayComparatorFunction,
        >(this, __k);
        if eq::<ValueTypeFunction, __tree_node<ValueTypeFunction, PairIsolateConstFunction>>(
            i,
            Self::end_mut::<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>(this),
        ) {
            return 0;
        }
        Self::erase_isolate(this, __tree_const_iterator::<ValueTypeFunction, *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>>::from___tree_iterator(i));
        1
    }
}

impl __tree<ValueTypeModuleString, MapValueCompareModuleTypeStringModule, allocator<PairStringPairConstModule>> {
    #[inline]
    pub unsafe fn __emplace_unique_string_pair_value_type(
        this: *mut Self,
        __args: *mut PairStringPairConstModule,
    ) -> PairStringPairValueTypeModule {
        __try_key_extraction_closure_string(
            move |__key: *const pair<string, ModuleType>,
                  __args2: *mut PairStringPairConstModule|
                  -> PairStringPairValueTypeModule {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<string, ModuleType>,
                    LazySynthThreeWayComparatorModuleTypeVoidModule,
                    strong_ordering,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeModuleString, PairStringPairConstModule>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrStringPairValueTypeModule,
                        h = Self::__construct_node_pair_move_2(this, __args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeModuleString, PairStringPairConstModule>,
                            __tree_node_base,
                        >(UniquePtrStringPairValueTypeModule::get(&raw const h)),
                    );
                    r = UniquePtrStringPairValueTypeModule::release(&raw mut h);
                    inserted = true;
                }
                PairStringPairValueTypeModule::with_u1(
                    __tree_iterator::<
                        ValueTypeModuleString,
                        *mut __tree_node<ValueTypeModuleString, PairStringPairConstModule>,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut PairStringPairConstModule| -> PairStringPairValueTypeModule {
                rt::scoped!(UniquePtrStringPairValueTypeModule, h = Self::__construct_node_pair_move_2(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    PairStringPairConstModule,
                    LazySynthThreeWayComparatorMapValueComparePair<
                        MapValueCompareModuleTypeVoidModule,
                        PairStringPairConstModule,
                        LazySynthThreeWayComparatorStringVoidModuleType,
                    >,
                    (),
                >(
                    this,
                    __tree_node::<ValueTypeModuleString, PairStringPairConstModule>::__get_value(
                        UniquePtrStringPairValueTypeModule::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeModuleString, PairStringPairConstModule>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeModuleString, PairStringPairConstModule>,
                            __tree_node_base,
                        >(UniquePtrStringPairValueTypeModule::get(&raw const h)),
                    );
                    r = UniquePtrStringPairValueTypeModule::release(&raw mut h);
                    inserted = true;
                }
                PairStringPairValueTypeModule::with_u1(
                    __tree_iterator::<
                        ValueTypeModuleString,
                        *mut __tree_node<ValueTypeModuleString, PairStringPairConstModule>,
                    >::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }

    pub unsafe fn erase_string(
        this: *mut Self,
        __p: __tree_const_iterator<
            ValueTypeModuleString,
            *mut __tree_node<ValueTypeModuleString, PairStringPairConstModule>,
        >,
    ) -> __tree_iterator<ValueTypeModuleString, *mut __tree_node<ValueTypeModuleString, PairStringPairConstModule>>
    {
        let np = __tree_const_iterator::<
            ValueTypeModuleString,
            *mut __tree_node<ValueTypeModuleString, PairStringPairConstModule>,
        >::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer::<__tree_node<ValueTypeModuleString, PairStringPairConstModule>>(this, np);
        let na =
            Self::__node_alloc_mut::<allocator<__tree_node<ValueTypeModuleString, PairStringPairConstModule>>>(this);
        allocator_traits::<allocator<__tree_node<ValueTypeModuleString, PairStringPairConstModule>>>::destroy_string_pair_pair(*na, __tree_const_iterator::<ValueTypeModuleString, *mut __tree_node<ValueTypeModuleString, PairStringPairConstModule>>::deref::<PairStringPairConstModule>(&raw const __p) as *mut PairStringPairConstModule);
        allocator_traits::<allocator<__tree_node<ValueTypeModuleString, PairStringPairConstModule>>>::deallocate::<
            __tree_node<ValueTypeModuleString, PairStringPairConstModule>,
        >(na, np, 1);
        r
    }
}

impl __tree<ValueTypeObject, MapValueCompareModuleTypeStringObject, allocator<PairStringPairConstObject>> {
    #[inline]
    pub unsafe fn __emplace_unique_string_pair_value_type(
        this: *mut Self,
        __args: *mut PairStringPairConstObject,
    ) -> PairStringPairValueTypeObject {
        __try_key_extraction_closure_string_2(
            move |__key: *const pair<string, ModuleType>,
                  __args2: *mut PairStringPairConstObject|
                  -> PairStringPairValueTypeObject {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<string, ModuleType>,
                    LazySynthThreeWayComparatorModuleTypeVoidObject,
                    strong_ordering,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeObject, PairStringPairConstObject>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrStringPairValueTypeObject,
                        h = Self::__construct_node_pair_move_2(this, __args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeObject, PairStringPairConstObject>,
                            __tree_node_base,
                        >(UniquePtrStringPairValueTypeObject::get(&raw const h)),
                    );
                    r = UniquePtrStringPairValueTypeObject::release(&raw mut h);
                    inserted = true;
                }
                PairStringPairValueTypeObject::with_u1(__tree_iterator::<ValueTypeObject, *mut __tree_node<ValueTypeObject, PairStringPairConstObject>>::with_p(r), inserted)
            },
            move |__args2: *mut PairStringPairConstObject| -> PairStringPairValueTypeObject {
                rt::scoped!(UniquePtrStringPairValueTypeObject, h = Self::__construct_node_pair_move_2(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    PairStringPairConstObject,
                    LazySynthThreeWayComparatorMapValueComparePair<
                        MapValueCompareModuleTypeVoidObject,
                        PairStringPairConstObject,
                        LazySynthThreeWayComparatorStringVoidModuleType,
                    >,
                    (),
                >(
                    this,
                    __tree_node::<ValueTypeObject, PairStringPairConstObject>::__get_value(
                        UniquePtrStringPairValueTypeObject::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeObject, PairStringPairConstObject>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeObject, PairStringPairConstObject>,
                            __tree_node_base,
                        >(UniquePtrStringPairValueTypeObject::get(&raw const h)),
                    );
                    r = UniquePtrStringPairValueTypeObject::release(&raw mut h);
                    inserted = true;
                }
                PairStringPairValueTypeObject::with_u1(__tree_iterator::<ValueTypeObject, *mut __tree_node<ValueTypeObject, PairStringPairConstObject>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl TreeTimeTicks {
    #[inline]
    pub unsafe fn __emplace_unique_string_tuple_time_ticks(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_1_2<*mut TimeTicks>,
    ) -> PairStringValueTypeTimeTicks {
        __try_key_extraction_string_tuple(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_1_2<*mut TimeTicks>|
                  -> PairStringValueTypeTimeTicks {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsTimeTicks, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeTimeTicks>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeTimeTicks, __tree_node_destructor<allocator<TreeNodeTimeTicks>>>, h = Self::__construct_node_tuple_move::<tuple_1<*const string>, *const string>(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeTimeTicks, __tree_node_base>(<unique_ptr_2<
                            TreeNodeTimeTicks,
                            __tree_node_destructor<allocator<TreeNodeTimeTicks>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeTimeTicks, __tree_node_destructor<allocator<TreeNodeTimeTicks>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeTimeTicks::with_u1(
                    __tree_iterator::<__value_type<string, TimeTicks>, *mut TreeNodeTimeTicks>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_1_2<*mut TimeTicks>|
                  -> PairStringValueTypeTimeTicks {
                rt::scoped!(unique_ptr_2<TreeNodeTimeTicks, __tree_node_destructor<allocator<TreeNodeTimeTicks>>>, h = Self::__construct_node_tuple_move::<tuple_1<*const string>, *const string>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, TimeTicks>, LazySynthThreeWayComparatorTimeTicks, ()>(
                        this,
                        TreeNodeTimeTicks::__get_value(<unique_ptr_2<
                            TreeNodeTimeTicks,
                            __tree_node_destructor<allocator<TreeNodeTimeTicks>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeTimeTicks>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeTimeTicks, __tree_node_base>(<unique_ptr_2<
                            TreeNodeTimeTicks,
                            __tree_node_destructor<allocator<TreeNodeTimeTicks>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeTimeTicks, __tree_node_destructor<allocator<TreeNodeTimeTicks>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeTimeTicks::with_u1(
                    __tree_iterator::<__value_type<string, TimeTicks>, *mut TreeNodeTimeTicks>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeU32U32Pair {
    #[inline]
    pub unsafe fn __emplace_unique_u32_move(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut u32>,
        __args_3: tuple_0,
    ) -> PairU32ValueTypeU32 {
        __try_key_extraction_u32(
            move |__key: *const u32,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut u32>,
                  __args2_3: tuple_0|
                  -> PairU32ValueTypeU32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<u32, LazySynthThreeWayComparatorU32U32Void>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32U32>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1_2<*mut u32>, TreeNodeU32U32>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeU32U32, __tree_node_base>(<unique_ptr_2<
                            TreeNodeU32U32,
                            __tree_node_destructor<allocator<TreeNodeU32U32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairU32ValueTypeU32::with_u1(
                    __tree_iterator::<__value_type<u32, u32>, *mut TreeNodeU32U32>::with_p(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1_2<*mut u32>,
                  __args2_3: tuple_0|
                  -> PairU32ValueTypeU32 {
                rt::scoped!(unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1_2<*mut u32>, TreeNodeU32U32>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<pair<u32, u32>, LazySynthThreeWayComparatorU32U32Pair>(
                        this,
                        TreeNodeU32U32::__get_value(<unique_ptr_2<
                            TreeNodeU32U32,
                            __tree_node_destructor<allocator<TreeNodeU32U32>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32U32>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeU32U32, __tree_node_base>(<unique_ptr_2<
                            TreeNodeU32U32,
                            __tree_node_destructor<allocator<TreeNodeU32U32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairU32ValueTypeU32::with_u1(
                    __tree_iterator::<__value_type<u32, u32>, *mut TreeNodeU32U32>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeWorker {
    #[inline]
    pub unsafe fn __emplace_unique_worker(
        this: *mut Self,
        __args: *mut shared_ptr<Worker>,
    ) -> pair<TreeIteratorWorker, bool> {
        __try_key_extraction_closure_worker(
            move |__key: *const shared_ptr<Worker>,
                  __args2: *mut shared_ptr<Worker>|
                  -> pair<TreeIteratorWorker, bool> {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_5::<Worker, Worker>(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<shared_ptr<Worker>, shared_ptr<Worker>>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrWorkerTreeNode,
                        h = Self::__construct_node_5::<*mut shared_ptr<Worker>>(this, __args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<shared_ptr<Worker>, shared_ptr<Worker>>,
                            __tree_node_base,
                        >(UniquePtrWorkerTreeNode::get(&raw const h)),
                    );
                    r = UniquePtrWorkerTreeNode::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorWorker, bool>::with_u1(TreeIteratorWorker::with_p(r), inserted)
            },
            move |__args2: *mut shared_ptr<Worker>| -> pair<TreeIteratorWorker, bool> {
                rt::scoped!(
                    UniquePtrWorkerTreeNode,
                    h = Self::__construct_node_5::<*mut shared_ptr<Worker>>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_5::<Worker, Worker>(
                    this,
                    __tree_node::<shared_ptr<Worker>, shared_ptr<Worker>>::__get_value(UniquePtrWorkerTreeNode::arrow(
                        &raw const h,
                    )),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<shared_ptr<Worker>, shared_ptr<Worker>>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<shared_ptr<Worker>, shared_ptr<Worker>>,
                            __tree_node_base,
                        >(UniquePtrWorkerTreeNode::get(&raw const h)),
                    );
                    r = UniquePtrWorkerTreeNode::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorWorker, bool>::with_u1(TreeIteratorWorker::with_p(r), inserted)
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_mut_worker(this: *mut Self, __key: *const shared_ptr<Worker>) -> TreeIteratorWorker {
        let __match = Self::__find_equal_mut_5::<Worker, Worker>(this, __key).second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node<shared_ptr<Worker>, shared_ptr<Worker>>>(this);
        }
        TreeIteratorWorker::with_p(__static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<shared_ptr<Worker>, shared_ptr<Worker>>,
        >(*__match))
    }

    #[inline]
    pub unsafe fn __find_equal_worker(
        this: *const Self,
        __v: *const shared_ptr<Worker>,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        Self::__find_equal_mut_5::<Worker, Worker>(this as *mut Self, __v)
    }

    pub unsafe fn __erase_unique_worker(this: *mut Self, __k: *const shared_ptr<Worker>) -> usize {
        let i = Self::find_mut_worker(this, __k);
        if eq::<shared_ptr<Worker>, __tree_node<shared_ptr<Worker>, shared_ptr<Worker>>>(
            i,
            Self::end_mut::<__tree_node<shared_ptr<Worker>, shared_ptr<Worker>>>(this),
        ) {
            return 0;
        }
        Self::erase_tree_const_iterator(this, TreeConstIteratorWorker::from___tree_iterator(i));
        1
    }
}
