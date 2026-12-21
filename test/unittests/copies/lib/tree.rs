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

use crate::include::v8_internal::StrongRootAllocator;
use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::iterator;
use crate::lib::array::array;
use crate::lib::functional::less;
use crate::lib::iterator::{__wrap_iter, distance_2, eq_wrap_iter};
use crate::lib::map::{
    LazySynthThreeWayComparatorI32I32I32, LazySynthThreeWayComparatorI32MoveOnlyType,
    LazySynthThreeWayComparatorI32MoveOnlyTypePair, LazySynthThreeWayComparatorSourceTextModuleDescriptorEntry,
};
use crate::lib::memory::{
    UniquePtrAddressRegion, UniquePtrI32TreeNodeAllocator, UniquePtrI32VectorDefaultDelete,
    UniquePtrPositionTableEntry, UniquePtrStringTreeNode, __construct_at_i32, __static_fancy_pointer_cast, allocator,
    allocator_traits, pointer_traits, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeDeleterI32I32Allocator, TreeDeleterI32I32Allocator_2, TreeDeleterI32U32, TreeDeleterInterpreterStateKey,
    TreeI32I32Allocator, TreeI32I32Allocator_2, TreeI32MoveOnlyType, TreeI32String, TreeI32U32, TreeI8Array,
    TreeI8CharTraitsString, TreeInterpreterStateKey, TreeIteratorI32MoveOnlyType, TreeIteratorI32Pair, TreeIteratorI8,
    TreeNodeBlock, TreeNodeBoolUsizeValueType, TreeNodeCapturedOperation, TreeNodeCompilationPriority,
    TreeNodeI32I32ValueType, TreeNodeI32MoveOnlyType, TreeNodeI32String, TreeNodeI32U32, TreeNodeI32UseCounterFeature,
    TreeNodeI32Vector, TreeNodeI8Array, TreeNodeInterpreterStateKey, TreeNodeMutablePage, TreeNodeNodeAllocator,
    TreeNodeSourceTextModuleDescriptorEntry, TreeNodeStringBasicStringI32,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer, __tree, __tree_const_iterator, __tree_end_node,
    __tree_iterator, __tree_max, __tree_min, __tree_node, __tree_node_2, __tree_node_base, __tree_node_destructor,
    eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::type_traits::__as_transparent;
use crate::lib::utility::{
    PairAstRawStringTreeConstIterator, PairI32TreeIterator, PairMachineRepresentationConstAllocatedOperand,
    PairMachineRepresentationConstConstantOperand, PairStringBasicStringGcHistogram, __default_three_way_comparator,
    __lazy_synth_three_way_comparator_2, __try_key_extraction, __try_key_extraction_closure_closure,
    __try_key_extraction_closure_closure_2, pair,
};
use crate::opaque::{ValueTypeAllocatedOperand, ValueTypeConstantOperand, ValueTypeGcHistogram, __value_type};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::SourceTextModuleDescriptorEntry;
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::wasm::wasm_module::CompilationPriority;
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;
use crate::test_::unittests::copies::lib::memory::__construct_at_string_value_type;
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
use crate::third_party::re2::src::re2::prefilter::LengthThenLex;
use crate::third_party::re2::src::re2::regexp::RuneRange;
use rt::{Place as _, Ptr, Text as _};

impl TreeNodeI32String {
    #[inline]
    pub unsafe fn construct_string_value_type_i32_string(&self, __na: allocator<Self>, __args: Ptr<pair<string, i32>>) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::construct_string_move_allocator_ref(__na, self.__get_value(), __args);
    }
}

rt::leads!(TreeIteratorI32Pair => pair<i32, pair<i32, i32>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<i32, string>, Ptr<TreeNodeStringBasicStringI32>> => pair<i32, string>, |this| this.arrow());

rt::leads!(TreeIteratorI32MoveOnlyType => pair<i32, MoveOnlyType<i32>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<i32, Ptr<MutablePage>>, Ptr<TreeNodeMutablePage>> => pair<i32, Ptr<MutablePage>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<i32, Ptr<Block>>, Ptr<TreeNodeBlock>> => pair<i32, Ptr<Block>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<string, i32>, Ptr<TreeNodeI32String>> => pair<string, i32>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<string, UniquePtrI32VectorDefaultDelete>, Ptr<TreeNodeI32Vector>> => pair<string, UniquePtrI32VectorDefaultDelete>, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeGcHistogram, Ptr<__tree_node<ValueTypeGcHistogram, PairStringBasicStringGcHistogram>>> => PairStringBasicStringGcHistogram, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<string, CapturedOperation>, Ptr<TreeNodeCapturedOperation>> => pair<string, CapturedOperation>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<u32, CompilationPriority>, Ptr<TreeNodeCompilationPriority>> => pair<u32, CompilationPriority>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<usize, bool>, Ptr<TreeNodeBoolUsizeValueType>> => pair<usize, bool>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<UseCounterFeature, i32>, Ptr<TreeNodeI32UseCounterFeature>> => pair<UseCounterFeature, i32>, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeAllocatedOperand, Ptr<__tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>>> => PairMachineRepresentationConstAllocatedOperand, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeConstantOperand, Ptr<__tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>>> => PairMachineRepresentationConstConstantOperand, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<InterpreterStateKey, InterpreterStateKey>, Ptr<TreeNodeInterpreterStateKey>> => pair<InterpreterStateKey, InterpreterStateKey>, |this| this.arrow());

