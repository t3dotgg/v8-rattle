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

use crate::lib::functional::LessVoid;
use crate::lib::map::{
    LazySynthThreeWayComparatorI8CharTraitsClassTypeString, LazySynthThreeWayComparatorInstanceTypeTree,
    LazySynthThreeWayComparatorStringDefinitionLocation, MapValueCompareI8CharTraitsJsonObjectString,
    MapValueCompareStringVoidDefinitionLocation,
};
use crate::lib::memory::{
    AllocatorStringValueTypeTreeNodeAnnotationParameter, AllocatorStringValueTypeTreeNodeExternMacro,
    AllocatorStringValueTypeTreeNodeStringBasicStringConst, AllocatorStringValueTypeTreeNodeStringMapSourcePosition,
    AllocatorStringValueTypeTreeNodeUsize, AllocatorTypePtrTreeNode, UniquePtrCppInclude, UniquePtrDefinitionLocation,
    UniquePtrI32ValueTypeTreeNodeInstanceTypeTree, UniquePtrInstanceTypeTree,
    UniquePtrInstanceTypeTreePtrValueTypeTreeNode, UniquePtrSourceIdTreeNode, UniquePtrStringTreeNode,
    UniquePtrStringValueTypeTreeNodeI8StringBasicString, UniquePtrStringValueTypeTreeNodeJsonValue,
    UniquePtrStringValueTypeTreeNodeStringBasicString, UniquePtrTypePtrTreeNodeTreeDeleter,
    UniquePtrTypePtrTreeNodeType, __static_fancy_pointer_cast, __static_fancy_pointer_cast_2, allocator,
    allocator_traits,
};
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeAggregateType, TreeAnnotationParameter, TreeBitFieldStructDeclaration, TreeClassType,
    TreeConstIteratorInstanceTypeTree, TreeConstIteratorStringBasicString, TreeConstIteratorStringValueTypeJsonValue,
    TreeConstIteratorType, TreeCopyConstructTreeClosureStringBasicString, TreeCopyConstructTreeClosureType,
    TreeCppInclude, TreeDeclarable, TreeEmplaceUniqueClosureCppInclude, TreeEmplaceUniqueClosureCppInclude_2,
    TreeEmplaceUniqueClosureDefinitionLocation, TreeEmplaceUniqueClosureDefinitionLocation_2,
    TreeEmplaceUniqueClosureInstanceTypeTree, TreeEmplaceUniqueClosureInstanceTypeTree_2,
    TreeEmplaceUniqueClosureSourceIdSourceId, TreeEmplaceUniqueClosureSourceIdSourceId_2,
    TreeEmplaceUniqueClosureSourceIdSourceId_3, TreeEmplaceUniqueClosureSourceIdSourceId_4,
    TreeEmplaceUniqueClosureStringBasicStringI8, TreeEmplaceUniqueClosureStringBasicStringI8Allocator,
    TreeEmplaceUniqueClosureStringBasicStringI8Allocator_2, TreeEmplaceUniqueClosureStringBasicStringI8_2,
    TreeEmplaceUniqueClosureStringMoveTupleJsonValue, TreeEmplaceUniqueClosureStringMoveTupleJsonValue_2,
    TreeEmplaceUniqueClosureStringMoveTupleStringString, TreeEmplaceUniqueClosureStringMoveTupleStringString_2,
    TreeEmplaceUniqueClosureStringTupleJsonValue, TreeEmplaceUniqueClosureStringTupleJsonValue_2,
    TreeEmplaceUniqueClosureStringValueTypeJsonValue, TreeEmplaceUniqueClosureStringValueTypeJsonValue_2,
    TreeExternMacro, TreeI8CharTraitsString, TreeInsertRangeUniqueClosureStringPtr,
    TreeInsertRangeUniqueClosureStringPtr_2, TreeInsertRangeUniqueClosureType, TreeInsertRangeUniqueClosureType_2,
    TreeInstanceTypeTreeI32, TreeInstanceTypeTreeInstanceTypeTree, TreeItem, TreeIteratorCppInclude,
    TreeIteratorI8CharTraits, TreeIteratorInstanceTypeTreeI32, TreeIteratorInstanceTypeTreeInstanceTypeTree,
    TreeIteratorJsonValue, TreeIteratorSourceId, TreeIteratorStringBasicStringConst,
    TreeIteratorStringBasicStringDefinitionLocation, TreeIteratorSymbolString, TreeIteratorType, TreeJsonObject,
    TreeJsonValue, TreeLocalValue, TreeNodeI8CharTraitsString, TreeNodeInstanceTypeTreeI32,
    TreeNodeInstanceTypeTreeInstanceTypeTree, TreeNodeSourceId, TreeNodeSourceIdSet, TreePerFileStreams,
    TreePublishDiagnosticsNotification, TreeSourceIdSet, TreeSourceIdSourceId, TreeSourceIdString,
    TreeSourceIdTorqueMacro, TreeSourcePositionPairVector, TreeSourcePositionString,
    TreeStringBasicStringDefinitionLocation, TreeStringBasicStringExternMacro, TreeStringBasicStringString,
    TreeStringMapSourcePosition, TreeSymbolFn, TreeSymbolString, TreeTreeDeleterAnnotationParameter,
    TreeTreeDeleterExternMacro, TreeTreeDeleterSourceIdSet, TreeTreeDeleterStringBasicStringString,
    TreeTreeDeleterStringMapSourcePosition, TreeTreeDeleterTypeLess, TreeTypeLess, TreeUsizeString, TreeVisitResult,
    __tree_end_node, __tree_is_left_child, __tree_max, __tree_min, __tree_node, __tree_node_2, __tree_node_base,
    __tree_node_destructor,
};
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::type_traits::{__as_transparent_less, integral_constant};
use crate::lib::utility::{
    LazyCompareResultSourceId, LazySynthThreeWayComparatorSourceId, LazySynthThreeWayComparatorStringBasicStringConst,
    LazySynthThreeWayComparatorTorqueMacro, PairDefinitionLocationConst, PairStringBasicStringConstAnnotationParameter,
    PairStringBasicStringConstClassType, PairStringBasicStringConstExternMacro, PairStringBasicStringConstJsonObject,
    PairStringBasicStringConstJsonValue, PairStringBasicStringConstStringBasicStringConst,
    PairStringBasicStringConstStringMapSourcePosition, PairStringBasicStringConstUsize, __eager_compare_result,
    __lazy_compare_result, __lazy_synth_three_way_comparator, __try_key_extraction_insert_range_unique_closure, pair,
    piecewise_construct_t,
};
use crate::opaque::{
    ValueTypeAnnotationParameter, ValueTypeClassType, ValueTypeExternMacro, ValueTypeJsonObject, ValueTypeJsonValue,
    ValueTypeStringBasicStringConst, ValueTypeStringBasicStringDefinitionLocation, ValueTypeStringMapSourcePosition,
    ValueTypeUsize,
};
use crate::src::torque::copies::lib::memory::__construct_at_string_pair;
use crate::src::torque::copies::lib::utility::{
    __try_key_extraction_cpp_include, __try_key_extraction_definition_location,
    __try_key_extraction_emplace_unique_closure_string_move_tuple_2,
    __try_key_extraction_emplace_unique_closure_string_move_tuple_3,
    __try_key_extraction_emplace_unique_closure_string_tuple, __try_key_extraction_instance_type_tree,
    __try_key_extraction_source_id, __try_key_extraction_source_id_move,
    __try_key_extraction_string_emplace_unique_closure_2, __try_key_extraction_string_insert_range_unique_closure,
    __try_key_extraction_string_move, __try_key_extraction_string_pair_move,
};
use crate::src::torque::declarable::{ExternMacro, TorqueMacro};
use crate::src::torque::global_context::CppInclude;
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Type, TypeLess};

