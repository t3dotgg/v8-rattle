// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::map;
use crate::lib::map::{
    LazySynthThreeWayComparatorMapValueComparePair, LazySynthThreeWayComparatorMockObjectStatePtr, MapContextVector,
    MapDevToolsSession, MapI32Map, MapIteratorContextVector, MapIteratorTypeParameterizedTestSuiteInfo,
    MapMockObjectState, MapModuleU16, MapTypeParameterizedTestSuiteInfo, MapU32I32Allocator, MapValueCompareU16U16,
    MapValueCompareU16Void,
};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tree::{
    TreeContext, TreeDevToolsSession, TreeI32Map, TreeIteratorDevToolsSession, TreeMockObjectState, TreeNodeContext,
    TreeNodeDevToolsSession, TreeNodeI32Map, TreeNodeMockObjectState, TreeNodeTypeParameterizedTestSuiteInfo,
    TreeTypeParameterizedTestSuiteInfo, __tree, __tree_const_iterator, __tree_iterator, __tree_node,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_9, forward_as_tuple_move, tuple_1, tuple_1_2};
use crate::lib::utility::{
    LazySynthThreeWayComparatorU16, PIECEWISE_CONSTRUCT_STATIC, PairU16Const, __eager_compare_result, pair,
};
use crate::lib::vector::{VectorContextGlobal, vector};
use crate::opaque::{ValueTypeModuleU16, __value_type};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::inspector::devtools_session::DevToolsSession;
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteInfo;

impl
    LazySynthThreeWayComparatorMapValueComparePair<MapValueCompareU16Void, PairU16Const, LazySynthThreeWayComparatorU16>
{
    #[inline]
    pub unsafe fn call_u16(
        this: *const Self,
        __lhs: *const PairU16Const,
        __rhs: *const PairU16Const,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorU16::call_2::<*const vector<u16, allocator<u16>>, u16, allocator<u16>>(
            &raw const (*__lhs).first,
            &raw const (*__rhs).first,
        )
    }
}

impl map::LazySynthThreeWayComparatorU16 {
    #[inline]
    pub unsafe fn call_u16(
        this: *const Self,
        __lhs: *const vector<u16, allocator<u16>>,
        __rhs: *const PairU16Const,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorU16::call_2::<*const vector<u16, allocator<u16>>, u16, allocator<u16>>(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl MapTypeParameterizedTestSuiteInfo {
    #[inline]
    pub unsafe fn emplace_type_parameterized_test_suite_info(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut TypeParameterizedTestSuiteInfo,
    ) -> pair<MapIteratorTypeParameterizedTestSuiteInfo, bool> {
        pair::<MapIteratorTypeParameterizedTestSuiteInfo, bool>::from_pair::<
            __tree_iterator<
                __value_type<string, TypeParameterizedTestSuiteInfo>,
                *mut TreeNodeTypeParameterizedTestSuiteInfo,
            >,
        >(TreeTypeParameterizedTestSuiteInfo::__emplace_unique_type_parameterized_test_suite_info(
            &raw mut (*this).__tree,
            __args,
            __args_2,
        ))
    }
}

impl MapContextVector {
    #[inline]
    pub unsafe fn erase_tree_iterator_i32(this: *mut Self, __p: MapIteratorContextVector) -> MapIteratorContextVector {
        MapIteratorContextVector::from___value_type(TreeContext::erase_i32(
            &raw mut (*this).__tree,
            __tree_const_iterator::<__value_type<i32, VectorContextGlobal>, *mut TreeNodeContext>::from___tree_iterator(
                __p.__i,
            ),
        ))
    }

    pub unsafe fn index_copy_context(this: *mut Self, __k: *const i32) -> *mut VectorContextGlobal {
        &raw mut (*__tree_iterator::<__value_type<i32, VectorContextGlobal>, *mut TreeNodeContext>::arrow(
            &TreeContext::__emplace_unique_i32_tuple_context(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const i32, tuple_1<*const i32>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapModuleU16 {
    #[inline]
    pub unsafe fn erase_k_u16(this: *mut Self, __k: *const vector<u16, allocator<u16>>) -> usize {
        __tree::<ValueTypeModuleU16, MapValueCompareU16U16, allocator<PairU16Const>>::__erase_unique_u16(
            &raw mut (*this).__tree,
            __k,
        )
    }

    pub unsafe fn index_copy_module(this: *mut Self, __k: *const vector<u16, allocator<u16>>) -> *mut Global<Module> {
        &raw mut (*__tree_iterator::<ValueTypeModuleU16, *mut __tree_node<ValueTypeModuleU16, PairU16Const>>::arrow(
            &__tree::<ValueTypeModuleU16, MapValueCompareU16U16, allocator<PairU16Const>>::__emplace_unique_u16_tuple(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<
                    *const vector<u16, allocator<u16>>,
                    tuple_1<*const vector<u16, allocator<u16>>>,
                >(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn index_module(this: *mut Self, __k: *mut vector<u16, allocator<u16>>) -> *mut Global<Module> {
        &raw mut (*__tree_iterator::<ValueTypeModuleU16, *mut __tree_node<ValueTypeModuleU16, PairU16Const>>::arrow(
            &__tree::<ValueTypeModuleU16, MapValueCompareU16U16, allocator<PairU16Const>>::__emplace_unique_u16_move(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_move::<
                    *mut vector<u16, allocator<u16>>,
                    tuple_1_2<*mut vector<u16, allocator<u16>>>,
                    vector<u16, allocator<u16>>,
                >(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapDevToolsSession {
    #[inline]
    pub unsafe fn clear_i32(this: *mut Self) {
        TreeDevToolsSession::clear_2::<TreeNodeDevToolsSession>(&raw mut (*this).__tree);
    }

    pub unsafe fn index_dev_tools_session(
        this: *mut Self,
        __k: *mut i32,
    ) -> *mut BasicPersistent<DevToolsSession, StrongPersistentPolicy> {
        &raw mut (*TreeIteratorDevToolsSession::arrow(
            &TreeDevToolsSession::__emplace_unique_i32_move_dev_tools_session(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_move::<*mut i32, tuple_1_2<*mut i32>, i32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapMockObjectState {
    #[inline]
    pub unsafe fn count_void(this: *const Self, __k: *const *const rt::c_void) -> usize {
        TreeMockObjectState::__count_unique_ptr::<*const rt::c_void, LazySynthThreeWayComparatorMockObjectStatePtr>(
            &raw const (*this).__tree,
            __k,
        )
    }

    pub unsafe fn index_copy_mock_object_state(this: *mut Self, __k: *const *const rt::c_void) -> *mut MockObjectState {
        &raw mut (*__tree_iterator::<__value_type<*const rt::c_void, MockObjectState>, *mut TreeNodeMockObjectState>::arrow(&TreeMockObjectState::__emplace_unique_void_tuple(&raw mut (*this).__tree, PIECEWISE_CONSTRUCT_STATIC.p(), &mut forward_as_tuple_9::<*const *const rt::c_void, tuple_1<*const *const rt::c_void>>(__k), &mut forward_as_tuple()).first)).second
    }
}

impl MapI32Map {
    pub unsafe fn index_copy_i32_map(this: *mut Self, __k: *const WasmOpcode) -> *mut MapU32I32Allocator {
        &raw mut (*__tree_iterator::<__value_type<WasmOpcode, MapU32I32Allocator>, *mut TreeNodeI32Map>::arrow(
            &TreeI32Map::__emplace_unique_wasm_opcode(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const WasmOpcode, tuple_1<*const u32>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
