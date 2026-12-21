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
use crate::lib::functional::{LessVoid, less};
use crate::lib::map::{
    LazySynthThreeWayComparatorI8CharTraitsClassTypeString, LazySynthThreeWayComparatorInstanceTypeTree,
    MapSourcePosition, __map_value_compare,
};
use crate::lib::memory::{
    UniquePtrI32ValueType, UniquePtrStringTreeNode, UniquePtrStringValueTypeString, UniquePtrTypePtr,
    __construct_at_tuple_string_move, __construct_at_tuple_string_tuple, __construct_at_with_3_args_2,
    __static_fancy_pointer_cast, __static_fancy_pointer_cast_2, allocator, allocator_traits, unique_ptr_2,
};
use crate::lib::set::SetSourceId;
use crate::lib::string::string;
use crate::lib::tree::{
    CopyConstructTreeClosure, CopyConstructTreeClosureString, TreeAggregateType, TreeAnnotationParameter,
    TreeBitFieldStructDeclaration, TreeClassType, TreeCppInclude, TreeDeclarable, TreeDeleterStringBasicStringString,
    TreeDeleterTypeLess, TreeEmplaceUniqueClosureCppInclude, TreeEmplaceUniqueClosureCppInclude_2,
    TreeEmplaceUniqueClosureJsonValue, TreeEmplaceUniqueClosureJsonValue_2,
    TreeEmplaceUniqueClosureStringBasicStringStringBasicString,
    TreeEmplaceUniqueClosureStringBasicStringStringBasicString_2,
    TreeEmplaceUniqueClosureStringBasicStringStringPairMove, TreeEmplaceUniqueClosureStringBasicStringStringPairTuple,
    TreeEmplaceUniqueClosureStringPairString, TreeEmplaceUniqueClosureStringPairString_2, TreeExternMacro,
    TreeI8CharTraitsString, TreeInsertRangeUniqueClosure, TreeInsertRangeUniqueClosure_2, TreeInstanceTypeTreeI32,
    TreeInstanceTypeTreeInstanceTypeTree, TreeItem, TreeIteratorSymbol, TreeJsonObject, TreeJsonValue, TreeLocalValue,
    TreeNodeAggregateType, TreeNodeClassType, TreeNodeJsonValue, TreeNodePerFileStreams,
    TreeNodePublishDiagnosticsNotification, TreeNodeSourceIdSet, TreeNodeSourceIdTorqueMacro,
    TreeNodeSourcePositionPair, TreeNodeStringBasicStringExternMacro, TreeNodeStringConst,
    TreeNodeStringMapSourcePosition, TreeNodeSymbolString, TreeNodeVisitResult, TreePerFileStreams,
    TreePublishDiagnosticsNotification, TreeSourceIdSet, TreeSourceIdSourceId, TreeSourceIdString,
    TreeSourceIdTorqueMacro, TreeSourcePositionPair, TreeSourcePositionString, TreeStringBasicStringDefinitionLocation,
    TreeStringBasicStringExternMacro, TreeStringBasicStringString, TreeStringMapSourcePosition, TreeSymbolFn,
    TreeSymbolString, TreeUsizeString, TreeVisitResult, __tree, __tree_const_iterator, __tree_end_node,
    __tree_is_left_child, __tree_iterator, __tree_max, __tree_node, __tree_node_2, __tree_node_base,
    __tree_node_destructor,
};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::type_traits::__as_transparent_less;
use crate::lib::utility::{
    LazySynthThreeWayComparatorTorqueMacro, PairCppIncludeTreeIterator, PairI32ConstInstanceTypeTree,
    PairInstanceTypeTree, PairSourceIdConst, PairStringBasicStringExternMacro, PairStringValueTypeJsonValue,
    PairStringValueTypeStringBasicString, __eager_compare_result, __lazy_compare_result,
    __lazy_synth_three_way_comparator, __lazy_synth_three_way_comparator_2,
    __try_key_extraction_insert_range_unique_closure, pair, piecewise_construct_t,
};
use crate::lib::vector::VectorSourcePosition;
use crate::opaque::{
    ValueTypeDeclarable, ValueTypeExternMacro, ValueTypeInstanceTypeTreeI32, ValueTypeInstanceTypeTreeInstanceTypeTree,
    __value_type,
};
use crate::src::torque::copies::lib::utility::{
    __try_key_extraction_cpp_include, __try_key_extraction_piecewise_construct_t_move,
    __try_key_extraction_piecewise_construct_t_move_2, __try_key_extraction_piecewise_construct_t_tuple,
    __try_key_extraction_string_pair, __try_key_extraction_string_ref,
};
use crate::src::torque::declarable::{ExternMacro, TorqueMacro};
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::global_context::{CppInclude, PerFileStreams};
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message::PublishDiagnosticsNotification;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{AggregateType, ClassType, Type, TypeLess, VisitResult};
use rt::{Place as _, Ptr, Text as _};