/// Returns:  pointer to the previous in-order node before __x.
/// Note: __x may be the end node.
#[inline]
pub unsafe fn __tree_prev_iter(__x: *mut __tree_end_node) -> *mut __tree_node_base {
    if !(*__x).__left.is_null() {
        return __tree_max((*__x).__left);
    }
    let mut xx: *mut __tree_node_base = __static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>(__x);
    while __tree_is_left_child(xx) {
        xx = __tree_node_base::__parent_unsafe(xx);
    }
    __tree_node_base::__parent_unsafe(xx)
}

impl __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst> {
    #[inline]
    pub unsafe fn construct_string___value_type(
        this: *mut Self,
        __na: AllocatorStringValueTypeTreeNodeStringBasicStringConst,
        __args: *const PairStringBasicStringConstStringBasicStringConst,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<AllocatorStringValueTypeTreeNodeStringBasicStringConst>::construct_string_pair_string_pair(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __tree_node<ValueTypeUsize, PairStringBasicStringConstUsize> {
    #[inline]
    pub unsafe fn construct_string_tuple_string___value_type(
        this: *mut Self,
        __na: AllocatorStringValueTypeTreeNodeUsize,
        __args: piecewise_construct_t,
        __args_3: tuple<*const basic_string<i8>>,
        __args_4: tuple_5,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<AllocatorStringValueTypeTreeNodeUsize>::construct_allocator_ref_string(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl __tree_node_destructor<AllocatorStringValueTypeTreeNodeStringMapSourcePosition> {
    #[inline]
    pub unsafe fn call_string___value_type___tree_node_allocator(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeStringMapSourcePosition, PairStringBasicStringConstStringMapSourcePosition>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<AllocatorStringValueTypeTreeNodeStringMapSourcePosition>::destroy_string_pair_string(*(*this).__na, __tree_node::<ValueTypeStringMapSourcePosition, PairStringBasicStringConstStringMapSourcePosition>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<AllocatorStringValueTypeTreeNodeStringMapSourcePosition>::deallocate_allocator_ref(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl __tree_node_destructor<AllocatorStringValueTypeTreeNodeAnnotationParameter> {
    #[inline]
    pub unsafe fn call_string___value_type___tree_node_allocator(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeAnnotationParameter, PairStringBasicStringConstAnnotationParameter>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<AllocatorStringValueTypeTreeNodeAnnotationParameter>::destroy_string_pair_annotation_parameter(*(*this).__na, __tree_node::<ValueTypeAnnotationParameter, PairStringBasicStringConstAnnotationParameter>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<AllocatorStringValueTypeTreeNodeAnnotationParameter>::deallocate_allocator_ref(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl __tree_node_destructor<AllocatorStringValueTypeTreeNodeExternMacro> {
    #[inline]
    pub unsafe fn call_string___value_type___tree_node_allocator(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeExternMacro, PairStringBasicStringConstExternMacro>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<AllocatorStringValueTypeTreeNodeExternMacro>::destroy_string_pair::<*const ExternMacro>(
                *(*this).__na,
                __tree_node::<ValueTypeExternMacro, PairStringBasicStringConstExternMacro>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<AllocatorStringValueTypeTreeNodeExternMacro>::deallocate_allocator_ref(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl __tree_node_destructor<allocator<TreeNodeSourceIdSet>> {
    #[inline]
    pub unsafe fn call_source_id_value_type_tree_node_allocator(this: *mut Self, __p: *mut TreeNodeSourceIdSet) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<TreeNodeSourceIdSet>>::destroy_pair_2::<SourceId, SourceId>(
                *(*this).__na,
                TreeNodeSourceIdSet::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<TreeNodeSourceIdSet>>::deallocate_allocator_ref((*this).__na, __p, 1);
        }
    }
}

impl TreeIteratorSymbolString {
    #[inline]
    pub unsafe fn dec_string(this: *mut Self) -> *mut Self {
        (*this).__ptr =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_prev_iter((*this).__ptr));
        this
    }
}

impl TreeTreeDeleterStringMapSourcePosition {
    #[inline]
    pub unsafe fn call_string(
        this: *mut Self,
        __ptr: *mut __tree_node<ValueTypeStringMapSourcePosition, PairStringBasicStringConstStringMapSourcePosition>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_string(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeStringMapSourcePosition, PairStringBasicStringConstStringMapSourcePosition>,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<AllocatorStringValueTypeTreeNodeStringMapSourcePosition>::destroy_string_pair_string(*(*this).__alloc, __tree_node::<ValueTypeStringMapSourcePosition, PairStringBasicStringConstStringMapSourcePosition>::__get_value(__ptr));
        allocator_traits::<AllocatorStringValueTypeTreeNodeStringMapSourcePosition>::deallocate_allocator_ref(
            (*this).__alloc,
            __ptr,
            1,
        );
        Self::call_string(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeStringMapSourcePosition, PairStringBasicStringConstStringMapSourcePosition>,
            >(right),
        );
    }
}

impl TreeTreeDeleterAnnotationParameter {
    #[inline]
    pub unsafe fn call_annotation_parameter(
        this: *mut Self,
        __ptr: *mut __tree_node<ValueTypeAnnotationParameter, PairStringBasicStringConstAnnotationParameter>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_annotation_parameter(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeAnnotationParameter, PairStringBasicStringConstAnnotationParameter>,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<AllocatorStringValueTypeTreeNodeAnnotationParameter>::destroy_string_pair_annotation_parameter(*(*this).__alloc, __tree_node::<ValueTypeAnnotationParameter, PairStringBasicStringConstAnnotationParameter>::__get_value(__ptr));
        allocator_traits::<AllocatorStringValueTypeTreeNodeAnnotationParameter>::deallocate_allocator_ref(
            (*this).__alloc,
            __ptr,
            1,
        );
        Self::call_annotation_parameter(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeAnnotationParameter, PairStringBasicStringConstAnnotationParameter>,
            >(right),
        );
    }
}

impl TreeTreeDeleterExternMacro {
    #[inline]
    pub unsafe fn call_extern_macro(
        this: *mut Self,
        __ptr: *mut __tree_node<ValueTypeExternMacro, PairStringBasicStringConstExternMacro>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_extern_macro(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeExternMacro, PairStringBasicStringConstExternMacro>,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<AllocatorStringValueTypeTreeNodeExternMacro>::destroy_string_pair::<*const ExternMacro>(
            *(*this).__alloc,
            __tree_node::<ValueTypeExternMacro, PairStringBasicStringConstExternMacro>::__get_value(__ptr),
        );
        allocator_traits::<AllocatorStringValueTypeTreeNodeExternMacro>::deallocate_allocator_ref(
            (*this).__alloc,
            __ptr,
            1,
        );
        Self::call_extern_macro(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeExternMacro, PairStringBasicStringConstExternMacro>,
            >(right),
        );
    }
}

impl TreeTreeDeleterSourceIdSet {
    #[inline]
    pub unsafe fn call_source_id_2(this: *mut Self, __ptr: *mut TreeNodeSourceIdSet) {
        if __ptr.is_null() {
            return;
        }
        Self::call_source_id_2(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceIdSet>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<TreeNodeSourceIdSet>>::destroy_pair_2::<SourceId, SourceId>(
            *(*this).__alloc,
            TreeNodeSourceIdSet::__get_value(__ptr),
        );
        allocator_traits::<allocator<TreeNodeSourceIdSet>>::deallocate_allocator_ref((*this).__alloc, __ptr, 1);
        Self::call_source_id_2(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceIdSet>(right));
    }
}

impl TreeJsonObject {
    #[inline]
    pub unsafe fn assign_move_string___value_type(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign_string___value_type(this, __t, rt::zeroed!(integral_constant<bool>));
        this
    }

    pub unsafe fn __move_assign_string___value_type(this: *mut Self, __t: *mut Self, p2: integral_constant<bool>) {
        Self::destroy_with_nd_string___value_type___tree_node_ptr(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeJsonObject, PairStringBasicStringConstJsonObject>,
            >((*Self::__end_node(this)).__left),
        );
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        Self::__move_assign_alloc(this, __t);
        (*this).__size = (*__t).__size;
        MapValueCompareI8CharTraitsJsonObjectString::assign_move(
            &raw mut (*this).__begin_node as *mut MapValueCompareI8CharTraitsJsonObjectString,
            &raw mut (*__t).__begin_node as *mut MapValueCompareI8CharTraitsJsonObjectString,
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left).__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node(this));
            (*__t).__begin_node = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left = std::ptr::null_mut::<__tree_node_base>();
            (*__t).__size = 0;
        }
    }
}

impl TreeStringMapSourcePosition {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        Self::destroy_with_nd_string(
            this,
            Self::__root::<
                __tree_node<ValueTypeStringMapSourcePosition, PairStringBasicStringConstStringMapSourcePosition>,
            >(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_string(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeStringMapSourcePosition, PairStringBasicStringConstStringMapSourcePosition>,
    ) {
        TreeTreeDeleterStringMapSourcePosition::call_string(
            &mut TreeTreeDeleterStringMapSourcePosition::new(
                &raw mut (*this).__begin_node as *mut AllocatorStringValueTypeTreeNodeStringMapSourcePosition,
            ),
            __nd,
        );
    }
}

impl TreeAnnotationParameter {
    #[inline]
    pub unsafe fn destroy_annotation_parameter(this: *mut Self) {
        Self::destroy_with_nd_annotation_parameter(
            this,
            Self::__root::<__tree_node<ValueTypeAnnotationParameter, PairStringBasicStringConstAnnotationParameter>>(
                this,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_annotation_parameter(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeAnnotationParameter, PairStringBasicStringConstAnnotationParameter>,
    ) {
        TreeTreeDeleterAnnotationParameter::call_annotation_parameter(
            &mut TreeTreeDeleterAnnotationParameter::new(
                &raw mut (*this).__begin_node as *mut AllocatorStringValueTypeTreeNodeAnnotationParameter,
            ),
            __nd,
        );
    }
}

impl TreeExternMacro {
    #[inline]
    pub unsafe fn destroy_extern_macro(this: *mut Self) {
        Self::destroy_with_nd_extern_macro(
            this,
            Self::__root::<__tree_node<ValueTypeExternMacro, PairStringBasicStringConstExternMacro>>(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_extern_macro(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeExternMacro, PairStringBasicStringConstExternMacro>,
    ) {
        TreeTreeDeleterExternMacro::call_extern_macro(
            &mut TreeTreeDeleterExternMacro::new(
                &raw mut (*this).__begin_node as *mut AllocatorStringValueTypeTreeNodeExternMacro,
            ),
            __nd,
        );
    }
}

impl TreeSourceIdSet {
    #[inline]
    pub unsafe fn destroy_source_id(this: *mut Self) {
        Self::destroy_with_nd_source_id_2(this, Self::__root::<TreeNodeSourceIdSet>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_source_id_2(this: *mut Self, __nd: *mut TreeNodeSourceIdSet) {
        TreeTreeDeleterSourceIdSet::call_source_id_2(
            &mut TreeTreeDeleterSourceIdSet::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeSourceIdSet>),
            __nd,
        );
    }
}

impl TreeStringBasicStringString {
    #[inline]
    pub unsafe fn __emplace_unique_piecewise_construct_t_string_3(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*mut basic_string<i8>>,
        __args_3: *mut tuple_5,
    ) -> pair<TreeIteratorStringBasicStringConst, bool> {
        __try_key_extraction_emplace_unique_closure_string_move_tuple_2(
            TreeEmplaceUniqueClosureStringMoveTupleStringString { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureStringMoveTupleStringString_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_string(
        this: *mut Self,
        __src: *mut __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        __construct: TreeCopyConstructTreeClosureStringBasicString,
    ) -> *mut __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst> {
        if __src.is_null() {
            return std::ptr::null_mut::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >();
        }
        rt::scoped!(UniquePtrStringValueTypeTreeNodeStringBasicString, new_node = TreeCopyConstructTreeClosureStringBasicString::call_string(&raw const __construct, __tree_node::<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>::__get_value(__src)));
        rt::scoped!(
            UniquePtrStringValueTypeTreeNodeI8StringBasicString,
            left = UniquePtrStringValueTypeTreeNodeI8StringBasicString::with_p_move(
                Self::__construct_from_tree_string(
                    this,
                    __static_fancy_pointer_cast::<
                        __tree_node_base,
                        __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                    >((*(__src as *mut __tree_end_node)).__left),
                    __construct
                ),
                TreeTreeDeleterStringBasicStringString::new(
                    &raw mut (*this).__begin_node as *mut AllocatorStringValueTypeTreeNodeStringBasicStringConst
                )
            )
        );
        let right: *mut __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst> =
            Self::__construct_from_tree_string(
                this,
                __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                >((*(__src as *mut __tree_node_base)).__right),
                __construct,
            );
        let new_node_ptr: *mut __tree_node<
            ValueTypeStringBasicStringConst,
            PairStringBasicStringConstStringBasicStringConst,
        > = UniquePtrStringValueTypeTreeNodeStringBasicString::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                __tree_node_base,
            >(UniquePtrStringValueTypeTreeNodeI8StringBasicString::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            __tree_node_base,
        >(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                __tree_end_node,
            >(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                __tree_end_node,
            >(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree_string(
        this: *mut Self,
        __src: *mut __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
    ) -> *mut __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst> {
        Self::__construct_from_tree_string(
            this,
            __src,
            TreeCopyConstructTreeClosureStringBasicString { this_: this, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn construct_copy_string(this: *mut Self, __t: *const Self) {
        (*this).__begin_node = Self::__end_node(this);
        (*this).__end_node = __tree_end_node::new();
        _ = allocator_traits::<AllocatorStringValueTypeTreeNodeStringBasicStringConst>::select_on_container_copy_construction(*Self::__node_alloc_const::<AllocatorStringValueTypeTreeNodeStringBasicStringConst>(__t));
        (*this).__size = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) = __static_fancy_pointer_cast::<
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            __tree_node_base,
        >(Self::__copy_construct_tree_string(
            this,
            Self::__root::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(__t),
        ));
        (*(Self::__root::<__tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>>(this) as *mut __tree_node_base)).__parent = Self::__end_node(this);
        (*this).__begin_node = __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(
            (*Self::__end_node(this)).__left,
        ));
        (*this).__size = Self::size(__t);
    }

    pub unsafe fn __construct_node_string___value_type(
        this: *mut Self,
        __args: *const PairStringBasicStringConstStringBasicStringConst,
    ) -> UniquePtrStringValueTypeTreeNodeStringBasicString {
        let na: *mut AllocatorStringValueTypeTreeNodeStringBasicStringConst =
            Self::__node_alloc::<AllocatorStringValueTypeTreeNodeStringBasicStringConst>(this);
        let mut h: UniquePtrStringValueTypeTreeNodeStringBasicString =
            UniquePtrStringValueTypeTreeNodeStringBasicString::new(
                allocator_traits::<AllocatorStringValueTypeTreeNodeStringBasicStringConst>::allocate_allocator_ref_2(
                    na, 1,
                ),
                __tree_node_destructor::<AllocatorStringValueTypeTreeNodeStringBasicStringConst>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_pair(UniquePtrStringValueTypeTreeNodeStringBasicString::deref(&raw const h), *na, __args);
        (*UniquePtrStringValueTypeTreeNodeStringBasicString::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeJsonValue {
    #[inline]
    pub unsafe fn __emplace_unique_piecewise_construct_t_json_value_string_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*const basic_string<i8>>,
        __args_3: *mut tuple_5,
    ) -> pair<TreeIteratorJsonValue, bool> {
        __try_key_extraction_emplace_unique_closure_string_tuple(
            TreeEmplaceUniqueClosureStringTupleJsonValue { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureStringTupleJsonValue_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_piecewise_construct_t_json_value_string_move_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*mut basic_string<i8>>,
        __args_3: *mut tuple_5,
    ) -> pair<TreeIteratorJsonValue, bool> {
        __try_key_extraction_emplace_unique_closure_string_move_tuple_3(
            TreeEmplaceUniqueClosureStringMoveTupleJsonValue { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureStringMoveTupleJsonValue_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_pair_string___value_type(
        this: *mut Self,
        __args: *mut PairStringBasicStringConstJsonValue,
    ) -> pair<TreeIteratorJsonValue, bool> {
        __try_key_extraction_string_pair_move(
            TreeEmplaceUniqueClosureStringValueTypeJsonValue { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureStringValueTypeJsonValue_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_const_string___value_type(
        this: *const Self,
        __key: *const [i8; 7],
    ) -> TreeConstIteratorStringValueTypeJsonValue {
        let __match = Self::__find_equal_i8::<7>(this, __key).second;
        if (*__match).is_null() {
            return Self::end_const::<__tree_node<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>>(this);
        }
        TreeConstIteratorStringValueTypeJsonValue::with_p(__static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>,
        >(*__match))
    }
}

impl TreeInstanceTypeTreeInstanceTypeTree {
    #[inline]
    pub unsafe fn __emplace_unique_instance_type_tree(
        this: *mut Self,
        __args: *mut pair<*mut InstanceTypeTree, UniquePtrInstanceTypeTree>,
    ) -> pair<TreeIteratorInstanceTypeTreeInstanceTypeTree, bool> {
        __try_key_extraction_instance_type_tree(
            TreeEmplaceUniqueClosureInstanceTypeTree { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureInstanceTypeTree_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn erase_instance_type_tree(
        this: *mut Self,
        __p: TreeConstIteratorInstanceTypeTree,
    ) -> TreeIteratorInstanceTypeTreeInstanceTypeTree {
        let np: *mut TreeNodeInstanceTypeTreeInstanceTypeTree =
            TreeConstIteratorInstanceTypeTree::__get_np(&raw const __p);
        let r: TreeIteratorInstanceTypeTreeInstanceTypeTree = Self::__remove_node_pointer_2(this, np);
        let na: *mut allocator<TreeNodeInstanceTypeTreeInstanceTypeTree> =
            Self::__node_alloc::<allocator<TreeNodeInstanceTypeTreeInstanceTypeTree>>(this);
        allocator_traits::<allocator<TreeNodeInstanceTypeTreeInstanceTypeTree>>::destroy_pair_3::<
            *mut InstanceTypeTree,
            InstanceTypeTree,
        >(
            *na,
            TreeConstIteratorInstanceTypeTree::deref::<pair<*mut InstanceTypeTree, UniquePtrInstanceTypeTree>>(
                &raw const __p,
            ) as *mut pair<*mut InstanceTypeTree, UniquePtrInstanceTypeTree>,
        );
        allocator_traits::<allocator<TreeNodeInstanceTypeTreeInstanceTypeTree>>::deallocate_allocator_ref(na, np, 1);
        r
    }
}

impl TreeStringBasicStringDefinitionLocation {
    #[inline]
    pub unsafe fn __emplace_unique_definition_location(
        this: *mut Self,
        __args: *mut PairDefinitionLocationConst,
    ) -> pair<TreeIteratorStringBasicStringDefinitionLocation, bool> {
        __try_key_extraction_definition_location(
            TreeEmplaceUniqueClosureDefinitionLocation { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureDefinitionLocation_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }
}

impl TreeI8CharTraitsString {
    #[inline]
    pub unsafe fn __emplace_unique_string_string(
        this: *mut Self,
        __args: *const basic_string<i8>,
    ) -> pair<TreeIteratorI8CharTraits, bool> {
        __try_key_extraction_string_emplace_unique_closure_2(
            TreeEmplaceUniqueClosureStringBasicStringI8Allocator { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureStringBasicStringI8Allocator_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_basic_string(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) -> pair<TreeIteratorI8CharTraits, bool> {
        __try_key_extraction_string_move(
            TreeEmplaceUniqueClosureStringBasicStringI8 { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureStringBasicStringI8_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_string_ptr(
        this: *mut Self,
        mut __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<TreeNodeI8CharTraitsString>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left,
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(
                    UniquePtrStringTreeNode::release(
                        &mut rt::scoped(Self::__construct_node_11::<*const basic_string<i8>>(this, __first)).0,
                    ),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node: *mut TreeNodeI8CharTraitsString =
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(__tree_max(
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(Self::__root::<
                    TreeNodeI8CharTraitsString,
                >(this)),
            ));
        while __first != __last {
            __try_key_extraction_string_insert_range_unique_closure(
                TreeInsertRangeUniqueClosureStringPtr {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                TreeInsertRangeUniqueClosureStringPtr_2 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn find_const_string_basic_string(
        this: *const Self,
        __key: *const basic_string<i8>,
    ) -> TreeConstIteratorStringBasicString {
        let __match = Self::__find_equal_string_basic_string(this, __key).second;
        if (*__match).is_null() {
            return Self::end_const::<TreeNodeI8CharTraitsString>(this);
        }
        TreeConstIteratorStringBasicString::with_p(__static_fancy_pointer_cast::<
            __tree_node_base,
            TreeNodeI8CharTraitsString,
        >(*__match))
    }

    #[inline]
    pub unsafe fn __find_equal_string_basic_string(
        this: *const Self,
        __v: *const basic_string<i8>,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        Self::__find_equal_mut_string_basic_string_string(this as *mut Self, __v)
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_mut_string_basic_string_string(
        this: *mut Self,
        __v: *const basic_string<i8>,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd: *mut TreeNodeI8CharTraitsString = Self::__root::<TreeNodeI8CharTraitsString>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node = Self::__end_node(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr: *mut *mut __tree_node_base = Self::__root_ptr(this);
        loop {
            let comp_res: __eager_compare_result = LazySynthThreeWayComparatorStringBasicStringConst::call_string(
                __v,
                TreeNodeI8CharTraitsString::__get_value(nd),
            );
            if comp_res.__less() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }
}

impl TreeCppInclude {
    #[inline]
    pub unsafe fn __emplace_unique_cpp_include(
        this: *mut Self,
        __args: *mut CppInclude,
    ) -> pair<TreeIteratorCppInclude, bool> {
        __try_key_extraction_cpp_include(
            TreeEmplaceUniqueClosureCppInclude { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureCppInclude_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }
}

impl TreeSourceIdSourceId {
    #[inline]
    pub unsafe fn __emplace_unique_source_id_source_id(
        this: *mut Self,
        __args: *const SourceId,
    ) -> pair<TreeIteratorSourceId, bool> {
        __try_key_extraction_source_id(
            TreeEmplaceUniqueClosureSourceIdSourceId { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureSourceIdSourceId_4 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_source_id_source_id_move(
        this: *mut Self,
        __args: *mut SourceId,
    ) -> pair<TreeIteratorSourceId, bool> {
        __try_key_extraction_source_id_move(
            TreeEmplaceUniqueClosureSourceIdSourceId_2 { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureSourceIdSourceId_3 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn __find_equal_mut_source_id(
        this: *mut Self,
        __v: *const SourceId,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd: *mut __tree_node_2<SourceId> = Self::__root::<__tree_node_2<SourceId>>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node = Self::__end_node(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr: *mut *mut __tree_node_base = Self::__root_ptr(this);
        let transparent: LessVoid = __as_transparent_less::<SourceId>(*Self::value_comp(this));
        let comp: __lazy_synth_three_way_comparator<LessVoid, SourceId> =
            __lazy_synth_three_way_comparator::<LessVoid, SourceId>::new(&raw const transparent);
        loop {
            let comp_res: __lazy_compare_result<LessVoid, SourceId> =
                __lazy_synth_three_way_comparator::<LessVoid, SourceId>::call(
                    &raw const comp,
                    __v,
                    <__tree_node_2<SourceId>>::__get_value(nd),
                );
            if __lazy_compare_result::<LessVoid, SourceId>::__less_source_id(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<SourceId>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<SourceId>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if __lazy_compare_result::<LessVoid, SourceId>::__greater_source_id(&raw const comp_res) {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<SourceId>, __tree_end_node>(nd),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<SourceId>>((*nd).__right);
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node_2<SourceId>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __count_unique_source_id(this: *const Self, __k: *const SourceId) -> usize {
        let mut rt_: *mut __tree_node_2<SourceId> = Self::__root::<__tree_node_2<SourceId>>(this);
        let comp: LazySynthThreeWayComparatorSourceId =
            LazySynthThreeWayComparatorSourceId::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res: LazyCompareResultSourceId = LazySynthThreeWayComparatorSourceId::call(
                &raw const comp,
                __k,
                <__tree_node_2<SourceId>>::__get_value(rt_),
            );
            if LazyCompareResultSourceId::__less_source_id(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<SourceId>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if LazyCompareResultSourceId::__greater_source_id(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<SourceId>>((*rt_).__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeEmplaceUniqueClosureStringValueTypeJsonValue {
    #[inline]
    pub unsafe fn call_string___value_type(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut PairStringBasicStringConstJsonValue,
    ) -> pair<TreeIteratorJsonValue, bool> {
        let pair { first: __parent, second: __child } = TreeJsonValue::__find_equal_mut_string((*this).this_, __key);
        let mut r: *mut __tree_node<ValueTypeJsonValue, PairStringBasicStringConstJsonValue> =
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>,
            >(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrStringValueTypeTreeNodeJsonValue,
                h = TreeJsonValue::__construct_node_pair_move_4((*this).this_, __args2)
            );
            TreeJsonValue::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<
                    __tree_node<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>,
                    __tree_node_base,
                >(UniquePtrStringValueTypeTreeNodeJsonValue::get(&raw const h)),
            );
            r = UniquePtrStringValueTypeTreeNodeJsonValue::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorJsonValue::with_p(r), inserted)
    }
}

impl TreeEmplaceUniqueClosureInstanceTypeTree {
    #[inline]
    pub unsafe fn call_instance_type_tree(
        this: *const Self,
        __key: *const *mut InstanceTypeTree,
        __args2: *mut pair<*mut InstanceTypeTree, UniquePtrInstanceTypeTree>,
    ) -> pair<TreeIteratorInstanceTypeTreeInstanceTypeTree, bool> {
        let pair { first: __parent, second: __child } = TreeInstanceTypeTreeInstanceTypeTree::__find_equal_mut_ptr::<
            *mut InstanceTypeTree,
            LazySynthThreeWayComparatorInstanceTypeTree,
            CompareUnconstrainedTypes,
        >((*this).this_, __key);
        let mut r: *mut TreeNodeInstanceTypeTreeInstanceTypeTree =
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeInstanceTypeTreeInstanceTypeTree>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrInstanceTypeTreePtrValueTypeTreeNode,
                h = TreeInstanceTypeTreeInstanceTypeTree::__construct_node_pair_move_2((*this).this_, __args2)
            );
            TreeInstanceTypeTreeInstanceTypeTree::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeInstanceTypeTreeInstanceTypeTree, __tree_node_base>(
                    UniquePtrInstanceTypeTreePtrValueTypeTreeNode::get(&raw const h),
                ),
            );
            r = UniquePtrInstanceTypeTreePtrValueTypeTreeNode::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorInstanceTypeTreeInstanceTypeTree::with_p(r), inserted)
    }
}

impl TreeEmplaceUniqueClosureDefinitionLocation {
    #[inline]
    pub unsafe fn call_definition_location(
        this: *const Self,
        __key: *const DefinitionLocation,
        __args2: *mut PairDefinitionLocationConst,
    ) -> pair<TreeIteratorStringBasicStringDefinitionLocation, bool> {
        let pair { first: __parent, second: __child } = TreeStringBasicStringDefinitionLocation::__find_equal_mut_3::<
            DefinitionLocation,
            MapValueCompareStringVoidDefinitionLocation,
            LazySynthThreeWayComparatorStringDefinitionLocation,
        >((*this).this_, __key);
        let mut r: *mut __tree_node<ValueTypeStringBasicStringDefinitionLocation, PairDefinitionLocationConst> =
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeStringBasicStringDefinitionLocation, PairDefinitionLocationConst>,
            >(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrDefinitionLocation,
                h = TreeStringBasicStringDefinitionLocation::__construct_node_pair_move_4((*this).this_, __args2)
            );
            TreeStringBasicStringDefinitionLocation::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<
                    __tree_node<ValueTypeStringBasicStringDefinitionLocation, PairDefinitionLocationConst>,
                    __tree_node_base,
                >(UniquePtrDefinitionLocation::get(&raw const h)),
            );
            r = UniquePtrDefinitionLocation::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorStringBasicStringDefinitionLocation::with_p(r), inserted)
    }
}

impl TreeEmplaceUniqueClosureCppInclude {
    #[inline]
    pub unsafe fn call_cpp_include(
        this: *const Self,
        __key: *const CppInclude,
        __args2: *mut CppInclude,
    ) -> pair<TreeIteratorCppInclude, bool> {
        let pair { first: __parent, second: __child } = TreeCppInclude::__find_equal_mut_3::<
            CppInclude,
            LessVoid,
            __lazy_synth_three_way_comparator<LessVoid, CppInclude>,
        >((*this).this_, __key);
        let mut r: *mut __tree_node<CppInclude, CppInclude> =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<CppInclude, CppInclude>>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrCppInclude,
                h = TreeCppInclude::__construct_node_11::<*mut CppInclude>((*this).this_, __args2)
            );
            TreeCppInclude::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<CppInclude, CppInclude>, __tree_node_base>(
                    UniquePtrCppInclude::get(&raw const h),
                ),
            );
            r = UniquePtrCppInclude::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorCppInclude::with_p(r), inserted)
    }
}

impl TreeEmplaceUniqueClosureSourceIdSourceId {
    #[inline]
    pub unsafe fn call_source_id(
        this: *const Self,
        __key: *const SourceId,
        __args2: *const SourceId,
    ) -> pair<TreeIteratorSourceId, bool> {
        let pair { first: __parent, second: __child } =
            TreeSourceIdSourceId::__find_equal_mut_source_id((*this).this_, __key);
        let mut r: *mut __tree_node_2<SourceId> =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<SourceId>>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrSourceIdTreeNode,
                h = TreeSourceIdSourceId::__construct_node_8::<
                    SourceId,
                    UniquePtrSourceIdTreeNode,
                    __tree_node_2<SourceId>,
                    *const SourceId,
                >((*this).this_, *__args2)
            );
            TreeSourceIdSourceId::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node_2<SourceId>, __tree_node_base>(
                    UniquePtrSourceIdTreeNode::get(&raw const h),
                ),
            );
            r = UniquePtrSourceIdTreeNode::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorSourceId::with_p(r), inserted)
    }
}

impl TreeEmplaceUniqueClosureSourceIdSourceId_2 {
    #[inline]
    pub unsafe fn call_source_id(
        this: *const Self,
        __key: *const SourceId,
        __args2: *mut SourceId,
    ) -> pair<TreeIteratorSourceId, bool> {
        let pair { first: __parent, second: __child } =
            TreeSourceIdSourceId::__find_equal_mut_source_id((*this).this_, __key);
        let mut r: *mut __tree_node_2<SourceId> =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<SourceId>>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrSourceIdTreeNode,
                h = TreeSourceIdSourceId::__construct_node_8::<
                    SourceId,
                    UniquePtrSourceIdTreeNode,
                    __tree_node_2<SourceId>,
                    SourceId,
                >((*this).this_, *__args2)
            );
            TreeSourceIdSourceId::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node_2<SourceId>, __tree_node_base>(
                    UniquePtrSourceIdTreeNode::get(&raw const h),
                ),
            );
            r = UniquePtrSourceIdTreeNode::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorSourceId::with_p(r), inserted)
    }
}

impl TreeTypeLess {
    #[inline]
    pub unsafe fn __insert_range_unique_type(
        this: *mut Self,
        mut __first: *const *const Type,
        __last: *const *const Type,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__tree_node<*const Type, *const Type>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left,
                __static_fancy_pointer_cast::<__tree_node<*const Type, *const Type>, __tree_node_base>(
                    UniquePtrTypePtrTreeNodeType::release(&mut rt::scoped(Self::__construct_node_6(this, *__first)).0),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node: *mut __tree_node<*const Type, *const Type> = __static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<*const Type, *const Type>,
        >(__tree_max(
            __static_fancy_pointer_cast::<__tree_node<*const Type, *const Type>, __tree_node_base>(Self::__root::<
                __tree_node<*const Type, *const Type>,
            >(this)),
        ));
        while __first != __last {
            __try_key_extraction_insert_range_unique_closure::<
                *const Type,
                TypeLess,
                allocator<*const Type>,
                *const *const Type,
                Self,
                __tree_node<*const Type, *const Type>,
                *const *const Type,
                *const Type,
            >(
                TreeInsertRangeUniqueClosureType {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                TreeInsertRangeUniqueClosureType_2 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __construct_from_tree_type(
        this: *mut Self,
        __src: *mut __tree_node<*const Type, *const Type>,
        __construct: TreeCopyConstructTreeClosureType,
    ) -> *mut __tree_node<*const Type, *const Type> {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node<*const Type, *const Type>>();
        }
        rt::scoped!(
            UniquePtrTypePtrTreeNodeType,
            new_node = TreeCopyConstructTreeClosureType::call_type(
                &raw const __construct,
                *__tree_node::<*const Type, *const Type>::__get_value(__src)
            )
        );
        rt::scoped!(
            UniquePtrTypePtrTreeNodeTreeDeleter,
            left = UniquePtrTypePtrTreeNodeTreeDeleter::with_p_move(
                Self::__construct_from_tree_type(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*const Type, *const Type>>(
                        (*(__src as *mut __tree_end_node)).__left
                    ),
                    __construct
                ),
                TreeTreeDeleterTypeLess::new(&raw mut (*this).__begin_node as *mut AllocatorTypePtrTreeNode)
            )
        );
        let right: *mut __tree_node<*const Type, *const Type> = Self::__construct_from_tree_type(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*const Type, *const Type>>(
                (*(__src as *mut __tree_node_base)).__right,
            ),
            __construct,
        );
        let new_node_ptr: *mut __tree_node<*const Type, *const Type> =
            UniquePtrTypePtrTreeNodeType::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<__tree_node<*const Type, *const Type>, __tree_node_base>(
                UniquePtrTypePtrTreeNodeTreeDeleter::release(&raw mut left),
            );
        (*(new_node_ptr as *mut __tree_node_base)).__right =
            __static_fancy_pointer_cast::<__tree_node<*const Type, *const Type>, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<__tree_node<*const Type, *const Type>, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<__tree_node<*const Type, *const Type>, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree_type(
        this: *mut Self,
        __src: *mut __tree_node<*const Type, *const Type>,
    ) -> *mut __tree_node<*const Type, *const Type> {
        Self::__construct_from_tree_type(
            this,
            __src,
            TreeCopyConstructTreeClosureType { this_: this, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn erase_type(this: *mut Self, __p: TreeConstIteratorType) -> TreeIteratorType {
        let np: *mut __tree_node<*const Type, *const Type> = TreeConstIteratorType::__get_np(&raw const __p);
        let r: TreeIteratorType = Self::__remove_node_pointer_2(this, np);
        let na: *mut AllocatorTypePtrTreeNode = Self::__node_alloc::<AllocatorTypePtrTreeNode>(this);
        allocator_traits::<AllocatorTypePtrTreeNode>::deallocate_allocator_ref(na, np, 1);
        r
    }
}

impl TreeInsertRangeUniqueClosureType {
    #[inline]
    pub unsafe fn call_type(this: *const Self, __key: *const *const Type, __val: *const *const Type) {
        if (*TreeTypeLess::value_comp((*this).this_))
            .call(*__tree_node::<*const Type, *const Type>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(UniquePtrTypePtrTreeNodeType, nd = TreeTypeLess::__construct_node_6((*this).this_, *__val));
            TreeTypeLess::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<__tree_node<*const Type, *const Type>, __tree_end_node>(
                    *(*this).__max_node,
                ),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<__tree_node<*const Type, *const Type>, __tree_node_base>(
                    UniquePtrTypePtrTreeNodeType::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrTypePtrTreeNodeType::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = TreeTypeLess::__find_equal_mut_ptr::<
                *const Type,
                __lazy_synth_three_way_comparator<TypeLess, *const Type>,
                TypeLess,
            >((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(UniquePtrTypePtrTreeNodeType, nd = TreeTypeLess::__construct_node_6((*this).this_, *__val));
                TreeTypeLess::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node<*const Type, *const Type>, __tree_node_base>(
                        UniquePtrTypePtrTreeNodeType::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureStringPtr {
    #[inline]
    pub unsafe fn call_string_ptr(this: *const Self, __key: *const basic_string<i8>, __val: *const basic_string<i8>) {
        if (*TreeI8CharTraitsString::value_comp((*this).this_))
            .call_string(TreeNodeI8CharTraitsString::__get_value(*(*this).__max_node), __key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrStringTreeNode,
                nd = TreeI8CharTraitsString::__construct_node_11::<*const basic_string<i8>>((*this).this_, __val)
            );
            TreeI8CharTraitsString::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(
                    UniquePtrStringTreeNode::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrStringTreeNode::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } =
                TreeI8CharTraitsString::__find_equal_mut_string_basic_string_string((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrStringTreeNode,
                    nd = TreeI8CharTraitsString::__construct_node_11::<*const basic_string<i8>>((*this).this_, __val)
                );
                TreeI8CharTraitsString::__insert_node_at(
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

impl TreeCopyConstructTreeClosureType {
    #[inline]
    pub unsafe fn call_type(this: *const Self, __val: *const Type) -> UniquePtrTypePtrTreeNodeType {
        TreeTypeLess::__construct_node_6((*this).this_, __val)
    }
}

impl TreeCopyConstructTreeClosureStringBasicString {
    #[inline]
    pub unsafe fn call_string(
        this: *const Self,
        __val: *const PairStringBasicStringConstStringBasicStringConst,
    ) -> UniquePtrStringValueTypeTreeNodeStringBasicString {
        TreeStringBasicStringString::__construct_node_string___value_type((*this).this_, __val)
    }
}

impl rt::Destroy for TreeItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeItem) { TreeItem::destroy_4(this) }
}

impl rt::Destroy for TreeTypeLess {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeTypeLess) { TreeTypeLess::destroy_4(this) }
}

impl rt::Destroy for TreeSymbolFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSymbolFn) { TreeSymbolFn::destroy(this) }
}

impl rt::Destroy for TreeStringBasicStringExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeStringBasicStringExternMacro) { TreeStringBasicStringExternMacro::destroy(this) }
}

impl rt::Destroy for TreeInstanceTypeTreeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeInstanceTypeTreeI32) { TreeInstanceTypeTreeI32::destroy_6(this) }
}

impl rt::Destroy for TreeJsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeJsonObject) { TreeJsonObject::destroy_11(this) }
}

impl rt::Destroy for TreeAggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeAggregateType) { TreeAggregateType::destroy_11(this) }
}

impl rt::Destroy for TreeClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeClassType) { TreeClassType::destroy_11(this) }
}

impl rt::Destroy for TreeStringMapSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeStringMapSourcePosition) { TreeStringMapSourcePosition::destroy_string(this) }
}

impl rt::Destroy for TreeAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeAnnotationParameter) {
        TreeAnnotationParameter::destroy_annotation_parameter(this)
    }
}

impl rt::Destroy for TreeStringBasicStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeStringBasicStringString) { TreeStringBasicStringString::destroy_12(this) }
}

impl rt::Destroy for TreeExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeExternMacro) { TreeExternMacro::destroy_extern_macro(this) }
}

impl rt::Destroy for TreeUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeUsizeString) { TreeUsizeString::destroy_11(this) }
}

impl rt::Destroy for TreeBitFieldStructDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeBitFieldStructDeclaration) { TreeBitFieldStructDeclaration::destroy_11(this) }
}

impl rt::Destroy for TreeLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeLocalValue) { TreeLocalValue::destroy_12(this) }
}

impl rt::Destroy for TreeSourceIdString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourceIdString) { TreeSourceIdString::destroy_11(this) }
}

impl rt::Destroy for TreeSourcePositionString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourcePositionString) { TreeSourcePositionString::destroy_11(this) }
}

impl rt::Destroy for TreeSymbolString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSymbolString) { TreeSymbolString::destroy_12(this) }
}

impl rt::Destroy for TreeVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeVisitResult) { TreeVisitResult::destroy_12(this) }
}

impl rt::Destroy for TreeJsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeJsonValue) { TreeJsonValue::destroy_12(this) }
}

impl rt::Destroy for TreeInstanceTypeTreeInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeInstanceTypeTreeInstanceTypeTree) {
        TreeInstanceTypeTreeInstanceTypeTree::destroy_6(this)
    }
}

impl rt::Destroy for TreeStringBasicStringDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeStringBasicStringDefinitionLocation) {
        TreeStringBasicStringDefinitionLocation::destroy(this)
    }
}

impl rt::Destroy for TreeSourceIdSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourceIdSet) { TreeSourceIdSet::destroy_source_id(this) }
}

impl rt::Destroy for TreeSourcePositionPairVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourcePositionPairVector) { TreeSourcePositionPairVector::destroy_14(this) }
}

impl rt::Destroy for TreeDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeDeclarable) { TreeDeclarable::destroy_14(this) }
}

impl rt::Destroy for TreePerFileStreams {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreePerFileStreams) { TreePerFileStreams::destroy(this) }
}

impl rt::Destroy for TreePublishDiagnosticsNotification {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreePublishDiagnosticsNotification) {
        TreePublishDiagnosticsNotification::destroy(this)
    }
}

impl rt::Destroy for TreeSourceIdTorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourceIdTorqueMacro) { TreeSourceIdTorqueMacro::destroy_4(this) }
}

impl rt::Destroy for TreeI8CharTraitsString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeI8CharTraitsString) { TreeI8CharTraitsString::destroy(this) }
}

impl rt::Destroy for TreeCppInclude {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeCppInclude) { TreeCppInclude::destroy(this) }
}

impl rt::Destroy for TreeSourceIdSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourceIdSourceId) { TreeSourceIdSourceId::destroy_15(this) }
}

impl TreeInstanceTypeTreeI32 {
    /// Find upper_bound place to insert
    /// Set __parent to parent of null leaf
    /// Return reference to null leaf
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node,
        __v: *const pair<i32, UniquePtrInstanceTypeTree>,
    ) -> *mut *mut __tree_node_base {
        let mut nd: *mut TreeNodeInstanceTypeTreeI32 = Self::__root::<TreeNodeInstanceTypeTreeI32>(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp(this)).call(*__v, *TreeNodeInstanceTypeTreeI32::__get_value(nd)) {
                    if !(*(nd as *mut __tree_end_node)).__left.is_null() {
                        nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeInstanceTypeTreeI32>(
                            (*(nd as *mut __tree_end_node)).__left,
                        );
                    } else {
                        *__parent = __static_fancy_pointer_cast::<TreeNodeInstanceTypeTreeI32, __tree_end_node>(nd);
                        return &raw mut (**__parent).__left;
                    }
                } else if !(*(nd as *mut __tree_node_base)).__right.is_null() {
                    nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeInstanceTypeTreeI32>(
                        (*(nd as *mut __tree_node_base)).__right,
                    );
                } else {
                    *__parent = __static_fancy_pointer_cast::<TreeNodeInstanceTypeTreeI32, __tree_end_node>(nd);
                    return &raw mut (*(nd as *mut __tree_node_base)).__right;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left
    }

    pub unsafe fn __emplace_multi_i32(
        this: *mut Self,
        __args: *mut pair<i32, UniquePtrInstanceTypeTree>,
    ) -> TreeIteratorInstanceTypeTreeI32 {
        rt::scoped!(
            UniquePtrI32ValueTypeTreeNodeInstanceTypeTree,
            h = Self::__construct_node_pair_move_2(this, __args)
        );
        let mut parent = std::ptr::null_mut::<__tree_end_node>();
        let child: *mut *mut __tree_node_base = Self::__find_leaf_high(
            this,
            &raw mut parent,
            TreeNodeInstanceTypeTreeI32::__get_value(UniquePtrI32ValueTypeTreeNodeInstanceTypeTree::arrow(
                &raw const h,
            )),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast::<TreeNodeInstanceTypeTreeI32, __tree_node_base>(
                UniquePtrI32ValueTypeTreeNodeInstanceTypeTree::get(&raw const h),
            ),
        );
        TreeIteratorInstanceTypeTreeI32::with_p(__static_fancy_pointer_cast_2::<TreeNodeInstanceTypeTreeI32>(
            UniquePtrI32ValueTypeTreeNodeInstanceTypeTree::release(&raw mut h),
        ))
    }
}

impl TreeSourceIdTorqueMacro {
    pub unsafe fn __find_equal_mut_torque_macro(
        this: *mut Self,
        __v: *const pair<*mut TorqueMacro, SourceId>,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd: *mut TreeNodeSourceId = Self::__root::<TreeNodeSourceId>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node = Self::__end_node(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr: *mut *mut __tree_node_base = Self::__root_ptr(this);
        loop {
            let comp_res: __eager_compare_result =
                LazySynthThreeWayComparatorTorqueMacro::call_void(*__v, *TreeNodeSourceId::__get_value(nd));
            if comp_res.__less() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeSourceId, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceId>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeSourceId, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceId>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<TreeNodeSourceId, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl TreeClassType {
    pub unsafe fn __count_unique_string___value_type(this: *const Self, __k: *const basic_string<i8>) -> usize {
        let mut rt_: *mut __tree_node<ValueTypeClassType, PairStringBasicStringConstClassType> =
            Self::__root::<__tree_node<ValueTypeClassType, PairStringBasicStringConstClassType>>(this);
        let comp: LazySynthThreeWayComparatorI8CharTraitsClassTypeString =
            LazySynthThreeWayComparatorI8CharTraitsClassTypeString::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res: __eager_compare_result = LazySynthThreeWayComparatorI8CharTraitsClassTypeString::call_string(
                &raw const comp,
                __k,
                __tree_node::<ValueTypeClassType, PairStringBasicStringConstClassType>::__get_value(rt_),
            );
            if comp_res.__less() {
                rt_ = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeClassType, PairStringBasicStringConstClassType>,
                >((*(rt_ as *mut __tree_end_node)).__left);
            } else if comp_res.__greater() {
                rt_ = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeClassType, PairStringBasicStringConstClassType>,
                >((*(rt_ as *mut __tree_node_base)).__right);
            } else {
                return 1;
            }
        }
        0
    }
}
