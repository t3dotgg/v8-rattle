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

use std::ptr;
use crate::include::v8_internal::StrongRootAllocator;
use crate::lib::iterator;
use crate::lib::array::array;
use crate::lib::functional::less;
use crate::lib::iterator::{__wrap_iter, distance_tree_const_iterator, eq_wrap_iter_wrap_iter};
use crate::lib::map::{
    LazySynthThreeWayComparatorI32I32I32, LazySynthThreeWayComparatorI32I32Pair, LazySynthThreeWayComparatorI32I32Void,
    LazySynthThreeWayComparatorI32MachineRepresentation, LazySynthThreeWayComparatorI32MachineRepresentationPair,
    LazySynthThreeWayComparatorI32MoveOnlyType, LazySynthThreeWayComparatorI32MoveOnlyTypePair,
    LazySynthThreeWayComparatorI8Array, LazySynthThreeWayComparatorI8ArrayPair,
    LazySynthThreeWayComparatorSourceTextModuleDescriptorEntry_2, MapValueCompareI32VoidMachineRepresentation,
    MapValueCompareI8ArrayVoid, MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2,
};
use crate::lib::memory::{
    UniquePtrI32TreeNodeAllocator, UniquePtrPositionTableEntry, UniquePtrStringTreeNode,
    UniquePtrUsizeTreeNodeStrongRootAllocator, __construct_at_ref_tree_node, __construct_at_ref_value_type_pair_2,
    __static_fancy_pointer_cast, allocator, allocator_traits, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeCapturedOperation, TreeDeleterI32I32Allocator, TreeDeleterI32I32Allocator_2, TreeDeleterI32I32ZoneAllocator,
    TreeDeleterI32U32, TreeDeleterI8CharTraitsString, TreeDeleterInterpreterStateKey, TreeDeleterU32I32ZoneAllocator,
    TreeDeleterUsizeUsizeStrongRootAllocator, TreeDeleterValue, TreeI32I32Allocator, TreeI32I32Allocator_2,
    TreeI32I32ZoneAllocator, TreeI32MachineRepresentation, TreeI32MoveOnlyType, TreeI32String, TreeI32U32, TreeI8Array,
    TreeI8CharTraitsString, TreeInterpreterStateKey, TreeNodeBoolUsizeValueType, TreeNodeCapturedOperation,
    TreeNodeI32I32ValueType, TreeNodeI32MachineRepresentation, TreeNodeI32MoveOnlyType, TreeNodeI32String,
    TreeNodeI32U32, TreeNodeI8Array, TreeNodeInterpreterStateKey, TreeNodeNodeAllocator,
    TreeNodeSourceTextModuleDescriptorEntry_2, TreeNodeU32I32, TreeNodeUsizeMoveOnlyType, TreeNodeValue,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2, TreeU32I32ZoneAllocator, TreeUsizeMoveOnlyType,
    TreeValueString, __tree, __tree_const_iterator, __tree_end_node, __tree_iterator, __tree_max, __tree_min,
    __tree_node, __tree_node_2, __tree_node_base, __tree_node_destructor, eq_tree_const_iterator,
    ne_tree_const_iterator,
};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::__as_transparent;
use crate::lib::utility::{
    PairAstRawStringTreeConstIterator, PairI32ValueTypeI32, PairMachineRepresentationValueTypeI32,
    __lazy_compare_result, __lazy_synth_three_way_comparator_2, __try_key_extraction_closure,
    __try_key_extraction_closure_3, pair, piecewise_construct_t,
};
use crate::opaque::__value_type;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstRawStringComparer, SourceTextModuleDescriptorEntry};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::node::Node;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;
use crate::test_::unittests::copies::lib::memory::{
    __construct_at_i32_value_type, __construct_at_string_value_type, __construct_at_string_value_type_2,
    __construct_at_tuple_string,
};
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
use crate::third_party::re2::src::re2::prefilter::LengthThenLex;
use crate::third_party::re2::src::re2::regexp::{RuneRange, RuneRangeLess};