/// Returns:  pointer to the previous in-order node before __x.
/// Note: __x may be the end node.
#[inline]
pub unsafe fn __tree_prev_iter(__x: Ptr<__tree_end_node>) -> Ptr<__tree_node_base> {
    if !__x.__left.is_null() {
        return __tree_max(__x.__left);
    }
    let mut xx: Ptr<__tree_node_base> = __static_fancy_pointer_cast::<_, __tree_node_base>(__x);
    while __tree_is_left_child(xx) {
        xx = xx.__parent_unsafe();
    }
    xx.__parent_unsafe()
}

impl TreeNodeStringConst {
    #[inline]
    pub unsafe fn construct_string_ref(
        &self,
        __na: allocator<TreeNodeStringConst>,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<TreeNodeStringConst>>::construct_string_tree_node(
            __na,
            self.__get_value(),
            __args,
            __args_2,
        );
    }
}

impl TreeNodeJsonValue {
    #[inline]
    pub unsafe fn construct_string_value_type_json_value(
        &self,
        __na: allocator<Self>,
        __args: Ptr<pair<string, JsonValue>>,
    ) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_value_type(__na, self.__get_value(), __args);
    }
}

impl __tree_iterator<__value_type<string, Symbol>, Ptr<TreeNodeSymbolString>> {
    #[inline]
    pub unsafe fn dec_string(&self) -> Ptr<Self> {
        self.m().__ptr = __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_prev_iter(self.__ptr));
        self.p()
    }
}

rt::leads!(TreeIteratorSymbol => pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<Ptr<ExternMacro>, string>, Ptr<TreeNodeStringBasicStringExternMacro>> => pair<Ptr<ExternMacro>, string>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<string, Ptr<AggregateType>>, Ptr<TreeNodeAggregateType>> => pair<string, Ptr<AggregateType>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<string, Ptr<ClassType>>, Ptr<TreeNodeClassType>> => pair<string, Ptr<ClassType>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<string, MapSourcePosition>, Ptr<TreeNodeStringMapSourcePosition>> => pair<string, MapSourcePosition>, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeExternMacro, Ptr<__tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>>> => PairStringBasicStringExternMacro, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<string, Symbol>, Ptr<TreeNodeSymbolString>> => pair<string, Symbol>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<string, VisitResult>, Ptr<TreeNodeVisitResult>> => pair<string, VisitResult>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<string, JsonValue>, Ptr<TreeNodeJsonValue>> => pair<string, JsonValue>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<SourceId, SetSourceId>, Ptr<TreeNodeSourceIdSet>> => pair<SourceId, SetSourceId>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<SourceId, VectorSourcePosition>, Ptr<TreeNodeSourcePositionPair>> => pair<SourceId, VectorSourcePosition>, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeDeclarable, Ptr<__tree_node<ValueTypeDeclarable, PairSourceIdConst>>> => PairSourceIdConst, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<SourceId, PerFileStreams>, Ptr<TreeNodePerFileStreams>> => pair<SourceId, PerFileStreams>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<SourceId, PublishDiagnosticsNotification>, Ptr<TreeNodePublishDiagnosticsNotification>> => pair<SourceId, PublishDiagnosticsNotification>, |this| this.arrow());

