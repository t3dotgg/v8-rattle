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

use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_context::Context;
use crate::include::v8_persistent_handle::Global;
use crate::lib::utility;
use crate::lib::functional::LessVoid;
use crate::lib::map::{
    ConstLazySynthThreeWayComparatorMockObjectState, LazySynthThreeWayComparatorContextVectorPair,
    LazySynthThreeWayComparatorDevToolsSessionPair, LazySynthThreeWayComparatorI32Map,
    LazySynthThreeWayComparatorI32MapPair, LazySynthThreeWayComparatorI8CharTraitsTypeParameterizedTestSuiteInfo,
    LazySynthThreeWayComparatorMapValueComparePair, LazySynthThreeWayComparatorMockObjectState,
    LazySynthThreeWayComparatorTypeParameterizedTestSuiteInfo, LazySynthThreeWayComparatorU16,
    LazySynthThreeWayComparatorU32I32, LazySynthThreeWayComparatorU32I32Pair, MapU32I32Allocator,
    MapValueCompareI32MapVoid, MapValueCompareMockObjectStateLess, MapValueCompareU16U16, MapValueCompareU16Void,
};
use crate::lib::memory::{
    UniquePtrExpectation, UniquePtrU16ValueType, UniquePtrUntypedFunctionMockerBase, __static_fancy_pointer_cast,
    allocator, allocator_traits, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeContext, TreeDeleterU32U32Pair, TreeDevToolsSession, TreeI32Map, TreeIteratorDevToolsSession,
    TreeMockObjectState, TreeNodeContext, TreeNodeDevToolsSession, TreeNodeI32Map, TreeNodeMockObjectState,
    TreeNodeTypeParameterizedTestSuiteInfo, TreeNodeU32I32, TreeNodeU32U32, TreeTypeParameterizedTestSuiteInfo,
    TreeU32I32Allocator, TreeU32U32Pair, TreeUntypedFunctionMockerBase, __tree, __tree_const_iterator, __tree_end_node,
    __tree_iterator, __tree_node, __tree_node_base, __tree_node_destructor, eq,
};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::utility::{
    PairExpectationTreeIterator, PairI32ValueTypeContext, PairI32ValueTypeU32,
    PairStringValueTypeTypeParameterizedTestSuiteInfo, PairU16Const, PairU16ValueType,
    PairUntypedFunctionMockerBaseTreeIterator, PairVoidValueTypeMockObjectState, PairWasmOpcode,
    __lazy_synth_three_way_comparator_2, pair, piecewise_construct_t,
};
use crate::lib::vector::{VectorContextGlobal, vector};
use crate::opaque::{ValueTypeModuleU16, __value_type};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::copies::lib::utility::{
    __try_key_extraction_closure_expectation, __try_key_extraction_closure_untyped_function_mocker_base,
    __try_key_extraction_i32_move, __try_key_extraction_i32_tuple, __try_key_extraction_i32_tuple_2,
    __try_key_extraction_type_parameterized_test_suite_info, __try_key_extraction_u16_move,
    __try_key_extraction_u16_tuple, __try_key_extraction_void, __try_key_extraction_wasm_opcode,
};
use crate::test_::inspector::devtools_session::DevToolsSession;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, ExpectationLess, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteInfo;

