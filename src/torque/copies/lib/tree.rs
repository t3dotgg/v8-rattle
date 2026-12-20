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

use std::marker::PhantomData;
use std::ptr;
use crate::lib::functional::{LessVoid, less};
use crate::lib::map::{
    LazySynthThreeWayComparatorI8CharTraitsClassTypeString, MapSourcePosition,
    MapValueCompareI8CharTraitsJsonObjectString,
};
use crate::lib::memory::{
    UniquePtrI32ValueType, UniquePtrStringTreeNode, UniquePtrStringValueTypeString, UniquePtrTypePtr,
    __static_fancy_pointer_cast, __static_fancy_pointer_cast_2, allocator, allocator_traits, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::tree::{
    CopyConstructTreeClosure, CopyConstructTreeClosureString, TreeAggregateType, TreeAnnotationParameter,
    TreeBitFieldStructDeclaration, TreeClassType, TreeCppInclude, TreeDeclarable, TreeDeleterAnnotationParameter,
    TreeDeleterExternMacro, TreeDeleterSourceIdSet, TreeDeleterStringBasicStringString,
    TreeDeleterStringMapSourcePosition, TreeDeleterTypeLess, TreeEmplaceUniqueClosureCppInclude,
    TreeEmplaceUniqueClosureCppInclude_2, TreeEmplaceUniqueClosureI8, TreeEmplaceUniqueClosureI8_2,
    TreeEmplaceUniqueClosureStringMap, TreeEmplaceUniqueClosureStringMap_2, TreeExternMacro, TreeI8CharTraitsString,
    TreeInsertRangeUniqueClosure, TreeInsertRangeUniqueClosure_2, TreeInstanceTypeTreeI32,
    TreeInstanceTypeTreeInstanceTypeTree, TreeItem, TreeJsonObject, TreeJsonValue, TreeLocalValue,
    TreeNodeAnnotationParameter, TreeNodeClassType, TreeNodeJsonObject, TreeNodeJsonValue, TreeNodeLocalValue,
    TreeNodeSourceIdSet, TreeNodeSourceIdTorqueMacro, TreeNodeStringConst, TreeNodeStringMapSourcePosition,
    TreeNodeSymbolString, TreeNodeUsizeString, TreePerFileStreams, TreePublishDiagnosticsNotification, TreeSourceIdSet,
    TreeSourceIdSourceId, TreeSourceIdString, TreeSourceIdTorqueMacro, TreeSourcePositionPair,
    TreeSourcePositionString, TreeStringBasicStringDefinitionLocation, TreeStringBasicStringExternMacro,
    TreeStringBasicStringString, TreeStringMapSourcePosition, TreeSymbolFn, TreeSymbolString, TreeUsizeString,
    TreeVisitResult, __tree, __tree_const_iterator, __tree_end_node, __tree_is_left_child, __tree_iterator, __tree_max,
    __tree_node, __tree_node_2, __tree_node_base, __tree_node_destructor,
};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::type_traits::{__as_transparent_less, false_type};
use crate::lib::utility::{
    LazySynthThreeWayComparatorTorqueMacro, PairCppIncludeTreeIterator, PairI32ConstInstanceTypeTree,
    PairInstanceTypeTree, PairStringBasicStringExternMacro, PairStringTreeIterator,
    PairStringValueTypeStringMapSourcePosition, __eager_compare_result, __lazy_compare_result,
    __lazy_synth_three_way_comparator, __lazy_synth_three_way_comparator_2,
    __try_key_extraction_emplace_unique_closure_emplace_unique_closure_move,
    __try_key_extraction_insert_range_unique_closure, pair, piecewise_construct_t,
};
use crate::opaque::{
    ValueTypeExternMacro, ValueTypeInstanceTypeTreeI32, ValueTypeInstanceTypeTreeInstanceTypeTree, __value_type,
};
use crate::src::torque::ast::AnnotationParameter;
use crate::src::torque::copies::lib::memory::{
    __construct_at_piecewise_construct_t, __construct_at_string_pair, __construct_at_string_pair_move,
};
use crate::src::torque::copies::lib::utility::{
    __try_key_extraction_cpp_include, __try_key_extraction_piecewise_construct_t,
};
use crate::src::torque::declarable::{ExternMacro, TorqueMacro};
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::global_context::CppInclude;
use crate::src::torque::implementation_visitor::LocalValue;
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::types::{Type, TypeLess};

/// Returns:  pointer to the previous in-order node before __x.
/// Note: __x may be the end node.
#[inline]
pub unsafe fn __tree_prev_iter(__x: *mut __tree_end_node) -> *mut __tree_node_base {
    if !(*__x).__left.is_null() {
        return __tree_max((*__x).__left);
    }
    let mut xx: *mut __tree_node_base = __static_fancy_pointer_cast::<_, __tree_node_base>(__x);
    while __tree_is_left_child(xx) {
        xx = __tree_node_base::__parent_unsafe(xx);
    }
    __tree_node_base::__parent_unsafe(xx)
}

impl TreeNodeStringMapSourcePosition {
    #[inline]
    pub unsafe fn construct_string_tuple_string(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_allocator_value_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl TreeNodeAnnotationParameter {
    #[inline]
    pub unsafe fn construct_string_value_type_annotation_parameter(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut pair<string, pair<AnnotationParameter, SourcePosition>>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_value_type_annotation_parameter(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl TreeNodeStringConst {
    #[inline]
    pub unsafe fn construct_string_value_type_string(
        this: *mut Self,
        __na: allocator<TreeNodeStringConst>,
        __args: *const pair<string, string>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::construct_string_pair_2(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn construct_string_value_type_string_move(
        this: *mut Self,
        __na: allocator<TreeNodeStringConst>,
        __args: *mut pair<string, string>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<TreeNodeStringConst>>::construct_string_value_type_string(
            __na,
            Self::__get_value(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn construct_string(
        this: *mut Self,
        __na: allocator<TreeNodeStringConst>,
        __args: *mut string,
        __args_2: *const string,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<TreeNodeStringConst>>::construct_string_tree_node(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
        );
    }
}

impl TreeNodeUsizeString {
    #[inline]
    pub unsafe fn construct_string_tuple_usize(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::construct_allocator_string_2(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl TreeNodeLocalValue {
    #[inline]
    pub unsafe fn construct_string_value_type_local_value(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut pair<string, LocalValue>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_value_type_local_value(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl TreeNodeJsonValue {
    #[inline]
    pub unsafe fn construct_string_value_type_json_value(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut pair<string, JsonValue>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_value_type_json_value(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __tree_node_destructor<allocator<TreeNodeStringMapSourcePosition>> {
    #[inline]
    pub unsafe fn call_string_2(this: *mut Self, __p: *mut TreeNodeStringMapSourcePosition) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<TreeNodeStringMapSourcePosition>>::destroy_string_value_type(
                *(*this).__na,
                TreeNodeStringMapSourcePosition::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<TreeNodeAnnotationParameter>> {
    #[inline]
    pub unsafe fn call_annotation_parameter(this: *mut Self, __p: *mut TreeNodeAnnotationParameter) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<TreeNodeAnnotationParameter>>::destroy_string_value_type(
                *(*this).__na,
                TreeNodeAnnotationParameter::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>>> {
    #[inline]
    pub unsafe fn call_extern_macro(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::destroy_string_pair_ptr::<*const ExternMacro>(
                *(*this).__na,
                __tree_node::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<TreeNodeSourceIdSet>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut TreeNodeSourceIdSet) {
        if (*this).__value_constructed {
            allocator_traits::destroy_pair_6::<SourceId, SourceId>(
                *(*this).__na,
                TreeNodeSourceIdSet::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

impl __tree_iterator<__value_type<string, Symbol>, *mut TreeNodeSymbolString> {
    #[inline]
    pub unsafe fn dec_string(this: *mut Self) -> *mut Self {
        (*this).__ptr =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_prev_iter((*this).__ptr));
        this
    }
}

impl TreeDeleterStringMapSourcePosition {
    #[inline]
    pub unsafe fn call_string(this: *mut Self, __ptr: *mut TreeNodeStringMapSourcePosition) {
        if __ptr.is_null() {
            return;
        }
        Self::call_string(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeStringMapSourcePosition>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<TreeNodeStringMapSourcePosition>>::destroy_string_value_type(
            *(*this).__alloc,
            TreeNodeStringMapSourcePosition::__get_value(__ptr),
        );
        allocator_traits::deallocate_allocator((*this).__alloc, __ptr, 1);
        Self::call_string(this, __static_fancy_pointer_cast::<_, TreeNodeStringMapSourcePosition>(right));
    }
}

impl TreeDeleterAnnotationParameter {
    #[inline]
    pub unsafe fn call_annotation_parameter(this: *mut Self, __ptr: *mut TreeNodeAnnotationParameter) {
        if __ptr.is_null() {
            return;
        }
        Self::call_annotation_parameter(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeAnnotationParameter>((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<TreeNodeAnnotationParameter>>::destroy_string_value_type(
            *(*this).__alloc,
            TreeNodeAnnotationParameter::__get_value(__ptr),
        );
        allocator_traits::deallocate_allocator((*this).__alloc, __ptr, 1);
        Self::call_annotation_parameter(this, __static_fancy_pointer_cast::<_, TreeNodeAnnotationParameter>(right));
    }
}

impl TreeDeleterExternMacro {
    #[inline]
    pub unsafe fn call_extern_macro(
        this: *mut Self,
        __ptr: *mut __tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_extern_macro(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::destroy_string_pair_ptr::<*const ExternMacro>(
            *(*this).__alloc,
            __tree_node::__get_value(__ptr),
        );
        allocator_traits::deallocate_allocator((*this).__alloc, __ptr, 1);
        Self::call_extern_macro(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>>(
                right,
            ),
        );
    }
}

impl TreeDeleterSourceIdSet {
    #[inline]
    pub unsafe fn call_source_id(this: *mut Self, __ptr: *mut TreeNodeSourceIdSet) {
        if __ptr.is_null() {
            return;
        }
        Self::call_source_id(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeSourceIdSet>((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::destroy_pair_6::<SourceId, SourceId>(
            *(*this).__alloc,
            TreeNodeSourceIdSet::__get_value(__ptr),
        );
        allocator_traits::deallocate_allocator((*this).__alloc, __ptr, 1);
        Self::call_source_id(this, __static_fancy_pointer_cast::<_, TreeNodeSourceIdSet>(right));
    }
}

impl TreeJsonObject {
    #[inline]
    pub unsafe fn assign_move_string_value_type(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign_string_value_type(this, __t, rt::zeroed!(false_type));
        this
    }

    pub unsafe fn __move_assign_string_value_type(this: *mut Self, __t: *mut Self, p2: false_type) {
        Self::destroy_with_nd_string_value_type(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeJsonObject>((*Self::__end_node_mut(this)).__left),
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
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node_mut(this));
            (*__t).__begin_node = Self::__end_node_mut(__t);
            (*Self::__end_node_mut(__t)).__left = ptr::null_mut();
            (*__t).__size = 0;
        }
    }
}

impl TreeStringMapSourcePosition {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        Self::destroy_with_nd_string(this, Self::__root::<TreeNodeStringMapSourcePosition>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_tuple_string(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeStringMapSourcePosition {
        __try_key_extraction_piecewise_construct_t(
            TreeEmplaceUniqueClosureStringMap { this_: this, _of: PhantomData },
            TreeEmplaceUniqueClosureStringMap_2 { this_: this, _of: PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy_with_nd_string(this: *mut Self, __nd: *mut TreeNodeStringMapSourcePosition) {
        TreeDeleterStringMapSourcePosition::call_string(
            &mut TreeDeleterStringMapSourcePosition::new(
                &raw mut (*this).__begin_node as *mut allocator<TreeNodeStringMapSourcePosition>,
            ),
            __nd,
        );
    }

    pub unsafe fn __construct_node_string_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<TreeNodeStringMapSourcePosition, __tree_node_destructor<allocator<TreeNodeStringMapSourcePosition>>>
    {
        let na: *mut allocator<TreeNodeStringMapSourcePosition> =
            Self::__node_alloc_mut::<allocator<TreeNodeStringMapSourcePosition>>(this);
        let mut h: unique_ptr_2<
            TreeNodeStringMapSourcePosition,
            __tree_node_destructor<allocator<TreeNodeStringMapSourcePosition>>,
        > = <unique_ptr_2<
            TreeNodeStringMapSourcePosition,
            __tree_node_destructor<allocator<TreeNodeStringMapSourcePosition>>,
        >>::with_ptr_move(
            allocator_traits::allocate_allocator(na, 1), __tree_node_destructor::new(na, false)
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_piecewise_construct_t(unique_ptr_2::deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeAnnotationParameter {
    #[inline]
    pub unsafe fn destroy_annotation_parameter(this: *mut Self) {
        Self::destroy_with_nd_annotation_parameter(this, Self::__root::<TreeNodeAnnotationParameter>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_annotation_parameter(this: *mut Self, __nd: *mut TreeNodeAnnotationParameter) {
        TreeDeleterAnnotationParameter::call_annotation_parameter(
            &mut TreeDeleterAnnotationParameter::new(
                &raw mut (*this).__begin_node as *mut allocator<TreeNodeAnnotationParameter>,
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
            Self::__root::<__tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>>(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_extern_macro(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>,
    ) {
        TreeDeleterExternMacro::call_extern_macro(
            &mut TreeDeleterExternMacro::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<__tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>>,
            ),
            __nd,
        );
    }
}

impl TreeSourceIdSet {
    #[inline]
    pub unsafe fn destroy_source_id(this: *mut Self) {
        Self::destroy_with_nd_source_id(this, Self::__root::<TreeNodeSourceIdSet>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_source_id(this: *mut Self, __nd: *mut TreeNodeSourceIdSet) {
        TreeDeleterSourceIdSet::call_source_id(
            &mut TreeDeleterSourceIdSet::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeSourceIdSet>),
            __nd,
        );
    }
}

impl TreeI8CharTraitsString {
    #[inline]
    pub unsafe fn __emplace_unique_string_basic_string(this: *mut Self, __args: *mut string) -> PairStringTreeIterator {
        __try_key_extraction_emplace_unique_closure_emplace_unique_closure_move(
            TreeEmplaceUniqueClosureI8 { this_: this, _of: PhantomData },
            TreeEmplaceUniqueClosureI8_2 { this_: this, _of: PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_string_ptr(this: *mut Self, mut __first: *const string, __last: *const string) {
        if __first == __last {
            return;
        }
        if Self::__root::<__tree_node<string, string>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                    UniquePtrStringTreeNode::release(&mut rt::scoped(Self::__construct_node_2(this, __first)).0),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node: *mut __tree_node<string, string> =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(__tree_max(
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(Self::__root::<
                    __tree_node<string, string>,
                >(this)),
            ));
        while __first != __last {
            __try_key_extraction_insert_range_unique_closure(
                TreeInsertRangeUniqueClosure::<string, less<string>> {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: PhantomData,
                },
                TreeInsertRangeUniqueClosure_2::<string, less<string>> {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn find_string_basic_string(
        this: *const Self,
        __key: *const string,
    ) -> __tree_const_iterator<string, *mut __tree_node<string, string>> {
        let __match = Self::__find_equal_string_basic_string(this, __key).second;
        if (*__match).is_null() {
            return Self::end::<__tree_node<string, string>>(this);
        }
        __tree_const_iterator::with___tree_node(__static_fancy_pointer_cast::<_, __tree_node<string, string>>(*__match))
    }

    #[inline]
    pub unsafe fn __find_equal_string_basic_string(
        this: *const Self,
        __v: *const string,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        Self::__find_equal_mut_string_basic_string(this as *mut Self, __v)
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_mut_string_basic_string(
        this: *mut Self,
        __v: *const string,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd: *mut __tree_node<string, string> = Self::__root::<__tree_node<string, string>>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr: *mut *mut __tree_node_base = Self::__root_ptr(this);
        loop {
            let comp_res: __eager_compare_result =
                __lazy_synth_three_way_comparator::<LessVoid, string, string>::call_string(
                    __v,
                    __tree_node::__get_value(nd),
                );
            if comp_res.__less() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl TreeCppInclude {
    #[inline]
    pub unsafe fn __emplace_unique_cpp_include(this: *mut Self, __args: *mut CppInclude) -> PairCppIncludeTreeIterator {
        __try_key_extraction_cpp_include(
            TreeEmplaceUniqueClosureCppInclude { this_: this, _of: PhantomData },
            TreeEmplaceUniqueClosureCppInclude_2 { this_: this, _of: PhantomData },
            __args,
        )
    }
}

impl TreeEmplaceUniqueClosureStringMap {
    #[inline]
    pub unsafe fn call_piecewise_construct_t(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const string>,
        __args2_3: *mut tuple_0,
    ) -> PairStringValueTypeStringMapSourcePosition {
        let pair { first: __parent, second: __child } =
            TreeStringMapSourcePosition::__find_equal_mut_string((*this).this_, __key);
        let mut r: *mut TreeNodeStringMapSourcePosition =
            __static_fancy_pointer_cast::<_, TreeNodeStringMapSourcePosition>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(unique_ptr_2<TreeNodeStringMapSourcePosition, __tree_node_destructor<allocator<TreeNodeStringMapSourcePosition>>>, h = TreeStringMapSourcePosition::__construct_node_string_tuple((*this).this_, __args2, __args2_2, __args2_3));
            TreeStringMapSourcePosition::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeStringMapSourcePosition, __tree_node_base>(unique_ptr_2::get(
                    &raw const h,
                )),
            );
            r = unique_ptr_2::release(&raw mut h);
            inserted = true;
        }
        PairStringValueTypeStringMapSourcePosition::with_u1(__tree_iterator::<__value_type<string, MapSourcePosition>, *mut TreeNodeStringMapSourcePosition>::with___tree_node(r), inserted)
    }
}

impl __tree<*const Type, TypeLess, allocator<*const Type>> {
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
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<__tree_node<*const Type, *const Type>, __tree_node_base>(
                    UniquePtrTypePtr::release(&mut rt::scoped(Self::__construct_node_8(this, *__first)).0),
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
            __try_key_extraction_insert_range_unique_closure(
                TreeInsertRangeUniqueClosure::<*const Type, TypeLess> {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: PhantomData,
                },
                TreeInsertRangeUniqueClosure_2::<*const Type, TypeLess> {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_type(
        this: *mut Self,
        __src: *mut __tree_node<*const Type, *const Type>,
        __construct: CopyConstructTreeClosure<*const Type, TypeLess, allocator<*const Type>>,
    ) -> *mut __tree_node<*const Type, *const Type> {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(
            UniquePtrTypePtr,
            new_node = CopyConstructTreeClosure::<*const Type, TypeLess, allocator<*const Type>>::call::<
                Type,
                UniquePtrTypePtr,
            >(&raw const __construct, *__tree_node::__get_value(__src))
        );
        rt::scoped!(
            unique_ptr_2<__tree_node<*const Type, *const Type>, TreeDeleterTypeLess>,
            left = <unique_ptr_2<__tree_node<*const Type, *const Type>, TreeDeleterTypeLess>>::with_ptr_move(
                Self::__construct_from_tree_type(
                    this,
                    __static_fancy_pointer_cast::<_, __tree_node<*const Type, *const Type>>(
                        (*(__src as *mut __tree_end_node)).__left
                    ),
                    __construct
                ),
                TreeDeleterTypeLess::new(
                    &raw mut (*this).__begin_node as *mut allocator<__tree_node<*const Type, *const Type>>
                )
            )
        );
        let right: *mut __tree_node<*const Type, *const Type> = Self::__construct_from_tree_type(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<*const Type, *const Type>>(
                (*(__src as *mut __tree_node_base)).__right,
            ),
            __construct,
        );
        let new_node_ptr: *mut __tree_node<*const Type, *const Type> = UniquePtrTypePtr::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<
            __tree_node<*const Type, *const Type>,
            __tree_node_base,
        >(unique_ptr_2::release(&raw mut left));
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

    pub unsafe fn erase_type(
        this: *mut Self,
        __p: __tree_const_iterator<*const Type, *mut __tree_node<*const Type, *const Type>>,
    ) -> __tree_iterator<*const Type, *mut __tree_node<*const Type, *const Type>> {
        let np: *mut __tree_node<*const Type, *const Type> = __tree_const_iterator::__get_np(&raw const __p);
        let r: __tree_iterator<*const Type, *mut __tree_node<*const Type, *const Type>> =
            Self::__remove_node_pointer_2(this, np);
        let na: *mut allocator<__tree_node<*const Type, *const Type>> =
            Self::__node_alloc_mut::<allocator<__tree_node<*const Type, *const Type>>>(this);
        allocator_traits::deallocate_allocator(na, np, 1);
        r
    }
}

impl TreeInsertRangeUniqueClosure<*const Type, TypeLess> {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *const Type, __val: *const *const Type) {
        if (*__tree::value_comp_mut((*this).this_)).call(*__tree_node::__get_value(*(*this).__max_node), *__key) {
            // __key > __max_node
            rt::scoped!(UniquePtrTypePtr, nd = __tree::__construct_node_8((*this).this_, *__val));
            __tree::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<_, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<__tree_node<*const Type, *const Type>, __tree_node_base>(
                    UniquePtrTypePtr::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrTypePtr::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = __tree::__find_equal_mut_ptr::<
                _,
                __lazy_synth_three_way_comparator_2<TypeLess, *const Type>,
                TypeLess,
            >((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(UniquePtrTypePtr, nd = __tree::__construct_node_8((*this).this_, *__val));
                __tree::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node<*const Type, *const Type>, __tree_node_base>(
                        UniquePtrTypePtr::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosure<string, less<string>> {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __val: *const string) {
        if (*TreeI8CharTraitsString::value_comp_mut((*this).this_))
            .call_string(__tree_node::__get_value(*(*this).__max_node), __key)
        {
            // __key > __max_node
            rt::scoped!(UniquePtrStringTreeNode, nd = TreeI8CharTraitsString::__construct_node_2((*this).this_, __val));
            TreeI8CharTraitsString::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<_, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                    UniquePtrStringTreeNode::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrStringTreeNode::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } =
                TreeI8CharTraitsString::__find_equal_mut_string_basic_string((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrStringTreeNode,
                    nd = TreeI8CharTraitsString::__construct_node_2((*this).this_, __val)
                );
                TreeI8CharTraitsString::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                        UniquePtrStringTreeNode::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeJsonValue {
    #[inline]
    pub unsafe fn find_string_value_type(
        this: *const Self,
        __key: *const [i8; 7],
    ) -> __tree_const_iterator<__value_type<string, JsonValue>, *mut TreeNodeJsonValue> {
        let __match = Self::__find_equal_i8(this, __key).second;
        if (*__match).is_null() {
            return Self::end::<TreeNodeJsonValue>(this);
        }
        __tree_const_iterator::with___tree_node(__static_fancy_pointer_cast::<_, TreeNodeJsonValue>(*__match))
    }
}

impl TreeStringBasicStringString {
    #[inline]
    pub unsafe fn __construct_from_tree_string_value_type(
        this: *mut Self,
        __src: *mut TreeNodeStringConst,
        __construct: CopyConstructTreeClosureString,
    ) -> *mut TreeNodeStringConst {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(
            UniquePtrStringValueTypeString,
            new_node = CopyConstructTreeClosureString::call::<pair<string, string>, UniquePtrStringValueTypeString>(
                &raw const __construct,
                TreeNodeStringConst::__get_value(__src)
            )
        );
        rt::scoped!(unique_ptr_2<TreeNodeStringConst, TreeDeleterStringBasicStringString>, left = <unique_ptr_2<TreeNodeStringConst, TreeDeleterStringBasicStringString>>::with_ptr_move(Self::__construct_from_tree_string_value_type(this, __static_fancy_pointer_cast::<_, TreeNodeStringConst>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterStringBasicStringString::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeStringConst>)));
        let right: *mut TreeNodeStringConst = Self::__construct_from_tree_string_value_type(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeStringConst>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr: *mut TreeNodeStringConst = UniquePtrStringValueTypeString::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<TreeNodeStringConst, __tree_node_base>(unique_ptr_2::release(&raw mut left));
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

    pub unsafe fn __construct_node_string_value_type_string(
        this: *mut Self,
        __args: *const pair<string, string>,
    ) -> UniquePtrStringValueTypeString {
        let na: *mut allocator<TreeNodeStringConst> = Self::__node_alloc_mut::<allocator<TreeNodeStringConst>>(this);
        let mut h: UniquePtrStringValueTypeString = UniquePtrStringValueTypeString::new(
            allocator_traits::allocate_allocator(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_pair(UniquePtrStringValueTypeString::deref(&raw const h), *na, __args);
        (*UniquePtrStringValueTypeString::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl rt::Destroy for TreeItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeItem) { TreeItem::destroy_5(this) }
}

impl rt::Destroy for __tree<*const Type, TypeLess, allocator<*const Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree<*const Type, TypeLess, allocator<*const Type>>) { __tree::destroy_5(this) }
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
    unsafe fn destroy(this: *mut TreeJsonObject) { TreeJsonObject::destroy_2(this) }
}

impl rt::Destroy for TreeAggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeAggregateType) { TreeAggregateType::destroy_2(this) }
}

impl rt::Destroy for TreeClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeClassType) { TreeClassType::destroy_2(this) }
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
    unsafe fn destroy(this: *mut TreeStringBasicStringString) { TreeStringBasicStringString::destroy_3(this) }
}

impl rt::Destroy for TreeExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeExternMacro) { TreeExternMacro::destroy_extern_macro(this) }
}

impl rt::Destroy for TreeUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeUsizeString) { TreeUsizeString::destroy_2(this) }
}

impl rt::Destroy for TreeBitFieldStructDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeBitFieldStructDeclaration) { TreeBitFieldStructDeclaration::destroy_2(this) }
}

impl rt::Destroy for TreeLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeLocalValue) { TreeLocalValue::destroy_3(this) }
}

impl rt::Destroy for TreeSourceIdString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourceIdString) { TreeSourceIdString::destroy_2(this) }
}

impl rt::Destroy for TreeSourcePositionString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourcePositionString) { TreeSourcePositionString::destroy_2(this) }
}

impl rt::Destroy for TreeSymbolString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSymbolString) { TreeSymbolString::destroy_3(this) }
}

impl rt::Destroy for TreeVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeVisitResult) { TreeVisitResult::destroy_3(this) }
}

impl rt::Destroy for TreeJsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeJsonValue) { TreeJsonValue::destroy_3(this) }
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

impl rt::Destroy for TreeSourcePositionPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourcePositionPair) { TreeSourcePositionPair::destroy_2(this) }
}

impl rt::Destroy for TreeDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeDeclarable) { TreeDeclarable::destroy_2(this) }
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
    unsafe fn destroy(this: *mut TreeSourceIdTorqueMacro) { TreeSourceIdTorqueMacro::destroy_5(this) }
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
    unsafe fn destroy(this: *mut TreeSourceIdSourceId) { TreeSourceIdSourceId::destroy_2(this) }
}

impl TreeInstanceTypeTreeI32 {
    /// Find upper_bound place to insert
    /// Set __parent to parent of null leaf
    /// Return reference to null leaf
    pub unsafe fn __find_leaf_high_i32(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node,
        __v: *const PairI32ConstInstanceTypeTree,
    ) -> *mut *mut __tree_node_base {
        let mut nd: *mut __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree> =
            Self::__root::<__tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>>(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp_mut(this)).call(*__v, *__tree_node::__get_value(nd)) {
                    if !(*(nd as *mut __tree_end_node)).__left.is_null() {
                        nd = __static_fancy_pointer_cast::<
                            _,
                            __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>,
                        >((*(nd as *mut __tree_end_node)).__left);
                    } else {
                        *__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                        return &raw mut (**__parent).__left;
                    }
                } else if !(*(nd as *mut __tree_node_base)).__right.is_null() {
                    nd = __static_fancy_pointer_cast::<
                        _,
                        __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>,
                    >((*(nd as *mut __tree_node_base)).__right);
                } else {
                    *__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                    return &raw mut (*(nd as *mut __tree_node_base)).__right;
                }
            }
        }
        *__parent = Self::__end_node_mut(this);
        &raw mut (**__parent).__left
    }

    pub unsafe fn __emplace_multi_i32(
        this: *mut Self,
        __args: *mut PairI32ConstInstanceTypeTree,
    ) -> __tree_iterator<
        ValueTypeInstanceTypeTreeI32,
        *mut __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>,
    > {
        rt::scoped!(
            UniquePtrI32ValueType,
            h = Self::__construct_node_7::<PairI32ConstInstanceTypeTree, _, UniquePtrI32ValueType, _>(this, __args)
        );
        let mut parent = ptr::null_mut::<__tree_end_node>();
        let child: *mut *mut __tree_node_base = Self::__find_leaf_high_i32(
            this,
            &raw mut parent,
            __tree_node::<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>::__get_value(
                UniquePtrI32ValueType::arrow(&raw const h),
            ),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast::<
                __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>,
                __tree_node_base,
            >(UniquePtrI32ValueType::get(&raw const h)),
        );
        __tree_iterator::with___tree_node(__static_fancy_pointer_cast_2::<
            __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>,
        >(UniquePtrI32ValueType::release(&raw mut h)))
    }
}

impl TreeSourceIdTorqueMacro {
    pub unsafe fn __find_equal_mut_torque_macro(
        this: *mut Self,
        __v: *const pair<*mut TorqueMacro, SourceId>,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd: *mut TreeNodeSourceIdTorqueMacro = Self::__root::<TreeNodeSourceIdTorqueMacro>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr: *mut *mut __tree_node_base = Self::__root_ptr(this);
        loop {
            let comp_res: __eager_compare_result =
                LazySynthThreeWayComparatorTorqueMacro::call_void(*__v, *TreeNodeSourceIdTorqueMacro::__get_value(nd));
            if comp_res.__less() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<_, TreeNodeSourceIdTorqueMacro>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<_, TreeNodeSourceIdTorqueMacro>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl TreeSourceIdSourceId {
    pub unsafe fn __find_equal_mut_source_id(
        this: *mut Self,
        __v: *const SourceId,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd: *mut __tree_node_2<SourceId> = Self::__root::<__tree_node_2<SourceId>>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr: *mut *mut __tree_node_base = Self::__root_ptr(this);
        let transparent: LessVoid = __as_transparent_less(*Self::value_comp_mut(this));
        let comp: __lazy_synth_three_way_comparator_2<LessVoid, SourceId> =
            __lazy_synth_three_way_comparator_2::<LessVoid, SourceId>::new(&raw const transparent);
        loop {
            let comp_res: __lazy_compare_result<LessVoid, SourceId> =
                __lazy_synth_three_way_comparator_2::call(&raw const comp, __v, __tree_node_2::__get_value(nd));
            if __lazy_compare_result::__less_5(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<SourceId>>((*(nd as *mut __tree_end_node)).__left);
            } else if __lazy_compare_result::__greater_5(&raw const comp_res) {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<SourceId>>((*nd).__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __count_unique_source_id(this: *const Self, __k: *const SourceId) -> usize {
        let mut rt_: *mut __tree_node_2<SourceId> = Self::__root::<__tree_node_2<SourceId>>(this);
        let comp: __lazy_synth_three_way_comparator_2<less<SourceId>, SourceId> =
            __lazy_synth_three_way_comparator_2::<less<SourceId>, SourceId>::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res: __lazy_compare_result<less<SourceId>, SourceId> =
                __lazy_synth_three_way_comparator_2::call(&raw const comp, __k, __tree_node_2::__get_value(rt_));
            if __lazy_compare_result::__less_6(&raw const comp_res) {
                rt_ =
                    __static_fancy_pointer_cast::<_, __tree_node_2<SourceId>>((*(rt_ as *mut __tree_end_node)).__left);
            } else if __lazy_compare_result::__greater_6(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<SourceId>>((*rt_).__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeLocalValue {
    pub unsafe fn __construct_node_string_value_type_local_value(
        this: *mut Self,
        __args: *mut pair<string, LocalValue>,
    ) -> unique_ptr_2<TreeNodeLocalValue, __tree_node_destructor<allocator<TreeNodeLocalValue>>> {
        let na: *mut allocator<TreeNodeLocalValue> = Self::__node_alloc_mut::<allocator<TreeNodeLocalValue>>(this);
        let mut h: unique_ptr_2<TreeNodeLocalValue, __tree_node_destructor<allocator<TreeNodeLocalValue>>> =
            <unique_ptr_2<TreeNodeLocalValue, __tree_node_destructor<allocator<TreeNodeLocalValue>>>>::with_ptr_move(
                allocator_traits::allocate_allocator(na, 1),
                __tree_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_pair_move(unique_ptr_2::deref(&raw const h), *na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeInstanceTypeTreeInstanceTypeTree {
    pub unsafe fn erase_instance_type_tree(
        this: *mut Self,
        __p: __tree_const_iterator<
            ValueTypeInstanceTypeTreeInstanceTypeTree,
            *mut __tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>,
        >,
    ) -> __tree_iterator<
        ValueTypeInstanceTypeTreeInstanceTypeTree,
        *mut __tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>,
    > {
        let np: *mut __tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree> =
            __tree_const_iterator::__get_np(&raw const __p);
        let r: __tree_iterator<
            ValueTypeInstanceTypeTreeInstanceTypeTree,
            *mut __tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>,
        > = Self::__remove_node_pointer_2(this, np);
        let na: *mut allocator<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>> =
            Self::__node_alloc_mut::<
                allocator<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>>,
            >(this);
        allocator_traits::destroy_pair_3::<*mut InstanceTypeTree, InstanceTypeTree>(
            *na,
            __tree_const_iterator::deref::<PairInstanceTypeTree>(&raw const __p) as *mut PairInstanceTypeTree,
        );
        allocator_traits::deallocate_allocator(na, np, 1);
        r
    }
}

impl TreeClassType {
    pub unsafe fn __count_unique_string_value_type(this: *const Self, __k: *const string) -> usize {
        let mut rt_: *mut TreeNodeClassType = Self::__root::<TreeNodeClassType>(this);
        let comp: LazySynthThreeWayComparatorI8CharTraitsClassTypeString =
            LazySynthThreeWayComparatorI8CharTraitsClassTypeString::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res: __eager_compare_result = LazySynthThreeWayComparatorI8CharTraitsClassTypeString::call_string(
                &raw const comp,
                __k,
                TreeNodeClassType::__get_value(rt_),
            );
            if comp_res.__less() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeClassType>((*(rt_ as *mut __tree_end_node)).__left);
            } else if comp_res.__greater() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeClassType>((*(rt_ as *mut __tree_node_base)).__right);
            } else {
                return 1;
            }
        }
        0
    }
}