impl TreeStringBasicStringString {
    #[inline]
    pub unsafe fn __emplace_unique_string_tuple_string(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> PairStringValueTypeStringBasicString {
        __try_key_extraction_piecewise_construct_t_tuple(
            TreeEmplaceUniqueClosureStringBasicStringStringPairMove { this_: self.p(), _of: PhantomData },
            TreeEmplaceUniqueClosureStringBasicStringStringPairTuple { this_: self.p(), _of: PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_move(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> PairStringValueTypeStringBasicString {
        __try_key_extraction_piecewise_construct_t_move(
            TreeEmplaceUniqueClosureStringBasicStringStringPairMove { this_: self.p(), _of: PhantomData },
            TreeEmplaceUniqueClosureStringBasicStringStringPairTuple { this_: self.p(), _of: PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_value_type(
        &self,
        __args: Ptr<pair<string, string>>,
    ) -> PairStringValueTypeStringBasicString {
        __try_key_extraction_string_pair(
            TreeEmplaceUniqueClosureStringBasicStringStringBasicString { this_: self.p(), _of: PhantomData },
            TreeEmplaceUniqueClosureStringBasicStringStringBasicString_2 { this_: self.p(), _of: PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_ref(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) -> PairStringValueTypeStringBasicString {
        __try_key_extraction_string_ref(
            TreeEmplaceUniqueClosureStringPairString { this_: self.p(), _of: PhantomData },
            TreeEmplaceUniqueClosureStringPairString_2 { this_: self.p(), _of: PhantomData },
            __args,
            __args_2,
        )
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_string_value_type(
        &self,
        __src: Ptr<TreeNodeStringConst>,
        __construct: CopyConstructTreeClosureString,
    ) -> Ptr<TreeNodeStringConst> {
        if __src.is_null() {
            return Ptr::null();
        }
        rt::scoped!(
            UniquePtrStringValueTypeString,
            new_node = __construct.call::<pair<string, string>, UniquePtrStringValueTypeString>(__src.__get_value())
        );
        rt::scoped!(unique_ptr_2<TreeNodeStringConst, TreeDeleterStringBasicStringString>, left = <unique_ptr_2<TreeNodeStringConst, TreeDeleterStringBasicStringString>>::with_ptr_move(self.__construct_from_tree_string_value_type(__static_fancy_pointer_cast::<_, TreeNodeStringConst>(__src.__left), __construct), TreeDeleterStringBasicStringString::new(self.__begin_node.p().cast())));
        let right: Ptr<TreeNodeStringConst> = self.__construct_from_tree_string_value_type(
            __static_fancy_pointer_cast::<_, TreeNodeStringConst>(__src.__right),
            __construct,
        );
        let new_node_ptr: Ptr<TreeNodeStringConst> = new_node.release();
        new_node_ptr.m().__is_black = __src.__is_black;
        new_node_ptr.m().__left = __static_fancy_pointer_cast::<TreeNodeStringConst, __tree_node_base>(left.release());
        new_node_ptr.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !new_node_ptr.__left.is_null() {
            new_node_ptr.__left.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !new_node_ptr.__right.is_null() {
            new_node_ptr.__right.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    pub unsafe fn __construct_node_string_tuple_string(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> UniquePtrStringValueTypeString {
        let na: Ptr<allocator<TreeNodeStringConst>> = self.__node_alloc_mut::<allocator<TreeNodeStringConst>>();
        let mut h: UniquePtrStringValueTypeString = UniquePtrStringValueTypeString::new(
            allocator_traits::allocate_2(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_tuple_string_tuple(h.deref(), *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_string_move(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> UniquePtrStringValueTypeString {
        let na: Ptr<allocator<TreeNodeStringConst>> = self.__node_alloc_mut::<allocator<TreeNodeStringConst>>();
        let mut h: UniquePtrStringValueTypeString = UniquePtrStringValueTypeString::new(
            allocator_traits::allocate_2(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_tuple_string_move(h.deref(), *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_string_ref(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) -> UniquePtrStringValueTypeString {
        let na: Ptr<allocator<TreeNodeStringConst>> = self.__node_alloc_mut::<allocator<TreeNodeStringConst>>();
        let mut h: UniquePtrStringValueTypeString = UniquePtrStringValueTypeString::new(
            allocator_traits::allocate_2(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_3_args_2::<
            TreeNodeStringConst,
            Ptr<allocator<TreeNodeStringConst>>,
            Ptr<string>,
            Ptr<string>,
            allocator<TreeNodeStringConst>,
            Ptr<string>,
            Ptr<string>,
        >(h.deref(), *na, __args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeJsonValue {
    #[inline]
    pub unsafe fn __emplace_unique_string_move(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> PairStringValueTypeJsonValue {
        __try_key_extraction_piecewise_construct_t_move_2(
            TreeEmplaceUniqueClosureJsonValue { this_: self.p(), _of: PhantomData },
            TreeEmplaceUniqueClosureJsonValue_2 { this_: self.p(), _of: PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_string_move(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>> {
        let na: Ptr<allocator<TreeNodeJsonValue>> = self.__node_alloc_mut::<allocator<TreeNodeJsonValue>>();
        let mut h: unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>> =
            <unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>>::with_ptr_move(
                allocator_traits::allocate_2(na, 1),
                __tree_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_tuple_string_move(h.deref(), *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeCppInclude {
    #[inline]
    pub unsafe fn __emplace_unique_cpp_include(&self, __args: Ptr<CppInclude>) -> PairCppIncludeTreeIterator {
        __try_key_extraction_cpp_include(
            TreeEmplaceUniqueClosureCppInclude { this_: self.p(), _of: PhantomData },
            TreeEmplaceUniqueClosureCppInclude_2 { this_: self.p(), _of: PhantomData },
            __args,
        )
    }
}

impl TreeEmplaceUniqueClosureStringBasicStringStringPairMove {
    #[inline]
    pub unsafe fn call_piecewise_construct_t_string_tuple(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<string>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> PairStringValueTypeStringBasicString {
        let pair { first: __parent, second: __child } = self.this_.__find_equal_mut_6(__key);
        let mut r: Ptr<TreeNodeStringConst> = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrStringValueTypeString,
                h = self.this_.__construct_node_string_tuple_string(__args2, __args2_2, __args2_3)
            );
            self.this_.__insert_node_at(
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeStringConst, __tree_node_base>(h.get()),
            );
            r = h.release();
            inserted = true;
        }
        PairStringValueTypeStringBasicString::with_u1(
            __tree_iterator::<__value_type<string, string>, Ptr<TreeNodeStringConst>>::with___tree_node(r),
            inserted,
        )
    }

    #[inline]
    pub unsafe fn call_piecewise_construct_t_string_move(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<string>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> PairStringValueTypeStringBasicString {
        let pair { first: __parent, second: __child } = self.this_.__find_equal_mut_6(__key);
        let mut r: Ptr<TreeNodeStringConst> = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrStringValueTypeString,
                h = self.this_.__construct_node_string_move(__args2, __args2_2, __args2_3)
            );
            self.this_.__insert_node_at(
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeStringConst, __tree_node_base>(h.get()),
            );
            r = h.release();
            inserted = true;
        }
        PairStringValueTypeStringBasicString::with_u1(
            __tree_iterator::<__value_type<string, string>, Ptr<TreeNodeStringConst>>::with___tree_node(r),
            inserted,
        )
    }
}

impl TreeEmplaceUniqueClosureStringBasicStringStringBasicString {
    #[inline]
    pub unsafe fn call_string_value_type(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<pair<string, string>>,
    ) -> PairStringValueTypeStringBasicString {
        let pair { first: __parent, second: __child } = self.this_.__find_equal_mut_6(__key);
        let mut r: Ptr<TreeNodeStringConst> = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrStringValueTypeString,
                h = self.this_.__construct_node_string_2::<pair<string, string>>(__args2)
            );
            self.this_.__insert_node_at(
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeStringConst, __tree_node_base>(h.get()),
            );
            r = h.release();
            inserted = true;
        }
        PairStringValueTypeStringBasicString::with_u1(
            __tree_iterator::<__value_type<string, string>, Ptr<TreeNodeStringConst>>::with___tree_node(r),
            inserted,
        )
    }
}

impl TreeEmplaceUniqueClosureStringPairString {
    #[inline]
    pub unsafe fn call_string(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<string>,
        __args2_2: Ptr<string>,
    ) -> PairStringValueTypeStringBasicString {
        let pair { first: __parent, second: __child } = self.this_.__find_equal_mut_6(__key);
        let mut r: Ptr<TreeNodeStringConst> = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(UniquePtrStringValueTypeString, h = self.this_.__construct_node_string_ref(__args2, __args2_2));
            self.this_.__insert_node_at(
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeStringConst, __tree_node_base>(h.get()),
            );
            r = h.release();
            inserted = true;
        }
        PairStringValueTypeStringBasicString::with_u1(
            __tree_iterator::<__value_type<string, string>, Ptr<TreeNodeStringConst>>::with___tree_node(r),
            inserted,
        )
    }
}

impl TreeEmplaceUniqueClosureJsonValue {
    #[inline]
    pub unsafe fn call_piecewise_construct_t(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<string>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> PairStringValueTypeJsonValue {
        let pair { first: __parent, second: __child } = self.this_.__find_equal_mut_6(__key);
        let mut r: Ptr<TreeNodeJsonValue> = __static_fancy_pointer_cast::<_, TreeNodeJsonValue>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>, h = self.this_.__construct_node_string_move(__args2, __args2_2, __args2_3));
            self.this_.__insert_node_at(
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeJsonValue, __tree_node_base>(h.get()),
            );
            r = h.release();
            inserted = true;
        }
        PairStringValueTypeJsonValue::with_u1(
            __tree_iterator::<__value_type<string, JsonValue>, Ptr<TreeNodeJsonValue>>::with___tree_node(r),
            inserted,
        )
    }
}

impl __tree<Ptr<Type>, TypeLess, allocator<Ptr<Type>>> {
    #[inline]
    pub unsafe fn __insert_range_unique(&self, mut __first: Ptr<Ptr<Type>>, __last: Ptr<Ptr<Type>>) {
        if __first == __last {
            return;
        }
        if self.__root::<__tree_node<Ptr<Type>, Ptr<Type>>>().is_null() {
            self.__insert_node_at(
                self.__end_node_mut(),
                self.__end_node_mut().__left.p(),
                __static_fancy_pointer_cast::<__tree_node<Ptr<Type>, Ptr<Type>>, __tree_node_base>(
                    Ptr::to(
                        &mut rt::scoped(
                            self.__construct_node_5::<Ptr<Ptr<Type>>, _, __tree_node<Ptr<Type>, Ptr<Type>>>(*__first),
                        )
                        .0,
                    )
                    .release(),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node: Ptr<__tree_node<Ptr<Type>, Ptr<Type>>> =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<Ptr<Type>, Ptr<Type>>>(__tree_max(
                __static_fancy_pointer_cast::<__tree_node<Ptr<Type>, Ptr<Type>>, __tree_node_base>(
                    self.__root::<__tree_node<Ptr<Type>, Ptr<Type>>>(),
                ),
            ));
        while __first != __last {
            __try_key_extraction_insert_range_unique_closure(
                TreeInsertRangeUniqueClosure::<Ptr<Type>, TypeLess> {
                    this_: self.p(),
                    __max_node: max_node.p(),
                    _of: PhantomData,
                },
                TreeInsertRangeUniqueClosure_2::<Ptr<Type>, TypeLess> {
                    this_: self.p(),
                    __max_node: max_node.p(),
                    _of: PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __construct_from_tree_type(
        &self,
        __src: Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>,
        __construct: CopyConstructTreeClosure<Ptr<Type>, TypeLess, allocator<Ptr<Type>>>,
    ) -> Ptr<__tree_node<Ptr<Type>, Ptr<Type>>> {
        if __src.is_null() {
            return Ptr::null();
        }
        rt::scoped!(UniquePtrTypePtr, new_node = __construct.call::<_, UniquePtrTypePtr>(*__src.__get_value()));
        rt::scoped!(
            unique_ptr_2<__tree_node<Ptr<Type>, Ptr<Type>>, TreeDeleterTypeLess>,
            left = <unique_ptr_2<__tree_node<Ptr<Type>, Ptr<Type>>, TreeDeleterTypeLess>>::with_ptr_move(
                self.__construct_from_tree_type(
                    __static_fancy_pointer_cast::<_, __tree_node<Ptr<Type>, Ptr<Type>>>(__src.__left),
                    __construct
                ),
                TreeDeleterTypeLess::new(self.__begin_node.p().cast())
            )
        );
        let right: Ptr<__tree_node<Ptr<Type>, Ptr<Type>>> = self.__construct_from_tree_type(
            __static_fancy_pointer_cast::<_, __tree_node<Ptr<Type>, Ptr<Type>>>(__src.__right),
            __construct,
        );
        let new_node_ptr: Ptr<__tree_node<Ptr<Type>, Ptr<Type>>> = new_node.release();
        new_node_ptr.m().__is_black = __src.__is_black;
        new_node_ptr.m().__left =
            __static_fancy_pointer_cast::<__tree_node<Ptr<Type>, Ptr<Type>>, __tree_node_base>(left.release());
        new_node_ptr.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !new_node_ptr.__left.is_null() {
            new_node_ptr.__left.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !new_node_ptr.__right.is_null() {
            new_node_ptr.__right.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_mut(
        &self,
        __v: Ptr<Ptr<Type>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        let mut nd: Ptr<__tree_node<Ptr<Type>, Ptr<Type>>> = self.__root::<__tree_node<Ptr<Type>, Ptr<Type>>>();
        if nd.is_null() {
            let end: Ptr<__tree_end_node> = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr: Ptr<Ptr<__tree_node_base>> = self.__root_ptr();
        let transparent: Ptr<TypeLess> = self.value_comp_mut();
        let comp: __lazy_synth_three_way_comparator_2<TypeLess, Ptr<Type>> =
            __lazy_synth_three_way_comparator_2::<TypeLess, Ptr<Type>>::new(transparent);
        loop {
            let comp_res: __lazy_compare_result<TypeLess, Ptr<Type>> = comp.call(__v, nd.__get_value());
            if comp_res.__less() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<Ptr<Type>, Ptr<Type>>>(nd.__left);
            } else if comp_res.__greater() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<Ptr<Type>, Ptr<Type>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn erase_type(
        &self,
        __p: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>>,
    ) -> __tree_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> {
        let np: Ptr<__tree_node<Ptr<Type>, Ptr<Type>>> = __p.__get_np();
        let r: __tree_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.__remove_node_pointer_2(np);
        let na: Ptr<allocator<__tree_node<Ptr<Type>, Ptr<Type>>>> =
            self.__node_alloc_mut::<allocator<__tree_node<Ptr<Type>, Ptr<Type>>>>();
        allocator_traits::deallocate_2(na, np, 1);
        r
    }
}

impl TreeI8CharTraitsString {
    #[inline]
    pub unsafe fn __insert_range_unique_string(&self, mut __first: Ptr<string>, __last: Ptr<string>) {
        if __first == __last {
            return;
        }
        if self.__root::<__tree_node<string, string>>().is_null() {
            self.__insert_node_at(
                self.__end_node_mut(),
                self.__end_node_mut().__left.p(),
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                    Ptr::to(
                        &mut rt::scoped(
                            self.__construct_node_5::<Ptr<string>, _, __tree_node<string, string>>(__first),
                        )
                        .0,
                    )
                    .release(),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node: Ptr<__tree_node<string, string>> =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(__tree_max(
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                    self.__root::<__tree_node<string, string>>(),
                ),
            ));
        while __first != __last {
            __try_key_extraction_insert_range_unique_closure(
                TreeInsertRangeUniqueClosure::<string, less<string>> {
                    this_: self.p(),
                    __max_node: max_node.p(),
                    _of: PhantomData,
                },
                TreeInsertRangeUniqueClosure_2::<string, less<string>> {
                    this_: self.p(),
                    __max_node: max_node.p(),
                    _of: PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn find_string(
        &self,
        __key: Ptr<string>,
    ) -> __tree_const_iterator<string, Ptr<__tree_node<string, string>>> {
        let __match = self.__find_equal_string(__key).second;
        if (*__match).is_null() {
            return self.end::<__tree_node<string, string>>();
        }
        __tree_const_iterator::with___tree_node(__static_fancy_pointer_cast::<_, __tree_node<string, string>>(*__match))
    }

    #[inline]
    pub unsafe fn __find_equal_string(
        &self,
        __v: Ptr<string>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        self.__find_equal_mut_string_basic_string(__v)
    }

    pub unsafe fn __find_equal_mut_string_basic_string(
        &self,
        __v: Ptr<string>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        let mut nd: Ptr<__tree_node<string, string>> = self.__root::<__tree_node<string, string>>();
        if nd.is_null() {
            let end: Ptr<__tree_end_node> = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr: Ptr<Ptr<__tree_node_base>> = self.__root_ptr();
        loop {
            let comp_res: __eager_compare_result =
                __lazy_synth_three_way_comparator::<LessVoid, string, string>::call_string(__v, nd.__get_value());
            if comp_res.__less() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(nd.__left);
            } else if comp_res.__greater() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl TreeInsertRangeUniqueClosure<Ptr<Type>, TypeLess> {
    #[inline]
    pub unsafe fn call(&self, __key: Ptr<Ptr<Type>>, __val: Ptr<Ptr<Type>>) {
        if self.this_.value_comp_mut().call(*(*self.__max_node).__get_value(), *__key) {
            // __key > __max_node
            rt::scoped!(
                UniquePtrTypePtr,
                nd = self.this_.__construct_node_5::<Ptr<Ptr<Type>>, _, __tree_node<Ptr<Type>, Ptr<Type>>>(*__val)
            );
            self.this_.__insert_node_at(
                __static_fancy_pointer_cast::<_, __tree_end_node>(*self.__max_node),
                (*self.__max_node).__right.p(),
                __static_fancy_pointer_cast::<__tree_node<Ptr<Type>, Ptr<Type>>, __tree_node_base>(nd.get()),
            );
            *self.__max_node.m() = nd.release();
        } else {
            let pair { first: __parent, second: __child } = self.this_.__find_equal_mut(__key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrTypePtr,
                    nd = self.this_.__construct_node_5::<Ptr<Ptr<Type>>, _, __tree_node<Ptr<Type>, Ptr<Type>>>(*__val)
                );
                self.this_.__insert_node_at(
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node<Ptr<Type>, Ptr<Type>>, __tree_node_base>(nd.release()),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosure<string, less<string>> {
    #[inline]
    pub unsafe fn call(&self, __key: Ptr<string>, __val: Ptr<string>) {
        if self.this_.value_comp_mut().call((*self.__max_node).__get_value(), __key) {
            // __key > __max_node
            rt::scoped!(
                UniquePtrStringTreeNode,
                nd = self.this_.__construct_node_5::<Ptr<string>, _, __tree_node<string, string>>(__val)
            );
            self.this_.__insert_node_at(
                __static_fancy_pointer_cast::<_, __tree_end_node>(*self.__max_node),
                (*self.__max_node).__right.p(),
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(nd.get()),
            );
            *self.__max_node.m() = nd.release();
        } else {
            let pair { first: __parent, second: __child } = self.this_.__find_equal_mut_string_basic_string(__key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrStringTreeNode,
                    nd = self.this_.__construct_node_5::<Ptr<string>, _, __tree_node<string, string>>(__val)
                );
                self.this_.__insert_node_at(
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(nd.release()),
                );
            }
        }
    }
}

impl rt::Destroy for TreeItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeItem) { TreeItem::destroy_4(&*this) }
}

impl rt::Destroy for __tree<Ptr<Type>, TypeLess, allocator<Ptr<Type>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tree<Ptr<Type>, TypeLess, allocator<Ptr<Type>>>) {
        __tree::<Ptr<Type>, TypeLess, allocator<Ptr<Type>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for TreeSymbolFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSymbolFn) { TreeSymbolFn::destroy(&*this) }
}

impl rt::Destroy for TreeStringBasicStringExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeStringBasicStringExternMacro) { TreeStringBasicStringExternMacro::destroy(&*this) }
}

impl rt::Destroy for TreeInstanceTypeTreeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeInstanceTypeTreeI32) { TreeInstanceTypeTreeI32::destroy(&*this) }
}

impl rt::Destroy for TreeJsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeJsonObject) { TreeJsonObject::destroy(&*this) }
}

impl rt::Destroy for TreeAggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeAggregateType) { TreeAggregateType::destroy(&*this) }
}

impl rt::Destroy for TreeClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeClassType) { TreeClassType::destroy(&*this) }
}

impl rt::Destroy for TreeStringMapSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeStringMapSourcePosition) { TreeStringMapSourcePosition::destroy(&*this) }
}

impl rt::Destroy for TreeAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeAnnotationParameter) { TreeAnnotationParameter::destroy(&*this) }
}

impl rt::Destroy for TreeStringBasicStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeStringBasicStringString) { TreeStringBasicStringString::destroy(&*this) }
}

impl rt::Destroy for TreeExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeExternMacro) { TreeExternMacro::destroy(&*this) }
}

impl rt::Destroy for TreeUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeUsizeString) { TreeUsizeString::destroy(&*this) }
}

impl rt::Destroy for TreeBitFieldStructDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeBitFieldStructDeclaration) { TreeBitFieldStructDeclaration::destroy(&*this) }
}

impl rt::Destroy for TreeLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeLocalValue) { TreeLocalValue::destroy(&*this) }
}

impl rt::Destroy for TreeSourceIdString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourceIdString) { TreeSourceIdString::destroy(&*this) }
}

impl rt::Destroy for TreeSourcePositionString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourcePositionString) { TreeSourcePositionString::destroy(&*this) }
}

impl rt::Destroy for TreeSymbolString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSymbolString) { TreeSymbolString::destroy(&*this) }
}

impl rt::Destroy for TreeVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeVisitResult) { TreeVisitResult::destroy(&*this) }
}

impl rt::Destroy for TreeJsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeJsonValue) { TreeJsonValue::destroy(&*this) }
}

impl rt::Destroy for TreeInstanceTypeTreeInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeInstanceTypeTreeInstanceTypeTree) {
        TreeInstanceTypeTreeInstanceTypeTree::destroy(&*this)
    }
}

impl rt::Destroy for TreeStringBasicStringDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeStringBasicStringDefinitionLocation) {
        TreeStringBasicStringDefinitionLocation::destroy(&*this)
    }
}

impl rt::Destroy for TreeSourceIdSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourceIdSet) { TreeSourceIdSet::destroy(&*this) }
}

impl rt::Destroy for TreeSourcePositionPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourcePositionPair) { TreeSourcePositionPair::destroy(&*this) }
}

impl rt::Destroy for TreeDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeDeclarable) { TreeDeclarable::destroy(&*this) }
}

impl rt::Destroy for TreePerFileStreams {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreePerFileStreams) { TreePerFileStreams::destroy(&*this) }
}

impl rt::Destroy for TreePublishDiagnosticsNotification {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreePublishDiagnosticsNotification) {
        TreePublishDiagnosticsNotification::destroy(&*this)
    }
}

impl rt::Destroy for TreeSourceIdTorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourceIdTorqueMacro) { TreeSourceIdTorqueMacro::destroy_4(&*this) }
}

impl rt::Destroy for TreeI8CharTraitsString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeI8CharTraitsString) { TreeI8CharTraitsString::destroy(&*this) }
}

impl rt::Destroy for TreeCppInclude {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeCppInclude) { TreeCppInclude::destroy(&*this) }
}

impl rt::Destroy for TreeSourceIdSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut TreeSourceIdSourceId) { TreeSourceIdSourceId::destroy_5(&*this) }
}