impl TreeNodeDevToolsSession {
    #[inline]
    pub unsafe fn construct_i32_move(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut i32>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_i32_value_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __tree_node<ValueTypeModuleU16, PairU16Const> {
    #[inline]
    pub unsafe fn construct_u16(
        this: *mut Self,
        __na: allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const vector<u16, allocator<u16>>>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>>::construct_u16(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl TreeMockObjectState {
    #[inline]
    pub unsafe fn __emplace_unique_void_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const *const rt::c_void>,
        __args_3: *mut tuple_0,
    ) -> PairVoidValueTypeMockObjectState {
        __try_key_extraction_void(
            move |__key: *const *const rt::c_void,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const *const rt::c_void>,
                  __args2_3: *mut tuple_0|
                  -> PairVoidValueTypeMockObjectState {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *const rt::c_void,
                    MapValueCompareMockObjectStateLess,
                    *const rt::c_void,
                    LazySynthThreeWayComparatorMockObjectState,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeMockObjectState>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeMockObjectState, __tree_node_destructor<allocator<TreeNodeMockObjectState>>>, h = Self::__construct_node_tuple_tuple_4(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeMockObjectState, __tree_node_base>(<unique_ptr_2<
                            TreeNodeMockObjectState,
                            __tree_node_destructor<allocator<TreeNodeMockObjectState>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeMockObjectState,
                        __tree_node_destructor<allocator<TreeNodeMockObjectState>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairVoidValueTypeMockObjectState::with_u1(__tree_iterator::<__value_type<*const rt::c_void, MockObjectState>, *mut TreeNodeMockObjectState>::with_p(r), inserted)
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const *const rt::c_void>,
                  __args2_3: *mut tuple_0|
                  -> PairVoidValueTypeMockObjectState {
                rt::scoped!(unique_ptr_2<TreeNodeMockObjectState, __tree_node_destructor<allocator<TreeNodeMockObjectState>>>, h = Self::__construct_node_tuple_tuple_4(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    pair<*const rt::c_void, MockObjectState>,
                    MapValueCompareMockObjectStateLess,
                    *const rt::c_void,
                    ConstLazySynthThreeWayComparatorMockObjectState,
                >(
                    this,
                    TreeNodeMockObjectState::__get_value(<unique_ptr_2<
                        TreeNodeMockObjectState,
                        __tree_node_destructor<allocator<TreeNodeMockObjectState>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeMockObjectState>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeMockObjectState, __tree_node_base>(<unique_ptr_2<
                            TreeNodeMockObjectState,
                            __tree_node_destructor<allocator<TreeNodeMockObjectState>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeMockObjectState,
                        __tree_node_destructor<allocator<TreeNodeMockObjectState>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairVoidValueTypeMockObjectState::with_u1(__tree_iterator::<__value_type<*const rt::c_void, MockObjectState>, *mut TreeNodeMockObjectState>::with_p(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeDevToolsSession {
    #[inline]
    pub unsafe fn __emplace_unique_i32_move_dev_tools_session(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut i32>,
        __args_3: *mut tuple_0,
    ) -> pair<TreeIteratorDevToolsSession, bool> {
        __try_key_extraction_i32_move(
            move |__key: *const i32,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut i32>,
                  __args2_3: *mut tuple_0|
                  -> pair<TreeIteratorDevToolsSession, bool> {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<i32>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeDevToolsSession>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeDevToolsSession, __tree_node_destructor<allocator<TreeNodeDevToolsSession>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut i32>, unique_ptr_2<TreeNodeDevToolsSession, __tree_node_destructor<allocator<TreeNodeDevToolsSession>>>, ()>(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeDevToolsSession, __tree_node_base>(<unique_ptr_2<
                            TreeNodeDevToolsSession,
                            __tree_node_destructor<allocator<TreeNodeDevToolsSession>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeDevToolsSession,
                        __tree_node_destructor<allocator<TreeNodeDevToolsSession>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorDevToolsSession, bool>::with_u1(TreeIteratorDevToolsSession::with_p(r), inserted)
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut i32>,
                  __args2_3: *mut tuple_0|
                  -> pair<TreeIteratorDevToolsSession, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeDevToolsSession, __tree_node_destructor<allocator<TreeNodeDevToolsSession>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut i32>, unique_ptr_2<TreeNodeDevToolsSession, __tree_node_destructor<allocator<TreeNodeDevToolsSession>>>, ()>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
                    LazySynthThreeWayComparatorDevToolsSessionPair,
                    (),
                >(
                    this,
                    TreeNodeDevToolsSession::__get_value(<unique_ptr_2<
                        TreeNodeDevToolsSession,
                        __tree_node_destructor<allocator<TreeNodeDevToolsSession>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeDevToolsSession>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeDevToolsSession, __tree_node_base>(<unique_ptr_2<
                            TreeNodeDevToolsSession,
                            __tree_node_destructor<allocator<TreeNodeDevToolsSession>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeDevToolsSession,
                        __tree_node_destructor<allocator<TreeNodeDevToolsSession>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorDevToolsSession, bool>::with_u1(TreeIteratorDevToolsSession::with_p(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeContext {
    #[inline]
    pub unsafe fn __emplace_unique_i32_tuple_context(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: *mut tuple_0,
    ) -> PairI32ValueTypeContext {
        __try_key_extraction_i32_tuple_2(
            move |__key: *const i32,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const i32>,
                  __args2_3: *mut tuple_0|
                  -> PairI32ValueTypeContext {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<i32>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeContext>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeContext, __tree_node_destructor<allocator<TreeNodeContext>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1<*const i32>, unique_ptr_2<TreeNodeContext, __tree_node_destructor<allocator<TreeNodeContext>>>, ()>(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeContext, __tree_node_base>(<unique_ptr_2<
                            TreeNodeContext,
                            __tree_node_destructor<allocator<TreeNodeContext>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeContext, __tree_node_destructor<allocator<TreeNodeContext>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeContext::with_u1(
                    __tree_iterator::<__value_type<i32, VectorContextGlobal>, *mut TreeNodeContext>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const i32>,
                  __args2_3: *mut tuple_0|
                  -> PairI32ValueTypeContext {
                rt::scoped!(unique_ptr_2<TreeNodeContext, __tree_node_destructor<allocator<TreeNodeContext>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1<*const i32>, unique_ptr_2<TreeNodeContext, __tree_node_destructor<allocator<TreeNodeContext>>>, ()>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<i32, VectorContextGlobal>,
                    LazySynthThreeWayComparatorContextVectorPair,
                    (),
                >(
                    this,
                    TreeNodeContext::__get_value(<unique_ptr_2<
                        TreeNodeContext,
                        __tree_node_destructor<allocator<TreeNodeContext>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeContext>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeContext, __tree_node_base>(<unique_ptr_2<
                            TreeNodeContext,
                            __tree_node_destructor<allocator<TreeNodeContext>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeContext, __tree_node_destructor<allocator<TreeNodeContext>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeContext::with_u1(
                    __tree_iterator::<__value_type<i32, VectorContextGlobal>, *mut TreeNodeContext>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn erase_i32(
        this: *mut Self,
        __p: __tree_const_iterator<__value_type<i32, VectorContextGlobal>, *mut TreeNodeContext>,
    ) -> __tree_iterator<__value_type<i32, VectorContextGlobal>, *mut TreeNodeContext> {
        let np = __tree_const_iterator::<__value_type<i32, VectorContextGlobal>, *mut TreeNodeContext>::__get_np(
            &raw const __p,
        );
        let r = Self::__remove_node_pointer::<TreeNodeContext>(this, np);
        let na = Self::__node_alloc_mut::<allocator<TreeNodeContext>>(this);
        allocator_traits::<allocator<TreeNodeContext>>::destroy_pair_4::<i32, Global<Context>>(
            *na,
            __tree_const_iterator::<__value_type<i32, VectorContextGlobal>, *mut TreeNodeContext>::deref::<
                pair<i32, VectorContextGlobal>,
            >(&raw const __p) as *mut pair<i32, VectorContextGlobal>,
        );
        allocator_traits::<allocator<TreeNodeContext>>::deallocate::<TreeNodeContext>(na, np, 1);
        r
    }
}

impl TreeU32I32Allocator {
    #[inline]
    pub unsafe fn __emplace_unique_i32_tuple_u32(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: tuple_0,
    ) -> PairI32ValueTypeU32 {
        __try_key_extraction_i32_tuple(
            move |__key: *const i32,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const i32>,
                  __args2_3: tuple_0|
                  -> PairI32ValueTypeU32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<i32, LazySynthThreeWayComparatorU32I32>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32I32>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<allocator<TreeNodeU32I32>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const i32>, TreeNodeU32I32>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_node_base>(<unique_ptr_2<
                            TreeNodeU32I32,
                            __tree_node_destructor<allocator<TreeNodeU32I32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<allocator<TreeNodeU32I32>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeU32::with_u1(
                    __tree_iterator::<__value_type<i32, u32>, *mut TreeNodeU32I32>::with_p(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<*const i32>,
                  __args2_3: tuple_0|
                  -> PairI32ValueTypeU32 {
                rt::scoped!(unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<allocator<TreeNodeU32I32>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const i32>, TreeNodeU32I32>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<pair<i32, u32>, LazySynthThreeWayComparatorU32I32Pair>(
                        this,
                        TreeNodeU32I32::__get_value(<unique_ptr_2<
                            TreeNodeU32I32,
                            __tree_node_destructor<allocator<TreeNodeU32I32>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32I32>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_node_base>(<unique_ptr_2<
                            TreeNodeU32I32,
                            __tree_node_destructor<allocator<TreeNodeU32I32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<allocator<TreeNodeU32I32>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeU32::with_u1(
                    __tree_iterator::<__value_type<i32, u32>, *mut TreeNodeU32I32>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeTypeParameterizedTestSuiteInfo {
    #[inline]
    pub unsafe fn __emplace_unique_type_parameterized_test_suite_info(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut TypeParameterizedTestSuiteInfo,
    ) -> PairStringValueTypeTypeParameterizedTestSuiteInfo {
        __try_key_extraction_type_parameterized_test_suite_info(
            move |__key: *const string,
                  __args2: *mut string,
                  __args2_2: *mut TypeParameterizedTestSuiteInfo|
                  -> PairStringValueTypeTypeParameterizedTestSuiteInfo {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    string,
                    LazySynthThreeWayComparatorI8CharTraitsTypeParameterizedTestSuiteInfo,
                    (),
                >(this, __key);
                let mut r =
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeTypeParameterizedTestSuiteInfo>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeTypeParameterizedTestSuiteInfo, __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>>, h = Self::__construct_node_2::<*mut string, *mut TypeParameterizedTestSuiteInfo, unique_ptr_2<TreeNodeTypeParameterizedTestSuiteInfo, __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>>, TreeNodeTypeParameterizedTestSuiteInfo, string, TypeParameterizedTestSuiteInfo>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeTypeParameterizedTestSuiteInfo, __tree_node_base>(
                            <unique_ptr_2<
                                TreeNodeTypeParameterizedTestSuiteInfo,
                                __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>,
                            >>::get(&raw const h),
                        ),
                    );
                    r = <unique_ptr_2<
                        TreeNodeTypeParameterizedTestSuiteInfo,
                        __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeTypeParameterizedTestSuiteInfo::with_u1(
                    __tree_iterator::<
                        __value_type<string, TypeParameterizedTestSuiteInfo>,
                        *mut TreeNodeTypeParameterizedTestSuiteInfo,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut string,
                  __args2_2: *mut TypeParameterizedTestSuiteInfo|
                  -> PairStringValueTypeTypeParameterizedTestSuiteInfo {
                rt::scoped!(unique_ptr_2<TreeNodeTypeParameterizedTestSuiteInfo, __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>>, h = Self::__construct_node_2::<*mut string, *mut TypeParameterizedTestSuiteInfo, unique_ptr_2<TreeNodeTypeParameterizedTestSuiteInfo, __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>>, TreeNodeTypeParameterizedTestSuiteInfo, string, TypeParameterizedTestSuiteInfo>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<string, TypeParameterizedTestSuiteInfo>,
                    LazySynthThreeWayComparatorTypeParameterizedTestSuiteInfo,
                    (),
                >(
                    this,
                    TreeNodeTypeParameterizedTestSuiteInfo::__get_value(<unique_ptr_2<
                        TreeNodeTypeParameterizedTestSuiteInfo,
                        __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>,
                    >>::arrow(&raw const h)),
                );
                let mut r =
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeTypeParameterizedTestSuiteInfo>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeTypeParameterizedTestSuiteInfo, __tree_node_base>(
                            <unique_ptr_2<
                                TreeNodeTypeParameterizedTestSuiteInfo,
                                __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>,
                            >>::get(&raw const h),
                        ),
                    );
                    r = <unique_ptr_2<
                        TreeNodeTypeParameterizedTestSuiteInfo,
                        __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeTypeParameterizedTestSuiteInfo::with_u1(
                    __tree_iterator::<
                        __value_type<string, TypeParameterizedTestSuiteInfo>,
                        *mut TreeNodeTypeParameterizedTestSuiteInfo,
                    >::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }
}

impl __tree<ValueTypeModuleU16, MapValueCompareU16U16, allocator<PairU16Const>> {
    #[inline]
    pub unsafe fn __emplace_unique_u16_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const vector<u16, allocator<u16>>>,
        __args_3: *mut tuple_0,
    ) -> PairU16ValueType {
        __try_key_extraction_u16_tuple(
            move |__key: *const vector<u16, allocator<u16>>,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const vector<u16, allocator<u16>>>,
                  __args2_3: *mut tuple_0|
                  -> PairU16ValueType {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<vector<u16, allocator<u16>>, LazySynthThreeWayComparatorU16, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeModuleU16, PairU16Const>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrU16ValueType,
                        h = Self::__construct_node_tuple_tuple_2::<
                            tuple_1<*const vector<u16, allocator<u16>>>,
                            UniquePtrU16ValueType,
                            (),
                        >(this, __args2, __args2_2, __args2_3)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<ValueTypeModuleU16, PairU16Const>, __tree_node_base>(
                            UniquePtrU16ValueType::get(&raw const h),
                        ),
                    );
                    r = UniquePtrU16ValueType::release(&raw mut h);
                    inserted = true;
                }
                PairU16ValueType::with_u1(
                    __tree_iterator::<ValueTypeModuleU16, *mut __tree_node<ValueTypeModuleU16, PairU16Const>>::with_p(
                        r,
                    ),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const vector<u16, allocator<u16>>>,
                  __args2_3: *mut tuple_0|
                  -> PairU16ValueType {
                rt::scoped!(
                    UniquePtrU16ValueType,
                    h = Self::__construct_node_tuple_tuple_2::<
                        tuple_1<*const vector<u16, allocator<u16>>>,
                        UniquePtrU16ValueType,
                        (),
                    >(this, __args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    PairU16Const,
                    LazySynthThreeWayComparatorMapValueComparePair<
                        MapValueCompareU16Void,
                        PairU16Const,
                        utility::LazySynthThreeWayComparatorU16,
                    >,
                    (),
                >(
                    this,
                    __tree_node::<ValueTypeModuleU16, PairU16Const>::__get_value(UniquePtrU16ValueType::arrow(
                        &raw const h,
                    )),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeModuleU16, PairU16Const>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<ValueTypeModuleU16, PairU16Const>, __tree_node_base>(
                            UniquePtrU16ValueType::get(&raw const h),
                        ),
                    );
                    r = UniquePtrU16ValueType::release(&raw mut h);
                    inserted = true;
                }
                PairU16ValueType::with_u1(
                    __tree_iterator::<ValueTypeModuleU16, *mut __tree_node<ValueTypeModuleU16, PairU16Const>>::with_p(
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
    pub unsafe fn __emplace_unique_u16_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut vector<u16, allocator<u16>>>,
        __args_3: *mut tuple_0,
    ) -> PairU16ValueType {
        __try_key_extraction_u16_move(
            move |__key: *const vector<u16, allocator<u16>>,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut vector<u16, allocator<u16>>>,
                  __args2_3: *mut tuple_0|
                  -> PairU16ValueType {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<vector<u16, allocator<u16>>, LazySynthThreeWayComparatorU16, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeModuleU16, PairU16Const>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrU16ValueType,
                        h = Self::__construct_node_tuple_tuple_2::<
                            tuple_1_2<*mut vector<u16, allocator<u16>>>,
                            UniquePtrU16ValueType,
                            (),
                        >(this, __args2, __args2_2, __args2_3)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<ValueTypeModuleU16, PairU16Const>, __tree_node_base>(
                            UniquePtrU16ValueType::get(&raw const h),
                        ),
                    );
                    r = UniquePtrU16ValueType::release(&raw mut h);
                    inserted = true;
                }
                PairU16ValueType::with_u1(
                    __tree_iterator::<ValueTypeModuleU16, *mut __tree_node<ValueTypeModuleU16, PairU16Const>>::with_p(
                        r,
                    ),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut vector<u16, allocator<u16>>>,
                  __args2_3: *mut tuple_0|
                  -> PairU16ValueType {
                rt::scoped!(
                    UniquePtrU16ValueType,
                    h = Self::__construct_node_tuple_tuple_2::<
                        tuple_1_2<*mut vector<u16, allocator<u16>>>,
                        UniquePtrU16ValueType,
                        (),
                    >(this, __args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    PairU16Const,
                    LazySynthThreeWayComparatorMapValueComparePair<
                        MapValueCompareU16Void,
                        PairU16Const,
                        utility::LazySynthThreeWayComparatorU16,
                    >,
                    (),
                >(
                    this,
                    __tree_node::<ValueTypeModuleU16, PairU16Const>::__get_value(UniquePtrU16ValueType::arrow(
                        &raw const h,
                    )),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeModuleU16, PairU16Const>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<ValueTypeModuleU16, PairU16Const>, __tree_node_base>(
                            UniquePtrU16ValueType::get(&raw const h),
                        ),
                    );
                    r = UniquePtrU16ValueType::release(&raw mut h);
                    inserted = true;
                }
                PairU16ValueType::with_u1(
                    __tree_iterator::<ValueTypeModuleU16, *mut __tree_node<ValueTypeModuleU16, PairU16Const>>::with_p(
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

    pub unsafe fn __erase_unique_u16(this: *mut Self, __k: *const vector<u16, allocator<u16>>) -> usize {
        let i = Self::find_mut::<
            vector<u16, allocator<u16>>,
            __tree_node<ValueTypeModuleU16, PairU16Const>,
            LazySynthThreeWayComparatorU16,
            (),
        >(this, __k);
        if eq::<ValueTypeModuleU16, __tree_node<ValueTypeModuleU16, PairU16Const>>(
            i,
            Self::end_mut::<__tree_node<ValueTypeModuleU16, PairU16Const>>(this),
        ) {
            return 0;
        }
        Self::erase_value_type(this, __tree_const_iterator::<ValueTypeModuleU16, *mut __tree_node<ValueTypeModuleU16, PairU16Const>>::from___tree_iterator(i));
        1
    }
}

impl TreeI32Map {
    #[inline]
    pub unsafe fn __emplace_unique_wasm_opcode(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const u32>,
        __args_3: *mut tuple_0,
    ) -> PairWasmOpcode {
        __try_key_extraction_wasm_opcode(
            move |__key: *const WasmOpcode,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const u32>,
                  __args2_3: *mut tuple_0|
                  -> PairWasmOpcode {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    WasmOpcode,
                    MapValueCompareI32MapVoid,
                    WasmOpcode,
                    LazySynthThreeWayComparatorI32Map,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32Map>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32Map, __tree_node_destructor<allocator<TreeNodeI32Map>>>, h = Self::__construct_node_tuple_tuple_4(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32Map, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32Map,
                            __tree_node_destructor<allocator<TreeNodeI32Map>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32Map, __tree_node_destructor<allocator<TreeNodeI32Map>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairWasmOpcode::with_u1(
                    __tree_iterator::<__value_type<WasmOpcode, MapU32I32Allocator>, *mut TreeNodeI32Map>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const u32>,
                  __args2_3: *mut tuple_0|
                  -> PairWasmOpcode {
                rt::scoped!(unique_ptr_2<TreeNodeI32Map, __tree_node_destructor<allocator<TreeNodeI32Map>>>, h = Self::__construct_node_tuple_tuple_4(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    pair<WasmOpcode, MapU32I32Allocator>,
                    MapValueCompareI32MapVoid,
                    WasmOpcode,
                    LazySynthThreeWayComparatorI32MapPair,
                >(
                    this,
                    TreeNodeI32Map::__get_value(<unique_ptr_2<
                        TreeNodeI32Map,
                        __tree_node_destructor<allocator<TreeNodeI32Map>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32Map>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32Map, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32Map,
                            __tree_node_destructor<allocator<TreeNodeI32Map>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32Map, __tree_node_destructor<allocator<TreeNodeI32Map>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairWasmOpcode::with_u1(
                    __tree_iterator::<__value_type<WasmOpcode, MapU32I32Allocator>, *mut TreeNodeI32Map>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree<Expectation, ExpectationLess, allocator<Expectation>> {
    #[inline]
    pub unsafe fn __emplace_unique_expectation(
        this: *mut Self,
        __args: *const Expectation,
    ) -> PairExpectationTreeIterator {
        __try_key_extraction_closure_expectation(
            move |__key: *const Expectation, __args2: *const Expectation| -> PairExpectationTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                    Expectation,
                    __lazy_synth_three_way_comparator_2<ExpectationLess, Expectation>,
                    ExpectationLess,
                    Expectation,
                >(this, __key);
                let mut r =
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node<Expectation, Expectation>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrExpectation,
                        h = Self::__construct_node_5::<*const Expectation>(this, __args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<Expectation, Expectation>, __tree_node_base>(
                            UniquePtrExpectation::get(&raw const h),
                        ),
                    );
                    r = UniquePtrExpectation::release(&raw mut h);
                    inserted = true;
                }
                PairExpectationTreeIterator::with_u1(
                    __tree_iterator::<Expectation, *mut __tree_node<Expectation, Expectation>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const Expectation| -> PairExpectationTreeIterator {
                rt::scoped!(UniquePtrExpectation, h = Self::__construct_node_5::<*const Expectation>(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                    Expectation,
                    __lazy_synth_three_way_comparator_2<ExpectationLess, Expectation>,
                    ExpectationLess,
                    Expectation,
                >(
                    this,
                    __tree_node::<Expectation, Expectation>::__get_value(UniquePtrExpectation::arrow(&raw const h)),
                );
                let mut r =
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node<Expectation, Expectation>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<Expectation, Expectation>, __tree_node_base>(
                            UniquePtrExpectation::get(&raw const h),
                        ),
                    );
                    r = UniquePtrExpectation::release(&raw mut h);
                    inserted = true;
                }
                PairExpectationTreeIterator::with_u1(
                    __tree_iterator::<Expectation, *mut __tree_node<Expectation, Expectation>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

impl TreeUntypedFunctionMockerBase {
    #[inline]
    pub unsafe fn __emplace_unique_untyped_function_mocker_base(
        this: *mut Self,
        __args: *const *mut UntypedFunctionMockerBase,
    ) -> PairUntypedFunctionMockerBaseTreeIterator {
        __try_key_extraction_closure_untyped_function_mocker_base(
            move |__key: *const *mut UntypedFunctionMockerBase,
                  __args2: *const *mut UntypedFunctionMockerBase|
                  -> PairUntypedFunctionMockerBaseTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *mut UntypedFunctionMockerBase,
                    LessVoid,
                    *mut UntypedFunctionMockerBase,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut UntypedFunctionMockerBase>,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrUntypedFunctionMockerBase,
                        h = Self::__construct_node::<
                            __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
                            *const *mut UntypedFunctionMockerBase,
                        >(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
                            __tree_node_base,
                        >(UniquePtrUntypedFunctionMockerBase::get(&raw const h)),
                    );
                    r = UniquePtrUntypedFunctionMockerBase::release(&raw mut h);
                    inserted = true;
                }
                PairUntypedFunctionMockerBaseTreeIterator::with_u1(
                    __tree_iterator::<
                        *mut UntypedFunctionMockerBase,
                        *mut __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut UntypedFunctionMockerBase| -> PairUntypedFunctionMockerBaseTreeIterator {
                rt::scoped!(
                    UniquePtrUntypedFunctionMockerBase,
                    h = Self::__construct_node::<
                        __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
                        *const *mut UntypedFunctionMockerBase,
                    >(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *mut UntypedFunctionMockerBase,
                    LessVoid,
                    *mut UntypedFunctionMockerBase,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut UntypedFunctionMockerBase>,
                >(
                    this,
                    __tree_node::<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>::__get_value(
                        UniquePtrUntypedFunctionMockerBase::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
                            __tree_node_base,
                        >(UniquePtrUntypedFunctionMockerBase::get(&raw const h)),
                    );
                    r = UniquePtrUntypedFunctionMockerBase::release(&raw mut h);
                    inserted = true;
                }
                PairUntypedFunctionMockerBaseTreeIterator::with_u1(
                    __tree_iterator::<
                        *mut UntypedFunctionMockerBase,
                        *mut __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
                    >::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

impl TreeU32U32Pair {
    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_u32(
        this: *mut Self,
        __src: *mut TreeNodeU32U32,
        __construct: impl Fn(
            pair<u32, u32>,
        ) -> unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>
        + Copy,
    ) -> *mut TreeNodeU32U32 {
        if __src.is_null() {
            return std::ptr::null_mut::<TreeNodeU32U32>();
        }
        rt::scoped!(unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>, new_node = __construct(*TreeNodeU32U32::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeU32U32, TreeDeleterU32U32Pair>, left = <unique_ptr_2<TreeNodeU32U32, TreeDeleterU32U32Pair>>::with_p_move(Self::__construct_from_tree_u32(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32U32>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterU32U32Pair::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeU32U32>)));
        let right = Self::__construct_from_tree_u32(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32U32>((*__src).__right),
            __construct,
        );
        let new_node_ptr = <unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>>::release(
            &raw mut new_node,
        );
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<TreeNodeU32U32, __tree_node_base>(<unique_ptr_2<
                TreeNodeU32U32,
                TreeDeleterU32U32Pair,
            >>::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<TreeNodeU32U32, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<TreeNodeU32U32, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent =
                __static_fancy_pointer_cast::<TreeNodeU32U32, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree_u32(this: *mut Self, __src: *mut TreeNodeU32U32) -> *mut TreeNodeU32U32 {
        Self::__construct_from_tree_u32(this, __src, move |__val: pair<u32, u32>| {
            Self::__construct_node::<TreeNodeU32U32, *const pair<u32, u32>>(this, __val)
        })
    }
}
