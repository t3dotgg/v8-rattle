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
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::map::{LazySynthThreeWayComparatorMockObjectStatePtr, MapU32I32Allocator, MapValueCompareU16U16};
use crate::lib::memory::{UniquePtrU16ValueType, __static_fancy_pointer_cast, allocator, allocator_traits, unique_ptr_2};
use crate::lib::tree::{
    TreeDeleterU32U32Pair, TreeIteratorDevToolsSession, TreeMockObjectState, TreeNodeContext, TreeNodeI32Map,
    TreeNodeMockObjectState, TreeNodeU32I32, TreeNodeU32U32, TreeU32U32Pair, __tree, __tree_const_iterator,
    __tree_end_node, __tree_iterator, __tree_node, __tree_node_base, __tree_node_destructor,
};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::utility::{PairU16Const, PairU16ValueType, __try_key_extraction_tuple, pair, piecewise_construct_t};
use crate::lib::vector::{VectorContextGlobal, vector};
use crate::opaque::{ValueTypeModuleU16, __value_type};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::copies::lib::memory::__construct_at_u16;
use crate::test_::inspector::devtools_session::DevToolsSession;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Expectation;
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
use rt::{Place as _, Ptr, Text as _};

impl __tree_node<ValueTypeModuleU16, PairU16Const> {
    #[inline]
    pub unsafe fn construct_u16(
        &self,
        __na: allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<vector<u16, allocator<u16>>>>,
        __args_3: tuple_0,
    ) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>>::construct_u16(
            __na,
            self.__get_value(),
            __args,
            __args_2,
            __args_3,
        );
    }
}

rt::leads!(__tree_iterator<__value_type<Ptr<rt::c_void>, MockObjectState>, Ptr<TreeNodeMockObjectState>> => pair<Ptr<rt::c_void>, MockObjectState>, |this| this.arrow());

rt::leads!(TreeIteratorDevToolsSession => pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<i32, VectorContextGlobal>, Ptr<TreeNodeContext>> => pair<i32, VectorContextGlobal>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<i32, u32>, Ptr<TreeNodeU32I32>> => pair<i32, u32>, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeModuleU16, Ptr<__tree_node<ValueTypeModuleU16, PairU16Const>>> => PairU16Const, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<WasmOpcode, MapU32I32Allocator>, Ptr<TreeNodeI32Map>> => pair<WasmOpcode, MapU32I32Allocator>, |this| this.arrow());

rt::leads!(__tree_const_iterator<Expectation, Ptr<__tree_node<Expectation, Expectation>>> => Expectation, |this| this.arrow());

impl __tree<ValueTypeModuleU16, MapValueCompareU16U16, allocator<PairU16Const>> {
    #[inline]
    pub unsafe fn __emplace_unique_u16(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<vector<u16, allocator<u16>>>>>,
        __args_3: Ptr<tuple_0>,
    ) -> PairU16ValueType {
        __try_key_extraction_tuple::<
            _,
            _,
            _,
            Global<Module>,
            __tree_node<ValueTypeModuleU16, PairU16Const>,
            Ptr<piecewise_construct_t>,
            Ptr<tuple_1<Ptr<vector<u16, allocator<u16>>>>>,
            Ptr<tuple_0>,
        >(
            move |__key: Ptr<vector<u16, allocator<u16>>>,
                  __args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<vector<u16, allocator<u16>>>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> PairU16ValueType {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_4::<_, ()>(__key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<ValueTypeModuleU16, PairU16Const>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(UniquePtrU16ValueType, h = self.__construct_node_u16(__args2, __args2_2, __args2_3));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairU16ValueType::with_u1(__tree_iterator::<ValueTypeModuleU16, Ptr<__tree_node<ValueTypeModuleU16, PairU16Const>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<vector<u16, allocator<u16>>>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> PairU16ValueType {
                rt::scoped!(UniquePtrU16ValueType, h = self.__construct_node_u16(__args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<ValueTypeModuleU16, PairU16Const>>(*__child);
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
                PairU16ValueType::with_u1(__tree_iterator::<ValueTypeModuleU16, Ptr<__tree_node<ValueTypeModuleU16, PairU16Const>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_u16(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<vector<u16, allocator<u16>>>>>,
        __args_3: Ptr<tuple_0>,
    ) -> UniquePtrU16ValueType {
        let na = self.__node_alloc_mut::<allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>>();
        let mut h = UniquePtrU16ValueType::with_ptr_move(
            allocator_traits::<allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_u16(h.deref(), *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeU32U32Pair {
    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_u32(
        &self,
        __src: Ptr<TreeNodeU32U32>,
        __construct: impl Fn(
            pair<u32, u32>,
        ) -> unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>
        + Copy,
    ) -> Ptr<TreeNodeU32U32> {
        if __src.is_null() {
            return Ptr::null();
        }
        rt::scoped!(unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>, new_node = __construct(*__src.__get_value()));
        rt::scoped!(unique_ptr_2<TreeNodeU32U32, TreeDeleterU32U32Pair>, left = <unique_ptr_2<TreeNodeU32U32, TreeDeleterU32U32Pair>>::with_ptr_move(self.__construct_from_tree_u32(__static_fancy_pointer_cast::<_, TreeNodeU32U32>(__src.__left), __construct), TreeDeleterU32U32Pair::new(self.__begin_node.p().cast())));
        let right = self
            .__construct_from_tree_u32(__static_fancy_pointer_cast::<_, TreeNodeU32U32>(__src.__right), __construct);
        let new_node_ptr = new_node.release();
        new_node_ptr.m().__is_black = __src.__is_black;
        new_node_ptr.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(left.release());
        new_node_ptr.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !new_node_ptr.__left.is_null() {
            new_node_ptr.__left.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !new_node_ptr.__right.is_null() {
            new_node_ptr.__right.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }
}

impl TreeMockObjectState {
    pub unsafe fn __count_unique_void(&self, __k: Ptr<Ptr<rt::c_void>>) -> usize {
        let mut rt_ = self.__root::<TreeNodeMockObjectState>();
        let comp = LazySynthThreeWayComparatorMockObjectStatePtr::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call(__k, rt_.__get_value());
            if comp_res.__less() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeMockObjectState>(rt_.__left);
            } else if comp_res.__greater() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeMockObjectState>(rt_.__right);
            } else {
                return 1;
            }
        }
        0
    }
}