impl TreeInstanceTypeTreeI32 {
    /// Find upper_bound place to insert
    /// Set __parent to parent of null leaf
    /// Return reference to null leaf
    pub unsafe fn __find_leaf_high_i32(
        &self,
        __parent: Ptr<Ptr<__tree_end_node>>,
        __v: Ptr<PairI32ConstInstanceTypeTree>,
    ) -> Ptr<Ptr<__tree_node_base>> {
        let mut nd: Ptr<__tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>> =
            self.__root::<__tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>>();
        if !nd.is_null() {
            loop {
                if self.value_comp_mut().call_pair(*__v, *nd.__get_value()) {
                    if !nd.__left.is_null() {
                        nd = __static_fancy_pointer_cast::<
                            _,
                            __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>,
                        >(nd.__left);
                    } else {
                        *__parent.m() = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                        return (*__parent).__left.p();
                    }
                } else if !nd.__right.is_null() {
                    nd = __static_fancy_pointer_cast::<
                        _,
                        __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>,
                    >(nd.__right);
                } else {
                    *__parent.m() = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                    return nd.__right.p();
                }
            }
        }
        *__parent.m() = self.__end_node_mut();
        (*__parent).__left.p()
    }

    pub unsafe fn __emplace_multi_i32(
        &self,
        __args: Ptr<PairI32ConstInstanceTypeTree>,
    ) -> __tree_iterator<
        ValueTypeInstanceTypeTreeI32,
        Ptr<__tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>>,
    > {
        rt::scoped!(UniquePtrI32ValueType, h = self.__construct_node_5::<PairI32ConstInstanceTypeTree, _, __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>>(__args));
        let mut parent = Ptr::<__tree_end_node>::null();
        let child: Ptr<Ptr<__tree_node_base>> = self.__find_leaf_high_i32(parent.p(), h.arrow().__get_value());
        self.__insert_node_at(
            parent,
            child,
            __static_fancy_pointer_cast::<
                __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>,
                __tree_node_base,
            >(h.get()),
        );
        __tree_iterator::with___tree_node(__static_fancy_pointer_cast_2::<
            __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>,
        >(h.release()))
    }
}

