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

use crate::include::v8_internal::StrongRootAllocatorUsizeTreeNode;
use crate::lib::iterator;
use crate::lib::functional::{LessVoid, less};
use crate::lib::iterator::{__wrap_iter, distance_tree_const_iterator, eq_wrap_iter_wrap_iter};
use crate::lib::map::{
    LazySynthThreeWayComparatorI32I32I32, LazySynthThreeWayComparatorI32MachineRepresentation,
    LazySynthThreeWayComparatorI32MoveOnlyType, LazySynthThreeWayComparatorI8ArrayConst,
    LazySynthThreeWayComparatorI8CharTraitsJsonValueString, LazySynthThreeWayComparatorI8CharTraitsValue,
    LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryAstRawStringComparer_2,
    MapValueCompareI32VoidMachineRepresentation, MapValueCompareI8ArrayConstVoid,
    MapValueCompareI8CharTraitsValueString, MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2,
};
use crate::lib::memory::{
    AllocatorI32ValueTypeTreeNodeI32, AllocatorStringValueTypeTreeNodeI32, AllocatorStringValueTypeTreeNodeValue,
    UniquePtrAddressRegion, UniquePtrI32TreeNodeI32TreeNodeAllocatorTreeNodeDestructor,
    UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor,
    UniquePtrI32ValueTypeTreeNodeI32MoveOnlyType, UniquePtrInterpreterStateKey,
    UniquePtrMachineRepresentationValueTypeTreeNodeI32,
    UniquePtrOpIndexTreeNodeOpIndexTreeNodeAllocatorTreeNodeDestructor, UniquePtrPositionTableEntry,
    UniquePtrShuffleKey, UniquePtrStringTreeNode, UniquePtrStringValueTypeTreeNodeI32,
    UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor,
    UniquePtrUsizeTreeNodeUsizeTreeNodeStrongRootAllocatorTreeNodeDestructor, __construct_at_ref_tree_node_ptr,
    __static_fancy_pointer_cast, allocator, allocator_traits, unique_ptr_2,
};
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2, TreeConstIteratorI32, TreeConstIteratorNodePtr,
    TreeConstIteratorStringBasicString, TreeConstIteratorStringValueTypeValue, TreeCopyAssignTreeClosureI8,
    TreeCopyAssignTreeClosureI8_2, TreeCopyConstructTreeClosureInterpreterStateKey, TreeEmplaceHintUniqueClosureString,
    TreeEmplaceHintUniqueClosureString_2, TreeEmplaceUniqueClosureI32I32MapValueCompareI32,
    TreeEmplaceUniqueClosureI32I32MapValueCompareI32_6, TreeEmplaceUniqueClosureI32MachineRepresentation,
    TreeEmplaceUniqueClosureI32MachineRepresentation_2, TreeI32I32Allocator, TreeI32I32PairAllocator,
    TreeI32MachineRepresentation, TreeI32MoveOnlyType, TreeI32String, TreeI8ArrayConst, TreeI8CharTraitsLengthThenLex,
    TreeI8CharTraitsString, TreeInsertRangeUniqueClosureAddressRegion, TreeInsertRangeUniqueClosureI32PairPtr,
    TreeInsertRangeUniqueClosureI32Ptr, TreeInsertRangeUniqueClosureMachineRepresentation,
    TreeInsertRangeUniqueClosureOpIndex, TreeInsertRangeUniqueClosurePositionTableEntry,
    TreeInsertRangeUniqueClosurePositionTableEntry_2, TreeInsertRangeUniqueClosureShuffleKey,
    TreeInsertRangeUniqueClosureStringTreeConstIterator, TreeInsertRangeUniqueClosureStringTreeConstIterator_2,
    TreeInsertRangeUniqueClosureUsizePtr, TreeInterpreterStateKey, TreeIteratorI32I32ValueType,
    TreeIteratorI32MachineRepresentation, TreeIteratorValue, TreeJsonValue, TreeNodeI32I32,
    TreeNodeI32MachineRepresentation, TreeNodeI8CharTraitsString, TreeNodeInterpreterStateKey,
    TreeNodePtrNodePtrAllocator, TreeNodeSourceTextModuleDescriptorEntry_2, TreeOpIndexOpIndexAllocator,
    TreePositionTableEntryComparer, TreeRuneRangeLess, TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2,
    TreeStartAddressLess, TreeStringBasicStringCrashKeyId, TreeTreeDeleterInterpreterStateKey,
    TreeTreeDeleterUsizeUsizeStrongRootAllocator, TreeTreeDeleterValue, TreeUsizeUsizeAllocator,
    TreeUsizeUsizeStrongRootAllocator, TreeValueString, __tree_end_node, __tree_max, __tree_min, __tree_node,
    __tree_node_2, __tree_node_base, __tree_node_destructor, eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::type_traits::__as_transparent;
use crate::lib::utility::{
    LazyCompareResultNode, LazySynthThreeWayComparatorNodePtr,
    LazySynthThreeWayComparatorStringBasicStringLengthThenLex, PairCrashKeyId, PairI32ConstI32MoveOnlyType,
    PairShuffleKey, PairStringBasicStringConstI32, PairStringBasicStringConstJsonValue,
    PairStringBasicStringConstValue, __lazy_compare_result, __lazy_synth_three_way_comparator,
    __try_key_extraction_insert_range_unique_closure, pair,
};
use crate::opaque::{
    ValueTypeI32MoveOnlyType, ValueTypeI32String, ValueTypeI8, ValueTypeJsonValue,
    ValueTypeStringBasicStringCrashKeyId, ValueTypeValue, __value_type,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstRawStringComparer, SourceTextModuleDescriptorEntry};
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
use crate::test_::unittests::copies::lib::memory::{
    __construct_at_i32___value_type___tree_node_ptr, __construct_at_string___value_type___tree_node_ptr,
};
use crate::test_::unittests::copies::lib::utility::{
    __try_key_extraction_i32, __try_key_extraction_machine_representation, __try_key_extraction_string,
};
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
use crate::third_party::re2::src::re2::prefilter::LengthThenLex;
use crate::third_party::re2::src::re2::regexp::{RuneRange, RuneRangeLess};