impl TreeNodeI32MoveOnlyType {
    #[inline]
    pub unsafe fn construct_i32_value_type(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut pair<i32, MoveOnlyType<i32>>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_with_arg_ref_3::<_, _, _, 0>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl TreeNodeI32String {
    #[inline]
    pub unsafe fn construct_string_value_type_i32_string(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut pair<string, i32>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::construct_string_move_allocator_ref(__na, Self::__get_value(this), __args);
    }
}

impl TreeNodeCapturedOperation {
    #[inline]
    pub unsafe fn construct_string_tuple_captured_operation(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::construct_allocator_string_3(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_string_value_type_captured_operation(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut pair<string, CapturedOperation>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_value_type_captured_operation(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl TreeNodeBoolUsizeValueType {
    #[inline]
    pub unsafe fn construct_usize_tuple(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const usize>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_ref_tuple_7(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn construct_usize_move(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut usize>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_ref_move(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __tree_node_destructor<allocator<TreeNodeValue>> {
    #[inline]
    pub unsafe fn call_value(this: *mut Self, __p: *mut TreeNodeValue) {
        if (*this).__value_constructed {
            allocator_traits::destroy_string_pair_ptr_2(*(*this).__na, TreeNodeValue::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<StrongRootAllocator<__tree_node<usize, usize>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node<usize, usize>) {
        if !__p.is_null() {
            allocator_traits::deallocate_strong_root_allocator((*this).__na, __p, 1);
        }
    }
}

impl TreeDeleterValue {
    #[inline]
    pub unsafe fn call_value(this: *mut Self, __ptr: *mut TreeNodeValue) {
        if __ptr.is_null() {
            return;
        }
        Self::call_value(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeValue>((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::destroy_string_pair_ptr_2(*(*this).__alloc, TreeNodeValue::__get_value(__ptr));
        allocator_traits::deallocate((*this).__alloc, __ptr, 1);
        Self::call_value(this, __static_fancy_pointer_cast::<_, TreeNodeValue>(right));
    }
}

impl TreeDeleterUsizeUsizeStrongRootAllocator {
    #[inline]
    pub unsafe fn call_usize(this: *mut Self, __ptr: *mut __tree_node<usize, usize>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_usize(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<usize, usize>>((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::deallocate_strong_root_allocator((*this).__alloc, __ptr, 1);
        Self::call_usize(this, __static_fancy_pointer_cast::<_, __tree_node<usize, usize>>(right));
    }
}

impl __tree<usize, less<usize>, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn construct_from_usize(this: *mut Self, __a: *const StrongRootAllocatorUsize) {
        (*this).__begin_node = ptr::null_mut();
        (*this).__end_node = __tree_end_node::new();
        _ = StrongRootAllocator::<__tree_node<usize, usize>>::from_usize(__a);
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node_mut(this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_with_nd(this, Self::__root::<__tree_node<usize, usize>>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd(this: *mut Self, __nd: *mut __tree_node<usize, usize>) {
        TreeDeleterUsizeUsizeStrongRootAllocator::call_usize(
            &mut TreeDeleterUsizeUsizeStrongRootAllocator::new(
                &raw mut (*this).__begin_node as *mut StrongRootAllocator<__tree_node<usize, usize>>,
            ),
            __nd,
        );
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: usize) -> UniquePtrUsizeTreeNodeStrongRootAllocator {
        let na = Self::__node_alloc_mut::<StrongRootAllocator<__tree_node<usize, usize>>>(this);
        let mut h = UniquePtrUsizeTreeNodeStrongRootAllocator::with_ptr_move(
            allocator_traits::allocate_strong_root_allocator(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_tree_node::<_, usize, _, _, StrongRootAllocator<__tree_node<usize, usize>>>(
            UniquePtrUsizeTreeNodeStrongRootAllocator::deref(&raw const h),
            *na,
            __args,
        );
        (*UniquePtrUsizeTreeNodeStrongRootAllocator::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeValueString {
    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) {
        Self::destroy_with_nd_value(this, Self::__root::<TreeNodeValue>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_value(this: *mut Self, __nd: *mut TreeNodeValue) {
        TreeDeleterValue::call_value(
            &mut TreeDeleterValue::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeValue>),
            __nd,
        );
    }
}

impl TreeI32I32Allocator_2 {
    #[inline]
    pub unsafe fn __emplace_unique_i32(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const i32,
    ) -> PairI32ValueTypeI32 {
        __try_key_extraction_closure::<i32, _, _, _, _, _, _, i32, _>(
            move |__key: *const i32, __args2: *const i32, __args2_2: *const i32| -> PairI32ValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<_, LazySynthThreeWayComparatorI32I32Void>(this, __key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_2::<*const i32, *const i32, _, _, unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, _>(this, *__args2, *__args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: i32, __args2_2: i32| -> PairI32ValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_2::<*const i32, *const i32, _, _, unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, _>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<_, LazySynthThreeWayComparatorI32I32Pair>(
                        this,
                        TreeNodeI32I32ValueType::__get_value(unique_ptr_2::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_i32_map_value_compare(
        this: *mut Self,
        __src: *mut TreeNodeI32I32ValueType,
        __construct: impl Fn(
            pair<i32, i32>,
        ) -> unique_ptr_2<
            TreeNodeI32I32ValueType,
            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
        > + Copy,
    ) -> *mut TreeNodeI32I32ValueType {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, new_node = __construct(*TreeNodeI32I32ValueType::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, TreeDeleterI32I32Allocator_2>, left = <unique_ptr_2<TreeNodeI32I32ValueType, TreeDeleterI32I32Allocator_2>>::with_ptr_move(Self::__construct_from_tree_i32_map_value_compare(this, __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterI32I32Allocator_2::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeI32I32ValueType>)));
        let right = Self::__construct_from_tree_i32_map_value_compare(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*__src).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeI32I32ValueType,
        __src: *mut TreeNodeI32I32ValueType,
        __assign: impl Fn(*mut pair<i32, i32>, *const pair<i32, i32>) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeI32I32ValueType) -> *mut TreeNodeI32I32ValueType + Copy,
    ) -> *mut TreeNodeI32I32ValueType {
        if __src.is_null() {
            Self::destroy_with_nd::<_, ()>(this, __dest);
            return ptr::null_mut();
        }
        __assign(TreeNodeI32I32ValueType::__get_value(__dest), TreeNodeI32I32ValueType::__get_value(__src));
        (*__dest).__is_black = (*__src).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeI32I32ValueType =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*new_left).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).__right.is_null() {
            (*__dest).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                this,
                __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*__dest).__right),
                __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*__src).__right),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).__right.is_null() {
            let new_right: *mut TreeNodeI32I32ValueType =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*__src).__right));
            (*__dest).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*new_right).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }

    pub unsafe fn __count_unique_i32(this: *const Self, __k: *const i32) -> usize {
        let mut rt_ = Self::__root::<TreeNodeI32I32ValueType>(this);
        let comp = LazySynthThreeWayComparatorI32I32I32::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorI32I32I32::call(
                &raw const comp,
                *__k,
                *TreeNodeI32I32ValueType::__get_value(rt_),
            );
            if comp_res.__less_2() {
                rt_ =
                    __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*(rt_ as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*rt_).__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeI32MachineRepresentation {
    #[inline]
    pub unsafe fn __emplace_unique_i32(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *const i32,
    ) -> PairMachineRepresentationValueTypeI32 {
        __try_key_extraction_closure::<MachineRepresentation, _, _, _, _, _, _, _, _>(
            move |__key: *const MachineRepresentation,
                  __args2: *mut MachineRepresentation,
                  __args2_2: *const i32|
                  -> PairMachineRepresentationValueTypeI32 {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<
                    _,
                    MapValueCompareI32VoidMachineRepresentation,
                    MachineRepresentation,
                    LazySynthThreeWayComparatorI32MachineRepresentation,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32MachineRepresentation>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32MachineRepresentation, __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>>, h = Self::__construct_node_2::<MachineRepresentation, *const i32, _, _, unique_ptr_2<TreeNodeI32MachineRepresentation, __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>>, _>(this, *__args2, *__args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                PairMachineRepresentationValueTypeI32::with_u1(__tree_iterator::<__value_type<MachineRepresentation, i32>, *mut TreeNodeI32MachineRepresentation>::with___tree_node(r), inserted)
            },
            move |__args2: MachineRepresentation, __args2_2: i32| -> PairMachineRepresentationValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32MachineRepresentation, __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>>, h = Self::__construct_node_2::<MachineRepresentation, *const i32, _, _, unique_ptr_2<TreeNodeI32MachineRepresentation, __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>>, _>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<
                    _,
                    MapValueCompareI32VoidMachineRepresentation,
                    MachineRepresentation,
                    LazySynthThreeWayComparatorI32MachineRepresentationPair,
                >(
                    this,
                    TreeNodeI32MachineRepresentation::__get_value(unique_ptr_2::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32MachineRepresentation>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                PairMachineRepresentationValueTypeI32::with_u1(__tree_iterator::<__value_type<MachineRepresentation, i32>, *mut TreeNodeI32MachineRepresentation>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }
}

impl TreeI8Array {
    #[inline]
    pub unsafe fn __insert_range_unique_shuffle_key(
        this: *mut Self,
        mut __first: *const pair<ShuffleKey, array<i8, 16>>,
        __last: *const pair<ShuffleKey, array<i8, 16>>,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<TreeNodeI8Array>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(
                    &mut rt::scoped(Self::__construct_node_pair(this, __first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, TreeNodeI8Array>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(
                Self::__root::<TreeNodeI8Array>(
                this,
            )
            )));
        while __first != __last {
            __try_key_extraction_closure_3::<ShuffleKey, _, _>(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const ShuffleKey, __val: *const pair<ShuffleKey, array<i8, 16>>| {
                        if (*Self::value_comp_mut(this)).call_value(TreeNodeI8Array::__get_value(*max_node), *__key) {
                            // __key > __max_node
                            rt::scoped!(unique_ptr_2<TreeNodeI8Array, __tree_node_destructor<allocator<TreeNodeI8Array>>>, nd = Self::__construct_node_pair(this, __val));
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const nd)),
                            );
                            *max_node = unique_ptr_2::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<
                                _,
                                MapValueCompareI8ArrayVoid,
                                ShuffleKey,
                                LazySynthThreeWayComparatorI8Array,
                            >(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(unique_ptr_2<TreeNodeI8Array, __tree_node_destructor<allocator<TreeNodeI8Array>>>, nd = Self::__construct_node_pair(this, __val));
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(
                                        &raw mut nd,
                                    )),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: *const pair<ShuffleKey, array<i8, 16>>| {
                        rt::scoped!(unique_ptr_2<TreeNodeI8Array, __tree_node_destructor<allocator<TreeNodeI8Array>>>, nd = Self::__construct_node_pair(this, __val));
                        if (*Self::value_comp_mut(this)).call_pair(
                            TreeNodeI8Array::__get_value(*max_node),
                            TreeNodeI8Array::__get_value(unique_ptr_2::arrow(&raw const nd)),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const nd)),
                            );
                            *max_node = unique_ptr_2::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<
                                _,
                                MapValueCompareI8ArrayVoid,
                                ShuffleKey,
                                LazySynthThreeWayComparatorI8ArrayPair,
                            >(
                                this,
                                TreeNodeI8Array::__get_value(unique_ptr_2::arrow(&raw const nd)),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(
                                        &raw mut nd,
                                    )),
                                );
                            }
                        }
                    }
                },
                __first,
            );
            __first = __first.add(1);
        }
    }
}

impl __tree<string, LengthThenLex, allocator<string>> {
    #[inline]
    pub unsafe fn __insert_range_unique_string_tree_const_iterator(
        this: *mut Self,
        mut __first: __tree_const_iterator<string, *mut __tree_node<string, string>>,
        __last: __tree_const_iterator<string, *mut __tree_node<string, string>>,
    ) {
        if eq_tree_const_iterator(__first, __last) {
            return;
        }
        if Self::__root::<__tree_node<string, string>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrStringTreeNode::release(
                    &mut rt::scoped(Self::__construct_node_5(
                        this,
                        __tree_const_iterator::deref::<string>(&raw const __first),
                    ))
                    .0,
                )),
            );
            __tree_const_iterator::inc(&raw mut __first);
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, __tree_node<string, string>>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(Self::__root::<
                __tree_node<string, string>,
            >(
                this
            ))));
        while ne_tree_const_iterator(__first, __last) {
            __try_key_extraction_closure_3::<string, _, *const string>(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const string, __val: *const string| {
                        if (*Self::value_comp_mut(this)).call(__tree_node::__get_value(*max_node), __key) {
                            // __key > __max_node
                            rt::scoped!(UniquePtrStringTreeNode, nd = Self::__construct_node_5(this, __val));
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrStringTreeNode::get(
                                    &raw const nd,
                                )),
                            );
                            *max_node = UniquePtrStringTreeNode::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                                string,
                                __lazy_synth_three_way_comparator_2<LengthThenLex, string>,
                                LengthThenLex,
                                string,
                            >(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(UniquePtrStringTreeNode, nd = Self::__construct_node_5(this, __val));
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(
                                        UniquePtrStringTreeNode::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: *const string| {
                        rt::scoped!(UniquePtrStringTreeNode, nd = Self::__construct_node_5(this, __val));
                        if (*Self::value_comp_mut(this)).call(
                            __tree_node::__get_value(*max_node),
                            __tree_node::__get_value(UniquePtrStringTreeNode::arrow(&raw const nd)),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrStringTreeNode::get(
                                    &raw const nd,
                                )),
                            );
                            *max_node = UniquePtrStringTreeNode::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                                string,
                                __lazy_synth_three_way_comparator_2<LengthThenLex, string>,
                                LengthThenLex,
                                string,
                            >(
                                this,
                                __tree_node::__get_value(UniquePtrStringTreeNode::arrow(&raw const nd)),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(
                                        UniquePtrStringTreeNode::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                __tree_const_iterator::deref::<string>(&raw const __first),
            );
            __tree_const_iterator::inc(&raw mut __first);
        }
    }
}

impl __tree<PositionTableEntry, PositionTableEntryComparer, allocator<PositionTableEntry>> {
    #[inline]
    pub unsafe fn __insert_range_unique_position_table_entry(
        this: *mut Self,
        mut __first: __wrap_iter<*const PositionTableEntry>,
        __last: __wrap_iter<*const PositionTableEntry>,
    ) {
        if eq_wrap_iter_wrap_iter(__first, __last) {
            return;
        }
        if Self::__root::<__tree_node<PositionTableEntry, PositionTableEntry>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrPositionTableEntry::release(
                    &mut rt::scoped(Self::__construct_node::<
                        *const PositionTableEntry,
                        __tree_node<PositionTableEntry, PositionTableEntry>,
                    >(this, *__first.deref()))
                    .0,
                )),
            );
            __wrap_iter::<*const PositionTableEntry>::inc(&raw mut __first);
        }
        let mut max_node = __static_fancy_pointer_cast::<_, __tree_node<PositionTableEntry, PositionTableEntry>>(
            __tree_max(__static_fancy_pointer_cast::<_, __tree_node_base>(Self::__root::<
                __tree_node<PositionTableEntry, PositionTableEntry>,
            >(this))),
        );
        while !eq_wrap_iter_wrap_iter(__first, __last) {
            __try_key_extraction_closure_3::<PositionTableEntry, _, _>(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const PositionTableEntry, __val: *const PositionTableEntry| {
                        if (*Self::value_comp_mut(this)).call(*__tree_node::__get_value(*max_node), *__key) {
                            // __key > __max_node
                            rt::scoped!(
                                UniquePtrPositionTableEntry,
                                nd = Self::__construct_node::<
                                    *const PositionTableEntry,
                                    __tree_node<PositionTableEntry, PositionTableEntry>,
                                >(this, *__val)
                            );
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrPositionTableEntry::get(
                                    &raw const nd,
                                )),
                            );
                            *max_node = UniquePtrPositionTableEntry::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                                PositionTableEntry,
                                __lazy_synth_three_way_comparator_2<PositionTableEntryComparer, PositionTableEntry>,
                                PositionTableEntryComparer,
                                PositionTableEntry,
                            >(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(
                                    UniquePtrPositionTableEntry,
                                    nd = Self::__construct_node::<
                                        *const PositionTableEntry,
                                        __tree_node<PositionTableEntry, PositionTableEntry>,
                                    >(this, *__val)
                                );
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(
                                        UniquePtrPositionTableEntry::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: PositionTableEntry| {
                        rt::scoped!(
                            UniquePtrPositionTableEntry,
                            nd = Self::__construct_node::<
                                *const PositionTableEntry,
                                __tree_node<PositionTableEntry, PositionTableEntry>,
                            >(this, __val)
                        );
                        if (*Self::value_comp_mut(this)).call(
                            *__tree_node::__get_value(*max_node),
                            *__tree_node::__get_value(UniquePtrPositionTableEntry::arrow(&raw const nd)),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrPositionTableEntry::get(
                                    &raw const nd,
                                )),
                            );
                            *max_node = UniquePtrPositionTableEntry::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                                PositionTableEntry,
                                __lazy_synth_three_way_comparator_2<PositionTableEntryComparer, PositionTableEntry>,
                                PositionTableEntryComparer,
                                PositionTableEntry,
                            >(
                                this,
                                __tree_node::__get_value(UniquePtrPositionTableEntry::arrow(&raw const nd)),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(
                                        UniquePtrPositionTableEntry::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                __first.deref(),
            );
            __wrap_iter::<*const PositionTableEntry>::inc(&raw mut __first);
        }
    }
}

impl TreeI8CharTraitsString {
    #[inline]
    pub unsafe fn __assign_value_string(__lhs: *mut string, __rhs: *const string) {
        string::assign_str_str_2(__lhs, __rhs);
    }

    #[inline]
    pub unsafe fn __construct_from_tree_string_less(
        this: *mut Self,
        __src: *mut __tree_node<string, string>,
        __construct: impl Fn(*const string) -> UniquePtrStringTreeNode + Copy,
    ) -> *mut __tree_node<string, string> {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(UniquePtrStringTreeNode, new_node = __construct(__tree_node::__get_value(__src)));
        rt::scoped!(
            unique_ptr_2<__tree_node<string, string>, TreeDeleterI8CharTraitsString>,
            left = <unique_ptr_2<__tree_node<string, string>, TreeDeleterI8CharTraitsString>>::with_ptr_move(
                Self::__construct_from_tree_string_less(
                    this,
                    __static_fancy_pointer_cast::<_, __tree_node<string, string>>(
                        (*(__src as *mut __tree_end_node)).__left
                    ),
                    __construct
                ),
                TreeDeleterI8CharTraitsString::new(
                    &raw mut (*this).__begin_node as *mut allocator<__tree_node<string, string>>
                )
            )
        );
        let right = Self::__construct_from_tree_string_less(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<string, string>>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = UniquePtrStringTreeNode::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut __tree_node<string, string>,
        __src: *mut __tree_node<string, string>,
        __assign: impl Fn(*mut string, *const string) + Copy,
        __construct_subtree: impl Fn(*mut __tree_node<string, string>) -> *mut __tree_node<string, string> + Copy,
    ) -> *mut __tree_node<string, string> {
        if __src.is_null() {
            Self::destroy_with_nd::<_, ()>(this, __dest);
            return ptr::null_mut();
        }
        __assign(__tree_node::__get_value(__dest), __tree_node::__get_value(__src));
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, __tree_node<string, string>>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<_, __tree_node<string, string>>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut __tree_node<string, string> =
                __construct_subtree(__static_fancy_pointer_cast::<_, __tree_node<string, string>>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, __tree_node<string, string>>(
                        (*(__dest as *mut __tree_node_base)).__right,
                    ),
                    __static_fancy_pointer_cast::<_, __tree_node<string, string>>(
                        (*(__src as *mut __tree_node_base)).__right,
                    ),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right: *mut __tree_node<string, string> =
                __construct_subtree(__static_fancy_pointer_cast::<_, __tree_node<string, string>>(
                    (*(__src as *mut __tree_node_base)).__right,
                ));
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut __tree_node<string, string>,
        __src: *mut __tree_node<string, string>,
    ) -> *mut __tree_node<string, string> {
        Self::__assign_from_tree(
            this,
            __dest,
            __src,
            |__lhs: *mut string, __rhs: *const string| {
                Self::__assign_value_string(__lhs, __rhs);
            },
            move |__nd: *mut __tree_node<string, string>| {
                Self::__copy_construct_tree::<_, *const string, UniquePtrStringTreeNode>(this, __nd)
            },
        )
    }

    pub unsafe fn assign(this: *mut Self, __t: *const Self) -> *mut Self {
        if this as *const Self == __t {
            return this;
        }
        less::assign(Self::value_comp_mut(this), *Self::value_comp(__t));
        if (*this).__size != 0 {
            *Self::__root_ptr(this) = __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__copy_assign_tree(
                this,
                Self::__root::<__tree_node<string, string>>(this),
                Self::__root::<__tree_node<string, string>>(__t),
            ));
        } else {
            *Self::__root_ptr(this) =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__copy_construct_tree::<
                    _,
                    *const string,
                    UniquePtrStringTreeNode,
                >(
                    this,
                    Self::__root::<__tree_node<string, string>>(__t),
                ));
            if !Self::__root::<__tree_node<string, string>>(this).is_null() {
                (*(Self::__root::<__tree_node<string, string>>(this) as *mut __tree_node_base)).__parent =
                    Self::__end_node_mut(this);
            }
        }
        (*this).__begin_node = if !(*Self::__end_node_mut(this)).__left.is_null() {
            __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min((*Self::__end_node_mut(this)).__left))
        } else {
            Self::__end_node_mut(this)
        };
        (*this).__size = Self::size(__t);
        this
    }
}

impl TreeI32I32Allocator {
    #[inline]
    pub unsafe fn __construct_from_tree_i32_less(
        this: *mut Self,
        __src: *mut __tree_node_2<i32>,
        __construct: impl Fn(i32) -> UniquePtrI32TreeNodeAllocator + Copy,
    ) -> *mut __tree_node_2<i32> {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(UniquePtrI32TreeNodeAllocator, new_node = __construct(*__tree_node_2::__get_value(__src)));
        rt::scoped!(
            unique_ptr_2<__tree_node_2<i32>, TreeDeleterI32I32Allocator>,
            left = <unique_ptr_2<__tree_node_2<i32>, TreeDeleterI32I32Allocator>>::with_ptr_move(
                Self::__construct_from_tree_i32_less(
                    this,
                    __static_fancy_pointer_cast::<_, __tree_node_2<i32>>((*(__src as *mut __tree_end_node)).__left),
                    __construct
                ),
                TreeDeleterI32I32Allocator::new(&raw mut (*this).__begin_node as *mut allocator<__tree_node_2<i32>>)
            )
        );
        let right = Self::__construct_from_tree_i32_less(
            this,
            __static_fancy_pointer_cast::<_, __tree_node_2<i32>>((*__src).__right),
            __construct,
        );
        let new_node_ptr = UniquePtrI32TreeNodeAllocator::release(&raw mut new_node);
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    pub unsafe fn __find_equal_tree_const_iterator_i32(
        this: *mut Self,
        __hint: __tree_const_iterator<i32, *mut __tree_node_2<i32>>,
        __dummy: *mut *mut __tree_node_base,
        __v: *const i32,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if eq_tree_const_iterator(
            __hint,
            __tree_const_iterator::from___tree_iterator(Self::end_mut::<__tree_node_2<i32>>(this)),
        ) || (*Self::value_comp_mut(this)).call_i32(*__v, *__tree_const_iterator::deref::<i32>(&raw const __hint))
        {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if eq_tree_const_iterator(
                prior,
                __tree_const_iterator::from___tree_iterator(Self::begin_mut::<__tree_node_2<i32>>(this)),
            ) || {
                let object = Self::value_comp_mut(this) as *const less<i32>;
                let p = __tree_const_iterator::deref::<i32>(__tree_const_iterator::dec(&raw mut prior));
                (*object).call_i32(*p, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr).__left.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__hint.__ptr).__left);
                }
                return pair::with_u1(
                    prior.__ptr,
                    &raw mut (*__static_fancy_pointer_cast::<_, __tree_node_2<i32>>(prior.__ptr)).__right,
                );
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_mut(this, __v);
        }
        if (*Self::value_comp_mut(this)).call_i32(*__tree_const_iterator::deref::<i32>(&raw const __hint), *__v) {
            // check after
            // *__hint < __v
            let next = iterator::next(__hint, 1);
            if eq_tree_const_iterator(
                next,
                __tree_const_iterator::from___tree_iterator(Self::end_mut::<__tree_node_2<i32>>(this)),
            ) || (*Self::value_comp_mut(this)).call_i32(*__v, *__tree_const_iterator::deref::<i32>(&raw const next))
            {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator::__get_np(&raw const __hint)).__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        &raw mut (*__static_fancy_pointer_cast::<_, __tree_node_2<i32>>(__hint.__ptr)).__right,
                    );
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<_, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

impl TreeI32I32ZoneAllocator {
    #[inline]
    pub unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut TreeNodeI32I32ValueType,
        __construct: impl Fn(
            *const pair<i32, i32>,
        ) -> unique_ptr_2<
            TreeNodeI32I32ValueType,
            __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
        > + Copy,
    ) -> *mut TreeNodeI32I32ValueType {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>>, new_node = __construct(TreeNodeI32I32ValueType::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, TreeDeleterI32I32ZoneAllocator>, left = <unique_ptr_2<TreeNodeI32I32ValueType, TreeDeleterI32I32ZoneAllocator>>::with_ptr_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterI32I32ZoneAllocator::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*__src).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeI32I32ValueType,
        __src: *mut TreeNodeI32I32ValueType,
        __assign: impl Fn(*mut pair<i32, i32>, *const pair<i32, i32>) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeI32I32ValueType) -> *mut TreeNodeI32I32ValueType + Copy,
    ) -> *mut TreeNodeI32I32ValueType {
        if __src.is_null() {
            Self::destroy_with_nd_2(this, __dest);
            return ptr::null_mut();
        }
        __assign(TreeNodeI32I32ValueType::__get_value(__dest), TreeNodeI32I32ValueType::__get_value(__src));
        (*__dest).__is_black = (*__src).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeI32I32ValueType =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*new_left).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).__right.is_null() {
            (*__dest).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                this,
                __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*__dest).__right),
                __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*__src).__right),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).__right.is_null() {
            let new_right: *mut TreeNodeI32I32ValueType =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*__src).__right));
            (*__dest).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*new_right).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }
}

impl TreeU32I32ZoneAllocator {
    #[inline]
    pub unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut TreeNodeU32I32,
        __construct: impl Fn(
            *const pair<i32, u32>,
        ) -> unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>>
        + Copy,
    ) -> *mut TreeNodeU32I32 {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>>, new_node = __construct(TreeNodeU32I32::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeU32I32, TreeDeleterU32I32ZoneAllocator>, left = <unique_ptr_2<TreeNodeU32I32, TreeDeleterU32I32ZoneAllocator>>::with_ptr_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<_, TreeNodeU32I32>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterU32I32ZoneAllocator::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeU32I32>((*__src).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeU32I32,
        __src: *mut TreeNodeU32I32,
        __assign: impl Fn(*mut pair<i32, u32>, *const pair<i32, u32>) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeU32I32) -> *mut TreeNodeU32I32 + Copy,
    ) -> *mut TreeNodeU32I32 {
        if __src.is_null() {
            Self::destroy_with_nd_2(this, __dest);
            return ptr::null_mut();
        }
        __assign(TreeNodeU32I32::__get_value(__dest), TreeNodeU32I32::__get_value(__src));
        (*__dest).__is_black = (*__src).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeU32I32>((*(__dest as *mut __tree_end_node)).__left),
                    __static_fancy_pointer_cast::<_, TreeNodeU32I32>((*(__src as *mut __tree_end_node)).__left),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeU32I32 = __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeU32I32>(
                (*(__src as *mut __tree_end_node)).__left,
            ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*new_left).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).__right.is_null() {
            (*__dest).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                this,
                __static_fancy_pointer_cast::<_, TreeNodeU32I32>((*__dest).__right),
                __static_fancy_pointer_cast::<_, TreeNodeU32I32>((*__src).__right),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).__right.is_null() {
            let new_right: *mut TreeNodeU32I32 =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeU32I32>((*__src).__right));
            (*__dest).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*new_right).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }
}

impl TreeI32U32 {
    #[inline]
    pub unsafe fn __construct_from_tree_u32(
        this: *mut Self,
        __src: *mut TreeNodeI32U32,
        __construct: impl Fn(
            pair<u32, i32>,
        ) -> unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>>
        + Copy,
    ) -> *mut TreeNodeI32U32 {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>>, new_node = __construct(*TreeNodeI32U32::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeI32U32, TreeDeleterI32U32>, left = <unique_ptr_2<TreeNodeI32U32, TreeDeleterI32U32>>::with_ptr_move(Self::__construct_from_tree_u32(this, __static_fancy_pointer_cast::<_, TreeNodeI32U32>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterI32U32::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeI32U32>)));
        let right = Self::__construct_from_tree_u32(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeI32U32>((*__src).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeI32U32,
        __src: *mut TreeNodeI32U32,
        __assign: impl Fn(*mut pair<u32, i32>, *const pair<u32, i32>) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeI32U32) -> *mut TreeNodeI32U32 + Copy,
    ) -> *mut TreeNodeI32U32 {
        if __src.is_null() {
            Self::destroy_with_nd::<_, ()>(this, __dest);
            return ptr::null_mut();
        }
        __assign(TreeNodeI32U32::__get_value(__dest), TreeNodeI32U32::__get_value(__src));
        (*__dest).__is_black = (*__src).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeI32U32>((*(__dest as *mut __tree_end_node)).__left),
                    __static_fancy_pointer_cast::<_, TreeNodeI32U32>((*(__src as *mut __tree_end_node)).__left),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeI32U32 = __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeI32U32>(
                (*(__src as *mut __tree_end_node)).__left,
            ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*new_left).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).__right.is_null() {
            (*__dest).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                this,
                __static_fancy_pointer_cast::<_, TreeNodeI32U32>((*__dest).__right),
                __static_fancy_pointer_cast::<_, TreeNodeI32U32>((*__src).__right),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).__right.is_null() {
            let new_right: *mut TreeNodeI32U32 =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeI32U32>((*__src).__right));
            (*__dest).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*new_right).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }
}

impl TreeInterpreterStateKey {
    #[inline]
    pub unsafe fn __construct_from_tree_interpreter_state_key(
        this: *mut Self,
        __src: *mut TreeNodeInterpreterStateKey,
        __construct: impl Fn(
            *const pair<InterpreterStateKey, InterpreterStateKey>,
        ) -> unique_ptr_2<
            TreeNodeInterpreterStateKey,
            __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>,
        > + Copy,
    ) -> *mut TreeNodeInterpreterStateKey {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeInterpreterStateKey, __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>>, new_node = __construct(TreeNodeInterpreterStateKey::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeInterpreterStateKey, TreeDeleterInterpreterStateKey>, left = <unique_ptr_2<TreeNodeInterpreterStateKey, TreeDeleterInterpreterStateKey>>::with_ptr_move(Self::__construct_from_tree_interpreter_state_key(this, __static_fancy_pointer_cast::<_, TreeNodeInterpreterStateKey>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterInterpreterStateKey::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeInterpreterStateKey>)));
        let right = Self::__construct_from_tree_interpreter_state_key(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeInterpreterStateKey>((*__src).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }
}

impl __tree<RuneRange, RuneRangeLess, allocator<RuneRange>> {
    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_mut(
        this: *mut Self,
        __v: *const RuneRange,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<__tree_node_2<RuneRange>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp_mut(this);
        let comp = __lazy_synth_three_way_comparator_2::<RuneRangeLess, RuneRange>::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_2::call(&raw const comp, __v, __tree_node_2::__get_value(nd));
            if __lazy_compare_result::__less(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<RuneRange>>((*(nd as *mut __tree_end_node)).__left);
            } else if __lazy_compare_result::__greater(&raw const comp_res) {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<RuneRange>>((*nd).__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl TreeI32MoveOnlyType {
    pub unsafe fn __find_equal_mut_i32(
        this: *mut Self,
        __v: *const i32,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<TreeNodeI32MoveOnlyType>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent(*Self::value_comp_mut(this));
        let comp = LazySynthThreeWayComparatorI32MoveOnlyType::new(&raw const transparent);
        loop {
            let comp_res = LazySynthThreeWayComparatorI32MoveOnlyType::call_2(
                &raw const comp,
                *__v,
                TreeNodeI32MoveOnlyType::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<_, TreeNodeI32MoveOnlyType>((*(nd as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<_, TreeNodeI32MoveOnlyType>((*nd).__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_i32_pair(
        this: *mut Self,
        __v: *const pair<i32, MoveOnlyType<i32>>,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<TreeNodeI32MoveOnlyType>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent(*Self::value_comp_mut(this));
        let comp = LazySynthThreeWayComparatorI32MoveOnlyTypePair::new(&raw const transparent);
        loop {
            let comp_res = LazySynthThreeWayComparatorI32MoveOnlyTypePair::call(
                &raw const comp,
                __v,
                TreeNodeI32MoveOnlyType::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<_, TreeNodeI32MoveOnlyType>((*(nd as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<_, TreeNodeI32MoveOnlyType>((*nd).__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_i32_value_type(
        this: *mut Self,
        __args: *mut pair<i32, MoveOnlyType<i32>>,
    ) -> unique_ptr_2<TreeNodeI32MoveOnlyType, __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeI32MoveOnlyType>>(this);
        let mut h = <unique_ptr_2<TreeNodeI32MoveOnlyType, __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>>>::with_ptr_move(allocator_traits::allocate::<TreeNodeI32MoveOnlyType>(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_i32_value_type(unique_ptr_2::deref(&raw const h), *na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeI32String {
    pub unsafe fn __construct_node_string_value_type_i32_string(
        this: *mut Self,
        __args: *mut pair<string, i32>,
    ) -> unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeI32String>>(this);
        let mut h =
            <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::with_ptr_move(
                allocator_traits::allocate::<TreeNodeI32String>(na, 1),
                __tree_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_value_type(unique_ptr_2::deref(&raw const h), *na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeCapturedOperation {
    pub unsafe fn __construct_node_string_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<TreeNodeCapturedOperation, __tree_node_destructor<allocator<TreeNodeCapturedOperation>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeCapturedOperation>>(this);
        let mut h = <unique_ptr_2<
            TreeNodeCapturedOperation,
            __tree_node_destructor<allocator<TreeNodeCapturedOperation>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<TreeNodeCapturedOperation>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_tuple_string(unique_ptr_2::deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_string_value_type_captured_operation(
        this: *mut Self,
        __args: *mut pair<string, CapturedOperation>,
    ) -> unique_ptr_2<TreeNodeCapturedOperation, __tree_node_destructor<allocator<TreeNodeCapturedOperation>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeCapturedOperation>>(this);
        let mut h = <unique_ptr_2<
            TreeNodeCapturedOperation,
            __tree_node_destructor<allocator<TreeNodeCapturedOperation>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<TreeNodeCapturedOperation>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_value_type_2(unique_ptr_2::deref(&raw const h), *na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeUsizeMoveOnlyType {
    pub unsafe fn __construct_node_usize(
        this: *mut Self,
        __args: *mut pair<usize, MoveOnlyType<usize>>,
    ) -> unique_ptr_2<TreeNodeUsizeMoveOnlyType, __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeUsizeMoveOnlyType>>(this);
        let mut h = <unique_ptr_2<
            TreeNodeUsizeMoveOnlyType,
            __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<TreeNodeUsizeMoveOnlyType>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_value_type_pair_2::<_, _, _, allocator<TreeNodeUsizeMoveOnlyType>>(
            unique_ptr_2::deref(&raw const h),
            *na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2 {
    pub unsafe fn __count_multi(this: *const Self, __k: *const *const AstRawString) -> usize {
        let mut result = Self::__end_node(this);
        let mut rt_ = Self::__root::<TreeNodeSourceTextModuleDescriptorEntry_2>(this);
        let comp = LazySynthThreeWayComparatorSourceTextModuleDescriptorEntry_2::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorSourceTextModuleDescriptorEntry_2::call(
                &raw const comp,
                __k,
                TreeNodeSourceTextModuleDescriptorEntry_2::__get_value(rt_),
            );
            if __lazy_compare_result::<AstRawStringComparer, *const AstRawString>::__less_2(&raw const comp_res) {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if __lazy_compare_result::<AstRawStringComparer, *const AstRawString>::__greater_2(
                &raw const comp_res,
            ) {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return distance_tree_const_iterator(
                    Self::__lower_bound_multi_ast_raw_string(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                            (*(rt_ as *mut __tree_end_node)).__left,
                        ),
                        __static_fancy_pointer_cast::<_, __tree_end_node>(rt_),
                    ),
                    Self::__upper_bound_multi_ast_raw_string(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                            (*(rt_ as *mut __tree_node_base)).__right,
                        ),
                        result,
                    ),
                ) as usize;
            }
        }
        0
    }

    pub unsafe fn __lower_bound_multi_ast_raw_string(
        this: *const Self,
        __v: *const *const AstRawString,
        mut __root: *mut TreeNodeSourceTextModuleDescriptorEntry_2,
        mut __result: *mut __tree_end_node,
    ) -> __tree_const_iterator<
        __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry_2,
    > {
        while !__root.is_null() {
            if !MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2::call_value(
                Self::value_comp(this),
                *TreeNodeSourceTextModuleDescriptorEntry_2::__get_value(__root),
                *__v,
            ) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        __tree_const_iterator::with_void(__result)
    }

    pub unsafe fn __upper_bound_multi_ast_raw_string(
        this: *const Self,
        __v: *const *const AstRawString,
        mut __root: *mut TreeNodeSourceTextModuleDescriptorEntry_2,
        mut __result: *mut __tree_end_node,
    ) -> __tree_const_iterator<
        __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry_2,
    > {
        while !__root.is_null() {
            if MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2::call_value_value(
                Self::value_comp(this),
                *__v,
                *TreeNodeSourceTextModuleDescriptorEntry_2::__get_value(__root),
            ) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        __tree_const_iterator::with_void(__result)
    }

    pub unsafe fn __equal_range_multi_ast_raw_string(
        this: *const Self,
        __k: *const *const AstRawString,
    ) -> PairAstRawStringTreeConstIterator {
        let mut result = Self::__end_node(this);
        let mut rt_ = Self::__root::<TreeNodeSourceTextModuleDescriptorEntry_2>(this);
        let comp = LazySynthThreeWayComparatorSourceTextModuleDescriptorEntry_2::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorSourceTextModuleDescriptorEntry_2::call(
                &raw const comp,
                __k,
                TreeNodeSourceTextModuleDescriptorEntry_2::__get_value(rt_),
            );
            if __lazy_compare_result::<AstRawStringComparer, *const AstRawString>::__less_2(&raw const comp_res) {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if __lazy_compare_result::<AstRawStringComparer, *const AstRawString>::__greater_2(
                &raw const comp_res,
            ) {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return PairAstRawStringTreeConstIterator::with_u1(
                    Self::__lower_bound_multi_ast_raw_string(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                            (*(rt_ as *mut __tree_end_node)).__left,
                        ),
                        __static_fancy_pointer_cast::<_, __tree_end_node>(rt_),
                    ),
                    Self::__upper_bound_multi_ast_raw_string(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                            (*(rt_ as *mut __tree_node_base)).__right,
                        ),
                        result,
                    ),
                );
            }
        }
        PairAstRawStringTreeConstIterator::with_u1(
            __tree_const_iterator::<
                __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
                *mut TreeNodeSourceTextModuleDescriptorEntry_2,
            >::with_void(result),
            __tree_const_iterator::<
                __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
                *mut TreeNodeSourceTextModuleDescriptorEntry_2,
            >::with_void(result),
        )
    }
}

impl TreeNodeNodeAllocator {
    pub unsafe fn __count_multi(this: *const Self, __k: *const *mut Node) -> usize {
        let mut result = Self::__end_node(this);
        let mut rt_ = Self::__root::<__tree_node<*mut Node, *mut Node>>(this);
        let comp = __lazy_synth_three_way_comparator_2::<less<*mut Node>, *mut Node>::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res =
                __lazy_synth_three_way_comparator_2::call(&raw const comp, __k, __tree_node::__get_value(rt_));
            if __lazy_compare_result::__less(&raw const comp_res) {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<*mut Node, *mut Node>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if __lazy_compare_result::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<*mut Node, *mut Node>>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return distance_tree_const_iterator(
                    Self::__lower_bound_multi_node(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<_, __tree_node<*mut Node, *mut Node>>(
                            (*(rt_ as *mut __tree_end_node)).__left,
                        ),
                        __static_fancy_pointer_cast::<_, __tree_end_node>(rt_),
                    ),
                    Self::__upper_bound_multi_node(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<_, __tree_node<*mut Node, *mut Node>>(
                            (*(rt_ as *mut __tree_node_base)).__right,
                        ),
                        result,
                    ),
                ) as usize;
            }
        }
        0
    }

    pub unsafe fn __lower_bound_multi_node(
        this: *const Self,
        __v: *const *mut Node,
        mut __root: *mut __tree_node<*mut Node, *mut Node>,
        mut __result: *mut __tree_end_node,
    ) -> __tree_const_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>> {
        while !__root.is_null() {
            if !(*Self::value_comp(this)).call_ptr(*__tree_node::__get_value(__root), *__v) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, __tree_node<*mut Node, *mut Node>>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<_, __tree_node<*mut Node, *mut Node>>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        __tree_const_iterator::with_void(__result)
    }

    pub unsafe fn __upper_bound_multi_node(
        this: *const Self,
        __v: *const *mut Node,
        mut __root: *mut __tree_node<*mut Node, *mut Node>,
        mut __result: *mut __tree_end_node,
    ) -> __tree_const_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>> {
        while !__root.is_null() {
            if (*Self::value_comp(this)).call_ptr(*__v, *__tree_node::__get_value(__root)) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, __tree_node<*mut Node, *mut Node>>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<_, __tree_node<*mut Node, *mut Node>>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        __tree_const_iterator::with_void(__result)
    }
}