impl TreeInstanceTypeTreeInstanceTypeTree {
    pub unsafe fn __find_equal_mut(
        &self,
        __v: Ptr<Ptr<InstanceTypeTree>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        let mut nd: Ptr<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>> =
            self.__root::<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>>();
        if nd.is_null() {
            let end: Ptr<__tree_end_node> = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr: Ptr<Ptr<__tree_node_base>> = self.__root_ptr();
        let transparent: Ptr<
            __map_value_compare<Ptr<InstanceTypeTree>, PairInstanceTypeTree, CompareUnconstrainedTypes>,
        > = self.value_comp_mut();
        let comp: LazySynthThreeWayComparatorInstanceTypeTree =
            LazySynthThreeWayComparatorInstanceTypeTree::new(transparent);
        loop {
            let comp_res: __lazy_compare_result<CompareUnconstrainedTypes, Ptr<InstanceTypeTree>> =
                comp.call(__v, nd.__get_value());
            if comp_res.__less() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<
                    _,
                    __tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>,
                >(nd.__left);
            } else if comp_res.__greater() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<
                    _,
                    __tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>,
                >(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn erase_instance_type_tree(
        &self,
        __p: __tree_const_iterator<
            ValueTypeInstanceTypeTreeInstanceTypeTree,
            Ptr<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>>,
        >,
    ) -> __tree_iterator<
        ValueTypeInstanceTypeTreeInstanceTypeTree,
        Ptr<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>>,
    > {
        let np: Ptr<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>> = __p.__get_np();
        let r: __tree_iterator<
            ValueTypeInstanceTypeTreeInstanceTypeTree,
            Ptr<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>>,
        > = self.__remove_node_pointer_2(np);
        let na: Ptr<allocator<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>>> = self.__node_alloc_mut::<allocator<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>>>();
        allocator_traits::<allocator<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>>>::destroy::<PairInstanceTypeTree, allocator<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>>, ()>(*na, __p.deref());
        allocator_traits::deallocate_2(na, np, 1);
        r
    }
}

impl TreeSourceIdTorqueMacro {
    pub unsafe fn __find_equal_mut_torque_macro(
        &self,
        __v: Ptr<pair<Ptr<TorqueMacro>, SourceId>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        let mut nd: Ptr<TreeNodeSourceIdTorqueMacro> = self.__root::<TreeNodeSourceIdTorqueMacro>();
        if nd.is_null() {
            let end: Ptr<__tree_end_node> = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr: Ptr<Ptr<__tree_node_base>> = self.__root_ptr();
        loop {
            let comp_res: __eager_compare_result =
                LazySynthThreeWayComparatorTorqueMacro::call_void(*__v, *nd.__get_value());
            if comp_res.__less() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, TreeNodeSourceIdTorqueMacro>(nd.__left);
            } else if comp_res.__greater() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, TreeNodeSourceIdTorqueMacro>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl TreeSourceIdSourceId {
    pub unsafe fn __find_equal_mut_source_id(
        &self,
        __v: Ptr<SourceId>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        let mut nd: Ptr<__tree_node_2<SourceId>> = self.__root::<__tree_node_2<SourceId>>();
        if nd.is_null() {
            let end: Ptr<__tree_end_node> = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr: Ptr<Ptr<__tree_node_base>> = self.__root_ptr();
        let transparent: LessVoid = __as_transparent_less(*self.value_comp_mut());
        let comp: __lazy_synth_three_way_comparator_2<LessVoid, SourceId> =
            __lazy_synth_three_way_comparator_2::<LessVoid, SourceId>::new(transparent.p());
        loop {
            let comp_res: __lazy_compare_result<LessVoid, SourceId> = comp.call(__v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<SourceId>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<SourceId>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __count_unique_source_id(&self, __k: Ptr<SourceId>) -> usize {
        let mut rt_: Ptr<__tree_node_2<SourceId>> = self.__root::<__tree_node_2<SourceId>>();
        let comp: __lazy_synth_three_way_comparator_2<less<SourceId>, SourceId> =
            __lazy_synth_three_way_comparator_2::<less<SourceId>, SourceId>::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res: __lazy_compare_result<less<SourceId>, SourceId> = comp.call(__k, rt_.__get_value());
            if comp_res.__less_source_id() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<SourceId>>(rt_.__left);
            } else if comp_res.__greater_source_id() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<SourceId>>(rt_.__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeClassType {
    pub unsafe fn __count_unique_string_value_type(&self, __k: Ptr<string>) -> usize {
        let mut rt_: Ptr<TreeNodeClassType> = self.__root::<TreeNodeClassType>();
        let comp: LazySynthThreeWayComparatorI8CharTraitsClassTypeString =
            LazySynthThreeWayComparatorI8CharTraitsClassTypeString::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res: __eager_compare_result = comp.call_string(__k, rt_.__get_value());
            if comp_res.__less() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeClassType>(rt_.__left);
            } else if comp_res.__greater() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeClassType>(rt_.__right);
            } else {
                return 1;
            }
        }
        0
    }
}