impl __tree_node_2<ValueTypeI32MoveOnlyType, PairI32ConstI32MoveOnlyType> {
    #[inline]
    pub unsafe fn construct_i32___value_type(
        this: *mut Self,
        __na: AllocatorI32ValueTypeTreeNodeI32,
        __args: *mut PairI32ConstI32MoveOnlyType,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<AllocatorI32ValueTypeTreeNodeI32>::construct_ref_4::<
            AllocatorI32ValueTypeTreeNodeI32,
            PairI32ConstI32MoveOnlyType,
            *mut PairI32ConstI32MoveOnlyType,
            0,
            0,
        >(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node<ValueTypeI32String, PairStringBasicStringConstI32> {
    #[inline]
    pub unsafe fn construct_string___value_type(
        this: *mut Self,
        __na: AllocatorStringValueTypeTreeNodeI32,
        __args: *mut PairStringBasicStringConstI32,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<AllocatorStringValueTypeTreeNodeI32>::construct_string_pair_move_allocator_ref::<i32>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __tree_node_destructor<AllocatorStringValueTypeTreeNodeValue> {
    #[inline]
    pub unsafe fn call_string___value_type___tree_node_allocator(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeValue, PairStringBasicStringConstValue>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<AllocatorStringValueTypeTreeNodeValue>::destroy_string_pair_2(
                *(*this).__na,
                __tree_node::<ValueTypeValue, PairStringBasicStringConstValue>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<AllocatorStringValueTypeTreeNodeValue>::deallocate::<
                __tree_node<ValueTypeValue, PairStringBasicStringConstValue>,
            >((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<StrongRootAllocatorUsizeTreeNode> {
    #[inline]
    pub unsafe fn call_usize(this: *mut Self, __p: *mut __tree_node<usize, usize>) {
        if !__p.is_null() {
            allocator_traits::<StrongRootAllocatorUsizeTreeNode>::deallocate_strong_root_allocator_ref(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl TreeTreeDeleterValue {
    #[inline]
    pub unsafe fn call_value(
        this: *mut Self,
        __ptr: *mut __tree_node<ValueTypeValue, PairStringBasicStringConstValue>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_value(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeValue, PairStringBasicStringConstValue>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<AllocatorStringValueTypeTreeNodeValue>::destroy_string_pair_2(
            *(*this).__alloc,
            __tree_node::<ValueTypeValue, PairStringBasicStringConstValue>::__get_value(__ptr),
        );
        allocator_traits::<AllocatorStringValueTypeTreeNodeValue>::deallocate::<
            __tree_node<ValueTypeValue, PairStringBasicStringConstValue>,
        >((*this).__alloc, __ptr, 1);
        Self::call_value(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeValue, PairStringBasicStringConstValue>>(
                right,
            ),
        );
    }
}

impl TreeTreeDeleterUsizeUsizeStrongRootAllocator {
    #[inline]
    pub unsafe fn call_usize(this: *mut Self, __ptr: *mut __tree_node<usize, usize>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_usize(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<usize, usize>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<StrongRootAllocatorUsizeTreeNode>::deallocate_strong_root_allocator_ref(
            (*this).__alloc,
            __ptr,
            1,
        );
        Self::call_usize(this, __static_fancy_pointer_cast::<__tree_node_base, __tree_node<usize, usize>>(right));
    }
}

impl TreeUsizeUsizeStrongRootAllocator {
    #[inline]
    pub unsafe fn construct_from_usize(this: *mut Self, __a: *const StrongRootAllocatorUsize) {
        (*this).__begin_node = std::ptr::null_mut::<__tree_end_node>();
        (*this).__end_node = __tree_end_node::new();
        _ = StrongRootAllocatorUsizeTreeNode::from_usize(__a);
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node(this);
    }

    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        Self::destroy_with_nd_usize(this, Self::__root::<__tree_node<usize, usize>>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_usize(this: *mut Self, __nd: *mut __tree_node<usize, usize>) {
        TreeTreeDeleterUsizeUsizeStrongRootAllocator::call_usize(
            &mut TreeTreeDeleterUsizeUsizeStrongRootAllocator::new(
                &raw mut (*this).__begin_node as *mut StrongRootAllocatorUsizeTreeNode,
            ),
            __nd,
        );
    }

    pub unsafe fn __construct_node_usize(
        this: *mut Self,
        __args: usize,
    ) -> UniquePtrUsizeTreeNodeUsizeTreeNodeStrongRootAllocatorTreeNodeDestructor {
        let na = Self::__node_alloc::<StrongRootAllocatorUsizeTreeNode>(this);
        let mut h = UniquePtrUsizeTreeNodeUsizeTreeNodeStrongRootAllocatorTreeNodeDestructor::with_p_move(
            allocator_traits::<StrongRootAllocatorUsizeTreeNode>::allocate_strong_root_allocator_ref(na, 1),
            __tree_node_destructor::<StrongRootAllocatorUsizeTreeNode>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_tree_node_ptr::<
            __tree_node<usize, usize>,
            StrongRootAllocatorUsizeTreeNode,
            usize,
            StrongRootAllocatorUsizeTreeNode,
            usize,
        >(
            UniquePtrUsizeTreeNodeUsizeTreeNodeStrongRootAllocatorTreeNodeDestructor::deref(&raw const h), *na, __args
        );
        (*UniquePtrUsizeTreeNodeUsizeTreeNodeStrongRootAllocatorTreeNodeDestructor::get_deleter(&raw mut h))
            .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeValueString {
    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) {
        Self::destroy_with_nd_value(
            this,
            Self::__root::<__tree_node<ValueTypeValue, PairStringBasicStringConstValue>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_hint_unique_string(
        this: *mut Self,
        __p: TreeConstIteratorStringValueTypeValue,
        __args: *mut PairStringBasicStringConstValue,
    ) -> pair<TreeIteratorValue, bool> {
        __try_key_extraction_string(
            TreeEmplaceHintUniqueClosureString { this_: this, __p, _of: std::marker::PhantomData },
            TreeEmplaceHintUniqueClosureString_2 { this_: this, __p, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy_with_nd_value(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeValue, PairStringBasicStringConstValue>,
    ) {
        TreeTreeDeleterValue::call_value(
            &mut TreeTreeDeleterValue::new(&raw mut (*this).__begin_node as *mut AllocatorStringValueTypeTreeNodeValue),
            __nd,
        );
    }

    pub unsafe fn __find_equal_tree_const_iterator_string(
        this: *mut Self,
        __hint: TreeConstIteratorStringValueTypeValue,
        __dummy: *mut *mut __tree_node_base,
        __v: *const basic_string<i8>,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if eq_tree_const_iterator::<ValueTypeValue, __tree_node<ValueTypeValue, PairStringBasicStringConstValue>>(
            __hint,
            TreeConstIteratorStringValueTypeValue::from___tree_iterator(Self::end::<
                __tree_node<ValueTypeValue, PairStringBasicStringConstValue>,
            >(this)),
        ) || (*Self::value_comp(this)).call_x_string(
            __v,
            TreeConstIteratorStringValueTypeValue::deref::<PairStringBasicStringConstValue>(&raw const __hint),
        ) {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if eq_tree_const_iterator::<ValueTypeValue, __tree_node<ValueTypeValue, PairStringBasicStringConstValue>>(
                prior,
                TreeConstIteratorStringValueTypeValue::from___tree_iterator(Self::begin::<
                    __tree_node<ValueTypeValue, PairStringBasicStringConstValue>,
                >(this)),
            ) || {
                let object = Self::value_comp(this) as *const MapValueCompareI8CharTraitsValueString;
                let a = TreeConstIteratorStringValueTypeValue::deref::<PairStringBasicStringConstValue>(
                    TreeConstIteratorStringValueTypeValue::dec(&raw mut prior),
                );
                (*object).call_y_string(a, __v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr).__left.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__hint.__ptr).__left);
                }
                return pair::with_u1(
                    prior.__ptr,
                    &raw mut (*__static_fancy_pointer_cast::<
                        __tree_end_node,
                        __tree_node<ValueTypeValue, PairStringBasicStringConstValue>,
                    >(prior.__ptr))
                    .base
                    .__right,
                );
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_mut_10::<basic_string<i8>, LazySynthThreeWayComparatorI8CharTraitsValue>(
                this, __v,
            );
        }
        if (*Self::value_comp(this)).call_y_string(
            TreeConstIteratorStringValueTypeValue::deref::<PairStringBasicStringConstValue>(&raw const __hint),
            __v,
        ) {
            // check after
            // *__hint < __v
            let next = iterator::next::<TreeConstIteratorStringValueTypeValue>(__hint, 1);
            if eq_tree_const_iterator::<ValueTypeValue, __tree_node<ValueTypeValue, PairStringBasicStringConstValue>>(
                next,
                TreeConstIteratorStringValueTypeValue::from___tree_iterator(Self::end::<
                    __tree_node<ValueTypeValue, PairStringBasicStringConstValue>,
                >(this)),
            ) || (*Self::value_comp(this)).call_x_string(
                __v,
                TreeConstIteratorStringValueTypeValue::deref::<PairStringBasicStringConstValue>(&raw const next),
            ) {
                // *__hint < __v < *std::next(__hint)
                if (*TreeConstIteratorStringValueTypeValue::__get_np(&raw const __hint)).base.__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        &raw mut (*__static_fancy_pointer_cast::<
                            __tree_end_node,
                            __tree_node<ValueTypeValue, PairStringBasicStringConstValue>,
                        >(__hint.__ptr))
                        .base
                        .__right,
                    );
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut_10::<basic_string<i8>, LazySynthThreeWayComparatorI8CharTraitsValue>(
                this, __v,
            );
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

impl TreeI32I32PairAllocator {
    #[inline]
    pub unsafe fn __emplace_unique_i32(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const i32,
    ) -> pair<TreeIteratorI32I32ValueType, bool> {
        __try_key_extraction_i32(
            TreeEmplaceUniqueClosureI32I32MapValueCompareI32 { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureI32I32MapValueCompareI32_6 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __count_unique_i32(this: *const Self, __k: *const i32) -> usize {
        let mut rt_ = Self::__root::<TreeNodeI32I32>(this);
        let comp = LazySynthThreeWayComparatorI32I32I32::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res =
                LazySynthThreeWayComparatorI32I32I32::call(&raw const comp, *__k, *TreeNodeI32I32::__get_value(rt_));
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32>((*rt_).__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeI32MachineRepresentation {
    #[inline]
    pub unsafe fn __emplace_unique_machine_representation(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *const i32,
    ) -> pair<TreeIteratorI32MachineRepresentation, bool> {
        __try_key_extraction_machine_representation(
            TreeEmplaceUniqueClosureI32MachineRepresentation { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureI32MachineRepresentation_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }
}

impl TreeEmplaceUniqueClosureI32I32MapValueCompareI32 {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        __key: *const i32,
        __args2: *const i32,
        __args2_3: *const i32,
    ) -> pair<TreeIteratorI32I32ValueType, bool> {
        let pair { first: __parent, second: __child } =
            TreeI32I32PairAllocator::__find_equal_mut_7((*this).this_, __key);
        let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor,
                h = TreeI32I32PairAllocator::__construct_node_2::<
                    i32,
                    i32,
                    UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor,
                    TreeNodeI32I32,
                    *const i32,
                    *const i32,
                >((*this).this_, *__args2, *__args2_3)
            );
            TreeI32I32PairAllocator::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeI32I32, __tree_node_base>(
                    UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor::get(&raw const h),
                ),
            );
            r = UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorI32I32ValueType::with_p(r), inserted)
    }
}

impl TreeEmplaceUniqueClosureI32MachineRepresentation {
    #[inline]
    pub unsafe fn call_machine_representation(
        this: *const Self,
        __key: *const MachineRepresentation,
        __args2: *mut MachineRepresentation,
        __args2_3: *const i32,
    ) -> pair<TreeIteratorI32MachineRepresentation, bool> {
        let pair { first: __parent, second: __child } = TreeI32MachineRepresentation::__find_equal_mut_11::<
            MachineRepresentation,
            MapValueCompareI32VoidMachineRepresentation,
            LazySynthThreeWayComparatorI32MachineRepresentation,
        >((*this).this_, __key);
        let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32MachineRepresentation>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrMachineRepresentationValueTypeTreeNodeI32,
                h = TreeI32MachineRepresentation::__construct_node_2::<
                    MachineRepresentation,
                    i32,
                    UniquePtrMachineRepresentationValueTypeTreeNodeI32,
                    TreeNodeI32MachineRepresentation,
                    MachineRepresentation,
                    *const i32,
                >((*this).this_, *__args2, *__args2_3)
            );
            TreeI32MachineRepresentation::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_node_base>(
                    UniquePtrMachineRepresentationValueTypeTreeNodeI32::get(&raw const h),
                ),
            );
            r = UniquePtrMachineRepresentationValueTypeTreeNodeI32::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorI32MachineRepresentation::with_p(r), inserted)
    }
}

impl TreeI8CharTraitsLengthThenLex {
    #[inline]
    pub unsafe fn __insert_range_unique_string___tree_const_iterator(
        this: *mut Self,
        mut __first: TreeConstIteratorStringBasicString,
        __last: TreeConstIteratorStringBasicString,
    ) {
        if eq_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(__first, __last) {
            return;
        }
        if Self::__root::<TreeNodeI8CharTraitsString>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left,
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(
                    UniquePtrStringTreeNode::release(
                        &mut rt::scoped(Self::__construct_node_string::<*const basic_string<i8>>(
                            this,
                            TreeConstIteratorStringBasicString::deref::<basic_string<i8>>(&raw const __first),
                        ))
                        .0,
                    ),
                ),
            );
            TreeConstIteratorStringBasicString::inc(&raw mut __first);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(__tree_max(
            __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(Self::__root::<
                TreeNodeI8CharTraitsString,
            >(this)),
        ));
        while ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(__first, __last) {
            __try_key_extraction_insert_range_unique_closure::<
                basic_string<i8>,
                LengthThenLex,
                allocator<basic_string<i8>>,
                TreeConstIteratorStringBasicString,
                Self,
                TreeNodeI8CharTraitsString,
                *const basic_string<i8>,
                basic_string<i8>,
            >(
                TreeInsertRangeUniqueClosureStringTreeConstIterator {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                TreeInsertRangeUniqueClosureStringTreeConstIterator_2 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                TreeConstIteratorStringBasicString::deref::<basic_string<i8>>(&raw const __first),
            );
            TreeConstIteratorStringBasicString::inc(&raw mut __first);
        }
    }
}

impl TreePositionTableEntryComparer {
    #[inline]
    pub unsafe fn __insert_range_unique_position_table_entry(
        this: *mut Self,
        mut __first: __wrap_iter<*const PositionTableEntry>,
        __last: __wrap_iter<*const PositionTableEntry>,
    ) {
        if eq_wrap_iter_wrap_iter::<PositionTableEntry>(__first, __last) {
            return;
        }
        if Self::__root::<__tree_node<PositionTableEntry, PositionTableEntry>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left,
                __static_fancy_pointer_cast::<__tree_node<PositionTableEntry, PositionTableEntry>, __tree_node_base>(
                    UniquePtrPositionTableEntry::release(
                        &mut rt::scoped(Self::__construct_node::<
                            __tree_node<PositionTableEntry, PositionTableEntry>,
                            *const PositionTableEntry,
                        >(this, *__first.deref()))
                        .0,
                    ),
                ),
            );
            __wrap_iter::<*const PositionTableEntry>::inc(&raw mut __first);
        }
        let mut max_node = __static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<PositionTableEntry, PositionTableEntry>,
        >(__tree_max(__static_fancy_pointer_cast::<
            __tree_node<PositionTableEntry, PositionTableEntry>,
            __tree_node_base,
        >(Self::__root::<
            __tree_node<PositionTableEntry, PositionTableEntry>,
        >(this))));
        while !eq_wrap_iter_wrap_iter::<PositionTableEntry>(__first, __last) {
            __try_key_extraction_insert_range_unique_closure::<
                PositionTableEntry,
                PositionTableEntryComparer,
                allocator<PositionTableEntry>,
                __wrap_iter<*const PositionTableEntry>,
                Self,
                __tree_node<PositionTableEntry, PositionTableEntry>,
                *const PositionTableEntry,
                PositionTableEntry,
            >(
                TreeInsertRangeUniqueClosurePositionTableEntry {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                TreeInsertRangeUniqueClosurePositionTableEntry_2 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first.deref(),
            );
            __wrap_iter::<*const PositionTableEntry>::inc(&raw mut __first);
        }
    }
}

impl TreeInsertRangeUniqueClosureI32Ptr {
    #[inline]
    pub unsafe fn call_i32_ptr(this: *const Self, __key: *const i32, __val: *const i32) {
        if (*TreeI32I32Allocator::value_comp((*this).this_))
            .call_i32(*<__tree_node_2<i32>>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrI32TreeNodeI32TreeNodeAllocatorTreeNodeDestructor,
                nd = TreeI32I32Allocator::__construct_node::<__tree_node_2<i32>, *const i32>((*this).this_, *__val)
            );
            TreeI32I32Allocator::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right,
                __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(
                    UniquePtrI32TreeNodeI32TreeNodeAllocatorTreeNodeDestructor::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrI32TreeNodeI32TreeNodeAllocatorTreeNodeDestructor::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } =
                TreeI32I32Allocator::__find_equal_mut_2((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrI32TreeNodeI32TreeNodeAllocatorTreeNodeDestructor,
                    nd = TreeI32I32Allocator::__construct_node::<__tree_node_2<i32>, *const i32>((*this).this_, *__val)
                );
                TreeI32I32Allocator::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(
                        UniquePtrI32TreeNodeI32TreeNodeAllocatorTreeNodeDestructor::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureI32PairPtr {
    #[inline]
    pub unsafe fn call_i32_pair_ptr(this: *const Self, __key: *const i32, __val: *const pair<i32, i32>) {
        if (*TreeI32I32PairAllocator::value_comp((*this).this_))
            .call_y_i32(*TreeNodeI32I32::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor,
                nd = TreeI32I32PairAllocator::__construct_node::<TreeNodeI32I32, *const pair<i32, i32>>(
                    (*this).this_,
                    *__val
                )
            );
            TreeI32I32PairAllocator::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<TreeNodeI32I32, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right,
                __static_fancy_pointer_cast::<TreeNodeI32I32, __tree_node_base>(
                    UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor::get(&raw const nd),
                ),
            );
            *(*this).__max_node =
                UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } =
                TreeI32I32PairAllocator::__find_equal_mut_7((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor,
                    nd = TreeI32I32PairAllocator::__construct_node::<TreeNodeI32I32, *const pair<i32, i32>>(
                        (*this).this_,
                        *__val
                    )
                );
                TreeI32I32PairAllocator::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<TreeNodeI32I32, __tree_node_base>(
                        UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor::release(
                            &raw mut nd,
                        ),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureMachineRepresentation {
    #[inline]
    pub unsafe fn call_machine_representation(
        this: *const Self,
        __key: *const MachineRepresentation,
        __val: *const pair<MachineRepresentation, i32>,
    ) {
        if (*TreeI32MachineRepresentation::value_comp((*this).this_))
            .call_y_machine_representation(*TreeNodeI32MachineRepresentation::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrMachineRepresentationValueTypeTreeNodeI32,
                nd = TreeI32MachineRepresentation::__construct_node::<
                    TreeNodeI32MachineRepresentation,
                    *const pair<MachineRepresentation, i32>,
                >((*this).this_, *__val)
            );
            TreeI32MachineRepresentation::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right,
                __static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_node_base>(
                    UniquePtrMachineRepresentationValueTypeTreeNodeI32::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrMachineRepresentationValueTypeTreeNodeI32::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = TreeI32MachineRepresentation::__find_equal_mut_11::<
                MachineRepresentation,
                MapValueCompareI32VoidMachineRepresentation,
                LazySynthThreeWayComparatorI32MachineRepresentation,
            >((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrMachineRepresentationValueTypeTreeNodeI32,
                    nd = TreeI32MachineRepresentation::__construct_node::<
                        TreeNodeI32MachineRepresentation,
                        *const pair<MachineRepresentation, i32>,
                    >((*this).this_, *__val)
                );
                TreeI32MachineRepresentation::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_node_base>(
                        UniquePtrMachineRepresentationValueTypeTreeNodeI32::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureShuffleKey {
    #[inline]
    pub unsafe fn call_shuffle_key(this: *const Self, __key: *const ShuffleKey, __val: *const PairShuffleKey) {
        if (*TreeI8ArrayConst::value_comp((*this).this_))
            .call_y_shuffle_key(__tree_node_2::<ValueTypeI8, PairShuffleKey>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(UniquePtrShuffleKey, nd = TreeI8ArrayConst::__construct_node_pair((*this).this_, __val));
            TreeI8ArrayConst::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<__tree_node_2<ValueTypeI8, PairShuffleKey>, __tree_end_node>(
                    *(*this).__max_node,
                ),
                &raw mut (**(*this).__max_node).__right,
                __static_fancy_pointer_cast::<__tree_node_2<ValueTypeI8, PairShuffleKey>, __tree_node_base>(
                    UniquePtrShuffleKey::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrShuffleKey::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = TreeI8ArrayConst::__find_equal_mut_11::<
                ShuffleKey,
                MapValueCompareI8ArrayConstVoid,
                LazySynthThreeWayComparatorI8ArrayConst,
            >((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(UniquePtrShuffleKey, nd = TreeI8ArrayConst::__construct_node_pair((*this).this_, __val));
                TreeI8ArrayConst::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node_2<ValueTypeI8, PairShuffleKey>, __tree_node_base>(
                        UniquePtrShuffleKey::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureStringTreeConstIterator {
    #[inline]
    pub unsafe fn call_string___tree_const_iterator(
        this: *const Self,
        __key: *const basic_string<i8>,
        __val: *const basic_string<i8>,
    ) {
        if (*TreeI8CharTraitsLengthThenLex::value_comp((*this).this_))
            .call(TreeNodeI8CharTraitsString::__get_value(*(*this).__max_node), __key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrStringTreeNode,
                nd = TreeI8CharTraitsLengthThenLex::__construct_node_string::<*const basic_string<i8>>(
                    (*this).this_,
                    __val
                )
            );
            TreeI8CharTraitsLengthThenLex::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(
                    UniquePtrStringTreeNode::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrStringTreeNode::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = TreeI8CharTraitsLengthThenLex::__find_equal_mut_12::<
                basic_string<i8>,
                LazySynthThreeWayComparatorStringBasicStringLengthThenLex,
                LengthThenLex,
            >((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrStringTreeNode,
                    nd = TreeI8CharTraitsLengthThenLex::__construct_node_string::<*const basic_string<i8>>(
                        (*this).this_,
                        __val
                    )
                );
                TreeI8CharTraitsLengthThenLex::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(
                        UniquePtrStringTreeNode::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureUsizePtr {
    #[inline]
    pub unsafe fn call_usize_ptr(this: *const Self, __key: *const usize, __val: *const usize) {
        if (*TreeUsizeUsizeAllocator::value_comp((*this).this_))
            .call_usize(*__tree_node::<usize, usize>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor,
                nd = TreeUsizeUsizeAllocator::__construct_node::<__tree_node<usize, usize>, *const usize>(
                    (*this).this_,
                    *__val
                )
            );
            TreeUsizeUsizeAllocator::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(
                    UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } =
                TreeUsizeUsizeAllocator::__find_equal_mut_4((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor,
                    nd = TreeUsizeUsizeAllocator::__construct_node::<__tree_node<usize, usize>, *const usize>(
                        (*this).this_,
                        *__val
                    )
                );
                TreeUsizeUsizeAllocator::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(
                        UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureAddressRegion {
    #[inline]
    pub unsafe fn call_address_region(this: *const Self, __key: *const AddressRegion, __val: *const AddressRegion) {
        if (*TreeStartAddressLess::value_comp((*this).this_))
            .call(*__tree_node::<AddressRegion, AddressRegion>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrAddressRegion,
                nd = TreeStartAddressLess::__construct_node::<
                    __tree_node<AddressRegion, AddressRegion>,
                    *const AddressRegion,
                >((*this).this_, *__val)
            );
            TreeStartAddressLess::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<__tree_node<AddressRegion, AddressRegion>, __tree_end_node>(
                    *(*this).__max_node,
                ),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<__tree_node<AddressRegion, AddressRegion>, __tree_node_base>(
                    UniquePtrAddressRegion::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrAddressRegion::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = TreeStartAddressLess::__find_equal_mut_12::<
                AddressRegion,
                __lazy_synth_three_way_comparator<StartAddressLess, AddressRegion>,
                StartAddressLess,
            >((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrAddressRegion,
                    nd = TreeStartAddressLess::__construct_node::<
                        __tree_node<AddressRegion, AddressRegion>,
                        *const AddressRegion,
                    >((*this).this_, *__val)
                );
                TreeStartAddressLess::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node<AddressRegion, AddressRegion>, __tree_node_base>(
                        UniquePtrAddressRegion::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosurePositionTableEntry {
    #[inline]
    pub unsafe fn call_position_table_entry(
        this: *const Self,
        __key: *const PositionTableEntry,
        __val: *const PositionTableEntry,
    ) {
        if (*TreePositionTableEntryComparer::value_comp((*this).this_))
            .call(*__tree_node::<PositionTableEntry, PositionTableEntry>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrPositionTableEntry,
                nd = TreePositionTableEntryComparer::__construct_node::<
                    __tree_node<PositionTableEntry, PositionTableEntry>,
                    *const PositionTableEntry,
                >((*this).this_, *__val)
            );
            TreePositionTableEntryComparer::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<__tree_node<PositionTableEntry, PositionTableEntry>, __tree_end_node>(
                    *(*this).__max_node,
                ),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<__tree_node<PositionTableEntry, PositionTableEntry>, __tree_node_base>(
                    UniquePtrPositionTableEntry::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrPositionTableEntry::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = TreePositionTableEntryComparer::__find_equal_mut_12::<
                PositionTableEntry,
                __lazy_synth_three_way_comparator<PositionTableEntryComparer, PositionTableEntry>,
                PositionTableEntryComparer,
            >((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrPositionTableEntry,
                    nd = TreePositionTableEntryComparer::__construct_node::<
                        __tree_node<PositionTableEntry, PositionTableEntry>,
                        *const PositionTableEntry,
                    >((*this).this_, *__val)
                );
                TreePositionTableEntryComparer::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node<PositionTableEntry, PositionTableEntry>, __tree_node_base>(
                        UniquePtrPositionTableEntry::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureOpIndex {
    #[inline]
    pub unsafe fn call_op_index(this: *const Self, __key: *const OpIndex, __val: *const OpIndex) {
        if (*TreeOpIndexOpIndexAllocator::value_comp((*this).this_))
            .call_op_index(*<__tree_node_2<OpIndex>>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrOpIndexTreeNodeOpIndexTreeNodeAllocatorTreeNodeDestructor,
                nd = TreeOpIndexOpIndexAllocator::__construct_node::<__tree_node_2<OpIndex>, *const OpIndex>(
                    (*this).this_,
                    *__val
                )
            );
            TreeOpIndexOpIndexAllocator::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<__tree_node_2<OpIndex>, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right,
                __static_fancy_pointer_cast::<__tree_node_2<OpIndex>, __tree_node_base>(
                    UniquePtrOpIndexTreeNodeOpIndexTreeNodeAllocatorTreeNodeDestructor::get(&raw const nd),
                ),
            );
            *(*this).__max_node =
                UniquePtrOpIndexTreeNodeOpIndexTreeNodeAllocatorTreeNodeDestructor::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = TreeOpIndexOpIndexAllocator::__find_equal_mut_11::<
                OpIndex,
                LessVoid,
                __lazy_synth_three_way_comparator<LessVoid, OpIndex>,
            >((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrOpIndexTreeNodeOpIndexTreeNodeAllocatorTreeNodeDestructor,
                    nd = TreeOpIndexOpIndexAllocator::__construct_node::<__tree_node_2<OpIndex>, *const OpIndex>(
                        (*this).this_,
                        *__val
                    )
                );
                TreeOpIndexOpIndexAllocator::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node_2<OpIndex>, __tree_node_base>(
                        UniquePtrOpIndexTreeNodeOpIndexTreeNodeAllocatorTreeNodeDestructor::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeI8CharTraitsString {
    #[inline]
    pub unsafe fn __assign_value_string(__lhs: *mut basic_string<i8>, __rhs: *const basic_string<i8>) {
        <basic_string<i8>>::assign_str_str_2(__lhs, __rhs);
    }

    #[inline]
    pub unsafe fn __assign_from_tree_i8(
        this: *mut Self,
        __dest: *mut TreeNodeI8CharTraitsString,
        __src: *mut TreeNodeI8CharTraitsString,
        __assign: TreeCopyAssignTreeClosureI8,
        __construct_subtree: TreeCopyAssignTreeClosureI8_2,
    ) -> *mut TreeNodeI8CharTraitsString {
        if __src.is_null() {
            Self::destroy_with_nd::<TreeNodeI8CharTraitsString, ()>(this, __dest);
            return std::ptr::null_mut::<TreeNodeI8CharTraitsString>();
        }
        TreeCopyAssignTreeClosureI8::call_string(
            &raw const __assign,
            TreeNodeI8CharTraitsString::__get_value(__dest),
            TreeNodeI8CharTraitsString::__get_value(__src),
        );
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<
                TreeNodeI8CharTraitsString,
                __tree_node_base,
            >(Self::__assign_from_tree_i8(
                this,
                __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(
                    (*(__dest as *mut __tree_end_node)).__left,
                ),
                __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(
                    (*(__src as *mut __tree_end_node)).__left,
                ),
                __assign,
                __construct_subtree,
            ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left = TreeCopyAssignTreeClosureI8_2::call::<TreeNodeI8CharTraitsString, ()>(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(
                    (*(__src as *mut __tree_end_node)).__left,
                ),
            );
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<
                TreeNodeI8CharTraitsString,
                __tree_node_base,
            >(Self::__assign_from_tree_i8(
                this,
                __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(
                    (*(__dest as *mut __tree_node_base)).__right,
                ),
                __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(
                    (*(__src as *mut __tree_node_base)).__right,
                ),
                __assign,
                __construct_subtree,
            ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right = TreeCopyAssignTreeClosureI8_2::call::<TreeNodeI8CharTraitsString, ()>(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(
                    (*(__src as *mut __tree_node_base)).__right,
                ),
            );
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_end_node>(__dest);
        }
        __dest
    }

    pub unsafe fn assign_string_basic_string(this: *mut Self, __t: *const Self) -> *mut Self {
        if this as *const Self == __t {
            return this;
        }
        less::<basic_string<i8>>::assign(Self::value_comp(this), *Self::value_comp_const(__t));
        if (*this).__size != 0 {
            *Self::__root_ptr(this) = __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(
                Self::__copy_assign_tree::<TreeNodeI8CharTraitsString>(
                    this,
                    Self::__root::<TreeNodeI8CharTraitsString>(this),
                    Self::__root::<TreeNodeI8CharTraitsString>(__t),
                ),
            );
        } else {
            *Self::__root_ptr(this) = __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(
                Self::__copy_construct_tree::<TreeNodeI8CharTraitsString, UniquePtrStringTreeNode>(
                    this,
                    Self::__root::<TreeNodeI8CharTraitsString>(__t),
                ),
            );
            if !Self::__root::<TreeNodeI8CharTraitsString>(this).is_null() {
                (*(Self::__root::<TreeNodeI8CharTraitsString>(this) as *mut __tree_node_base)).__parent =
                    Self::__end_node(this);
            }
        }
        (*this).__begin_node = if !(*Self::__end_node(this)).__left.is_null() {
            __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(
                (*Self::__end_node(this)).__left,
            ))
        } else {
            Self::__end_node(this)
        };
        (*this).__size = Self::size(__t);
        this
    }
}

impl TreeInterpreterStateKey {
    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_interpreter_state_key(
        this: *mut Self,
        __src: *mut TreeNodeInterpreterStateKey,
        __construct: TreeCopyConstructTreeClosureInterpreterStateKey,
    ) -> *mut TreeNodeInterpreterStateKey {
        if __src.is_null() {
            return std::ptr::null_mut::<TreeNodeInterpreterStateKey>();
        }
        rt::scoped!(
            UniquePtrInterpreterStateKey,
            new_node = TreeCopyConstructTreeClosureInterpreterStateKey::call::<
                *const pair<InterpreterStateKey, InterpreterStateKey>,
                UniquePtrInterpreterStateKey,
                pair<InterpreterStateKey, InterpreterStateKey>,
            >(&raw const __construct, TreeNodeInterpreterStateKey::__get_value(__src))
        );
        rt::scoped!(unique_ptr_2<TreeNodeInterpreterStateKey, TreeTreeDeleterInterpreterStateKey>, left = <unique_ptr_2<TreeNodeInterpreterStateKey, TreeTreeDeleterInterpreterStateKey>>::with_p_move(Self::__construct_from_tree_interpreter_state_key(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeInterpreterStateKey>((*(__src as *mut __tree_end_node)).__left), __construct), TreeTreeDeleterInterpreterStateKey::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeInterpreterStateKey>)));
        let right = Self::__construct_from_tree_interpreter_state_key(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeInterpreterStateKey>((*__src).__right),
            __construct,
        );
        let new_node_ptr = UniquePtrInterpreterStateKey::release(&raw mut new_node);
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<
            TreeNodeInterpreterStateKey,
            __tree_node_base,
        >(<unique_ptr_2<
            TreeNodeInterpreterStateKey,
            TreeTreeDeleterInterpreterStateKey,
        >>::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<TreeNodeInterpreterStateKey, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<TreeNodeInterpreterStateKey, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent =
                __static_fancy_pointer_cast::<TreeNodeInterpreterStateKey, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree_interpreter_state_key(
        this: *mut Self,
        __src: *mut TreeNodeInterpreterStateKey,
    ) -> *mut TreeNodeInterpreterStateKey {
        Self::__construct_from_tree_interpreter_state_key(
            this,
            __src,
            TreeCopyConstructTreeClosureInterpreterStateKey { this_: this, _of: std::marker::PhantomData },
        )
    }
}

impl TreeCopyAssignTreeClosureI8 {
    #[inline]
    pub unsafe fn call_string(this: *const Self, __lhs: *mut basic_string<i8>, __rhs: *const basic_string<i8>) {
        TreeI8CharTraitsString::__assign_value_string(__lhs, __rhs);
    }
}

impl TreeStringBasicStringCrashKeyId {
    /// Find upper_bound place to insert
    /// Set __parent to parent of null leaf
    /// Return reference to null leaf
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node,
        __v: *const PairCrashKeyId,
    ) -> *mut *mut __tree_node_base {
        let mut nd = Self::__root::<__tree_node<ValueTypeStringBasicStringCrashKeyId, PairCrashKeyId>>(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp(this))
                    .call(__v, __tree_node::<ValueTypeStringBasicStringCrashKeyId, PairCrashKeyId>::__get_value(nd))
                {
                    if !(*(nd as *mut __tree_end_node)).__left.is_null() {
                        nd = __static_fancy_pointer_cast::<
                            __tree_node_base,
                            __tree_node<ValueTypeStringBasicStringCrashKeyId, PairCrashKeyId>,
                        >((*(nd as *mut __tree_end_node)).__left);
                    } else {
                        *__parent = __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeStringBasicStringCrashKeyId, PairCrashKeyId>,
                            __tree_end_node,
                        >(nd);
                        return &raw mut (**__parent).__left;
                    }
                } else if !(*(nd as *mut __tree_node_base)).__right.is_null() {
                    nd = __static_fancy_pointer_cast::<
                        __tree_node_base,
                        __tree_node<ValueTypeStringBasicStringCrashKeyId, PairCrashKeyId>,
                    >((*(nd as *mut __tree_node_base)).__right);
                } else {
                    *__parent = __static_fancy_pointer_cast::<
                        __tree_node<ValueTypeStringBasicStringCrashKeyId, PairCrashKeyId>,
                        __tree_end_node,
                    >(nd);
                    return &raw mut (*(nd as *mut __tree_node_base)).__right;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left
    }
}

impl TreeNodePtrNodePtrAllocator {
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node,
        __v: *const *mut Node,
    ) -> *mut *mut __tree_node_base {
        let mut nd = Self::__root::<__tree_node<*mut Node, *mut Node>>(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp(this)).call(*__v, *__tree_node::<*mut Node, *mut Node>::__get_value(nd)) {
                    if !(*(nd as *mut __tree_end_node)).__left.is_null() {
                        nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut Node, *mut Node>>(
                            (*(nd as *mut __tree_end_node)).__left,
                        );
                    } else {
                        *__parent =
                            __static_fancy_pointer_cast::<__tree_node<*mut Node, *mut Node>, __tree_end_node>(nd);
                        return &raw mut (**__parent).__left;
                    }
                } else if !(*(nd as *mut __tree_node_base)).__right.is_null() {
                    nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut Node, *mut Node>>(
                        (*(nd as *mut __tree_node_base)).__right,
                    );
                } else {
                    *__parent = __static_fancy_pointer_cast::<__tree_node<*mut Node, *mut Node>, __tree_end_node>(nd);
                    return &raw mut (*(nd as *mut __tree_node_base)).__right;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left
    }

    pub unsafe fn __count_multi(this: *const Self, __k: *const *mut Node) -> usize {
        let mut result = Self::__end_node_const(this);
        let mut rt_ = Self::__root::<__tree_node<*mut Node, *mut Node>>(this);
        let comp = LazySynthThreeWayComparatorNodePtr::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorNodePtr::call(
                &raw const comp,
                __k,
                __tree_node::<*mut Node, *mut Node>::__get_value(rt_),
            );
            if LazyCompareResultNode::__less_3(&raw const comp_res) {
                result = __static_fancy_pointer_cast::<__tree_node<*mut Node, *mut Node>, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut Node, *mut Node>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if LazyCompareResultNode::__greater_3(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut Node, *mut Node>>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return distance_tree_const_iterator::<*mut Node, __tree_node<*mut Node, *mut Node>>(
                    Self::__lower_bound_multi_node(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut Node, *mut Node>>(
                            (*(rt_ as *mut __tree_end_node)).__left,
                        ),
                        __static_fancy_pointer_cast::<__tree_node<*mut Node, *mut Node>, __tree_end_node>(rt_),
                    ),
                    Self::__upper_bound_multi_node(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut Node, *mut Node>>(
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
    ) -> TreeConstIteratorNodePtr {
        while !__root.is_null() {
            if !(*Self::value_comp_const(this)).call(*__tree_node::<*mut Node, *mut Node>::__get_value(__root), *__v) {
                __result = __static_fancy_pointer_cast::<__tree_node<*mut Node, *mut Node>, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut Node, *mut Node>>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut Node, *mut Node>>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        TreeConstIteratorNodePtr::with_p_void(__result)
    }

    pub unsafe fn __upper_bound_multi_node(
        this: *const Self,
        __v: *const *mut Node,
        mut __root: *mut __tree_node<*mut Node, *mut Node>,
        mut __result: *mut __tree_end_node,
    ) -> TreeConstIteratorNodePtr {
        while !__root.is_null() {
            if (*Self::value_comp_const(this)).call(*__v, *__tree_node::<*mut Node, *mut Node>::__get_value(__root)) {
                __result = __static_fancy_pointer_cast::<__tree_node<*mut Node, *mut Node>, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut Node, *mut Node>>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut Node, *mut Node>>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        TreeConstIteratorNodePtr::with_p_void(__result)
    }
}

impl TreeRuneRangeLess {
    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_mut_rune_range(
        this: *mut Self,
        __v: *const RuneRange,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<__tree_node_2<RuneRange>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp(this);
        let comp = __lazy_synth_three_way_comparator::<RuneRangeLess, RuneRange>::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator::<RuneRangeLess, RuneRange>::call(
                &raw const comp,
                __v,
                <__tree_node_2<RuneRange>>::__get_value(nd),
            );
            if __lazy_compare_result::<RuneRangeLess, RuneRange>::__less_rune_range(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<RuneRange>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<RuneRange>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if __lazy_compare_result::<RuneRangeLess, RuneRange>::__greater_rune_range(&raw const comp_res) {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<RuneRange>, __tree_end_node>(nd),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<RuneRange>>((*nd).__right);
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node_2<RuneRange>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }
}

impl TreeI32MoveOnlyType {
    pub unsafe fn __find_equal_mut_i32(
        this: *mut Self,
        __v: *const i32,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<__tree_node_2<ValueTypeI32MoveOnlyType, PairI32ConstI32MoveOnlyType>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent::<i32, MoveOnlyType<i32>>(*Self::value_comp(this));
        let comp = LazySynthThreeWayComparatorI32MoveOnlyType::new(&raw const transparent);
        loop {
            let comp_res = LazySynthThreeWayComparatorI32MoveOnlyType::call_4(
                &raw const comp,
                *__v,
                __tree_node_2::<ValueTypeI32MoveOnlyType, PairI32ConstI32MoveOnlyType>::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<
                            __tree_node_2<ValueTypeI32MoveOnlyType, PairI32ConstI32MoveOnlyType>,
                            __tree_end_node,
                        >(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node_2<ValueTypeI32MoveOnlyType, PairI32ConstI32MoveOnlyType>,
                >((*(nd as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<
                            __tree_node_2<ValueTypeI32MoveOnlyType, PairI32ConstI32MoveOnlyType>,
                            __tree_end_node,
                        >(nd),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node_2<ValueTypeI32MoveOnlyType, PairI32ConstI32MoveOnlyType>,
                >((*nd).__right);
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<
                        __tree_node_2<ValueTypeI32MoveOnlyType, PairI32ConstI32MoveOnlyType>,
                        __tree_end_node,
                    >(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __construct_node_i32___value_type(
        this: *mut Self,
        __args: *mut PairI32ConstI32MoveOnlyType,
    ) -> UniquePtrI32ValueTypeTreeNodeI32MoveOnlyType {
        let na = Self::__node_alloc::<AllocatorI32ValueTypeTreeNodeI32>(this);
        let mut h = UniquePtrI32ValueTypeTreeNodeI32MoveOnlyType::with_p_move(
            allocator_traits::<AllocatorI32ValueTypeTreeNodeI32>::allocate::<
                __tree_node_2<ValueTypeI32MoveOnlyType, PairI32ConstI32MoveOnlyType>,
            >(na, 1),
            __tree_node_destructor::<AllocatorI32ValueTypeTreeNodeI32>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_i32___value_type___tree_node_ptr(
            UniquePtrI32ValueTypeTreeNodeI32MoveOnlyType::deref(&raw const h),
            *na,
            __args,
        );
        (*UniquePtrI32ValueTypeTreeNodeI32MoveOnlyType::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeI32I32Allocator {
    pub unsafe fn __find_equal_tree_const_iterator_i32(
        this: *mut Self,
        __hint: TreeConstIteratorI32,
        __dummy: *mut *mut __tree_node_base,
        __v: *const i32,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if eq_tree_const_iterator::<i32, __tree_node_2<i32>>(
            __hint,
            TreeConstIteratorI32::from___tree_iterator(Self::end::<__tree_node_2<i32>>(this)),
        ) || (*Self::value_comp(this)).call_i32(*__v, *TreeConstIteratorI32::deref::<i32>(&raw const __hint))
        {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if eq_tree_const_iterator::<i32, __tree_node_2<i32>>(
                prior,
                TreeConstIteratorI32::from___tree_iterator(Self::begin::<__tree_node_2<i32>>(this)),
            ) || {
                let object = Self::value_comp(this) as *const less<i32>;
                let p = TreeConstIteratorI32::deref::<i32>(TreeConstIteratorI32::dec(&raw mut prior));
                (*object).call_i32(*p, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr).__left.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__hint.__ptr).__left);
                }
                return pair::with_u1(
                    prior.__ptr,
                    &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, __tree_node_2<i32>>(prior.__ptr)).__right,
                );
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_mut_2(this, __v);
        }
        if (*Self::value_comp(this)).call_i32(*TreeConstIteratorI32::deref::<i32>(&raw const __hint), *__v) {
            // check after
            // *__hint < __v
            let next = iterator::next::<TreeConstIteratorI32>(__hint, 1);
            if eq_tree_const_iterator::<i32, __tree_node_2<i32>>(
                next,
                TreeConstIteratorI32::from___tree_iterator(Self::end::<__tree_node_2<i32>>(this)),
            ) || (*Self::value_comp(this)).call_i32(*__v, *TreeConstIteratorI32::deref::<i32>(&raw const next))
            {
                // *__hint < __v < *std::next(__hint)
                if (*TreeConstIteratorI32::__get_np(&raw const __hint)).__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, __tree_node_2<i32>>(__hint.__ptr))
                            .__right,
                    );
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut_2(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

impl TreeI32String {
    pub unsafe fn __construct_node_string___value_type(
        this: *mut Self,
        __args: *mut PairStringBasicStringConstI32,
    ) -> UniquePtrStringValueTypeTreeNodeI32 {
        let na = Self::__node_alloc::<AllocatorStringValueTypeTreeNodeI32>(this);
        let mut h = UniquePtrStringValueTypeTreeNodeI32::with_p_move(
            allocator_traits::<AllocatorStringValueTypeTreeNodeI32>::allocate::<
                __tree_node<ValueTypeI32String, PairStringBasicStringConstI32>,
            >(na, 1),
            __tree_node_destructor::<AllocatorStringValueTypeTreeNodeI32>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string___value_type___tree_node_ptr(
            UniquePtrStringValueTypeTreeNodeI32::deref(&raw const h),
            *na,
            __args,
        );
        (*UniquePtrStringValueTypeTreeNodeI32::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeJsonValue {
    pub unsafe fn __count_unique_string___value_type(this: *const Self, __k: *const basic_string<i8>) -> usize {
        let mut rt_ = Self::__root::<__tree_node<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>>(this);
        let comp = LazySynthThreeWayComparatorI8CharTraitsJsonValueString::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorI8CharTraitsJsonValueString::call_3::<*const basic_string<i8>>(
                &raw const comp,
                __k,
                __tree_node::<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>::__get_value(rt_),
            );
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>,
                >((*(rt_ as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>,
                >((*(rt_ as *mut __tree_node_base)).__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2 {
    pub unsafe fn __count_multi(this: *const Self, __k: *const *const AstRawString) -> usize {
        let mut result = Self::__end_node_const(this);
        let mut rt_ = Self::__root::<TreeNodeSourceTextModuleDescriptorEntry_2>(this);
        let comp = LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryAstRawStringComparer_2::new_2(
            Self::value_comp_const(this),
        );
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryAstRawStringComparer_2::call_2(
                &raw const comp,
                __k,
                TreeNodeSourceTextModuleDescriptorEntry_2::__get_value(rt_),
            );
            if __lazy_compare_result::<AstRawStringComparer, *const AstRawString>::__less(&raw const comp_res) {
                result = __static_fancy_pointer_cast::<TreeNodeSourceTextModuleDescriptorEntry_2, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if __lazy_compare_result::<AstRawStringComparer, *const AstRawString>::__greater(&raw const comp_res)
            {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return distance_tree_const_iterator::<
                    __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
                    TreeNodeSourceTextModuleDescriptorEntry_2,
                >(
                    Self::__lower_bound_multi_ast_raw_string(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
                            (*(rt_ as *mut __tree_end_node)).__left,
                        ),
                        __static_fancy_pointer_cast::<TreeNodeSourceTextModuleDescriptorEntry_2, __tree_end_node>(rt_),
                    ),
                    Self::__upper_bound_multi_ast_raw_string(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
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
    ) -> TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2 {
        while !__root.is_null() {
            if !MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2::call_y_ast_raw_string(
                Self::value_comp_const(this),
                *TreeNodeSourceTextModuleDescriptorEntry_2::__get_value(__root),
                *__v,
            ) {
                __result =
                    __static_fancy_pointer_cast::<TreeNodeSourceTextModuleDescriptorEntry_2, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2::with_p_void(__result)
    }

    pub unsafe fn __upper_bound_multi_ast_raw_string(
        this: *const Self,
        __v: *const *const AstRawString,
        mut __root: *mut TreeNodeSourceTextModuleDescriptorEntry_2,
        mut __result: *mut __tree_end_node,
    ) -> TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2 {
        while !__root.is_null() {
            if MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2::call_x_ast_raw_string(
                Self::value_comp_const(this),
                *__v,
                *TreeNodeSourceTextModuleDescriptorEntry_2::__get_value(__root),
            ) {
                __result =
                    __static_fancy_pointer_cast::<TreeNodeSourceTextModuleDescriptorEntry_2, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2::with_p_void(__result)
    }

    pub unsafe fn __equal_range_multi_ast_raw_string(
        this: *const Self,
        __k: *const *const AstRawString,
    ) -> pair<
        TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2,
        TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2,
    > {
        let mut result = Self::__end_node_const(this);
        let mut rt_ = Self::__root::<TreeNodeSourceTextModuleDescriptorEntry_2>(this);
        let comp = LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryAstRawStringComparer_2::new_2(
            Self::value_comp_const(this),
        );
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryAstRawStringComparer_2::call_2(
                &raw const comp,
                __k,
                TreeNodeSourceTextModuleDescriptorEntry_2::__get_value(rt_),
            );
            if __lazy_compare_result::<AstRawStringComparer, *const AstRawString>::__less(&raw const comp_res) {
                result = __static_fancy_pointer_cast::<TreeNodeSourceTextModuleDescriptorEntry_2, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if __lazy_compare_result::<AstRawStringComparer, *const AstRawString>::__greater(&raw const comp_res)
            {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    Self::__lower_bound_multi_ast_raw_string(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
                            (*(rt_ as *mut __tree_end_node)).__left,
                        ),
                        __static_fancy_pointer_cast::<TreeNodeSourceTextModuleDescriptorEntry_2, __tree_end_node>(rt_),
                    ),
                    Self::__upper_bound_multi_ast_raw_string(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
                            (*(rt_ as *mut __tree_node_base)).__right,
                        ),
                        result,
                    ),
                );
            }
        }
        pair::with_u1(
            TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2::with_p_void(result),
            TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2::with_p_void(result),
        )
    }
}