rt::leads!(TreeIteratorI8 => pair<ShuffleKey, array<i8, 16>>, |this| this.arrow());

impl __tree_const_iterator<RuneRange, Ptr<__tree_node_2<RuneRange>>> {
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<RuneRange> { pointer_traits::pointer_to(self.__get_np().__get_value()) }
}

rt::leads!(__tree_const_iterator<RuneRange, Ptr<__tree_node_2<RuneRange>>> => RuneRange, |this| this.arrow());

impl __tree<usize, less<usize>, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn construct_from_usize(&self, __a: Ptr<StrongRootAllocatorUsize>) {
        self.m().__begin_node = Ptr::null();
        self.m().__end_node = __tree_end_node::new();
        _ = StrongRootAllocator::<__tree_node<usize, usize>>::from_usize(__a);
        self.m().__size = 0;
        self.m().__begin_node = self.__end_node_mut();
    }
}

impl TreeI32MoveOnlyType {
    #[inline]
    pub unsafe fn __emplace_unique_i32_value_type(
        &self,
        __args: Ptr<pair<i32, MoveOnlyType<i32>>>,
    ) -> pair<TreeIteratorI32MoveOnlyType, bool> {
        __try_key_extraction::<
            i32,
            pair<i32, MoveOnlyType<i32>>,
            _,
            __value_type<i32, MoveOnlyType<i32>>,
            TreeNodeI32MoveOnlyType,
            Ptr<pair<i32, MoveOnlyType<i32>>>,
        >(
            move |__key: Ptr<i32>,
                  __args2: Ptr<pair<i32, MoveOnlyType<i32>>>|
                  -> pair<TreeIteratorI32MoveOnlyType, bool> {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_i32(__key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32MoveOnlyType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32MoveOnlyType, __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>>, h = self.__construct_node::<pair<i32, MoveOnlyType<i32>>, _, TreeNodeI32MoveOnlyType, allocator<TreeNodeI32MoveOnlyType>>(__args2));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(TreeIteratorI32MoveOnlyType::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<pair<i32, MoveOnlyType<i32>>>| -> pair<TreeIteratorI32MoveOnlyType, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeI32MoveOnlyType, __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>>, h = self.__construct_node::<pair<i32, MoveOnlyType<i32>>, _, TreeNodeI32MoveOnlyType, allocator<TreeNodeI32MoveOnlyType>>(__args2));
                let pair { first: __parent, second: __child } = self.__find_equal_mut_i32_pair(h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32MoveOnlyType>(*__child);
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
                pair::with_u1(TreeIteratorI32MoveOnlyType::with___tree_node(r), inserted)
            },
            __args,
        )
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_mut_i32(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        let mut nd = self.__root::<TreeNodeI32MoveOnlyType>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorI32MoveOnlyType::new(transparent.p());
        loop {
            let comp_res = comp.call::<__default_three_way_comparator<i32>>(*__v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, TreeNodeI32MoveOnlyType>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, TreeNodeI32MoveOnlyType>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_i32_pair(
        &self,
        __v: Ptr<pair<i32, MoveOnlyType<i32>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        let mut nd = self.__root::<TreeNodeI32MoveOnlyType>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorI32MoveOnlyTypePair::new(transparent.p());
        loop {
            let comp_res = comp.call::<__default_three_way_comparator<i32>>(__v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, TreeNodeI32MoveOnlyType>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, TreeNodeI32MoveOnlyType>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl TreeI32I32Allocator {
    #[inline]
    pub unsafe fn __emplace_hint_unique_i32(
        &self,
        __p: __tree_const_iterator<i32, Ptr<__tree_node_2<i32>>>,
        __args: Ptr<i32>,
    ) -> PairI32TreeIterator {
        __try_key_extraction::<i32, i32, _, i32, __tree_node_2<i32>, i32>(
            move |__key: Ptr<i32>, __args2: Ptr<i32>| -> PairI32TreeIterator {
                let mut dummy = Ptr::<__tree_node_base>::null();
                let pair { first: __parent, second: __child } =
                    self.__find_equal_tree_const_iterator(__p, dummy.p(), __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<i32>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrI32TreeNodeAllocator,
                        h = self
                            .__construct_node::<i32, _, __tree_node_2<i32>, allocator<__tree_node_2<i32>>>(*__args2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairI32TreeIterator::with_u1(
                    __tree_iterator::<i32, Ptr<__tree_node_2<i32>>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: i32| -> PairI32TreeIterator {
                rt::scoped!(
                    UniquePtrI32TreeNodeAllocator,
                    h = self.__construct_node::<i32, _, __tree_node_2<i32>, allocator<__tree_node_2<i32>>>(__args2)
                );
                let mut dummy = Ptr::<__tree_node_base>::null();
                let pair { first: __parent, second: __child } =
                    self.__find_equal_tree_const_iterator(__p, dummy.p(), h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<i32>>(*__child);
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                }
                PairI32TreeIterator::with_u1(
                    __tree_iterator::<i32, Ptr<__tree_node_2<i32>>>::with___tree_node(r),
                    (*__child).is_null(),
                )
            },
            __args,
        )
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_i32_less(
        &self,
        __src: Ptr<__tree_node_2<i32>>,
        __construct: impl Fn(i32) -> UniquePtrI32TreeNodeAllocator + Copy,
    ) -> Ptr<__tree_node_2<i32>> {
        if __src.is_null() {
            return Ptr::null();
        }
        rt::scoped!(UniquePtrI32TreeNodeAllocator, new_node = __construct(*__src.__get_value()));
        rt::scoped!(
            unique_ptr_2<__tree_node_2<i32>, TreeDeleterI32I32Allocator>,
            left = <unique_ptr_2<__tree_node_2<i32>, TreeDeleterI32I32Allocator>>::with_ptr_move(
                self.__construct_from_tree_i32_less(
                    __static_fancy_pointer_cast::<_, __tree_node_2<i32>>(__src.__left),
                    __construct
                ),
                TreeDeleterI32I32Allocator::new(self.__begin_node.p().cast())
            )
        );
        let right = self.__construct_from_tree_i32_less(
            __static_fancy_pointer_cast::<_, __tree_node_2<i32>>(__src.__right),
            __construct,
        );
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

    pub unsafe fn __find_equal_tree_const_iterator(
        &self,
        __hint: __tree_const_iterator<i32, Ptr<__tree_node_2<i32>>>,
        __dummy: Ptr<Ptr<__tree_node_base>>,
        __v: Ptr<i32>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        if eq_tree_const_iterator(
            __hint,
            __tree_const_iterator::from___tree_iterator(self.end_mut::<__tree_node_2<i32>>()),
        ) || self.value_comp_mut().call(*__v, *__hint.deref())
        {
            // check before
            // __v < *__hint
            let prior = __hint;
            if eq_tree_const_iterator(
                prior,
                __tree_const_iterator::from___tree_iterator(self.begin_mut::<__tree_node_2<i32>>()),
            ) || {
                let object = self.value_comp_mut();
                let p = (*prior.dec()).deref();
                object.call(*p, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if __hint.__ptr.__left.is_null() {
                    return pair::with_u1(__hint.__ptr, __hint.__ptr.__left.p());
                }
                return pair::with_u1(
                    prior.__ptr,
                    __static_fancy_pointer_cast::<_, __tree_node_2<i32>>(prior.__ptr).__right.p(),
                );
            }
            // __v <= *prev(__hint)
            return self.__find_equal_mut_3(__v);
        }
        if self.value_comp_mut().call(*__hint.deref(), *__v) {
            // check after
            // *__hint < __v
            let next = iterator::next(__hint, 1);
            if eq_tree_const_iterator(
                next,
                __tree_const_iterator::from___tree_iterator(self.end_mut::<__tree_node_2<i32>>()),
            ) || self.value_comp_mut().call(*__v, *next.deref())
            {
                // *__hint < __v < *std::next(__hint)
                if __hint.__get_np().__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        __static_fancy_pointer_cast::<_, __tree_node_2<i32>>(__hint.__ptr).__right.p(),
                    );
                }
                return pair::with_u1(next.__ptr, next.__ptr.__left.p());
            }
            // *next(__hint) <= __v
            return self.__find_equal_mut_3(__v);
        }
        // else __v == *__hint
        *__dummy.m() = __static_fancy_pointer_cast::<_, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

impl TreeI8Array {
    #[inline]
    pub unsafe fn __insert_range_unique(
        &self,
        mut __first: Ptr<pair<ShuffleKey, array<i8, 16>>>,
        __last: Ptr<pair<ShuffleKey, array<i8, 16>>>,
    ) {
        if __first == __last {
            return;
        }
        if self.__root::<TreeNodeI8Array>().is_null() {
            self.__insert_node_at(self.__end_node_mut(), self.__end_node_mut().__left.p(), __static_fancy_pointer_cast::<_, __tree_node_base>(Ptr::to(&mut rt::scoped(self.__construct_node::<Ptr<pair<ShuffleKey, array<i8, 16>>>, _, TreeNodeI8Array, allocator<TreeNodeI8Array>>(__first)).0).release()));
            __first = __first.add(1);
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, TreeNodeI8Array>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(
                self.__root::<TreeNodeI8Array>()
            )));
        while __first != __last {
            __try_key_extraction_closure_closure_2::<_, _, Ptr<pair<ShuffleKey, array<i8, 16>>>>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<ShuffleKey>, __val: Ptr<pair<ShuffleKey, array<i8, 16>>>| {
                        if self.value_comp_mut().call_value((*max_node).__get_value(), *__key) {
                            // __key > __max_node
                            rt::scoped!(unique_ptr_2<TreeNodeI8Array, __tree_node_destructor<allocator<TreeNodeI8Array>>>, nd = self.__construct_node::<Ptr<pair<ShuffleKey, array<i8, 16>>>, _, TreeNodeI8Array, allocator<TreeNodeI8Array>>(__val));
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut_9(__key);
                            if (*__child).is_null() {
                                rt::scoped!(unique_ptr_2<TreeNodeI8Array, __tree_node_destructor<allocator<TreeNodeI8Array>>>, nd = self.__construct_node::<Ptr<pair<ShuffleKey, array<i8, 16>>>, _, TreeNodeI8Array, allocator<TreeNodeI8Array>>(__val));
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: Ptr<pair<ShuffleKey, array<i8, 16>>>| {
                        rt::scoped!(unique_ptr_2<TreeNodeI8Array, __tree_node_destructor<allocator<TreeNodeI8Array>>>, nd = self.__construct_node::<Ptr<pair<ShuffleKey, array<i8, 16>>>, _, TreeNodeI8Array, allocator<TreeNodeI8Array>>(__val));
                        if self.value_comp_mut().call((*max_node).__get_value(), nd.__get_value()) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut_pair_5(nd.__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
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
    pub unsafe fn __insert_range_unique(
        &self,
        __first: __tree_const_iterator<string, Ptr<__tree_node<string, string>>>,
        __last: __tree_const_iterator<string, Ptr<__tree_node<string, string>>>,
    ) {
        if eq_tree_const_iterator(__first, __last) {
            return;
        }
        if self.__root::<__tree_node<string, string>>().is_null() {
            self.__insert_node_at(self.__end_node_mut(), self.__end_node_mut().__left.p(), __static_fancy_pointer_cast::<_, __tree_node_base>(Ptr::to(&mut rt::scoped(self.__construct_node::<Ptr<string>, _, __tree_node<string, string>, allocator<__tree_node<string, string>>>(__first.deref())).0).release()));
            __first.inc();
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, __tree_node<string, string>>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(
                self.__root::<__tree_node<string, string>>(),
            )));
        while ne_tree_const_iterator(__first, __last) {
            __try_key_extraction_closure_closure::<_, Ptr<string>>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<string>, __val: Ptr<string>| {
                        if self.value_comp_mut().call((*max_node).__get_value(), __key) {
                            // __key > __max_node
                            rt::scoped!(UniquePtrStringTreeNode, nd = self.__construct_node::<Ptr<string>, _, __tree_node<string, string>, allocator<__tree_node<string, string>>>(__val));
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut_2(__key);
                            if (*__child).is_null() {
                                rt::scoped!(UniquePtrStringTreeNode, nd = self.__construct_node::<Ptr<string>, _, __tree_node<string, string>, allocator<__tree_node<string, string>>>(__val));
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: Ptr<string>| {
                        rt::scoped!(UniquePtrStringTreeNode, nd = self.__construct_node::<Ptr<string>, _, __tree_node<string, string>, allocator<__tree_node<string, string>>>(__val));
                        if self.value_comp_mut().call((*max_node).__get_value(), nd.arrow().__get_value()) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut_2(nd.arrow().__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first.deref(),
            );
            __first.inc();
        }
    }
}

impl __tree<AddressRegion, StartAddressLess, allocator<AddressRegion>> {
    #[inline]
    pub unsafe fn __insert_range_unique(&self, mut __first: Ptr<AddressRegion>, __last: Ptr<AddressRegion>) {
        if __first == __last {
            return;
        }
        if self.__root::<__tree_node<AddressRegion, AddressRegion>>().is_null() {
            self.__insert_node_at(self.__end_node_mut(), self.__end_node_mut().__left.p(), __static_fancy_pointer_cast::<_, __tree_node_base>(Ptr::to(&mut rt::scoped(self.__construct_node::<Ptr<AddressRegion>, _, __tree_node<AddressRegion, AddressRegion>, allocator<__tree_node<AddressRegion, AddressRegion>>>(*__first)).0).release()));
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast::<_, __tree_node<AddressRegion, AddressRegion>>(__tree_max(
            __static_fancy_pointer_cast::<_, __tree_node_base>(
                self.__root::<__tree_node<AddressRegion, AddressRegion>>(),
            ),
        ));
        while __first != __last {
            __try_key_extraction_closure_closure::<_, AddressRegion>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<AddressRegion>, __val: Ptr<AddressRegion>| {
                        if self.value_comp_mut().call(*(*max_node).__get_value(), *__key) {
                            // __key > __max_node
                            rt::scoped!(UniquePtrAddressRegion, nd = self.__construct_node::<Ptr<AddressRegion>, _, __tree_node<AddressRegion, AddressRegion>, allocator<__tree_node<AddressRegion, AddressRegion>>>(*__val));
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut_2(__key);
                            if (*__child).is_null() {
                                rt::scoped!(UniquePtrAddressRegion, nd = self.__construct_node::<Ptr<AddressRegion>, _, __tree_node<AddressRegion, AddressRegion>, allocator<__tree_node<AddressRegion, AddressRegion>>>(*__val));
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: AddressRegion| {
                        rt::scoped!(UniquePtrAddressRegion, nd = self.__construct_node::<Ptr<AddressRegion>, _, __tree_node<AddressRegion, AddressRegion>, allocator<__tree_node<AddressRegion, AddressRegion>>>(__val));
                        if self.value_comp_mut().call(*(*max_node).__get_value(), *nd.arrow().__get_value()) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut_2(nd.arrow().__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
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

impl __tree<PositionTableEntry, PositionTableEntryComparer, allocator<PositionTableEntry>> {
    #[inline]
    pub unsafe fn __insert_range_unique(
        &self,
        __first: __wrap_iter<Ptr<PositionTableEntry>>,
        __last: __wrap_iter<Ptr<PositionTableEntry>>,
    ) {
        if eq_wrap_iter(__first, __last) {
            return;
        }
        if self.__root::<__tree_node<PositionTableEntry, PositionTableEntry>>().is_null() {
            self.__insert_node_at(self.__end_node_mut(), self.__end_node_mut().__left.p(), __static_fancy_pointer_cast::<_, __tree_node_base>(Ptr::to(&mut rt::scoped(self.__construct_node::<Ptr<PositionTableEntry>, _, __tree_node<PositionTableEntry, PositionTableEntry>, allocator<__tree_node<PositionTableEntry, PositionTableEntry>>>(*__first.deref())).0).release()));
            __first.inc();
        }
        let mut max_node = __static_fancy_pointer_cast::<_, __tree_node<PositionTableEntry, PositionTableEntry>>(
            __tree_max(__static_fancy_pointer_cast::<_, __tree_node_base>(
                self.__root::<__tree_node<PositionTableEntry, PositionTableEntry>>(),
            )),
        );
        while !eq_wrap_iter(__first, __last) {
            __try_key_extraction_closure_closure::<_, PositionTableEntry>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<PositionTableEntry>, __val: Ptr<PositionTableEntry>| {
                        if self.value_comp_mut().call(*(*max_node).__get_value(), *__key) {
                            // __key > __max_node
                            rt::scoped!(UniquePtrPositionTableEntry, nd = self.__construct_node::<Ptr<PositionTableEntry>, _, __tree_node<PositionTableEntry, PositionTableEntry>, allocator<__tree_node<PositionTableEntry, PositionTableEntry>>>(*__val));
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut_2(__key);
                            if (*__child).is_null() {
                                rt::scoped!(UniquePtrPositionTableEntry, nd = self.__construct_node::<Ptr<PositionTableEntry>, _, __tree_node<PositionTableEntry, PositionTableEntry>, allocator<__tree_node<PositionTableEntry, PositionTableEntry>>>(*__val));
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: PositionTableEntry| {
                        rt::scoped!(UniquePtrPositionTableEntry, nd = self.__construct_node::<Ptr<PositionTableEntry>, _, __tree_node<PositionTableEntry, PositionTableEntry>, allocator<__tree_node<PositionTableEntry, PositionTableEntry>>>(__val));
                        if self.value_comp_mut().call(*(*max_node).__get_value(), *nd.arrow().__get_value()) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut_2(nd.arrow().__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first.deref(),
            );
            __first.inc();
        }
    }
}

impl TreeI8CharTraitsString {
    #[inline]
    pub unsafe fn __assign_value_string(__lhs: Ptr<string>, __rhs: Ptr<string>) { __lhs.assign_str_str_2(__rhs); }

    #[inline]
    pub unsafe fn __copy_assign_tree(
        &self,
        __dest: Ptr<__tree_node<string, string>>,
        __src: Ptr<__tree_node<string, string>>,
    ) -> Ptr<__tree_node<string, string>> {
        self.__assign_from_tree(
            __dest,
            __src,
            |__lhs: Ptr<string>, __rhs: Ptr<string>| {
                Self::__assign_value_string(__lhs, __rhs);
            },
            move |__nd: Ptr<__tree_node<string, string>>| {
                self.__copy_construct_tree::<_, Ptr<string>, UniquePtrStringTreeNode>(__nd)
            },
        )
    }

    pub unsafe fn assign(&self, __t: Ptr<Self>) -> Ptr<Self> {
        if self.p() == __t {
            return self.p();
        }
        self.value_comp_mut().assign(*__t.value_comp());
        if self.__size != 0 {
            *self.__root_ptr().m() = __static_fancy_pointer_cast::<_, __tree_node_base>(self.__copy_assign_tree(
                self.__root::<__tree_node<string, string>>(),
                __t.__root::<__tree_node<string, string>>(),
            ));
        } else {
            *self.__root_ptr().m() = __static_fancy_pointer_cast::<_, __tree_node_base>(
                self.__copy_construct_tree::<_, Ptr<string>, UniquePtrStringTreeNode>(
                    __t.__root::<__tree_node<string, string>>(),
                ),
            );
            if !self.__root::<__tree_node<string, string>>().is_null() {
                self.__root::<__tree_node<string, string>>().m().__parent = self.__end_node_mut();
            }
        }
        self.m().__begin_node = if !self.__end_node_mut().__left.is_null() {
            __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(self.__end_node_mut().__left))
        } else {
            self.__end_node_mut()
        };
        self.m().__size = __t.size();
        self.p()
    }
}

impl TreeI32I32Allocator_2 {
    #[inline]
    pub unsafe fn __construct_from_tree_i32_map_value_compare(
        &self,
        __src: Ptr<TreeNodeI32I32ValueType>,
        __construct: impl Fn(
            pair<i32, i32>,
        ) -> unique_ptr_2<
            TreeNodeI32I32ValueType,
            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
        > + Copy,
    ) -> Ptr<TreeNodeI32I32ValueType> {
        if __src.is_null() {
            return Ptr::null();
        }
        rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, new_node = __construct(*__src.__get_value()));
        rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, TreeDeleterI32I32Allocator_2>, left = <unique_ptr_2<TreeNodeI32I32ValueType, TreeDeleterI32I32Allocator_2>>::with_ptr_move(self.__construct_from_tree_i32_map_value_compare(__static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(__src.__left), __construct), TreeDeleterI32I32Allocator_2::new(self.__begin_node.p().cast())));
        let right = self.__construct_from_tree_i32_map_value_compare(
            __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(__src.__right),
            __construct,
        );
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

    pub unsafe fn __construct_node_i32(
        &self,
        __args: i32,
        __args_2: i32,
    ) -> unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>> {
        let na = self.__node_alloc_mut::<allocator<TreeNodeI32I32ValueType>>();
        let mut h = <unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>>::with_ptr_move(allocator_traits::<allocator<TreeNodeI32I32ValueType>>::allocate(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_i32::<_, _, allocator<TreeNodeI32I32ValueType>>(h.deref(), *na, __args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __count_unique_i32(&self, __k: Ptr<i32>) -> usize {
        let mut rt_ = self.__root::<TreeNodeI32I32ValueType>();
        let comp = LazySynthThreeWayComparatorI32I32I32::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call_2(*__k, *rt_.__get_value());
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(rt_.__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(rt_.__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeI32U32 {
    #[inline]
    pub unsafe fn __construct_from_tree_u32(
        &self,
        __src: Ptr<TreeNodeI32U32>,
        __construct: impl Fn(
            pair<u32, i32>,
        ) -> unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>>
        + Copy,
    ) -> Ptr<TreeNodeI32U32> {
        if __src.is_null() {
            return Ptr::null();
        }
        rt::scoped!(unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>>, new_node = __construct(*__src.__get_value()));
        rt::scoped!(unique_ptr_2<TreeNodeI32U32, TreeDeleterI32U32>, left = <unique_ptr_2<TreeNodeI32U32, TreeDeleterI32U32>>::with_ptr_move(self.__construct_from_tree_u32(__static_fancy_pointer_cast::<_, TreeNodeI32U32>(__src.__left), __construct), TreeDeleterI32U32::new(self.__begin_node.p().cast())));
        let right = self
            .__construct_from_tree_u32(__static_fancy_pointer_cast::<_, TreeNodeI32U32>(__src.__right), __construct);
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

impl TreeInterpreterStateKey {
    #[inline]
    pub unsafe fn __construct_from_tree_interpreter_state_key(
        &self,
        __src: Ptr<TreeNodeInterpreterStateKey>,
        __construct: impl Fn(
            Ptr<pair<InterpreterStateKey, InterpreterStateKey>>,
        ) -> unique_ptr_2<
            TreeNodeInterpreterStateKey,
            __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>,
        > + Copy,
    ) -> Ptr<TreeNodeInterpreterStateKey> {
        if __src.is_null() {
            return Ptr::null();
        }
        rt::scoped!(unique_ptr_2<TreeNodeInterpreterStateKey, __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>>, new_node = __construct(__src.__get_value()));
        rt::scoped!(unique_ptr_2<TreeNodeInterpreterStateKey, TreeDeleterInterpreterStateKey>, left = <unique_ptr_2<TreeNodeInterpreterStateKey, TreeDeleterInterpreterStateKey>>::with_ptr_move(self.__construct_from_tree_interpreter_state_key(__static_fancy_pointer_cast::<_, TreeNodeInterpreterStateKey>(__src.__left), __construct), TreeDeleterInterpreterStateKey::new(self.__begin_node.p().cast())));
        let right = self.__construct_from_tree_interpreter_state_key(
            __static_fancy_pointer_cast::<_, TreeNodeInterpreterStateKey>(__src.__right),
            __construct,
        );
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

impl TreeNodeNodeAllocator {
    /// Find upper_bound place to insert
    /// Set __parent to parent of null leaf
    /// Return reference to null leaf
    pub unsafe fn __find_leaf_high(
        &self,
        __parent: Ptr<Ptr<__tree_end_node>>,
        __v: Ptr<Ptr<Node>>,
    ) -> Ptr<Ptr<__tree_node_base>> {
        let mut nd = self.__root::<__tree_node<Ptr<Node>, Ptr<Node>>>();
        if !nd.is_null() {
            loop {
                if self.value_comp_mut().call(*__v, *nd.__get_value()) {
                    if !nd.__left.is_null() {
                        nd = __static_fancy_pointer_cast::<_, __tree_node<Ptr<Node>, Ptr<Node>>>(nd.__left);
                    } else {
                        *__parent.m() = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                        return (*__parent).__left.p();
                    }
                } else if !nd.__right.is_null() {
                    nd = __static_fancy_pointer_cast::<_, __tree_node<Ptr<Node>, Ptr<Node>>>(nd.__right);
                } else {
                    *__parent.m() = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                    return nd.__right.p();
                }
            }
        }
        *__parent.m() = self.__end_node_mut();
        (*__parent).__left.p()
    }

    pub unsafe fn __count_multi(&self, __k: Ptr<Ptr<Node>>) -> usize {
        let mut result = self.__end_node();
        let mut rt_ = self.__root::<__tree_node<Ptr<Node>, Ptr<Node>>>();
        let comp = __lazy_synth_three_way_comparator_2::<less<Ptr<Node>>, Ptr<Node>>::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call(__k, rt_.__get_value());
            if comp_res.__less() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<Ptr<Node>, Ptr<Node>>>(rt_.__left);
            } else if comp_res.__greater() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<Ptr<Node>, Ptr<Node>>>(rt_.__right);
            } else {
                return distance_2(
                    self.__lower_bound_multi_node(
                        __k,
                        __static_fancy_pointer_cast::<_, __tree_node<Ptr<Node>, Ptr<Node>>>(rt_.__left),
                        __static_fancy_pointer_cast::<_, __tree_end_node>(rt_),
                    ),
                    self.__upper_bound_multi_node(
                        __k,
                        __static_fancy_pointer_cast::<_, __tree_node<Ptr<Node>, Ptr<Node>>>(rt_.__right),
                        result,
                    ),
                ) as usize;
            }
        }
        0
    }

    pub unsafe fn __lower_bound_multi_node(
        &self,
        __v: Ptr<Ptr<Node>>,
        mut __root: Ptr<__tree_node<Ptr<Node>, Ptr<Node>>>,
        mut __result: Ptr<__tree_end_node>,
    ) -> __tree_const_iterator<Ptr<Node>, Ptr<__tree_node<Ptr<Node>, Ptr<Node>>>> {
        while !__root.is_null() {
            if !self.value_comp().call(*__root.__get_value(), *__v) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, __tree_node<Ptr<Node>, Ptr<Node>>>(__root.__left);
            } else {
                __root = __static_fancy_pointer_cast::<_, __tree_node<Ptr<Node>, Ptr<Node>>>(__root.__right);
            }
        }
        __tree_const_iterator::with_void(__result)
    }

    pub unsafe fn __upper_bound_multi_node(
        &self,
        __v: Ptr<Ptr<Node>>,
        mut __root: Ptr<__tree_node<Ptr<Node>, Ptr<Node>>>,
        mut __result: Ptr<__tree_end_node>,
    ) -> __tree_const_iterator<Ptr<Node>, Ptr<__tree_node<Ptr<Node>, Ptr<Node>>>> {
        while !__root.is_null() {
            if self.value_comp().call(*__v, *__root.__get_value()) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, __tree_node<Ptr<Node>, Ptr<Node>>>(__root.__left);
            } else {
                __root = __static_fancy_pointer_cast::<_, __tree_node<Ptr<Node>, Ptr<Node>>>(__root.__right);
            }
        }
        __tree_const_iterator::with_void(__result)
    }
}

impl TreeI32String {
    pub unsafe fn __construct_node_string_value_type_i32_string(
        &self,
        __args: Ptr<pair<string, i32>>,
    ) -> unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>> {
        let na = self.__node_alloc_mut::<allocator<TreeNodeI32String>>();
        let mut h =
            <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::with_ptr_move(
                allocator_traits::<allocator<TreeNodeI32String>>::allocate(na, 1),
                __tree_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_string_value_type(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeSourceTextModuleDescriptorEntryAstRawStringComparer {
    pub unsafe fn __count_multi(&self, __k: Ptr<Ptr<AstRawString>>) -> usize {
        let mut result = self.__end_node();
        let mut rt_ = self.__root::<TreeNodeSourceTextModuleDescriptorEntry>();
        let comp = LazySynthThreeWayComparatorSourceTextModuleDescriptorEntry::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call(__k, rt_.__get_value());
            if comp_res.__less() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(rt_.__left);
            } else if comp_res.__greater() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(rt_.__right);
            } else {
                return distance_2(
                    self.__lower_bound_multi(
                        __k,
                        __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(rt_.__left),
                        __static_fancy_pointer_cast::<_, __tree_end_node>(rt_),
                    ),
                    self.__upper_bound_multi(
                        __k,
                        __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(rt_.__right),
                        result,
                    ),
                ) as usize;
            }
        }
        0
    }

    pub unsafe fn __lower_bound_multi(
        &self,
        __v: Ptr<Ptr<AstRawString>>,
        mut __root: Ptr<TreeNodeSourceTextModuleDescriptorEntry>,
        mut __result: Ptr<__tree_end_node>,
    ) -> __tree_const_iterator<
        __value_type<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
        Ptr<TreeNodeSourceTextModuleDescriptorEntry>,
    > {
        while !__root.is_null() {
            if !self.value_comp().call_value(*__root.__get_value(), *__v) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(__root.__left);
            } else {
                __root = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(__root.__right);
            }
        }
        __tree_const_iterator::with_void(__result)
    }

    pub unsafe fn __upper_bound_multi(
        &self,
        __v: Ptr<Ptr<AstRawString>>,
        mut __root: Ptr<TreeNodeSourceTextModuleDescriptorEntry>,
        mut __result: Ptr<__tree_end_node>,
    ) -> __tree_const_iterator<
        __value_type<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
        Ptr<TreeNodeSourceTextModuleDescriptorEntry>,
    > {
        while !__root.is_null() {
            if self.value_comp().call_value_value(*__v, *__root.__get_value()) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(__root.__left);
            } else {
                __root = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(__root.__right);
            }
        }
        __tree_const_iterator::with_void(__result)
    }

    pub unsafe fn __equal_range_multi(&self, __k: Ptr<Ptr<AstRawString>>) -> PairAstRawStringTreeConstIterator {
        let mut result = self.__end_node();
        let mut rt_ = self.__root::<TreeNodeSourceTextModuleDescriptorEntry>();
        let comp = LazySynthThreeWayComparatorSourceTextModuleDescriptorEntry::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call(__k, rt_.__get_value());
            if comp_res.__less() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(rt_.__left);
            } else if comp_res.__greater() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(rt_.__right);
            } else {
                return PairAstRawStringTreeConstIterator::with_u1(
                    self.__lower_bound_multi(
                        __k,
                        __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(rt_.__left),
                        __static_fancy_pointer_cast::<_, __tree_end_node>(rt_),
                    ),
                    self.__upper_bound_multi(
                        __k,
                        __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(rt_.__right),
                        result,
                    ),
                );
            }
        }
        PairAstRawStringTreeConstIterator::with_u1(
            __tree_const_iterator::<
                __value_type<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
                Ptr<TreeNodeSourceTextModuleDescriptorEntry>,
            >::with_void(result),
            __tree_const_iterator::<
                __value_type<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
                Ptr<TreeNodeSourceTextModuleDescriptorEntry>,
            >::with_void(result),
        )
    }
}
