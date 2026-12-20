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

use crate::experimental::fuzztests::modules_fuzztest::ExportSnapshot;
use crate::include::v8_callbacks::CrashKeyId;
use crate::include::v8_internal::StrongRootAllocator;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::iterator;
use crate::lib::array::array;
use crate::lib::functional::{LessVoid, less};
use crate::lib::iterator::{__wrap_iter, distance_tree_const_iterator, eq_wrap_iter_wrap_iter};
use crate::lib::json::value::Value;
use crate::lib::map::{
    LazySynthThreeWayComparatorAllocatedOperandVector, LazySynthThreeWayComparatorAllocatedOperandVectorPair,
    LazySynthThreeWayComparatorBlock, LazySynthThreeWayComparatorBlockPair, LazySynthThreeWayComparatorBoolUsize,
    LazySynthThreeWayComparatorBoolUsizePair, LazySynthThreeWayComparatorCanonicalTypeIndex,
    LazySynthThreeWayComparatorCapturedOperation, LazySynthThreeWayComparatorCompilationPriority,
    LazySynthThreeWayComparatorCompilationPriorityPair, LazySynthThreeWayComparatorConstantOperand,
    LazySynthThreeWayComparatorConstantOperandPair, LazySynthThreeWayComparatorConstantPair,
    LazySynthThreeWayComparatorExportSnapshot, LazySynthThreeWayComparatorGcHistogram,
    LazySynthThreeWayComparatorI32I32I32, LazySynthThreeWayComparatorI32I32Pair, LazySynthThreeWayComparatorI32I32Void,
    LazySynthThreeWayComparatorI32MachineRepresentation, LazySynthThreeWayComparatorI32MachineRepresentationPair,
    LazySynthThreeWayComparatorI32MoveOnlyType, LazySynthThreeWayComparatorI32MoveOnlyTypePair,
    LazySynthThreeWayComparatorI32String, LazySynthThreeWayComparatorI32UseCounterFeature,
    LazySynthThreeWayComparatorI32UseCounterFeaturePair, LazySynthThreeWayComparatorI32VectorUniquePtrString,
    LazySynthThreeWayComparatorI8Array, LazySynthThreeWayComparatorI8ArrayPair,
    LazySynthThreeWayComparatorI8CharTraitsCanonicalTypeIndex,
    LazySynthThreeWayComparatorI8CharTraitsCapturedOperation, LazySynthThreeWayComparatorI8CharTraitsExportSnapshot,
    LazySynthThreeWayComparatorI8CharTraitsGcHistogram, LazySynthThreeWayComparatorI8CharTraitsI32,
    LazySynthThreeWayComparatorI8CharTraitsI32Vector, LazySynthThreeWayComparatorI8CharTraitsJsonValueVoid,
    LazySynthThreeWayComparatorI8CharTraitsModule, LazySynthThreeWayComparatorI8CharTraitsValue,
    LazySynthThreeWayComparatorInterpreterStateKey, LazySynthThreeWayComparatorInterpreterStateKeyPair,
    LazySynthThreeWayComparatorJsonValueString, LazySynthThreeWayComparatorMachineRepresentation,
    LazySynthThreeWayComparatorMachineRepresentationPair, LazySynthThreeWayComparatorModuleString,
    LazySynthThreeWayComparatorMutablePage, LazySynthThreeWayComparatorMutablePagePair,
    LazySynthThreeWayComparatorSourceTextModuleDescriptorEntry_2, LazySynthThreeWayComparatorStringBasicStringI32Pair,
    LazySynthThreeWayComparatorU32I32, LazySynthThreeWayComparatorU32I32Pair,
    LazySynthThreeWayComparatorUsizeMoveOnlyTypePair, LazySynthThreeWayComparatorValue,
    MapValueCompareI32VoidMachineRepresentation, MapValueCompareI32VoidUseCounterFeature, MapValueCompareI8ArrayVoid,
    MapValueCompareI8CharTraitsValueString, MapValueCompareInterpreterStateKeyVoid,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2, __map_value_compare,
};
use crate::lib::memory::{
    UniquePtrAddressRegion, UniquePtrBasePageTreeNode, UniquePtrCopyAssignable, UniquePtrF32, UniquePtrF64TreeNode,
    UniquePtrI16, UniquePtrI32TreeNodeAllocator, UniquePtrI32VectorDefaultDelete, UniquePtrI64, UniquePtrI8TreeNode,
    UniquePtrInstructionOperandAllocator, UniquePtrIsizeTreeNode,
    UniquePtrMachineRepresentationTreeNodeAllocatedOperand, UniquePtrMachineRepresentationTreeNodeConstantOperand,
    UniquePtrMoveAssignable, UniquePtrNodeTreeNodeAllocator_2, UniquePtrNormalPage, UniquePtrNotAssignable,
    UniquePtrOpIndexTreeNodeAllocator, UniquePtrPositionTableEntry, UniquePtrRuneRange, UniquePtrSmi,
    UniquePtrStringTreeNode, UniquePtrStringValueTypeGcHistogram, UniquePtrU16Allocator, UniquePtrU32TreeNodeAllocator,
    UniquePtrU64, UniquePtrU8TreeNode, UniquePtrUsizeTreeNodeAllocator, UniquePtrUsizeTreeNodeStrongRootAllocator,
    UniquePtrVoidTreeNode, __construct_at_ref_tree_node, __construct_at_ref_value_type_pair_2,
    __static_fancy_pointer_cast, __static_fancy_pointer_cast_2, allocator, allocator_traits, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeAllocatedOperandVector, TreeBasePage, TreeBlock_2, TreeBoolUsizeValueType, TreeCanonicalTypeIndex,
    TreeCapturedOperation, TreeCompilationPriority, TreeConstant, TreeConstantOperand, TreeCopyAssignable,
    TreeDeleterI32I32Allocator, TreeDeleterI32I32Allocator_2, TreeDeleterI32I32ZoneAllocator, TreeDeleterI32U32,
    TreeDeleterI8CharTraitsString, TreeDeleterInterpreterStateKey, TreeDeleterU32I32ZoneAllocator,
    TreeDeleterUsizeUsizeStrongRootAllocator, TreeDeleterValue, TreeExportSnapshot, TreeF32, TreeF64F64,
    TreeGcHistogram, TreeI16, TreeI32I32Allocator, TreeI32I32Allocator_2, TreeI32I32ZoneAllocator,
    TreeI32MachineRepresentation, TreeI32MoveOnlyType, TreeI32String, TreeI32U32, TreeI32UseCounterFeature,
    TreeI32VectorUniquePtr, TreeI64, TreeI8, TreeI8Array, TreeI8CharTraitsString, TreeInterpreterStateKey, TreeIsize,
    TreeIteratorI32MoveOnlyType, TreeIteratorI8, TreeIteratorModule, TreeIteratorUsizeMoveOnlyType, TreeJsonValue,
    TreeMachineRepresentation, TreeModule, TreeMoveAssignable, TreeMutablePage, TreeNodeBlock,
    TreeNodeBoolUsizeValueType, TreeNodeCanonicalTypeIndex, TreeNodeCapturedOperation, TreeNodeCompilationPriority,
    TreeNodeConstant, TreeNodeExportSnapshot, TreeNodeI32I32ValueType, TreeNodeI32MachineRepresentation,
    TreeNodeI32MoveOnlyType, TreeNodeI32String, TreeNodeI32U32, TreeNodeI32UseCounterFeature, TreeNodeI32Vector,
    TreeNodeI8Array, TreeNodeInterpreterStateKey, TreeNodeJsonValue, TreeNodeMachineRepresentation, TreeNodeModule,
    TreeNodeMutablePage, TreeNodeNodeAllocator, TreeNodeNodeAllocator_2, TreeNodeSourceTextModuleDescriptorEntry_2,
    TreeNodeStringBasicStringCrashKeyId, TreeNodeStringBasicStringI32, TreeNodeU32I32, TreeNodeUsizeMoveOnlyType,
    TreeNodeValue, TreeNormalPage, TreeNotAssignable, TreeOpIndexAllocator, TreeSmi,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2, TreeStringBasicStringCrashKeyId,
    TreeStringBasicStringI32, TreeU16, TreeU32I32ZoneAllocator, TreeU32U32Allocator, TreeU64, TreeU8,
    TreeUsizeMoveOnlyType, TreeUsizeUsize, TreeValueString, TreeVoid, __tree, __tree_const_iterator, __tree_end_node,
    __tree_iterator, __tree_max, __tree_min, __tree_node, __tree_node_2, __tree_node_base, __tree_node_destructor, eq,
    eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::__as_transparent;
use crate::lib::utility::{
    PairAstRawStringTreeConstIterator, PairBasePageTreeIterator, PairCopyAssignableTreeIterator, PairF32TreeIterator,
    PairF64TreeIterator, PairI16TreeIterator, PairI32TreeIterator, PairI32ValueTypeBlock, PairI32ValueTypeConstant,
    PairI32ValueTypeI32, PairI32ValueTypeMutablePage, PairI32ValueTypeString, PairI32ValueTypeU32, PairI64TreeIterator,
    PairI8TreeIterator, PairInstructionOperandTreeIterator, PairInstructionOperandValueTypeMachineRepresentation,
    PairInterpreterStateKey, PairIsizeTreeIterator, PairMachineRepresentationConstAllocatedOperand,
    PairMachineRepresentationConstConstantOperand, PairMachineRepresentationValueTypeAllocatedOperand,
    PairMachineRepresentationValueTypeConstantOperand, PairMachineRepresentationValueTypeI32,
    PairMoveAssignableTreeIterator, PairNodeTreeIterator_2, PairNormalPageTreeIterator, PairNotAssignableTreeIterator,
    PairOpIndexTreeIterator, PairRuneRangeTreeIterator, PairSmiTreeIterator, PairStringBasicStringGcHistogram,
    PairStringTreeIterator, PairStringValueTypeCanonicalTypeIndex, PairStringValueTypeCapturedOperation,
    PairStringValueTypeExportSnapshot, PairStringValueTypeGcHistogram, PairStringValueTypeI32,
    PairStringValueTypeI32Vector, PairStringValueTypeJsonValue, PairStringValueTypeValue, PairU16TreeIterator,
    PairU32TreeIterator, PairU32ValueTypeCompilationPriority, PairU64TreeIterator, PairU8TreeIterator,
    PairUseCounterFeatureValueType, PairUsizeTreeIterator, PairUsizeValueTypeBool, PairVoidTreeIterator,
    __lazy_compare_result, __lazy_synth_three_way_comparator_2, __try_key_extraction_closure_i32,
    __try_key_extraction_closure_i32_2, __try_key_extraction_i32_move, __try_key_extraction_i32_pair,
    __try_key_extraction_op_index, __try_key_extraction_string_move, __try_key_extraction_string_pair,
    __try_key_extraction_u32_move, __try_key_extraction_usize, pair, piecewise_construct_t,
};
use crate::lib::vector::vector;
use crate::opaque::{ValueTypeAllocatedOperand, ValueTypeConstantOperand, ValueTypeGcHistogram, __value_type};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstRawStringComparer, SourceTextModuleDescriptorEntry};
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::node;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, CompareOperandModuloType, Constant, ConstantOperand, InstructionOperand,
};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::torque::ls::json::JsonValue;
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::src::wasm::wasm_module::CompilationPriority;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;
use crate::test_::unittests::copies::lib::utility;
use crate::test_::unittests::copies::lib::memory::{
    __construct_at_i32_value_type, __construct_at_string_tree_node, __construct_at_string_tree_node_2,
    __construct_at_tuple_string,
};
use crate::test_::unittests::copies::lib::utility::{
    __try_key_extraction_address_region, __try_key_extraction_base_page, __try_key_extraction_copy_assignable,
    __try_key_extraction_f32, __try_key_extraction_f64, __try_key_extraction_i16, __try_key_extraction_i32_closure,
    __try_key_extraction_i32_pair_move, __try_key_extraction_i32_pair_move_2, __try_key_extraction_i32_pair_move_3,
    __try_key_extraction_i32_ref, __try_key_extraction_i32_u32, __try_key_extraction_i64, __try_key_extraction_i8,
    __try_key_extraction_instruction_operand, __try_key_extraction_isize, __try_key_extraction_isize_move,
    __try_key_extraction_machine_representation, __try_key_extraction_machine_representation_pair,
    __try_key_extraction_machine_representation_ref_allocated_operand,
    __try_key_extraction_machine_representation_ref_constant_operand, __try_key_extraction_move_assignable,
    __try_key_extraction_node, __try_key_extraction_normal_page, __try_key_extraction_not_assignable,
    __try_key_extraction_piecewise_construct_t_i32_move_i32, __try_key_extraction_piecewise_construct_t_i32_move_tuple,
    __try_key_extraction_piecewise_construct_t_i32_tuple_i32,
    __try_key_extraction_piecewise_construct_t_i32_tuple_tuple,
    __try_key_extraction_piecewise_construct_t_i32_tuple_tuple_2,
    __try_key_extraction_piecewise_construct_t_i32_tuple_tuple_3,
    __try_key_extraction_piecewise_construct_t_i32_tuple_tuple_4,
    __try_key_extraction_piecewise_construct_t_i32_tuple_tuple_5,
    __try_key_extraction_piecewise_construct_t_interpreter_state_key,
    __try_key_extraction_piecewise_construct_t_machine_representation,
    __try_key_extraction_piecewise_construct_t_machine_representation_2,
    __try_key_extraction_piecewise_construct_t_shuffle_key, __try_key_extraction_piecewise_construct_t_string_move,
    __try_key_extraction_piecewise_construct_t_string_move_2, __try_key_extraction_piecewise_construct_t_string_move_3,
    __try_key_extraction_piecewise_construct_t_string_move_4, __try_key_extraction_piecewise_construct_t_string_tuple,
    __try_key_extraction_piecewise_construct_t_u32, __try_key_extraction_piecewise_construct_t_use_counter_feature,
    __try_key_extraction_piecewise_construct_t_usize_move, __try_key_extraction_piecewise_construct_t_usize_tuple,
    __try_key_extraction_position_table_entry, __try_key_extraction_rune_range, __try_key_extraction_rune_range_move,
    __try_key_extraction_shuffle_key, __try_key_extraction_smi, __try_key_extraction_string,
    __try_key_extraction_string_pair_2, __try_key_extraction_string_pair_3, __try_key_extraction_string_ref,
    __try_key_extraction_u16, __try_key_extraction_u64, __try_key_extraction_u8, __try_key_extraction_usize_pair,
    __try_key_extraction_usize_ref, __try_key_extraction_void, __try_key_extraction_void_move,
};
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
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
        allocator_traits::<allocator<Self>>::construct_ref_5::<
            allocator<Self>,
            pair<i32, MoveOnlyType<i32>>,
            *mut pair<i32, MoveOnlyType<i32>>,
            0,
        >(__na, Self::__get_value(this), __args);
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
        allocator_traits::<allocator<Self>>::construct_string_move_allocator_ref::<i32>(
            __na,
            Self::__get_value(this),
            __args,
        );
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
        allocator_traits::<allocator<Self>>::construct_allocator_string_3::<CapturedOperation>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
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
        allocator_traits::<allocator<Self>>::construct_ref_tuple_7::<allocator<Self>, usize>(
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
        allocator_traits::<allocator<Self>>::construct_ref_move::<allocator<Self>, usize>(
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
            allocator_traits::<allocator<TreeNodeValue>>::destroy_string_pair_ptr_2(
                *(*this).__na,
                TreeNodeValue::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<TreeNodeValue>>::deallocate::<TreeNodeValue>((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<StrongRootAllocator<__tree_node<usize, usize>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node<usize, usize>) {
        if !__p.is_null() {
            allocator_traits::<StrongRootAllocator<__tree_node<usize, usize>>>::deallocate_strong_root_allocator(
                (*this).__na,
                __p,
                1,
            );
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
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeValue>((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<TreeNodeValue>>::destroy_string_pair_ptr_2(
            *(*this).__alloc,
            TreeNodeValue::__get_value(__ptr),
        );
        allocator_traits::<allocator<TreeNodeValue>>::deallocate::<TreeNodeValue>((*this).__alloc, __ptr, 1);
        Self::call_value(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeValue>(right));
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
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<usize, usize>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<StrongRootAllocator<__tree_node<usize, usize>>>::deallocate_strong_root_allocator(
            (*this).__alloc,
            __ptr,
            1,
        );
        Self::call_usize(this, __static_fancy_pointer_cast::<__tree_node_base, __tree_node<usize, usize>>(right));
    }
}

impl __tree<usize, less<usize>, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn construct_from_usize(this: *mut Self, __a: *const StrongRootAllocatorUsize) {
        (*this).__begin_node = std::ptr::null_mut::<__tree_end_node>();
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
    pub unsafe fn __emplace_unique(this: *mut Self, __args: *mut usize) -> PairUsizeTreeIterator {
        __try_key_extraction_usize(
            move |__key: *const usize, __args2: *mut usize| -> PairUsizeTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<usize, usize>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(UniquePtrUsizeTreeNodeStrongRootAllocator, h = Self::__construct_node(this, *__args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(
                            UniquePtrUsizeTreeNodeStrongRootAllocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrUsizeTreeNodeStrongRootAllocator::release(&raw mut h);
                    inserted = true;
                }
                PairUsizeTreeIterator::with_u1(
                    __tree_iterator::<usize, *mut __tree_node<usize, usize>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: usize| -> PairUsizeTreeIterator {
                rt::scoped!(UniquePtrUsizeTreeNodeStrongRootAllocator, h = Self::__construct_node(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(
                    this,
                    __tree_node::<usize, usize>::__get_value(UniquePtrUsizeTreeNodeStrongRootAllocator::arrow(
                        &raw const h,
                    )),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<usize, usize>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(
                            UniquePtrUsizeTreeNodeStrongRootAllocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrUsizeTreeNodeStrongRootAllocator::release(&raw mut h);
                    inserted = true;
                }
                PairUsizeTreeIterator::with_u1(
                    __tree_iterator::<usize, *mut __tree_node<usize, usize>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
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
        let mut h = UniquePtrUsizeTreeNodeStrongRootAllocator::with_p_move(
            allocator_traits::<StrongRootAllocator<__tree_node<usize, usize>>>::allocate_strong_root_allocator(na, 1),
            __tree_node_destructor::<StrongRootAllocator<__tree_node<usize, usize>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_tree_node::<
            __tree_node<usize, usize>,
            StrongRootAllocator<__tree_node<usize, usize>>,
            usize,
            StrongRootAllocator<__tree_node<usize, usize>>,
            usize,
        >(UniquePtrUsizeTreeNodeStrongRootAllocator::deref(&raw const h), *na, __args);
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
    pub unsafe fn __emplace_unique_string_value_type_value(
        this: *mut Self,
        __args: *mut pair<string, Value>,
    ) -> PairStringValueTypeValue {
        __try_key_extraction_string_pair(
            move |__key: *const string, __args2: *mut pair<string, Value>| -> PairStringValueTypeValue {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsValue, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeValue>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeValue, __tree_node_destructor<allocator<TreeNodeValue>>>, h = Self::__construct_node_pair_move_2(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeValue, __tree_node_base>(<unique_ptr_2<
                            TreeNodeValue,
                            __tree_node_destructor<allocator<TreeNodeValue>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeValue, __tree_node_destructor<allocator<TreeNodeValue>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairStringValueTypeValue::with_u1(
                    __tree_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut pair<string, Value>| -> PairStringValueTypeValue {
                rt::scoped!(unique_ptr_2<TreeNodeValue, __tree_node_destructor<allocator<TreeNodeValue>>>, h = Self::__construct_node_pair_move_2(this, __args2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, Value>, LazySynthThreeWayComparatorValue, ()>(
                        this,
                        TreeNodeValue::__get_value(<unique_ptr_2<
                            TreeNodeValue,
                            __tree_node_destructor<allocator<TreeNodeValue>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeValue>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeValue, __tree_node_base>(<unique_ptr_2<
                            TreeNodeValue,
                            __tree_node_destructor<allocator<TreeNodeValue>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeValue, __tree_node_destructor<allocator<TreeNodeValue>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairStringValueTypeValue::with_u1(
                    __tree_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_hint_unique_string(
        this: *mut Self,
        __p: __tree_const_iterator<__value_type<string, Value>, *mut TreeNodeValue>,
        __args: *mut pair<string, Value>,
    ) -> PairStringValueTypeValue {
        __try_key_extraction_string_pair(
            move |__key: *const string, __args2: *mut pair<string, Value>| -> PairStringValueTypeValue {
                let mut dummy = std::ptr::null_mut::<__tree_node_base>();
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_tree_const_iterator_string(this, __p, &raw mut dummy, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeValue>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeValue, __tree_node_destructor<allocator<TreeNodeValue>>>, h = Self::__construct_node_pair_move_2(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeValue, __tree_node_base>(<unique_ptr_2<
                            TreeNodeValue,
                            __tree_node_destructor<allocator<TreeNodeValue>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeValue, __tree_node_destructor<allocator<TreeNodeValue>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairStringValueTypeValue::with_u1(
                    __tree_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut pair<string, Value>| -> PairStringValueTypeValue {
                rt::scoped!(unique_ptr_2<TreeNodeValue, __tree_node_destructor<allocator<TreeNodeValue>>>, h = Self::__construct_node_pair_move_2(this, __args2));
                let mut dummy = std::ptr::null_mut::<__tree_node_base>();
                let pair { first: __parent, second: __child } = Self::__find_equal_tree_const_iterator(
                    this,
                    __p,
                    &raw mut dummy,
                    TreeNodeValue::__get_value(<unique_ptr_2<
                        TreeNodeValue,
                        __tree_node_destructor<allocator<TreeNodeValue>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeValue>(*__child);
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeValue, __tree_node_base>(<unique_ptr_2<
                            TreeNodeValue,
                            __tree_node_destructor<allocator<TreeNodeValue>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeValue, __tree_node_destructor<allocator<TreeNodeValue>>>>::release(
                        &raw mut h,
                    );
                }
                PairStringValueTypeValue::with_u1(
                    __tree_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::with_p(r),
                    (*__child).is_null(),
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy_with_nd_value(this: *mut Self, __nd: *mut TreeNodeValue) {
        TreeDeleterValue::call_value(
            &mut TreeDeleterValue::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeValue>),
            __nd,
        );
    }

    pub unsafe fn __find_equal_tree_const_iterator(
        this: *mut Self,
        __hint: __tree_const_iterator<__value_type<string, Value>, *mut TreeNodeValue>,
        __dummy: *mut *mut __tree_node_base,
        __v: *const pair<string, Value>,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if eq_tree_const_iterator::<__value_type<string, Value>, TreeNodeValue>(
            __hint,
            __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::from___tree_iterator(
                Self::end_mut::<TreeNodeValue>(this),
            ),
        ) || (*Self::value_comp_mut(this)).call(
            __v,
            __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::deref::<pair<string, Value>>(
                &raw const __hint,
            ),
        ) {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if eq_tree_const_iterator::<__value_type<string, Value>, TreeNodeValue>(
                prior,
                __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::from___tree_iterator(
                    Self::begin_mut::<TreeNodeValue>(this),
                ),
            ) || {
                let object = Self::value_comp_mut(this) as *const MapValueCompareI8CharTraitsValueString;
                let a = __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::deref::<
                    pair<string, Value>,
                >(
                    __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::dec(&raw mut prior)
                );
                (*object).call(a, __v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr).__left.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__hint.__ptr).__left);
                }
                return pair::with_u1(
                    prior.__ptr,
                    &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, TreeNodeValue>(prior.__ptr)).base.__right,
                );
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_mut::<pair<string, Value>, LazySynthThreeWayComparatorValue, ()>(this, __v);
        }
        if (*Self::value_comp_mut(this)).call(
            __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::deref::<pair<string, Value>>(
                &raw const __hint,
            ),
            __v,
        ) {
            // check after
            // *__hint < __v
            let next =
                iterator::next::<__tree_const_iterator<__value_type<string, Value>, *mut TreeNodeValue>>(__hint, 1);
            if eq_tree_const_iterator::<__value_type<string, Value>, TreeNodeValue>(
                next,
                __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::from___tree_iterator(
                    Self::end_mut::<TreeNodeValue>(this),
                ),
            ) || (*Self::value_comp_mut(this)).call(
                __v,
                __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::deref::<pair<string, Value>>(
                    &raw const next,
                ),
            ) {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::__get_np(
                    &raw const __hint,
                ))
                .base
                .__right
                .is_null()
                {
                    return pair::with_u1(
                        __hint.__ptr,
                        &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, TreeNodeValue>(__hint.__ptr))
                            .base
                            .__right,
                    );
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut::<pair<string, Value>, LazySynthThreeWayComparatorValue, ()>(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }

    pub unsafe fn __find_equal_tree_const_iterator_string(
        this: *mut Self,
        __hint: __tree_const_iterator<__value_type<string, Value>, *mut TreeNodeValue>,
        __dummy: *mut *mut __tree_node_base,
        __v: *const string,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if eq_tree_const_iterator::<__value_type<string, Value>, TreeNodeValue>(
            __hint,
            __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::from___tree_iterator(
                Self::end_mut::<TreeNodeValue>(this),
            ),
        ) || (*Self::value_comp_mut(this)).call_x(
            __v,
            __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::deref::<pair<string, Value>>(
                &raw const __hint,
            ),
        ) {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if eq_tree_const_iterator::<__value_type<string, Value>, TreeNodeValue>(
                prior,
                __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::from___tree_iterator(
                    Self::begin_mut::<TreeNodeValue>(this),
                ),
            ) || {
                let object = Self::value_comp_mut(this) as *const MapValueCompareI8CharTraitsValueString;
                let a = __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::deref::<
                    pair<string, Value>,
                >(
                    __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::dec(&raw mut prior)
                );
                (*object).call_y(a, __v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr).__left.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__hint.__ptr).__left);
                }
                return pair::with_u1(
                    prior.__ptr,
                    &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, TreeNodeValue>(prior.__ptr)).base.__right,
                );
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsValue, ()>(this, __v);
        }
        if (*Self::value_comp_mut(this)).call_y(
            __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::deref::<pair<string, Value>>(
                &raw const __hint,
            ),
            __v,
        ) {
            // check after
            // *__hint < __v
            let next =
                iterator::next::<__tree_const_iterator<__value_type<string, Value>, *mut TreeNodeValue>>(__hint, 1);
            if eq_tree_const_iterator::<__value_type<string, Value>, TreeNodeValue>(
                next,
                __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::from___tree_iterator(
                    Self::end_mut::<TreeNodeValue>(this),
                ),
            ) || (*Self::value_comp_mut(this)).call_x(
                __v,
                __tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::deref::<pair<string, Value>>(
                    &raw const next,
                ),
            ) {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator::<__value_type<string, Value>, *mut TreeNodeValue>::__get_np(
                    &raw const __hint,
                ))
                .base
                .__right
                .is_null()
                {
                    return pair::with_u1(
                        __hint.__ptr,
                        &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, TreeNodeValue>(__hint.__ptr))
                            .base
                            .__right,
                    );
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsValue, ()>(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

impl TreeCopyAssignable {
    #[inline]
    pub unsafe fn __emplace_unique_copy_assignable(
        this: *mut Self,
        __args: *const *const CopyAssignable,
    ) -> PairCopyAssignableTreeIterator {
        __try_key_extraction_copy_assignable(
            move |__key: *const *const CopyAssignable,
                  __args2: *const *const CopyAssignable|
                  -> PairCopyAssignableTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *const CopyAssignable,
                    LessVoid,
                    *const CopyAssignable,
                    __lazy_synth_three_way_comparator_2<LessVoid, *const CopyAssignable>,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*const CopyAssignable, *const CopyAssignable>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrCopyAssignable,
                        h = Self::__construct_node::<
                            __tree_node<*const CopyAssignable, *const CopyAssignable>,
                            *const *const CopyAssignable,
                        >(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<*const CopyAssignable, *const CopyAssignable>,
                            __tree_node_base,
                        >(UniquePtrCopyAssignable::get(&raw const h)),
                    );
                    r = UniquePtrCopyAssignable::release(&raw mut h);
                    inserted = true;
                }
                PairCopyAssignableTreeIterator::with_u1(
                    __tree_iterator::<
                        *const CopyAssignable,
                        *mut __tree_node<*const CopyAssignable, *const CopyAssignable>,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const CopyAssignable| -> PairCopyAssignableTreeIterator {
                rt::scoped!(
                    UniquePtrCopyAssignable,
                    h = Self::__construct_node::<
                        __tree_node<*const CopyAssignable, *const CopyAssignable>,
                        *const *const CopyAssignable,
                    >(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *const CopyAssignable,
                    LessVoid,
                    *const CopyAssignable,
                    __lazy_synth_three_way_comparator_2<LessVoid, *const CopyAssignable>,
                >(
                    this,
                    __tree_node::<*const CopyAssignable, *const CopyAssignable>::__get_value(
                        UniquePtrCopyAssignable::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*const CopyAssignable, *const CopyAssignable>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<*const CopyAssignable, *const CopyAssignable>,
                            __tree_node_base,
                        >(UniquePtrCopyAssignable::get(&raw const h)),
                    );
                    r = UniquePtrCopyAssignable::release(&raw mut h);
                    inserted = true;
                }
                PairCopyAssignableTreeIterator::with_u1(
                    __tree_iterator::<
                        *const CopyAssignable,
                        *mut __tree_node<*const CopyAssignable, *const CopyAssignable>,
                    >::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

impl TreeMoveAssignable {
    #[inline]
    pub unsafe fn __emplace_unique_move_assignable(
        this: *mut Self,
        __args: *const *const MoveAssignable,
    ) -> PairMoveAssignableTreeIterator {
        __try_key_extraction_move_assignable(
            move |__key: *const *const MoveAssignable,
                  __args2: *const *const MoveAssignable|
                  -> PairMoveAssignableTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *const MoveAssignable,
                    LessVoid,
                    *const MoveAssignable,
                    __lazy_synth_three_way_comparator_2<LessVoid, *const MoveAssignable>,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*const MoveAssignable, *const MoveAssignable>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrMoveAssignable,
                        h = Self::__construct_node::<
                            __tree_node<*const MoveAssignable, *const MoveAssignable>,
                            *const *const MoveAssignable,
                        >(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<*const MoveAssignable, *const MoveAssignable>,
                            __tree_node_base,
                        >(UniquePtrMoveAssignable::get(&raw const h)),
                    );
                    r = UniquePtrMoveAssignable::release(&raw mut h);
                    inserted = true;
                }
                PairMoveAssignableTreeIterator::with_u1(
                    __tree_iterator::<
                        *const MoveAssignable,
                        *mut __tree_node<*const MoveAssignable, *const MoveAssignable>,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const MoveAssignable| -> PairMoveAssignableTreeIterator {
                rt::scoped!(
                    UniquePtrMoveAssignable,
                    h = Self::__construct_node::<
                        __tree_node<*const MoveAssignable, *const MoveAssignable>,
                        *const *const MoveAssignable,
                    >(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *const MoveAssignable,
                    LessVoid,
                    *const MoveAssignable,
                    __lazy_synth_three_way_comparator_2<LessVoid, *const MoveAssignable>,
                >(
                    this,
                    __tree_node::<*const MoveAssignable, *const MoveAssignable>::__get_value(
                        UniquePtrMoveAssignable::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*const MoveAssignable, *const MoveAssignable>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<*const MoveAssignable, *const MoveAssignable>,
                            __tree_node_base,
                        >(UniquePtrMoveAssignable::get(&raw const h)),
                    );
                    r = UniquePtrMoveAssignable::release(&raw mut h);
                    inserted = true;
                }
                PairMoveAssignableTreeIterator::with_u1(
                    __tree_iterator::<
                        *const MoveAssignable,
                        *mut __tree_node<*const MoveAssignable, *const MoveAssignable>,
                    >::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

impl TreeNotAssignable {
    #[inline]
    pub unsafe fn __emplace_unique_not_assignable(
        this: *mut Self,
        __args: *const *const NotAssignable,
    ) -> PairNotAssignableTreeIterator {
        __try_key_extraction_not_assignable(
            move |__key: *const *const NotAssignable,
                  __args2: *const *const NotAssignable|
                  -> PairNotAssignableTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *const NotAssignable,
                    LessVoid,
                    *const NotAssignable,
                    __lazy_synth_three_way_comparator_2<LessVoid, *const NotAssignable>,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*const NotAssignable, *const NotAssignable>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrNotAssignable,
                        h = Self::__construct_node::<
                            __tree_node<*const NotAssignable, *const NotAssignable>,
                            *const *const NotAssignable,
                        >(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<*const NotAssignable, *const NotAssignable>,
                            __tree_node_base,
                        >(UniquePtrNotAssignable::get(&raw const h)),
                    );
                    r = UniquePtrNotAssignable::release(&raw mut h);
                    inserted = true;
                }
                PairNotAssignableTreeIterator::with_u1(__tree_iterator::<*const NotAssignable, *mut __tree_node<*const NotAssignable, *const NotAssignable>>::with_p(r), inserted)
            },
            move |__args2: *const NotAssignable| -> PairNotAssignableTreeIterator {
                rt::scoped!(
                    UniquePtrNotAssignable,
                    h = Self::__construct_node::<
                        __tree_node<*const NotAssignable, *const NotAssignable>,
                        *const *const NotAssignable,
                    >(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *const NotAssignable,
                    LessVoid,
                    *const NotAssignable,
                    __lazy_synth_three_way_comparator_2<LessVoid, *const NotAssignable>,
                >(
                    this,
                    __tree_node::<*const NotAssignable, *const NotAssignable>::__get_value(
                        UniquePtrNotAssignable::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*const NotAssignable, *const NotAssignable>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<*const NotAssignable, *const NotAssignable>,
                            __tree_node_base,
                        >(UniquePtrNotAssignable::get(&raw const h)),
                    );
                    r = UniquePtrNotAssignable::release(&raw mut h);
                    inserted = true;
                }
                PairNotAssignableTreeIterator::with_u1(__tree_iterator::<*const NotAssignable, *mut __tree_node<*const NotAssignable, *const NotAssignable>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl TreeBasePage {
    #[inline]
    pub unsafe fn __emplace_unique_base_page(
        this: *mut Self,
        __args: *const *mut BasePage,
    ) -> PairBasePageTreeIterator {
        __try_key_extraction_base_page(
            move |__key: *const *mut BasePage, __args2: *const *mut BasePage| -> PairBasePageTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *mut BasePage,
                    LessVoid,
                    *mut BasePage,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut BasePage>,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut BasePage, *mut BasePage>>(
                    *__child,
                );
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrBasePageTreeNode,
                        h = Self::__construct_node::<__tree_node<*mut BasePage, *mut BasePage>, *const *mut BasePage>(
                            this, *__args2
                        )
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<*mut BasePage, *mut BasePage>, __tree_node_base>(
                            UniquePtrBasePageTreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrBasePageTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairBasePageTreeIterator::with_u1(
                    __tree_iterator::<*mut BasePage, *mut __tree_node<*mut BasePage, *mut BasePage>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut BasePage| -> PairBasePageTreeIterator {
                rt::scoped!(
                    UniquePtrBasePageTreeNode,
                    h = Self::__construct_node::<__tree_node<*mut BasePage, *mut BasePage>, *const *mut BasePage>(
                        this, __args2
                    )
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *mut BasePage,
                    LessVoid,
                    *mut BasePage,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut BasePage>,
                >(
                    this,
                    __tree_node::<*mut BasePage, *mut BasePage>::__get_value(UniquePtrBasePageTreeNode::arrow(
                        &raw const h,
                    )),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut BasePage, *mut BasePage>>(
                    *__child,
                );
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<*mut BasePage, *mut BasePage>, __tree_node_base>(
                            UniquePtrBasePageTreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrBasePageTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairBasePageTreeIterator::with_u1(
                    __tree_iterator::<*mut BasePage, *mut __tree_node<*mut BasePage, *mut BasePage>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

impl TreeF64F64 {
    #[inline]
    pub unsafe fn __emplace_unique_f64(this: *mut Self, __args: *const f64) -> PairF64TreeIterator {
        __try_key_extraction_f64(
            move |__key: *const f64, __args2: *const f64| -> PairF64TreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<f64, f64>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrF64TreeNode,
                        h = Self::__construct_node::<__tree_node<f64, f64>, *const f64>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<f64, f64>, __tree_node_base>(
                            UniquePtrF64TreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrF64TreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairF64TreeIterator::with_u1(__tree_iterator::<f64, *mut __tree_node<f64, f64>>::with_p(r), inserted)
            },
            move |__args2: f64| -> PairF64TreeIterator {
                rt::scoped!(
                    UniquePtrF64TreeNode,
                    h = Self::__construct_node::<__tree_node<f64, f64>, *const f64>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(
                    this,
                    __tree_node::<f64, f64>::__get_value(UniquePtrF64TreeNode::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<f64, f64>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<f64, f64>, __tree_node_base>(
                            UniquePtrF64TreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrF64TreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairF64TreeIterator::with_u1(__tree_iterator::<f64, *mut __tree_node<f64, f64>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl TreeF32 {
    #[inline]
    pub unsafe fn __emplace_unique_f32(this: *mut Self, __args: *const f32) -> PairF32TreeIterator {
        __try_key_extraction_f32(
            move |__key: *const f32, __args2: *const f32| -> PairF32TreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<f32>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrF32,
                        h = Self::__construct_node::<__tree_node_2<f32>, *const f32>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<f32>, __tree_node_base>(UniquePtrF32::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrF32::release(&raw mut h);
                    inserted = true;
                }
                PairF32TreeIterator::with_u1(__tree_iterator::<f32, *mut __tree_node_2<f32>>::with_p(r), inserted)
            },
            move |__args2: f32| -> PairF32TreeIterator {
                rt::scoped!(UniquePtrF32, h = Self::__construct_node::<__tree_node_2<f32>, *const f32>(this, __args2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut(this, <__tree_node_2<f32>>::__get_value(UniquePtrF32::arrow(&raw const h)));
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<f32>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<f32>, __tree_node_base>(UniquePtrF32::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrF32::release(&raw mut h);
                    inserted = true;
                }
                PairF32TreeIterator::with_u1(__tree_iterator::<f32, *mut __tree_node_2<f32>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl TreeI32I32Allocator {
    #[inline]
    pub unsafe fn __emplace_unique_i32_move(this: *mut Self, __args: *mut i32) -> PairI32TreeIterator {
        __try_key_extraction_i32_move(
            move |__key: *const i32, __args2: *mut i32| -> PairI32TreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i32>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrI32TreeNodeAllocator,
                        h = Self::__construct_node::<__tree_node_2<i32>, i32>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(
                            UniquePtrI32TreeNodeAllocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrI32TreeNodeAllocator::release(&raw mut h);
                    inserted = true;
                }
                PairI32TreeIterator::with_u1(__tree_iterator::<i32, *mut __tree_node_2<i32>>::with_p(r), inserted)
            },
            move |__args2: i32| -> PairI32TreeIterator {
                rt::scoped!(
                    UniquePtrI32TreeNodeAllocator,
                    h = Self::__construct_node::<__tree_node_2<i32>, i32>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(
                    this,
                    <__tree_node_2<i32>>::__get_value(UniquePtrI32TreeNodeAllocator::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i32>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(
                            UniquePtrI32TreeNodeAllocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrI32TreeNodeAllocator::release(&raw mut h);
                    inserted = true;
                }
                PairI32TreeIterator::with_u1(__tree_iterator::<i32, *mut __tree_node_2<i32>>::with_p(r), inserted)
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_hint_unique_i32(
        this: *mut Self,
        __p: __tree_const_iterator<i32, *mut __tree_node_2<i32>>,
        __args: *mut i32,
    ) -> PairI32TreeIterator {
        __try_key_extraction_i32_move(
            move |__key: *const i32, __args2: *mut i32| -> PairI32TreeIterator {
                let mut dummy = std::ptr::null_mut::<__tree_node_base>();
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_tree_const_iterator(this, __p, &raw mut dummy, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i32>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrI32TreeNodeAllocator,
                        h = Self::__construct_node::<__tree_node_2<i32>, i32>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(
                            UniquePtrI32TreeNodeAllocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrI32TreeNodeAllocator::release(&raw mut h);
                    inserted = true;
                }
                PairI32TreeIterator::with_u1(__tree_iterator::<i32, *mut __tree_node_2<i32>>::with_p(r), inserted)
            },
            move |__args2: i32| -> PairI32TreeIterator {
                rt::scoped!(
                    UniquePtrI32TreeNodeAllocator,
                    h = Self::__construct_node::<__tree_node_2<i32>, i32>(this, __args2)
                );
                let mut dummy = std::ptr::null_mut::<__tree_node_base>();
                let pair { first: __parent, second: __child } = Self::__find_equal_tree_const_iterator(
                    this,
                    __p,
                    &raw mut dummy,
                    <__tree_node_2<i32>>::__get_value(UniquePtrI32TreeNodeAllocator::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i32>>(*__child);
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(
                            UniquePtrI32TreeNodeAllocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrI32TreeNodeAllocator::release(&raw mut h);
                }
                PairI32TreeIterator::with_u1(
                    __tree_iterator::<i32, *mut __tree_node_2<i32>>::with_p(r),
                    (*__child).is_null(),
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_i32_ptr(this: *mut Self, mut __first: *const i32, __last: *const i32) {
        if __first == __last {
            return;
        }
        if Self::__root::<__tree_node_2<i32>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(
                    UniquePtrI32TreeNodeAllocator::release(
                        &mut rt::scoped(Self::__construct_node::<__tree_node_2<i32>, *const i32>(this, *__first)).0,
                    ),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i32>>(__tree_max(
            __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(Self::__root::<__tree_node_2<i32>>(
                this,
            )),
        ));
        while __first != __last {
            __try_key_extraction_i32_closure(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const i32, __val: *const i32| {
                        if (*Self::value_comp_mut(this)).call(*<__tree_node_2<i32>>::__get_value(*max_node), *__key) {
                            // __key > __max_node
                            rt::scoped!(
                                UniquePtrI32TreeNodeAllocator,
                                nd = Self::__construct_node::<__tree_node_2<i32>, *const i32>(this, *__val)
                            );
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(
                                    UniquePtrI32TreeNodeAllocator::get(&raw const nd),
                                ),
                            );
                            *max_node = UniquePtrI32TreeNodeAllocator::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(
                                    UniquePtrI32TreeNodeAllocator,
                                    nd = Self::__construct_node::<__tree_node_2<i32>, *const i32>(this, *__val)
                                );
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(
                                        UniquePtrI32TreeNodeAllocator::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: i32| {
                        rt::scoped!(
                            UniquePtrI32TreeNodeAllocator,
                            nd = Self::__construct_node::<__tree_node_2<i32>, *const i32>(this, __val)
                        );
                        if (*Self::value_comp_mut(this)).call(
                            *<__tree_node_2<i32>>::__get_value(*max_node),
                            *<__tree_node_2<i32>>::__get_value(UniquePtrI32TreeNodeAllocator::arrow(&raw const nd)),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(
                                    UniquePtrI32TreeNodeAllocator::get(&raw const nd),
                                ),
                            );
                            *max_node = UniquePtrI32TreeNodeAllocator::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut(
                                this,
                                <__tree_node_2<i32>>::__get_value(UniquePtrI32TreeNodeAllocator::arrow(&raw const nd)),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(
                                        UniquePtrI32TreeNodeAllocator::release(&raw mut nd),
                                    ),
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

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_i32_less(
        this: *mut Self,
        __src: *mut __tree_node_2<i32>,
        __construct: impl Fn(i32) -> UniquePtrI32TreeNodeAllocator + Copy,
    ) -> *mut __tree_node_2<i32> {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node_2<i32>>();
        }
        rt::scoped!(UniquePtrI32TreeNodeAllocator, new_node = __construct(*<__tree_node_2<i32>>::__get_value(__src)));
        rt::scoped!(
            unique_ptr_2<__tree_node_2<i32>, TreeDeleterI32I32Allocator>,
            left = <unique_ptr_2<__tree_node_2<i32>, TreeDeleterI32I32Allocator>>::with_p_move(
                Self::__construct_from_tree_i32_less(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i32>>(
                        (*(__src as *mut __tree_end_node)).__left
                    ),
                    __construct
                ),
                TreeDeleterI32I32Allocator::new(&raw mut (*this).__begin_node as *mut allocator<__tree_node_2<i32>>)
            )
        );
        let right = Self::__construct_from_tree_i32_less(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i32>>((*__src).__right),
            __construct,
        );
        let new_node_ptr = UniquePtrI32TreeNodeAllocator::release(&raw mut new_node);
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(<unique_ptr_2<
                __tree_node_2<i32>,
                TreeDeleterI32I32Allocator,
            >>::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent =
                __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree_i32(
        this: *mut Self,
        __src: *mut __tree_node_2<i32>,
    ) -> *mut __tree_node_2<i32> {
        Self::__construct_from_tree_i32_less(this, __src, move |__val: i32| {
            Self::__construct_node::<__tree_node_2<i32>, *const i32>(this, __val)
        })
    }

    pub unsafe fn __find_equal_tree_const_iterator(
        this: *mut Self,
        __hint: __tree_const_iterator<i32, *mut __tree_node_2<i32>>,
        __dummy: *mut *mut __tree_node_base,
        __v: *const i32,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if eq_tree_const_iterator::<i32, __tree_node_2<i32>>(
            __hint,
            __tree_const_iterator::<i32, *mut __tree_node_2<i32>>::from___tree_iterator(Self::end_mut::<
                __tree_node_2<i32>,
            >(this)),
        ) || (*Self::value_comp_mut(this))
            .call(*__v, *__tree_const_iterator::<i32, *mut __tree_node_2<i32>>::deref::<i32>(&raw const __hint))
        {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if eq_tree_const_iterator::<i32, __tree_node_2<i32>>(
                prior,
                __tree_const_iterator::<i32, *mut __tree_node_2<i32>>::from___tree_iterator(Self::begin_mut::<
                    __tree_node_2<i32>,
                >(this)),
            ) || {
                let object = Self::value_comp_mut(this) as *const less<i32>;
                let p = __tree_const_iterator::<i32, *mut __tree_node_2<i32>>::deref::<i32>(__tree_const_iterator::<
                    i32,
                    *mut __tree_node_2<i32>,
                >::dec(
                    &raw mut prior
                ));
                (*object).call(*p, *__v)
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
            return Self::__find_equal_mut(this, __v);
        }
        if (*Self::value_comp_mut(this))
            .call(*__tree_const_iterator::<i32, *mut __tree_node_2<i32>>::deref::<i32>(&raw const __hint), *__v)
        {
            // check after
            // *__hint < __v
            let next = iterator::next::<__tree_const_iterator<i32, *mut __tree_node_2<i32>>>(__hint, 1);
            if eq_tree_const_iterator::<i32, __tree_node_2<i32>>(
                next,
                __tree_const_iterator::<i32, *mut __tree_node_2<i32>>::from___tree_iterator(Self::end_mut::<
                    __tree_node_2<i32>,
                >(this)),
            ) || (*Self::value_comp_mut(this))
                .call(*__v, *__tree_const_iterator::<i32, *mut __tree_node_2<i32>>::deref::<i32>(&raw const next))
            {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator::<i32, *mut __tree_node_2<i32>>::__get_np(&raw const __hint))
                    .__right
                    .is_null()
                {
                    return pair::with_u1(
                        __hint.__ptr,
                        &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, __tree_node_2<i32>>(__hint.__ptr))
                            .__right,
                    );
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

impl TreeI64 {
    #[inline]
    pub unsafe fn __emplace_unique_i64(this: *mut Self, __args: *const i64) -> PairI64TreeIterator {
        __try_key_extraction_i64(
            move |__key: *const i64, __args2: *const i64| -> PairI64TreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<i64, i64>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrI64,
                        h = Self::__construct_node::<__tree_node<i64, i64>, *const i64>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<i64, i64>, __tree_node_base>(UniquePtrI64::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrI64::release(&raw mut h);
                    inserted = true;
                }
                PairI64TreeIterator::with_u1(__tree_iterator::<i64, *mut __tree_node<i64, i64>>::with_p(r), inserted)
            },
            move |__args2: i64| -> PairI64TreeIterator {
                rt::scoped!(
                    UniquePtrI64,
                    h = Self::__construct_node::<__tree_node<i64, i64>, *const i64>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(
                    this,
                    __tree_node::<i64, i64>::__get_value(UniquePtrI64::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<i64, i64>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<i64, i64>, __tree_node_base>(UniquePtrI64::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrI64::release(&raw mut h);
                    inserted = true;
                }
                PairI64TreeIterator::with_u1(__tree_iterator::<i64, *mut __tree_node<i64, i64>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl TreeIsize {
    #[inline]
    pub unsafe fn __emplace_unique_isize(this: *mut Self, __args: *const isize) -> PairIsizeTreeIterator {
        __try_key_extraction_isize(
            move |__key: *const isize, __args2: *const isize| -> PairIsizeTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<isize, isize>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrIsizeTreeNode,
                        h = Self::__construct_node::<__tree_node<isize, isize>, *const isize>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<isize, isize>, __tree_node_base>(
                            UniquePtrIsizeTreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrIsizeTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairIsizeTreeIterator::with_u1(
                    __tree_iterator::<isize, *mut __tree_node<isize, isize>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: isize| -> PairIsizeTreeIterator {
                rt::scoped!(
                    UniquePtrIsizeTreeNode,
                    h = Self::__construct_node::<__tree_node<isize, isize>, *const isize>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(
                    this,
                    __tree_node::<isize, isize>::__get_value(UniquePtrIsizeTreeNode::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<isize, isize>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<isize, isize>, __tree_node_base>(
                            UniquePtrIsizeTreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrIsizeTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairIsizeTreeIterator::with_u1(
                    __tree_iterator::<isize, *mut __tree_node<isize, isize>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_isize_move(this: *mut Self, __args: *mut isize) -> PairIsizeTreeIterator {
        __try_key_extraction_isize_move(
            move |__key: *const isize, __args2: *mut isize| -> PairIsizeTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<isize, isize>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrIsizeTreeNode,
                        h = Self::__construct_node::<__tree_node<isize, isize>, isize>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<isize, isize>, __tree_node_base>(
                            UniquePtrIsizeTreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrIsizeTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairIsizeTreeIterator::with_u1(
                    __tree_iterator::<isize, *mut __tree_node<isize, isize>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: isize| -> PairIsizeTreeIterator {
                rt::scoped!(
                    UniquePtrIsizeTreeNode,
                    h = Self::__construct_node::<__tree_node<isize, isize>, isize>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(
                    this,
                    __tree_node::<isize, isize>::__get_value(UniquePtrIsizeTreeNode::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<isize, isize>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<isize, isize>, __tree_node_base>(
                            UniquePtrIsizeTreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrIsizeTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairIsizeTreeIterator::with_u1(
                    __tree_iterator::<isize, *mut __tree_node<isize, isize>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

impl __tree<RuneRange, RuneRangeLess, allocator<RuneRange>> {
    #[inline]
    pub unsafe fn __emplace_unique_rune_range(this: *mut Self, __args: *const RuneRange) -> PairRuneRangeTreeIterator {
        __try_key_extraction_rune_range(
            move |__key: *const RuneRange, __args2: *const RuneRange| -> PairRuneRangeTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<RuneRange>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrRuneRange,
                        h = Self::__construct_node::<__tree_node_2<RuneRange>, *const RuneRange>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<RuneRange>, __tree_node_base>(
                            UniquePtrRuneRange::get(&raw const h),
                        ),
                    );
                    r = UniquePtrRuneRange::release(&raw mut h);
                    inserted = true;
                }
                PairRuneRangeTreeIterator::with_u1(
                    __tree_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: RuneRange| -> PairRuneRangeTreeIterator {
                rt::scoped!(
                    UniquePtrRuneRange,
                    h = Self::__construct_node::<__tree_node_2<RuneRange>, *const RuneRange>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(
                    this,
                    <__tree_node_2<RuneRange>>::__get_value(UniquePtrRuneRange::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<RuneRange>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<RuneRange>, __tree_node_base>(
                            UniquePtrRuneRange::get(&raw const h),
                        ),
                    );
                    r = UniquePtrRuneRange::release(&raw mut h);
                    inserted = true;
                }
                PairRuneRangeTreeIterator::with_u1(
                    __tree_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_rune_range_move(
        this: *mut Self,
        __args: *mut RuneRange,
    ) -> PairRuneRangeTreeIterator {
        __try_key_extraction_rune_range_move(
            move |__key: *const RuneRange, __args2: *mut RuneRange| -> PairRuneRangeTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<RuneRange>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrRuneRange,
                        h = Self::__construct_node::<__tree_node_2<RuneRange>, RuneRange>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<RuneRange>, __tree_node_base>(
                            UniquePtrRuneRange::get(&raw const h),
                        ),
                    );
                    r = UniquePtrRuneRange::release(&raw mut h);
                    inserted = true;
                }
                PairRuneRangeTreeIterator::with_u1(
                    __tree_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: RuneRange| -> PairRuneRangeTreeIterator {
                rt::scoped!(
                    UniquePtrRuneRange,
                    h = Self::__construct_node::<__tree_node_2<RuneRange>, RuneRange>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(
                    this,
                    <__tree_node_2<RuneRange>>::__get_value(UniquePtrRuneRange::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<RuneRange>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<RuneRange>, __tree_node_base>(
                            UniquePtrRuneRange::get(&raw const h),
                        ),
                    );
                    r = UniquePtrRuneRange::release(&raw mut h);
                    inserted = true;
                }
                PairRuneRangeTreeIterator::with_u1(
                    __tree_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }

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
            let comp_res = __lazy_synth_three_way_comparator_2::<RuneRangeLess, RuneRange>::call(
                &raw const comp,
                __v,
                <__tree_node_2<RuneRange>>::__get_value(nd),
            );
            if __lazy_compare_result::<RuneRangeLess, RuneRange>::__less(&raw const comp_res) {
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
            } else if __lazy_compare_result::<RuneRangeLess, RuneRange>::__greater(&raw const comp_res) {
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

impl TreeI16 {
    #[inline]
    pub unsafe fn __emplace_unique_i16(this: *mut Self, __args: *const i16) -> PairI16TreeIterator {
        __try_key_extraction_i16(
            move |__key: *const i16, __args2: *const i16| -> PairI16TreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i16>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(UniquePtrI16, h = Self::__construct_node_2(this, *__args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<i16>, __tree_node_base>(UniquePtrI16::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrI16::release(&raw mut h);
                    inserted = true;
                }
                PairI16TreeIterator::with_u1(__tree_iterator::<i16, *mut __tree_node_2<i16>>::with_p(r), inserted)
            },
            move |__args2: i16| -> PairI16TreeIterator {
                rt::scoped!(UniquePtrI16, h = Self::__construct_node_2(this, __args2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut(this, <__tree_node_2<i16>>::__get_value(UniquePtrI16::arrow(&raw const h)));
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i16>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<i16>, __tree_node_base>(UniquePtrI16::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrI16::release(&raw mut h);
                    inserted = true;
                }
                PairI16TreeIterator::with_u1(__tree_iterator::<i16, *mut __tree_node_2<i16>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl TreeI8 {
    #[inline]
    pub unsafe fn __emplace_unique_i8(this: *mut Self, __args: *const i8) -> PairI8TreeIterator {
        __try_key_extraction_i8(
            move |__key: *const i8, __args2: *const i8| -> PairI8TreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i8>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(UniquePtrI8TreeNode, h = Self::__construct_node_2(this, *__args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<i8>, __tree_node_base>(UniquePtrI8TreeNode::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrI8TreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairI8TreeIterator::with_u1(__tree_iterator::<i8, *mut __tree_node_2<i8>>::with_p(r), inserted)
            },
            move |__args2: i8| -> PairI8TreeIterator {
                rt::scoped!(UniquePtrI8TreeNode, h = Self::__construct_node_2(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(
                    this,
                    <__tree_node_2<i8>>::__get_value(UniquePtrI8TreeNode::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i8>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<i8>, __tree_node_base>(UniquePtrI8TreeNode::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrI8TreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairI8TreeIterator::with_u1(__tree_iterator::<i8, *mut __tree_node_2<i8>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl TreeI32I32Allocator_2 {
    #[inline]
    pub unsafe fn __emplace_unique_i32_i32(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const i32,
    ) -> PairI32ValueTypeI32 {
        __try_key_extraction_closure_i32_2::<i32>(
            move |__key: *const i32, __args2: *const i32, __args2_2: *const i32| -> PairI32ValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<i32, LazySynthThreeWayComparatorI32I32Void>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_2::<i32, i32, unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, TreeNodeI32I32ValueType, *const i32, *const i32>(this, *__args2, *__args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            move |__args2: i32, __args2_2: i32| -> PairI32ValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_2::<i32, i32, unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, TreeNodeI32I32ValueType, *const i32, *const i32>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<pair<i32, i32>, LazySynthThreeWayComparatorI32I32Pair>(
                        this,
                        TreeNodeI32I32ValueType::__get_value(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_tuple_i32_tuple(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: tuple_0,
    ) -> PairI32ValueTypeI32 {
        __try_key_extraction_piecewise_construct_t_i32_tuple_tuple(
            move |__key: *const i32,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const i32>,
                  __args2_3: tuple_0|
                  -> PairI32ValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<i32, LazySynthThreeWayComparatorI32I32Void>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const i32>, TreeNodeI32I32ValueType>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<*const i32>,
                  __args2_3: tuple_0|
                  -> PairI32ValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const i32>, TreeNodeI32I32ValueType>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<pair<i32, i32>, LazySynthThreeWayComparatorI32I32Pair>(
                        this,
                        TreeNodeI32I32ValueType::__get_value(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_tuple_i32_i32(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: *mut tuple_1_2<*mut i32>,
    ) -> PairI32ValueTypeI32 {
        __try_key_extraction_piecewise_construct_t_i32_tuple_i32(
            move |__key: *const i32,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const i32>,
                  __args2_3: *mut tuple_1_2<*mut i32>|
                  -> PairI32ValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<i32, LazySynthThreeWayComparatorI32I32Void>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_tuple_tuple::<tuple_1<*const i32>, tuple_1_2<*mut i32>, *const i32, *mut i32>(this, __args2, *__args2_2, *__args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<*const i32>,
                  __args2_3: tuple_1_2<*mut i32>|
                  -> PairI32ValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_tuple_tuple::<tuple_1<*const i32>, tuple_1_2<*mut i32>, *const i32, *mut i32>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<pair<i32, i32>, LazySynthThreeWayComparatorI32I32Pair>(
                        this,
                        TreeNodeI32I32ValueType::__get_value(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_move_i32_i32(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut i32>,
        __args_3: *mut tuple_1<*const i32>,
    ) -> PairI32ValueTypeI32 {
        __try_key_extraction_piecewise_construct_t_i32_move_i32(
            move |__key: *const i32,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut i32>,
                  __args2_3: *mut tuple_1<*const i32>|
                  -> PairI32ValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<i32, LazySynthThreeWayComparatorI32I32Void>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_tuple_tuple::<tuple_1_2<*mut i32>, tuple_1<*const i32>, *mut i32, *const i32>(this, __args2, *__args2_2, *__args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1_2<*mut i32>,
                  __args2_3: tuple_1<*const i32>|
                  -> PairI32ValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_tuple_tuple::<tuple_1_2<*mut i32>, tuple_1<*const i32>, *mut i32, *const i32>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<pair<i32, i32>, LazySynthThreeWayComparatorI32I32Pair>(
                        this,
                        TreeNodeI32I32ValueType::__get_value(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_i32_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut i32,
    ) -> PairI32ValueTypeI32 {
        __try_key_extraction_closure_i32::<i32>(
            move |__key: *const i32, __args2: *mut i32, __args2_2: *mut i32| -> PairI32ValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<i32, LazySynthThreeWayComparatorI32I32Void>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_2::<i32, i32, unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, TreeNodeI32I32ValueType, *mut i32, i32>(this, *__args2, *__args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            move |__args2: i32, __args2_2: i32| -> PairI32ValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_2::<i32, i32, unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, TreeNodeI32I32ValueType, *mut i32, i32>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<pair<i32, i32>, LazySynthThreeWayComparatorI32I32Pair>(
                        this,
                        TreeNodeI32I32ValueType::__get_value(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_value_type(this: *mut Self, __args: *mut pair<i32, i32>) -> PairI32ValueTypeI32 {
        __try_key_extraction_i32_pair::<pair<i32, i32>>(
            move |__key: *const i32, __args2: *mut pair<i32, i32>| -> PairI32ValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<i32, LazySynthThreeWayComparatorI32I32Void>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node::<TreeNodeI32I32ValueType, pair<i32, i32>>(this, *__args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            move |__args2: pair<i32, i32>| -> PairI32ValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node::<TreeNodeI32I32ValueType, pair<i32, i32>>(this, __args2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<pair<i32, i32>, LazySynthThreeWayComparatorI32I32Pair>(
                        this,
                        TreeNodeI32I32ValueType::__get_value(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_i32_pair(
        this: *mut Self,
        mut __first: *const pair<i32, i32>,
        __last: *const pair<i32, i32>,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<TreeNodeI32I32ValueType>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                    TreeNodeI32I32ValueType,
                    __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                >>::release(
                    &mut rt::scoped(Self::__construct_node::<TreeNodeI32I32ValueType, *const pair<i32, i32>>(
                        this, *__first,
                    ))
                    .0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(__tree_max(
            __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(Self::__root::<
                TreeNodeI32I32ValueType,
            >(this)),
        ));
        while __first != __last {
            utility::__try_key_extraction_i32_pair(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const i32, __val: *const pair<i32, i32>| {
                        if (*Self::value_comp_mut(this))
                            .call_y(*TreeNodeI32I32ValueType::__get_value(*max_node), *__key)
                        {
                            // __key > __max_node
                            rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, nd = Self::__construct_node::<TreeNodeI32I32ValueType, *const pair<i32, i32>>(this, *__val));
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(
                                    <unique_ptr_2<
                                        TreeNodeI32I32ValueType,
                                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                                    >>::get(&raw const nd),
                                ),
                            );
                            *max_node = <unique_ptr_2<
                                TreeNodeI32I32ValueType,
                                __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                            >>::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } =
                                Self::__find_equal_mut_4::<i32, LazySynthThreeWayComparatorI32I32Void>(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, nd = Self::__construct_node::<TreeNodeI32I32ValueType, *const pair<i32, i32>>(this, *__val));
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(
                                        <unique_ptr_2<
                                            TreeNodeI32I32ValueType,
                                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                                        >>::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: pair<i32, i32>| {
                        rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, nd = Self::__construct_node::<TreeNodeI32I32ValueType, *const pair<i32, i32>>(this, __val));
                        if (*Self::value_comp_mut(this)).call(
                            *TreeNodeI32I32ValueType::__get_value(*max_node),
                            *TreeNodeI32I32ValueType::__get_value(<unique_ptr_2<
                                TreeNodeI32I32ValueType,
                                __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                            >>::arrow(&raw const nd)),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(
                                    <unique_ptr_2<
                                        TreeNodeI32I32ValueType,
                                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                                    >>::get(&raw const nd),
                                ),
                            );
                            *max_node = <unique_ptr_2<
                                TreeNodeI32I32ValueType,
                                __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                            >>::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } =
                                Self::__find_equal_mut_4::<pair<i32, i32>, LazySynthThreeWayComparatorI32I32Pair>(
                                    this,
                                    TreeNodeI32I32ValueType::__get_value(<unique_ptr_2<
                                        TreeNodeI32I32ValueType,
                                        __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                                    >>::arrow(
                                        &raw const nd
                                    )),
                                );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(
                                        <unique_ptr_2<
                                            TreeNodeI32I32ValueType,
                                            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
                                        >>::release(&raw mut nd),
                                    ),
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
            return std::ptr::null_mut::<TreeNodeI32I32ValueType>();
        }
        rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, new_node = __construct(*TreeNodeI32I32ValueType::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, TreeDeleterI32I32Allocator_2>, left = <unique_ptr_2<TreeNodeI32I32ValueType, TreeDeleterI32I32Allocator_2>>::with_p_move(Self::__construct_from_tree_i32_map_value_compare(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterI32I32Allocator_2::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeI32I32ValueType>)));
        let right = Self::__construct_from_tree_i32_map_value_compare(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>((*__src).__right),
            __construct,
        );
        let new_node_ptr = <unique_ptr_2<
            TreeNodeI32I32ValueType,
            __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>,
        >>::release(&raw mut new_node);
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<
            TreeNodeI32I32ValueType,
            __tree_node_base,
        >(<unique_ptr_2<
            TreeNodeI32I32ValueType,
            TreeDeleterI32I32Allocator_2,
        >>::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent =
                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree_i32(
        this: *mut Self,
        __src: *mut TreeNodeI32I32ValueType,
    ) -> *mut TreeNodeI32I32ValueType {
        Self::__construct_from_tree_i32_map_value_compare(this, __src, move |__val: pair<i32, i32>| {
            Self::__construct_node::<TreeNodeI32I32ValueType, *const pair<i32, i32>>(this, __val)
        })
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
            Self::destroy_with_nd::<TreeNodeI32I32ValueType, ()>(this, __dest);
            return std::ptr::null_mut::<TreeNodeI32I32ValueType>();
        }
        __assign(TreeNodeI32I32ValueType::__get_value(__dest), TreeNodeI32I32ValueType::__get_value(__src));
        (*__dest).__is_black = (*__src).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeI32I32ValueType =
                __construct_subtree(__static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(new_left);
            (*new_left).__parent = __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).__right.is_null() {
            (*__dest).__right =
                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>((*__dest).__right),
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>((*__src).__right),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*__src).__right.is_null() {
            let new_right: *mut TreeNodeI32I32ValueType = __construct_subtree(__static_fancy_pointer_cast::<
                __tree_node_base,
                TreeNodeI32I32ValueType,
            >((*__src).__right));
            (*__dest).__right = __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(new_right);
            (*new_right).__parent = __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_end_node>(__dest);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut TreeNodeI32I32ValueType,
        __src: *mut TreeNodeI32I32ValueType,
    ) -> *mut TreeNodeI32I32ValueType {
        Self::__assign_from_tree(
            this,
            __dest,
            __src,
            |__lhs: *mut pair<i32, i32>, __rhs: *const pair<i32, i32>| {
                Self::__assign_value(__lhs, __rhs);
            },
            move |__nd: *mut TreeNodeI32I32ValueType| Self::__copy_construct_tree_i32(this, __nd),
        )
    }

    pub unsafe fn __erase_unique_i32_value_type(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::find_mut_7(this, __k);
        if eq::<__value_type<i32, i32>, TreeNodeI32I32ValueType>(i, Self::end_mut::<TreeNodeI32I32ValueType>(this)) {
            return 0;
        }
        Self::erase::<TreeNodeI32I32ValueType, allocator<TreeNodeI32I32ValueType>>(
            this,
            __tree_const_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::from___tree_iterator(i),
        );
        1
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
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>((*rt_).__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeI32I32ZoneAllocator {
    #[inline]
    pub unsafe fn __emplace_unique_i32_i32(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const i32,
    ) -> PairI32ValueTypeI32 {
        __try_key_extraction_closure_i32_2::<*const i32>(
            move |__key: *const i32, __args2: *const i32, __args2_2: *const i32| -> PairI32ValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<i32, LazySynthThreeWayComparatorI32I32Void>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_2(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const i32, __args2_2: *const i32| -> PairI32ValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node_2(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<i32, i32>, LazySynthThreeWayComparatorI32I32Pair>(
                        this,
                        TreeNodeI32I32ValueType::__get_value(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }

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
            return std::ptr::null_mut::<TreeNodeI32I32ValueType>();
        }
        rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>>, new_node = __construct(TreeNodeI32I32ValueType::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, TreeDeleterI32I32ZoneAllocator>, left = <unique_ptr_2<TreeNodeI32I32ValueType, TreeDeleterI32I32ZoneAllocator>>::with_p_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterI32I32ZoneAllocator::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>((*__src).__right),
            __construct,
        );
        let new_node_ptr = <unique_ptr_2<
            TreeNodeI32I32ValueType,
            __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
        >>::release(&raw mut new_node);
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<
            TreeNodeI32I32ValueType,
            __tree_node_base,
        >(<unique_ptr_2<
            TreeNodeI32I32ValueType,
            TreeDeleterI32I32ZoneAllocator,
        >>::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent =
                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree(
        this: *mut Self,
        __src: *mut TreeNodeI32I32ValueType,
    ) -> *mut TreeNodeI32I32ValueType {
        Self::__construct_from_tree(this, __src, move |__val: *const pair<i32, i32>| {
            Self::__construct_node_4::<pair<i32, i32>, TreeNodeI32I32ValueType>(this, __val)
        })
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
            return std::ptr::null_mut::<TreeNodeI32I32ValueType>();
        }
        __assign(TreeNodeI32I32ValueType::__get_value(__dest), TreeNodeI32I32ValueType::__get_value(__src));
        (*__dest).__is_black = (*__src).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeI32I32ValueType =
                __construct_subtree(__static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(new_left);
            (*new_left).__parent = __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).__right.is_null() {
            (*__dest).__right =
                __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>((*__dest).__right),
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>((*__src).__right),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*__src).__right.is_null() {
            let new_right: *mut TreeNodeI32I32ValueType = __construct_subtree(__static_fancy_pointer_cast::<
                __tree_node_base,
                TreeNodeI32I32ValueType,
            >((*__src).__right));
            (*__dest).__right = __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(new_right);
            (*new_right).__parent = __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_end_node>(__dest);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut TreeNodeI32I32ValueType,
        __src: *mut TreeNodeI32I32ValueType,
    ) -> *mut TreeNodeI32I32ValueType {
        Self::__assign_from_tree(
            this,
            __dest,
            __src,
            |__lhs: *mut pair<i32, i32>, __rhs: *const pair<i32, i32>| {
                Self::__assign_value(__lhs, __rhs);
            },
            move |__nd: *mut TreeNodeI32I32ValueType| Self::__copy_construct_tree(this, __nd),
        )
    }
}

impl TreeStringBasicStringI32 {
    #[inline]
    pub unsafe fn __emplace_unique_i32_tuple_string(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: *mut tuple_0,
    ) -> PairI32ValueTypeString {
        __try_key_extraction_piecewise_construct_t_i32_tuple_tuple_5(
            move |__key: *const i32,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const i32>,
                  __args2_3: *mut tuple_0|
                  -> PairI32ValueTypeString {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<i32>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringBasicStringI32>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeStringBasicStringI32, __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1<*const i32>, unique_ptr_2<TreeNodeStringBasicStringI32, __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>>, *const i32>(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeStringBasicStringI32, __tree_node_base>(<unique_ptr_2<
                            TreeNodeStringBasicStringI32,
                            __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeStringBasicStringI32,
                        __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeString::with_u1(
                    __tree_iterator::<__value_type<i32, string>, *mut TreeNodeStringBasicStringI32>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const i32>,
                  __args2_3: *mut tuple_0|
                  -> PairI32ValueTypeString {
                rt::scoped!(unique_ptr_2<TreeNodeStringBasicStringI32, __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1<*const i32>, unique_ptr_2<TreeNodeStringBasicStringI32, __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>>, *const i32>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<i32, string>,
                    LazySynthThreeWayComparatorStringBasicStringI32Pair,
                    (),
                >(
                    this,
                    TreeNodeStringBasicStringI32::__get_value(<unique_ptr_2<
                        TreeNodeStringBasicStringI32,
                        __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringBasicStringI32>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeStringBasicStringI32, __tree_node_base>(<unique_ptr_2<
                            TreeNodeStringBasicStringI32,
                            __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeStringBasicStringI32,
                        __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeString::with_u1(
                    __tree_iterator::<__value_type<i32, string>, *mut TreeNodeStringBasicStringI32>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_move_string(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut i32>,
        __args_3: *mut tuple_0,
    ) -> PairI32ValueTypeString {
        __try_key_extraction_piecewise_construct_t_i32_move_tuple(
            move |__key: *const i32,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut i32>,
                  __args2_3: *mut tuple_0|
                  -> PairI32ValueTypeString {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<i32>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringBasicStringI32>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeStringBasicStringI32, __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut i32>, unique_ptr_2<TreeNodeStringBasicStringI32, __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>>, *mut i32>(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeStringBasicStringI32, __tree_node_base>(<unique_ptr_2<
                            TreeNodeStringBasicStringI32,
                            __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeStringBasicStringI32,
                        __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeString::with_u1(
                    __tree_iterator::<__value_type<i32, string>, *mut TreeNodeStringBasicStringI32>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut i32>,
                  __args2_3: *mut tuple_0|
                  -> PairI32ValueTypeString {
                rt::scoped!(unique_ptr_2<TreeNodeStringBasicStringI32, __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut i32>, unique_ptr_2<TreeNodeStringBasicStringI32, __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>>, *mut i32>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<i32, string>,
                    LazySynthThreeWayComparatorStringBasicStringI32Pair,
                    (),
                >(
                    this,
                    TreeNodeStringBasicStringI32::__get_value(<unique_ptr_2<
                        TreeNodeStringBasicStringI32,
                        __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringBasicStringI32>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeStringBasicStringI32, __tree_node_base>(<unique_ptr_2<
                            TreeNodeStringBasicStringI32,
                            __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeStringBasicStringI32,
                        __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeString::with_u1(
                    __tree_iterator::<__value_type<i32, string>, *mut TreeNodeStringBasicStringI32>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeU32I32ZoneAllocator {
    #[inline]
    pub unsafe fn __emplace_unique(this: *mut Self, __args: *const i32, __args_2: *const u32) -> PairI32ValueTypeU32 {
        __try_key_extraction_i32_u32(
            move |__key: *const i32, __args2: *const i32, __args2_2: *const u32| -> PairI32ValueTypeU32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<i32, LazySynthThreeWayComparatorU32I32>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32I32>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>>, h = Self::__construct_node_2(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_node_base>(<unique_ptr_2<
                            TreeNodeU32I32,
                            __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeU32::with_u1(
                    __tree_iterator::<__value_type<i32, u32>, *mut TreeNodeU32I32>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const i32, __args2_2: *const u32| -> PairI32ValueTypeU32 {
                rt::scoped!(unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>>, h = Self::__construct_node_2(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<i32, u32>, LazySynthThreeWayComparatorU32I32Pair>(
                        this,
                        TreeNodeU32I32::__get_value(<unique_ptr_2<
                            TreeNodeU32I32,
                            __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>,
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
                            __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>>>::release(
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
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_u32_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut u32,
    ) -> PairI32ValueTypeU32 {
        __try_key_extraction_i32_ref(
            move |__key: *const i32, __args2: *mut i32, __args2_2: *mut u32| -> PairI32ValueTypeU32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<i32, LazySynthThreeWayComparatorU32I32>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32I32>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>>, h = Self::__construct_node::<i32, u32, *mut i32, *mut u32>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_node_base>(<unique_ptr_2<
                            TreeNodeU32I32,
                            __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeU32::with_u1(
                    __tree_iterator::<__value_type<i32, u32>, *mut TreeNodeU32I32>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut i32, __args2_2: *mut u32| -> PairI32ValueTypeU32 {
                rt::scoped!(unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>>, h = Self::__construct_node::<i32, u32, *mut i32, *mut u32>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<i32, u32>, LazySynthThreeWayComparatorU32I32Pair>(
                        this,
                        TreeNodeU32I32::__get_value(<unique_ptr_2<
                            TreeNodeU32I32,
                            __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>,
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
                            __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>>>::release(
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
        )
    }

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
            return std::ptr::null_mut::<TreeNodeU32I32>();
        }
        rt::scoped!(unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>>, new_node = __construct(TreeNodeU32I32::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeU32I32, TreeDeleterU32I32ZoneAllocator>, left = <unique_ptr_2<TreeNodeU32I32, TreeDeleterU32I32ZoneAllocator>>::with_p_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32I32>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterU32I32ZoneAllocator::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32I32>((*__src).__right),
            __construct,
        );
        let new_node_ptr =
            <unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<ZoneAllocator<TreeNodeU32I32>>>>::release(
                &raw mut new_node,
            );
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_node_base>(<unique_ptr_2<
                TreeNodeU32I32,
                TreeDeleterU32I32ZoneAllocator,
            >>::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent =
                __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeU32I32) -> *mut TreeNodeU32I32 {
        Self::__construct_from_tree(this, __src, move |__val: *const pair<i32, u32>| {
            Self::__construct_node_4::<pair<i32, u32>, TreeNodeU32I32>(this, __val)
        })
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
            return std::ptr::null_mut::<TreeNodeU32I32>();
        }
        __assign(TreeNodeU32I32::__get_value(__dest), TreeNodeU32I32::__get_value(__src));
        (*__dest).__is_black = (*__src).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32I32>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32I32>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeU32I32 =
                __construct_subtree(__static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32I32>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_node_base>(new_left);
            (*new_left).__parent = __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).__right.is_null() {
            (*__dest).__right =
                __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32I32>((*__dest).__right),
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32I32>((*__src).__right),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*__src).__right.is_null() {
            let new_right: *mut TreeNodeU32I32 =
                __construct_subtree(__static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32I32>((*__src).__right));
            (*__dest).__right = __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_node_base>(new_right);
            (*new_right).__parent = __static_fancy_pointer_cast::<TreeNodeU32I32, __tree_end_node>(__dest);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut TreeNodeU32I32,
        __src: *mut TreeNodeU32I32,
    ) -> *mut TreeNodeU32I32 {
        Self::__assign_from_tree(
            this,
            __dest,
            __src,
            |__lhs: *mut pair<i32, u32>, __rhs: *const pair<i32, u32>| {
                Self::__assign_value(__lhs, __rhs);
            },
            move |__nd: *mut TreeNodeU32I32| Self::__copy_construct_tree(this, __nd),
        )
    }
}

impl TreeI32MoveOnlyType {
    #[inline]
    pub unsafe fn __emplace_unique_i32_tuple_i32_move_only_type(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: tuple_0,
    ) -> pair<TreeIteratorI32MoveOnlyType, bool> {
        __try_key_extraction_piecewise_construct_t_i32_tuple_tuple_3(
            move |__key: *const i32,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const i32>,
                  __args2_3: tuple_0|
                  -> pair<TreeIteratorI32MoveOnlyType, bool> {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_i32(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32MoveOnlyType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32MoveOnlyType, __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const i32>, TreeNodeI32MoveOnlyType>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32MoveOnlyType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32MoveOnlyType,
                            __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32MoveOnlyType,
                        __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorI32MoveOnlyType, bool>::with_u1(TreeIteratorI32MoveOnlyType::with_p(r), inserted)
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<*const i32>,
                  __args2_3: tuple_0|
                  -> pair<TreeIteratorI32MoveOnlyType, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeI32MoveOnlyType, __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const i32>, TreeNodeI32MoveOnlyType>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_i32_pair(
                    this,
                    TreeNodeI32MoveOnlyType::__get_value(<unique_ptr_2<
                        TreeNodeI32MoveOnlyType,
                        __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32MoveOnlyType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32MoveOnlyType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32MoveOnlyType,
                            __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32MoveOnlyType,
                        __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorI32MoveOnlyType, bool>::with_u1(TreeIteratorI32MoveOnlyType::with_p(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_value_type(
        this: *mut Self,
        __args: *mut pair<i32, MoveOnlyType<i32>>,
    ) -> pair<TreeIteratorI32MoveOnlyType, bool> {
        __try_key_extraction_i32_pair_move(
            move |__key: *const i32,
                  __args2: *mut pair<i32, MoveOnlyType<i32>>|
                  -> pair<TreeIteratorI32MoveOnlyType, bool> {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_i32(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32MoveOnlyType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32MoveOnlyType, __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>>, h = Self::__construct_node_i32_value_type(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32MoveOnlyType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32MoveOnlyType,
                            __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32MoveOnlyType,
                        __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorI32MoveOnlyType, bool>::with_u1(TreeIteratorI32MoveOnlyType::with_p(r), inserted)
            },
            move |__args2: *mut pair<i32, MoveOnlyType<i32>>| -> pair<TreeIteratorI32MoveOnlyType, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeI32MoveOnlyType, __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>>, h = Self::__construct_node_i32_value_type(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_i32_pair(
                    this,
                    TreeNodeI32MoveOnlyType::__get_value(<unique_ptr_2<
                        TreeNodeI32MoveOnlyType,
                        __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32MoveOnlyType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32MoveOnlyType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32MoveOnlyType,
                            __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32MoveOnlyType,
                        __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorI32MoveOnlyType, bool>::with_u1(TreeIteratorI32MoveOnlyType::with_p(r), inserted)
            },
            __args,
        )
    }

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
        let transparent = __as_transparent::<i32, MoveOnlyType<i32>>(*Self::value_comp_mut(this));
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
                        __static_fancy_pointer_cast::<TreeNodeI32MoveOnlyType, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32MoveOnlyType>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeI32MoveOnlyType, __tree_end_node>(nd),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32MoveOnlyType>((*nd).__right);
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<TreeNodeI32MoveOnlyType, __tree_end_node>(nd),
                    node_ptr,
                );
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
        let transparent = __as_transparent::<i32, MoveOnlyType<i32>>(*Self::value_comp_mut(this));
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
                        __static_fancy_pointer_cast::<TreeNodeI32MoveOnlyType, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32MoveOnlyType>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeI32MoveOnlyType, __tree_end_node>(nd),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32MoveOnlyType>((*nd).__right);
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<TreeNodeI32MoveOnlyType, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __construct_node_i32_value_type(
        this: *mut Self,
        __args: *mut pair<i32, MoveOnlyType<i32>>,
    ) -> unique_ptr_2<TreeNodeI32MoveOnlyType, __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeI32MoveOnlyType>>(this);
        let mut h = <unique_ptr_2<TreeNodeI32MoveOnlyType, __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>>>::with_p_move(allocator_traits::<allocator<TreeNodeI32MoveOnlyType>>::allocate::<TreeNodeI32MoveOnlyType>(na, 1), __tree_node_destructor::<allocator<TreeNodeI32MoveOnlyType>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_i32_value_type(
            <unique_ptr_2<TreeNodeI32MoveOnlyType, __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>>>::deref(
                &raw const h,
            ),
            *na,
            __args,
        );
        (*<unique_ptr_2<TreeNodeI32MoveOnlyType, __tree_node_destructor<allocator<TreeNodeI32MoveOnlyType>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeMutablePage {
    #[inline]
    pub unsafe fn __emplace_unique_i32_tuple_mutable_page(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: tuple_0,
    ) -> PairI32ValueTypeMutablePage {
        __try_key_extraction_piecewise_construct_t_i32_tuple_tuple_2(
            move |__key: *const i32,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const i32>,
                  __args2_3: tuple_0|
                  -> PairI32ValueTypeMutablePage {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<i32, LazySynthThreeWayComparatorMutablePage>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeMutablePage>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeMutablePage, __tree_node_destructor<allocator<TreeNodeMutablePage>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const i32>, TreeNodeMutablePage>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeMutablePage, __tree_node_base>(<unique_ptr_2<
                            TreeNodeMutablePage,
                            __tree_node_destructor<allocator<TreeNodeMutablePage>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeMutablePage, __tree_node_destructor<allocator<TreeNodeMutablePage>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeMutablePage::with_u1(
                    __tree_iterator::<__value_type<i32, *mut MutablePage>, *mut TreeNodeMutablePage>::with_p(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<*const i32>,
                  __args2_3: tuple_0|
                  -> PairI32ValueTypeMutablePage {
                rt::scoped!(unique_ptr_2<TreeNodeMutablePage, __tree_node_destructor<allocator<TreeNodeMutablePage>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const i32>, TreeNodeMutablePage>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_5::<
                    pair<i32, *mut MutablePage>,
                    LazySynthThreeWayComparatorMutablePagePair,
                >(
                    this,
                    TreeNodeMutablePage::__get_value(<unique_ptr_2<
                        TreeNodeMutablePage,
                        __tree_node_destructor<allocator<TreeNodeMutablePage>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeMutablePage>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeMutablePage, __tree_node_base>(<unique_ptr_2<
                            TreeNodeMutablePage,
                            __tree_node_destructor<allocator<TreeNodeMutablePage>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeMutablePage, __tree_node_destructor<allocator<TreeNodeMutablePage>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeMutablePage::with_u1(
                    __tree_iterator::<__value_type<i32, *mut MutablePage>, *mut TreeNodeMutablePage>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeConstant {
    #[inline]
    pub unsafe fn __emplace_unique_i32_value_type(
        this: *mut Self,
        __args: *mut pair<i32, Constant>,
    ) -> PairI32ValueTypeConstant {
        __try_key_extraction_i32_pair_move_3(
            move |__key: *const i32, __args2: *mut pair<i32, Constant>| -> PairI32ValueTypeConstant {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<i32>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeConstant>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeConstant, __tree_node_destructor<allocator<TreeNodeConstant>>>, h = Self::__construct_node_pair_move::<*mut pair<i32, Constant>>(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeConstant, __tree_node_base>(<unique_ptr_2<
                            TreeNodeConstant,
                            __tree_node_destructor<allocator<TreeNodeConstant>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeConstant, __tree_node_destructor<allocator<TreeNodeConstant>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeConstant::with_u1(
                    __tree_iterator::<__value_type<i32, Constant>, *mut TreeNodeConstant>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut pair<i32, Constant>| -> PairI32ValueTypeConstant {
                rt::scoped!(unique_ptr_2<TreeNodeConstant, __tree_node_destructor<allocator<TreeNodeConstant>>>, h = Self::__construct_node_pair_move::<*mut pair<i32, Constant>>(this, __args2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<i32, Constant>, LazySynthThreeWayComparatorConstantPair, ()>(
                        this,
                        TreeNodeConstant::__get_value(<unique_ptr_2<
                            TreeNodeConstant,
                            __tree_node_destructor<allocator<TreeNodeConstant>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeConstant>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeConstant, __tree_node_base>(<unique_ptr_2<
                            TreeNodeConstant,
                            __tree_node_destructor<allocator<TreeNodeConstant>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeConstant, __tree_node_destructor<allocator<TreeNodeConstant>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeConstant::with_u1(
                    __tree_iterator::<__value_type<i32, Constant>, *mut TreeNodeConstant>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

impl TreeBlock_2 {
    #[inline]
    pub unsafe fn __emplace_unique_i32_tuple_block(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: tuple_0,
    ) -> PairI32ValueTypeBlock {
        __try_key_extraction_piecewise_construct_t_i32_tuple_tuple_4(
            move |__key: *const i32,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const i32>,
                  __args2_3: tuple_0|
                  -> PairI32ValueTypeBlock {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<i32, LazySynthThreeWayComparatorBlock>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeBlock>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeBlock, __tree_node_destructor<allocator<TreeNodeBlock>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const i32>, TreeNodeBlock>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeBlock, __tree_node_base>(<unique_ptr_2<
                            TreeNodeBlock,
                            __tree_node_destructor<allocator<TreeNodeBlock>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeBlock, __tree_node_destructor<allocator<TreeNodeBlock>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeBlock::with_u1(
                    __tree_iterator::<__value_type<i32, *mut Block>, *mut TreeNodeBlock>::with_p(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<*const i32>,
                  __args2_3: tuple_0|
                  -> PairI32ValueTypeBlock {
                rt::scoped!(unique_ptr_2<TreeNodeBlock, __tree_node_destructor<allocator<TreeNodeBlock>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const i32>, TreeNodeBlock>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<pair<i32, *mut Block>, LazySynthThreeWayComparatorBlockPair>(
                        this,
                        TreeNodeBlock::__get_value(<unique_ptr_2<
                            TreeNodeBlock,
                            __tree_node_destructor<allocator<TreeNodeBlock>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeBlock>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeBlock, __tree_node_base>(<unique_ptr_2<
                            TreeNodeBlock,
                            __tree_node_destructor<allocator<TreeNodeBlock>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeBlock, __tree_node_destructor<allocator<TreeNodeBlock>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeBlock::with_u1(
                    __tree_iterator::<__value_type<i32, *mut Block>, *mut TreeNodeBlock>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_value_type(
        this: *mut Self,
        __args: *mut pair<i32, *mut Block>,
    ) -> PairI32ValueTypeBlock {
        __try_key_extraction_i32_pair_move_2(
            move |__key: *const i32, __args2: *mut pair<i32, *mut Block>| -> PairI32ValueTypeBlock {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<i32, LazySynthThreeWayComparatorBlock>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeBlock>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeBlock, __tree_node_destructor<allocator<TreeNodeBlock>>>, h = Self::__construct_node::<TreeNodeBlock, pair<i32, *mut Block>>(this, *__args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeBlock, __tree_node_base>(<unique_ptr_2<
                            TreeNodeBlock,
                            __tree_node_destructor<allocator<TreeNodeBlock>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeBlock, __tree_node_destructor<allocator<TreeNodeBlock>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeBlock::with_u1(
                    __tree_iterator::<__value_type<i32, *mut Block>, *mut TreeNodeBlock>::with_p(r),
                    inserted,
                )
            },
            move |__args2: pair<i32, *mut Block>| -> PairI32ValueTypeBlock {
                rt::scoped!(unique_ptr_2<TreeNodeBlock, __tree_node_destructor<allocator<TreeNodeBlock>>>, h = Self::__construct_node::<TreeNodeBlock, pair<i32, *mut Block>>(this, __args2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<pair<i32, *mut Block>, LazySynthThreeWayComparatorBlockPair>(
                        this,
                        TreeNodeBlock::__get_value(<unique_ptr_2<
                            TreeNodeBlock,
                            __tree_node_destructor<allocator<TreeNodeBlock>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeBlock>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeBlock, __tree_node_base>(<unique_ptr_2<
                            TreeNodeBlock,
                            __tree_node_destructor<allocator<TreeNodeBlock>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeBlock, __tree_node_destructor<allocator<TreeNodeBlock>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairI32ValueTypeBlock::with_u1(
                    __tree_iterator::<__value_type<i32, *mut Block>, *mut TreeNodeBlock>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

impl TreeI32String {
    #[inline]
    pub unsafe fn __emplace_unique_string_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeI32 {
        __try_key_extraction_piecewise_construct_t_string_move(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsI32, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32String>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut string>, unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, ()>(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32String, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32String,
                            __tree_node_destructor<allocator<TreeNodeI32String>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<string, i32>, *mut TreeNodeI32String>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut string>, unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, ()>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, i32>, LazySynthThreeWayComparatorI32String, ()>(
                        this,
                        TreeNodeI32String::__get_value(<unique_ptr_2<
                            TreeNodeI32String,
                            __tree_node_destructor<allocator<TreeNodeI32String>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32String>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32String, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32String,
                            __tree_node_destructor<allocator<TreeNodeI32String>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<string, i32>, *mut TreeNodeI32String>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_value_type_i32_string(
        this: *mut Self,
        __args: *mut pair<string, i32>,
    ) -> PairStringValueTypeI32 {
        utility::__try_key_extraction_string_pair(
            move |__key: *const string, __args2: *mut pair<string, i32>| -> PairStringValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsI32, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32String>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, h = Self::__construct_node_string_value_type_i32_string(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32String, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32String,
                            __tree_node_destructor<allocator<TreeNodeI32String>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<string, i32>, *mut TreeNodeI32String>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut pair<string, i32>| -> PairStringValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, h = Self::__construct_node_string_value_type_i32_string(this, __args2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, i32>, LazySynthThreeWayComparatorI32String, ()>(
                        this,
                        TreeNodeI32String::__get_value(<unique_ptr_2<
                            TreeNodeI32String,
                            __tree_node_destructor<allocator<TreeNodeI32String>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32String>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32String, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32String,
                            __tree_node_destructor<allocator<TreeNodeI32String>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<string, i32>, *mut TreeNodeI32String>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_string_value_type_i32_string(
        this: *mut Self,
        __args: *mut pair<string, i32>,
    ) -> unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeI32String>>(this);
        let mut h =
            <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::with_p_move(
                allocator_traits::<allocator<TreeNodeI32String>>::allocate::<TreeNodeI32String>(na, 1),
                __tree_node_destructor::<allocator<TreeNodeI32String>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_tree_node(
            <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::deref(
                &raw const h,
            ),
            *na,
            __args,
        );
        (*<unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeI32VectorUniquePtr {
    #[inline]
    pub unsafe fn __emplace_unique_string_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeI32Vector {
        __try_key_extraction_piecewise_construct_t_string_move_3(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeI32Vector {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsI32Vector, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32Vector>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32Vector, __tree_node_destructor<allocator<TreeNodeI32Vector>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut string>, unique_ptr_2<TreeNodeI32Vector, __tree_node_destructor<allocator<TreeNodeI32Vector>>>, *mut string>(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32Vector, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32Vector,
                            __tree_node_destructor<allocator<TreeNodeI32Vector>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32Vector, __tree_node_destructor<allocator<TreeNodeI32Vector>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeI32Vector::with_u1(__tree_iterator::<__value_type<string, UniquePtrI32VectorDefaultDelete>, *mut TreeNodeI32Vector>::with_p(r), inserted)
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeI32Vector {
                rt::scoped!(unique_ptr_2<TreeNodeI32Vector, __tree_node_destructor<allocator<TreeNodeI32Vector>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut string>, unique_ptr_2<TreeNodeI32Vector, __tree_node_destructor<allocator<TreeNodeI32Vector>>>, *mut string>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<string, UniquePtrI32VectorDefaultDelete>,
                    LazySynthThreeWayComparatorI32VectorUniquePtrString,
                    (),
                >(
                    this,
                    TreeNodeI32Vector::__get_value(<unique_ptr_2<
                        TreeNodeI32Vector,
                        __tree_node_destructor<allocator<TreeNodeI32Vector>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32Vector>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32Vector, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32Vector,
                            __tree_node_destructor<allocator<TreeNodeI32Vector>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32Vector, __tree_node_destructor<allocator<TreeNodeI32Vector>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeI32Vector::with_u1(__tree_iterator::<__value_type<string, UniquePtrI32VectorDefaultDelete>, *mut TreeNodeI32Vector>::with_p(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeGcHistogram {
    #[inline]
    pub unsafe fn __emplace_unique_string_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeGcHistogram {
        __try_key_extraction_piecewise_construct_t_string_move_4(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeGcHistogram {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsGcHistogram, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeGcHistogram, PairStringBasicStringGcHistogram>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrStringValueTypeGcHistogram,
                        h = Self::__construct_node_tuple_tuple_2::<
                            tuple_1_2<*mut string>,
                            UniquePtrStringValueTypeGcHistogram,
                            *mut string,
                        >(this, __args2, __args2_2, __args2_3)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeGcHistogram, PairStringBasicStringGcHistogram>,
                            __tree_node_base,
                        >(UniquePtrStringValueTypeGcHistogram::get(&raw const h)),
                    );
                    r = UniquePtrStringValueTypeGcHistogram::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeGcHistogram::with_u1(
                    __tree_iterator::<
                        ValueTypeGcHistogram,
                        *mut __tree_node<ValueTypeGcHistogram, PairStringBasicStringGcHistogram>,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeGcHistogram {
                rt::scoped!(
                    UniquePtrStringValueTypeGcHistogram,
                    h = Self::__construct_node_tuple_tuple_2::<
                        tuple_1_2<*mut string>,
                        UniquePtrStringValueTypeGcHistogram,
                        *mut string,
                    >(this, __args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    PairStringBasicStringGcHistogram,
                    LazySynthThreeWayComparatorGcHistogram,
                    (),
                >(
                    this,
                    __tree_node::<ValueTypeGcHistogram, PairStringBasicStringGcHistogram>::__get_value(
                        UniquePtrStringValueTypeGcHistogram::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeGcHistogram, PairStringBasicStringGcHistogram>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeGcHistogram, PairStringBasicStringGcHistogram>,
                            __tree_node_base,
                        >(UniquePtrStringValueTypeGcHistogram::get(&raw const h)),
                    );
                    r = UniquePtrStringValueTypeGcHistogram::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeGcHistogram::with_u1(
                    __tree_iterator::<
                        ValueTypeGcHistogram,
                        *mut __tree_node<ValueTypeGcHistogram, PairStringBasicStringGcHistogram>,
                    >::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeExportSnapshot {
    #[inline]
    pub unsafe fn __emplace_unique_export_snapshot(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut ExportSnapshot,
    ) -> PairStringValueTypeExportSnapshot {
        __try_key_extraction_string(
            move |__key: *const string,
                  __args2: *const string,
                  __args2_2: *mut ExportSnapshot|
                  -> PairStringValueTypeExportSnapshot {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsExportSnapshot, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeExportSnapshot>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeExportSnapshot, __tree_node_destructor<allocator<TreeNodeExportSnapshot>>>, h = Self::__construct_node_2::<*const string, *mut ExportSnapshot, unique_ptr_2<TreeNodeExportSnapshot, __tree_node_destructor<allocator<TreeNodeExportSnapshot>>>, TreeNodeExportSnapshot, *const string, ExportSnapshot>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeExportSnapshot, __tree_node_base>(<unique_ptr_2<
                            TreeNodeExportSnapshot,
                            __tree_node_destructor<allocator<TreeNodeExportSnapshot>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeExportSnapshot, __tree_node_destructor<allocator<TreeNodeExportSnapshot>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeExportSnapshot::with_u1(
                    __tree_iterator::<__value_type<string, ExportSnapshot>, *mut TreeNodeExportSnapshot>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const string, __args2_2: *mut ExportSnapshot| -> PairStringValueTypeExportSnapshot {
                rt::scoped!(unique_ptr_2<TreeNodeExportSnapshot, __tree_node_destructor<allocator<TreeNodeExportSnapshot>>>, h = Self::__construct_node_2::<*const string, *mut ExportSnapshot, unique_ptr_2<TreeNodeExportSnapshot, __tree_node_destructor<allocator<TreeNodeExportSnapshot>>>, TreeNodeExportSnapshot, *const string, ExportSnapshot>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<string, ExportSnapshot>,
                    LazySynthThreeWayComparatorExportSnapshot,
                    (),
                >(
                    this,
                    TreeNodeExportSnapshot::__get_value(<unique_ptr_2<
                        TreeNodeExportSnapshot,
                        __tree_node_destructor<allocator<TreeNodeExportSnapshot>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeExportSnapshot>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeExportSnapshot, __tree_node_base>(<unique_ptr_2<
                            TreeNodeExportSnapshot,
                            __tree_node_destructor<allocator<TreeNodeExportSnapshot>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeExportSnapshot, __tree_node_destructor<allocator<TreeNodeExportSnapshot>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeExportSnapshot::with_u1(
                    __tree_iterator::<__value_type<string, ExportSnapshot>, *mut TreeNodeExportSnapshot>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }
}

impl TreeModule {
    #[inline]
    pub unsafe fn __emplace_unique_module(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut Global<Module>,
    ) -> pair<TreeIteratorModule, bool> {
        __try_key_extraction_string_ref(
            move |__key: *const string,
                  __args2: *mut string,
                  __args2_2: *mut Global<Module>|
                  -> pair<TreeIteratorModule, bool> {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsModule, ()>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeModule>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeModule, __tree_node_destructor<allocator<TreeNodeModule>>>, h = Self::__construct_node_2::<*mut string, *mut Global<Module>, unique_ptr_2<TreeNodeModule, __tree_node_destructor<allocator<TreeNodeModule>>>, TreeNodeModule, *mut string, Global<Module>>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeModule, __tree_node_base>(<unique_ptr_2<
                            TreeNodeModule,
                            __tree_node_destructor<allocator<TreeNodeModule>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeModule, __tree_node_destructor<allocator<TreeNodeModule>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                pair::<TreeIteratorModule, bool>::with_u1(TreeIteratorModule::with_p(r), inserted)
            },
            move |__args2: *mut string, __args2_2: *mut Global<Module>| -> pair<TreeIteratorModule, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeModule, __tree_node_destructor<allocator<TreeNodeModule>>>, h = Self::__construct_node_2::<*mut string, *mut Global<Module>, unique_ptr_2<TreeNodeModule, __tree_node_destructor<allocator<TreeNodeModule>>>, TreeNodeModule, *mut string, Global<Module>>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<string, Global<Module>>,
                    LazySynthThreeWayComparatorModuleString,
                    (),
                >(
                    this,
                    TreeNodeModule::__get_value(<unique_ptr_2<
                        TreeNodeModule,
                        __tree_node_destructor<allocator<TreeNodeModule>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeModule>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeModule, __tree_node_base>(<unique_ptr_2<
                            TreeNodeModule,
                            __tree_node_destructor<allocator<TreeNodeModule>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeModule, __tree_node_destructor<allocator<TreeNodeModule>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                pair::<TreeIteratorModule, bool>::with_u1(TreeIteratorModule::with_p(r), inserted)
            },
            __args,
            __args_2,
        )
    }
}

impl TreeCapturedOperation {
    #[inline]
    pub unsafe fn __emplace_unique_string_tuple_captured_operation(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeCapturedOperation {
        __try_key_extraction_piecewise_construct_t_string_tuple(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeCapturedOperation {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsCapturedOperation, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCapturedOperation>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeCapturedOperation, __tree_node_destructor<allocator<TreeNodeCapturedOperation>>>, h = Self::__construct_node_string_tuple(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCapturedOperation, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCapturedOperation,
                            __tree_node_destructor<allocator<TreeNodeCapturedOperation>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeCapturedOperation,
                        __tree_node_destructor<allocator<TreeNodeCapturedOperation>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeCapturedOperation::with_u1(
                    __tree_iterator::<__value_type<string, CapturedOperation>, *mut TreeNodeCapturedOperation>::with_p(
                        r,
                    ),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeCapturedOperation {
                rt::scoped!(unique_ptr_2<TreeNodeCapturedOperation, __tree_node_destructor<allocator<TreeNodeCapturedOperation>>>, h = Self::__construct_node_string_tuple(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<string, CapturedOperation>,
                    LazySynthThreeWayComparatorCapturedOperation,
                    (),
                >(
                    this,
                    TreeNodeCapturedOperation::__get_value(<unique_ptr_2<
                        TreeNodeCapturedOperation,
                        __tree_node_destructor<allocator<TreeNodeCapturedOperation>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCapturedOperation>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCapturedOperation, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCapturedOperation,
                            __tree_node_destructor<allocator<TreeNodeCapturedOperation>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeCapturedOperation,
                        __tree_node_destructor<allocator<TreeNodeCapturedOperation>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeCapturedOperation::with_u1(
                    __tree_iterator::<__value_type<string, CapturedOperation>, *mut TreeNodeCapturedOperation>::with_p(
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
    pub unsafe fn __emplace_unique_string_value_type_captured_operation(
        this: *mut Self,
        __args: *mut pair<string, CapturedOperation>,
    ) -> PairStringValueTypeCapturedOperation {
        __try_key_extraction_string_pair_2(
            move |__key: *const string,
                  __args2: *mut pair<string, CapturedOperation>|
                  -> PairStringValueTypeCapturedOperation {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsCapturedOperation, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCapturedOperation>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeCapturedOperation, __tree_node_destructor<allocator<TreeNodeCapturedOperation>>>, h = Self::__construct_node_string_value_type_captured_operation(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCapturedOperation, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCapturedOperation,
                            __tree_node_destructor<allocator<TreeNodeCapturedOperation>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeCapturedOperation,
                        __tree_node_destructor<allocator<TreeNodeCapturedOperation>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeCapturedOperation::with_u1(
                    __tree_iterator::<__value_type<string, CapturedOperation>, *mut TreeNodeCapturedOperation>::with_p(
                        r,
                    ),
                    inserted,
                )
            },
            move |__args2: *mut pair<string, CapturedOperation>| -> PairStringValueTypeCapturedOperation {
                rt::scoped!(unique_ptr_2<TreeNodeCapturedOperation, __tree_node_destructor<allocator<TreeNodeCapturedOperation>>>, h = Self::__construct_node_string_value_type_captured_operation(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<string, CapturedOperation>,
                    LazySynthThreeWayComparatorCapturedOperation,
                    (),
                >(
                    this,
                    TreeNodeCapturedOperation::__get_value(<unique_ptr_2<
                        TreeNodeCapturedOperation,
                        __tree_node_destructor<allocator<TreeNodeCapturedOperation>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCapturedOperation>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCapturedOperation, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCapturedOperation,
                            __tree_node_destructor<allocator<TreeNodeCapturedOperation>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeCapturedOperation,
                        __tree_node_destructor<allocator<TreeNodeCapturedOperation>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeCapturedOperation::with_u1(
                    __tree_iterator::<__value_type<string, CapturedOperation>, *mut TreeNodeCapturedOperation>::with_p(
                        r,
                    ),
                    inserted,
                )
            },
            __args,
        )
    }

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
        >>::with_p_move(
            allocator_traits::<allocator<TreeNodeCapturedOperation>>::allocate::<TreeNodeCapturedOperation>(na, 1),
            __tree_node_destructor::<allocator<TreeNodeCapturedOperation>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_tuple_string(<unique_ptr_2<TreeNodeCapturedOperation, __tree_node_destructor<allocator<TreeNodeCapturedOperation>>>>::deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*<unique_ptr_2<TreeNodeCapturedOperation, __tree_node_destructor<allocator<TreeNodeCapturedOperation>>>>::get_deleter(&raw mut h)).__value_constructed = true;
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
        >>::with_p_move(
            allocator_traits::<allocator<TreeNodeCapturedOperation>>::allocate::<TreeNodeCapturedOperation>(na, 1),
            __tree_node_destructor::<allocator<TreeNodeCapturedOperation>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_tree_node_2(<unique_ptr_2<TreeNodeCapturedOperation, __tree_node_destructor<allocator<TreeNodeCapturedOperation>>>>::deref(&raw const h), *na, __args);
        (*<unique_ptr_2<TreeNodeCapturedOperation, __tree_node_destructor<allocator<TreeNodeCapturedOperation>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeJsonValue {
    #[inline]
    pub unsafe fn __emplace_unique_string_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeJsonValue {
        __try_key_extraction_piecewise_construct_t_string_move_2(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeJsonValue {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsJsonValueVoid, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeJsonValue>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut string>, unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>, ()>(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeJsonValue, __tree_node_base>(<unique_ptr_2<
                            TreeNodeJsonValue,
                            __tree_node_destructor<allocator<TreeNodeJsonValue>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeJsonValue::with_u1(
                    __tree_iterator::<__value_type<string, JsonValue>, *mut TreeNodeJsonValue>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeJsonValue {
                rt::scoped!(unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>, h = Self::__construct_node_tuple_tuple_2::<tuple_1_2<*mut string>, unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>, ()>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<string, JsonValue>, LazySynthThreeWayComparatorJsonValueString, ()>(
                        this,
                        TreeNodeJsonValue::__get_value(<unique_ptr_2<
                            TreeNodeJsonValue,
                            __tree_node_destructor<allocator<TreeNodeJsonValue>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeJsonValue>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeJsonValue, __tree_node_base>(<unique_ptr_2<
                            TreeNodeJsonValue,
                            __tree_node_destructor<allocator<TreeNodeJsonValue>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeJsonValue::with_u1(
                    __tree_iterator::<__value_type<string, JsonValue>, *mut TreeNodeJsonValue>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeCanonicalTypeIndex {
    #[inline]
    pub unsafe fn __emplace_unique_string_value_type_canonical_type_index(
        this: *mut Self,
        __args: *mut pair<string, CanonicalTypeIndex>,
    ) -> PairStringValueTypeCanonicalTypeIndex {
        __try_key_extraction_string_pair_3(
            move |__key: *const string,
                  __args2: *mut pair<string, CanonicalTypeIndex>|
                  -> PairStringValueTypeCanonicalTypeIndex {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<string, LazySynthThreeWayComparatorI8CharTraitsCanonicalTypeIndex, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCanonicalTypeIndex>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeCanonicalTypeIndex, __tree_node_destructor<allocator<TreeNodeCanonicalTypeIndex>>>, h = Self::__construct_node_string_pair_move_3(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCanonicalTypeIndex, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCanonicalTypeIndex,
                            __tree_node_destructor<allocator<TreeNodeCanonicalTypeIndex>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeCanonicalTypeIndex,
                        __tree_node_destructor<allocator<TreeNodeCanonicalTypeIndex>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeCanonicalTypeIndex::with_u1(__tree_iterator::<__value_type<string, CanonicalTypeIndex>, *mut TreeNodeCanonicalTypeIndex>::with_p(r), inserted)
            },
            move |__args2: *mut pair<string, CanonicalTypeIndex>| -> PairStringValueTypeCanonicalTypeIndex {
                rt::scoped!(unique_ptr_2<TreeNodeCanonicalTypeIndex, __tree_node_destructor<allocator<TreeNodeCanonicalTypeIndex>>>, h = Self::__construct_node_string_pair_move_3(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<string, CanonicalTypeIndex>,
                    LazySynthThreeWayComparatorCanonicalTypeIndex,
                    (),
                >(
                    this,
                    TreeNodeCanonicalTypeIndex::__get_value(<unique_ptr_2<
                        TreeNodeCanonicalTypeIndex,
                        __tree_node_destructor<allocator<TreeNodeCanonicalTypeIndex>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCanonicalTypeIndex>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCanonicalTypeIndex, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCanonicalTypeIndex,
                            __tree_node_destructor<allocator<TreeNodeCanonicalTypeIndex>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeCanonicalTypeIndex,
                        __tree_node_destructor<allocator<TreeNodeCanonicalTypeIndex>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeCanonicalTypeIndex::with_u1(__tree_iterator::<__value_type<string, CanonicalTypeIndex>, *mut TreeNodeCanonicalTypeIndex>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl TreeCompilationPriority {
    #[inline]
    pub unsafe fn __emplace_unique_u32_move(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut u32>,
        __args_3: tuple_0,
    ) -> PairU32ValueTypeCompilationPriority {
        __try_key_extraction_piecewise_construct_t_u32(
            move |__key: *const u32,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut u32>,
                  __args2_3: tuple_0|
                  -> PairU32ValueTypeCompilationPriority {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_4::<u32, LazySynthThreeWayComparatorCompilationPriority>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCompilationPriority>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeCompilationPriority, __tree_node_destructor<allocator<TreeNodeCompilationPriority>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1_2<*mut u32>, TreeNodeCompilationPriority>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCompilationPriority, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCompilationPriority,
                            __tree_node_destructor<allocator<TreeNodeCompilationPriority>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeCompilationPriority,
                        __tree_node_destructor<allocator<TreeNodeCompilationPriority>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairU32ValueTypeCompilationPriority::with_u1(
                    __tree_iterator::<__value_type<u32, CompilationPriority>, *mut TreeNodeCompilationPriority>::with_p(
                        r,
                    ),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1_2<*mut u32>,
                  __args2_3: tuple_0|
                  -> PairU32ValueTypeCompilationPriority {
                rt::scoped!(unique_ptr_2<TreeNodeCompilationPriority, __tree_node_destructor<allocator<TreeNodeCompilationPriority>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1_2<*mut u32>, TreeNodeCompilationPriority>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4::<
                    pair<u32, CompilationPriority>,
                    LazySynthThreeWayComparatorCompilationPriorityPair,
                >(
                    this,
                    TreeNodeCompilationPriority::__get_value(<unique_ptr_2<
                        TreeNodeCompilationPriority,
                        __tree_node_destructor<allocator<TreeNodeCompilationPriority>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCompilationPriority>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeCompilationPriority, __tree_node_base>(<unique_ptr_2<
                            TreeNodeCompilationPriority,
                            __tree_node_destructor<allocator<TreeNodeCompilationPriority>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeCompilationPriority,
                        __tree_node_destructor<allocator<TreeNodeCompilationPriority>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairU32ValueTypeCompilationPriority::with_u1(
                    __tree_iterator::<__value_type<u32, CompilationPriority>, *mut TreeNodeCompilationPriority>::with_p(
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
}

impl TreeBoolUsizeValueType {
    #[inline]
    pub unsafe fn __emplace_unique_usize_tuple(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1<*const usize>,
        __args_3: tuple_0,
    ) -> PairUsizeValueTypeBool {
        __try_key_extraction_piecewise_construct_t_usize_tuple(
            move |__key: *const usize,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const usize>,
                  __args2_3: tuple_0|
                  -> PairUsizeValueTypeBool {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<usize, LazySynthThreeWayComparatorBoolUsize>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeBoolUsizeValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeBoolUsizeValueType, __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const usize>, TreeNodeBoolUsizeValueType>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeBoolUsizeValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeBoolUsizeValueType,
                            __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeBoolUsizeValueType,
                        __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairUsizeValueTypeBool::with_u1(
                    __tree_iterator::<__value_type<usize, bool>, *mut TreeNodeBoolUsizeValueType>::with_p(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<*const usize>,
                  __args2_3: tuple_0|
                  -> PairUsizeValueTypeBool {
                rt::scoped!(unique_ptr_2<TreeNodeBoolUsizeValueType, __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const usize>, TreeNodeBoolUsizeValueType>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<pair<usize, bool>, LazySynthThreeWayComparatorBoolUsizePair>(
                        this,
                        TreeNodeBoolUsizeValueType::__get_value(<unique_ptr_2<
                            TreeNodeBoolUsizeValueType,
                            __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeBoolUsizeValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeBoolUsizeValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeBoolUsizeValueType,
                            __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeBoolUsizeValueType,
                        __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairUsizeValueTypeBool::with_u1(
                    __tree_iterator::<__value_type<usize, bool>, *mut TreeNodeBoolUsizeValueType>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_usize_move(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut usize>,
        __args_3: tuple_0,
    ) -> PairUsizeValueTypeBool {
        __try_key_extraction_piecewise_construct_t_usize_move(
            move |__key: *const usize,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut usize>,
                  __args2_3: tuple_0|
                  -> PairUsizeValueTypeBool {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<usize, LazySynthThreeWayComparatorBoolUsize>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeBoolUsizeValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeBoolUsizeValueType, __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1_2<*mut usize>, TreeNodeBoolUsizeValueType>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeBoolUsizeValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeBoolUsizeValueType,
                            __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeBoolUsizeValueType,
                        __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairUsizeValueTypeBool::with_u1(
                    __tree_iterator::<__value_type<usize, bool>, *mut TreeNodeBoolUsizeValueType>::with_p(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1_2<*mut usize>,
                  __args2_3: tuple_0|
                  -> PairUsizeValueTypeBool {
                rt::scoped!(unique_ptr_2<TreeNodeBoolUsizeValueType, __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1_2<*mut usize>, TreeNodeBoolUsizeValueType>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<pair<usize, bool>, LazySynthThreeWayComparatorBoolUsizePair>(
                        this,
                        TreeNodeBoolUsizeValueType::__get_value(<unique_ptr_2<
                            TreeNodeBoolUsizeValueType,
                            __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeBoolUsizeValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeBoolUsizeValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeBoolUsizeValueType,
                            __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeBoolUsizeValueType,
                        __tree_node_destructor<allocator<TreeNodeBoolUsizeValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairUsizeValueTypeBool::with_u1(
                    __tree_iterator::<__value_type<usize, bool>, *mut TreeNodeBoolUsizeValueType>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeUsizeMoveOnlyType {
    #[inline]
    pub unsafe fn __emplace_unique_usize_value_type(
        this: *mut Self,
        __args: *mut pair<usize, MoveOnlyType<usize>>,
    ) -> pair<TreeIteratorUsizeMoveOnlyType, bool> {
        __try_key_extraction_usize_pair(
            move |__key: *const usize,
                  __args2: *mut pair<usize, MoveOnlyType<usize>>|
                  -> pair<TreeIteratorUsizeMoveOnlyType, bool> {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<usize>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeUsizeMoveOnlyType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeUsizeMoveOnlyType, __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>>, h = Self::__construct_node_usize(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeUsizeMoveOnlyType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeUsizeMoveOnlyType,
                            __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeUsizeMoveOnlyType,
                        __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorUsizeMoveOnlyType, bool>::with_u1(TreeIteratorUsizeMoveOnlyType::with_p(r), inserted)
            },
            move |__args2: *mut pair<usize, MoveOnlyType<usize>>| -> pair<TreeIteratorUsizeMoveOnlyType, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeUsizeMoveOnlyType, __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>>, h = Self::__construct_node_usize(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<usize, MoveOnlyType<usize>>,
                    LazySynthThreeWayComparatorUsizeMoveOnlyTypePair,
                    (),
                >(
                    this,
                    TreeNodeUsizeMoveOnlyType::__get_value(<unique_ptr_2<
                        TreeNodeUsizeMoveOnlyType,
                        __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeUsizeMoveOnlyType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeUsizeMoveOnlyType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeUsizeMoveOnlyType,
                            __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeUsizeMoveOnlyType,
                        __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorUsizeMoveOnlyType, bool>::with_u1(TreeIteratorUsizeMoveOnlyType::with_p(r), inserted)
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_usize_move_only_type(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut MoveOnlyType<usize>,
    ) -> pair<TreeIteratorUsizeMoveOnlyType, bool> {
        __try_key_extraction_usize_ref(
            move |__key: *const usize,
                  __args2: *mut usize,
                  __args2_2: *mut MoveOnlyType<usize>|
                  -> pair<TreeIteratorUsizeMoveOnlyType, bool> {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_6::<usize>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeUsizeMoveOnlyType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeUsizeMoveOnlyType, __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>>, h = Self::__construct_node_2::<usize, *mut MoveOnlyType<usize>, unique_ptr_2<TreeNodeUsizeMoveOnlyType, __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>>, TreeNodeUsizeMoveOnlyType, *mut usize, MoveOnlyType<usize>>(this, *__args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeUsizeMoveOnlyType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeUsizeMoveOnlyType,
                            __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeUsizeMoveOnlyType,
                        __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorUsizeMoveOnlyType, bool>::with_u1(TreeIteratorUsizeMoveOnlyType::with_p(r), inserted)
            },
            move |__args2: usize, __args2_2: *mut MoveOnlyType<usize>| -> pair<TreeIteratorUsizeMoveOnlyType, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeUsizeMoveOnlyType, __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>>, h = Self::__construct_node_2::<usize, *mut MoveOnlyType<usize>, unique_ptr_2<TreeNodeUsizeMoveOnlyType, __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>>, TreeNodeUsizeMoveOnlyType, *mut usize, MoveOnlyType<usize>>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<usize, MoveOnlyType<usize>>,
                    LazySynthThreeWayComparatorUsizeMoveOnlyTypePair,
                    (),
                >(
                    this,
                    TreeNodeUsizeMoveOnlyType::__get_value(<unique_ptr_2<
                        TreeNodeUsizeMoveOnlyType,
                        __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeUsizeMoveOnlyType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeUsizeMoveOnlyType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeUsizeMoveOnlyType,
                            __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeUsizeMoveOnlyType,
                        __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorUsizeMoveOnlyType, bool>::with_u1(TreeIteratorUsizeMoveOnlyType::with_p(r), inserted)
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_usize(
        this: *mut Self,
        __args: *mut pair<usize, MoveOnlyType<usize>>,
    ) -> unique_ptr_2<TreeNodeUsizeMoveOnlyType, __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeUsizeMoveOnlyType>>(this);
        let mut h = <unique_ptr_2<
            TreeNodeUsizeMoveOnlyType,
            __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>,
        >>::with_p_move(
            allocator_traits::<allocator<TreeNodeUsizeMoveOnlyType>>::allocate::<TreeNodeUsizeMoveOnlyType>(na, 1),
            __tree_node_destructor::<allocator<TreeNodeUsizeMoveOnlyType>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_value_type_pair_2::<usize, MoveOnlyType<usize>, allocator<TreeNodeUsizeMoveOnlyType>, allocator<TreeNodeUsizeMoveOnlyType>>(<unique_ptr_2<TreeNodeUsizeMoveOnlyType, __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>>>::deref(&raw const h), *na, __args);
        (*<unique_ptr_2<TreeNodeUsizeMoveOnlyType, __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeI32UseCounterFeature {
    #[inline]
    pub unsafe fn __emplace_unique_use_counter_feature(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1<*const UseCounterFeature>,
        __args_3: tuple_0,
    ) -> PairUseCounterFeatureValueType {
        __try_key_extraction_piecewise_construct_t_use_counter_feature(
            move |__key: *const UseCounterFeature,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const UseCounterFeature>,
                  __args2_3: tuple_0|
                  -> PairUseCounterFeatureValueType {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                    UseCounterFeature,
                    MapValueCompareI32VoidUseCounterFeature,
                    UseCounterFeature,
                    LazySynthThreeWayComparatorI32UseCounterFeature,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32UseCounterFeature>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32UseCounterFeature, __tree_node_destructor<allocator<TreeNodeI32UseCounterFeature>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const UseCounterFeature>, TreeNodeI32UseCounterFeature>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32UseCounterFeature, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32UseCounterFeature,
                            __tree_node_destructor<allocator<TreeNodeI32UseCounterFeature>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32UseCounterFeature,
                        __tree_node_destructor<allocator<TreeNodeI32UseCounterFeature>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairUseCounterFeatureValueType::with_u1(
                    __tree_iterator::<__value_type<UseCounterFeature, i32>, *mut TreeNodeI32UseCounterFeature>::with_p(
                        r,
                    ),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<*const UseCounterFeature>,
                  __args2_3: tuple_0|
                  -> PairUseCounterFeatureValueType {
                rt::scoped!(unique_ptr_2<TreeNodeI32UseCounterFeature, __tree_node_destructor<allocator<TreeNodeI32UseCounterFeature>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const UseCounterFeature>, TreeNodeI32UseCounterFeature>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                    pair<UseCounterFeature, i32>,
                    MapValueCompareI32VoidUseCounterFeature,
                    UseCounterFeature,
                    LazySynthThreeWayComparatorI32UseCounterFeaturePair,
                >(
                    this,
                    TreeNodeI32UseCounterFeature::__get_value(<unique_ptr_2<
                        TreeNodeI32UseCounterFeature,
                        __tree_node_destructor<allocator<TreeNodeI32UseCounterFeature>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32UseCounterFeature>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32UseCounterFeature, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32UseCounterFeature,
                            __tree_node_destructor<allocator<TreeNodeI32UseCounterFeature>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32UseCounterFeature,
                        __tree_node_destructor<allocator<TreeNodeI32UseCounterFeature>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairUseCounterFeatureValueType::with_u1(
                    __tree_iterator::<__value_type<UseCounterFeature, i32>, *mut TreeNodeI32UseCounterFeature>::with_p(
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
}

impl TreeI32MachineRepresentation {
    #[inline]
    pub unsafe fn __emplace_unique_i32_machine_representation(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *const i32,
    ) -> PairMachineRepresentationValueTypeI32 {
        __try_key_extraction_machine_representation(
            move |__key: *const MachineRepresentation,
                  __args2: *mut MachineRepresentation,
                  __args2_2: *const i32|
                  -> PairMachineRepresentationValueTypeI32 {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                    MachineRepresentation,
                    MapValueCompareI32VoidMachineRepresentation,
                    MachineRepresentation,
                    LazySynthThreeWayComparatorI32MachineRepresentation,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32MachineRepresentation>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32MachineRepresentation, __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>>, h = Self::__construct_node_2::<MachineRepresentation, i32, unique_ptr_2<TreeNodeI32MachineRepresentation, __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>>, TreeNodeI32MachineRepresentation, MachineRepresentation, *const i32>(this, *__args2, *__args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_node_base>(
                            <unique_ptr_2<
                                TreeNodeI32MachineRepresentation,
                                __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                            >>::get(&raw const h),
                        ),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32MachineRepresentation,
                        __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairMachineRepresentationValueTypeI32::with_u1(__tree_iterator::<__value_type<MachineRepresentation, i32>, *mut TreeNodeI32MachineRepresentation>::with_p(r), inserted)
            },
            move |__args2: MachineRepresentation, __args2_2: i32| -> PairMachineRepresentationValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32MachineRepresentation, __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>>, h = Self::__construct_node_2::<MachineRepresentation, i32, unique_ptr_2<TreeNodeI32MachineRepresentation, __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>>, TreeNodeI32MachineRepresentation, MachineRepresentation, *const i32>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                    pair<MachineRepresentation, i32>,
                    MapValueCompareI32VoidMachineRepresentation,
                    MachineRepresentation,
                    LazySynthThreeWayComparatorI32MachineRepresentationPair,
                >(
                    this,
                    TreeNodeI32MachineRepresentation::__get_value(<unique_ptr_2<
                        TreeNodeI32MachineRepresentation,
                        __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32MachineRepresentation>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_node_base>(
                            <unique_ptr_2<
                                TreeNodeI32MachineRepresentation,
                                __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                            >>::get(&raw const h),
                        ),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32MachineRepresentation,
                        __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairMachineRepresentationValueTypeI32::with_u1(__tree_iterator::<__value_type<MachineRepresentation, i32>, *mut TreeNodeI32MachineRepresentation>::with_p(r), inserted)
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_machine_representation(
        this: *mut Self,
        mut __first: *const pair<MachineRepresentation, i32>,
        __last: *const pair<MachineRepresentation, i32>,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<TreeNodeI32MachineRepresentation>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_node_base>(<unique_ptr_2<
                    TreeNodeI32MachineRepresentation,
                    __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                >>::release(
                    &mut rt::scoped(Self::__construct_node::<
                        TreeNodeI32MachineRepresentation,
                        *const pair<MachineRepresentation, i32>,
                    >(this, *__first))
                    .0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32MachineRepresentation>(
            __tree_max(__static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_node_base>(
                Self::__root::<TreeNodeI32MachineRepresentation>(this),
            )),
        );
        while __first != __last {
            __try_key_extraction_machine_representation_pair(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const MachineRepresentation, __val: *const pair<MachineRepresentation, i32>| {
                        if (*Self::value_comp_mut(this))
                            .call_y(*TreeNodeI32MachineRepresentation::__get_value(*max_node), *__key)
                        {
                            // __key > __max_node
                            rt::scoped!(unique_ptr_2<TreeNodeI32MachineRepresentation, __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>>, nd = Self::__construct_node::<TreeNodeI32MachineRepresentation, *const pair<MachineRepresentation, i32>>(this, *__val));
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_end_node>(
                                    *max_node,
                                ),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_node_base>(
                                    <unique_ptr_2<
                                        TreeNodeI32MachineRepresentation,
                                        __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                                    >>::get(&raw const nd),
                                ),
                            );
                            *max_node = <unique_ptr_2<
                                TreeNodeI32MachineRepresentation,
                                __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                            >>::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                                MachineRepresentation,
                                MapValueCompareI32VoidMachineRepresentation,
                                MachineRepresentation,
                                LazySynthThreeWayComparatorI32MachineRepresentation,
                            >(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(unique_ptr_2<TreeNodeI32MachineRepresentation, __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>>, nd = Self::__construct_node::<TreeNodeI32MachineRepresentation, *const pair<MachineRepresentation, i32>>(this, *__val));
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_node_base>(
                                        <unique_ptr_2<
                                            TreeNodeI32MachineRepresentation,
                                            __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                                        >>::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: pair<MachineRepresentation, i32>| {
                        rt::scoped!(unique_ptr_2<TreeNodeI32MachineRepresentation, __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>>, nd = Self::__construct_node::<TreeNodeI32MachineRepresentation, *const pair<MachineRepresentation, i32>>(this, __val));
                        if (*Self::value_comp_mut(this)).call(
                            *TreeNodeI32MachineRepresentation::__get_value(*max_node),
                            *TreeNodeI32MachineRepresentation::__get_value(<unique_ptr_2<
                                TreeNodeI32MachineRepresentation,
                                __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                            >>::arrow(
                                &raw const nd
                            )),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_end_node>(
                                    *max_node,
                                ),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_node_base>(
                                    <unique_ptr_2<
                                        TreeNodeI32MachineRepresentation,
                                        __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                                    >>::get(&raw const nd),
                                ),
                            );
                            *max_node = <unique_ptr_2<
                                TreeNodeI32MachineRepresentation,
                                __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                            >>::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                                pair<MachineRepresentation, i32>,
                                MapValueCompareI32VoidMachineRepresentation,
                                MachineRepresentation,
                                LazySynthThreeWayComparatorI32MachineRepresentationPair,
                            >(
                                this,
                                TreeNodeI32MachineRepresentation::__get_value(<unique_ptr_2<
                                    TreeNodeI32MachineRepresentation,
                                    __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                                >>::arrow(
                                    &raw const nd
                                )),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<TreeNodeI32MachineRepresentation, __tree_node_base>(
                                        <unique_ptr_2<
                                            TreeNodeI32MachineRepresentation,
                                            __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>,
                                        >>::release(&raw mut nd),
                                    ),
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

impl TreeAllocatedOperandVector {
    #[inline]
    pub unsafe fn __emplace_unique_machine_representation(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const MachineRepresentation>,
        __args_3: *mut tuple_0,
    ) -> PairMachineRepresentationValueTypeAllocatedOperand {
        __try_key_extraction_piecewise_construct_t_machine_representation_2(
            move |__key: *const MachineRepresentation,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const MachineRepresentation>,
                  __args2_3: *mut tuple_0|
                  -> PairMachineRepresentationValueTypeAllocatedOperand {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    MachineRepresentation,
                    __map_value_compare<
                        MachineRepresentation,
                        PairMachineRepresentationConstAllocatedOperand,
                        LessVoid,
                    >,
                    MachineRepresentation,
                    LazySynthThreeWayComparatorAllocatedOperandVector,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrMachineRepresentationTreeNodeAllocatedOperand,
                        h = Self::__construct_node_tuple_tuple_2::<
                            tuple_1<*const MachineRepresentation>,
                            UniquePtrMachineRepresentationTreeNodeAllocatedOperand,
                            (),
                        >(this, __args2, __args2_2, __args2_3)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
                            __tree_node_base,
                        >(UniquePtrMachineRepresentationTreeNodeAllocatedOperand::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrMachineRepresentationTreeNodeAllocatedOperand::release(&raw mut h);
                    inserted = true;
                }
                PairMachineRepresentationValueTypeAllocatedOperand::with_u1(
                    __tree_iterator::<
                        ValueTypeAllocatedOperand,
                        *mut __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const MachineRepresentation>,
                  __args2_3: *mut tuple_0|
                  -> PairMachineRepresentationValueTypeAllocatedOperand {
                rt::scoped!(
                    UniquePtrMachineRepresentationTreeNodeAllocatedOperand,
                    h = Self::__construct_node_tuple_tuple_2::<
                        tuple_1<*const MachineRepresentation>,
                        UniquePtrMachineRepresentationTreeNodeAllocatedOperand,
                        (),
                    >(this, __args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<PairMachineRepresentationConstAllocatedOperand, __map_value_compare<MachineRepresentation, PairMachineRepresentationConstAllocatedOperand, LessVoid>, MachineRepresentation, LazySynthThreeWayComparatorAllocatedOperandVectorPair>(this, __tree_node::<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>::__get_value(UniquePtrMachineRepresentationTreeNodeAllocatedOperand::arrow(&raw const h)));
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
                            __tree_node_base,
                        >(UniquePtrMachineRepresentationTreeNodeAllocatedOperand::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrMachineRepresentationTreeNodeAllocatedOperand::release(&raw mut h);
                    inserted = true;
                }
                PairMachineRepresentationValueTypeAllocatedOperand::with_u1(
                    __tree_iterator::<
                        ValueTypeAllocatedOperand,
                        *mut __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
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
    pub unsafe fn __emplace_unique_allocated_operand(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *mut vector<AllocatedOperand, allocator<AllocatedOperand>>,
    ) -> PairMachineRepresentationValueTypeAllocatedOperand {
        __try_key_extraction_machine_representation_ref_allocated_operand(
            move |__key: *const MachineRepresentation,
                  __args2: *mut MachineRepresentation,
                  __args2_2: *mut vector<AllocatedOperand, allocator<AllocatedOperand>>|
                  -> PairMachineRepresentationValueTypeAllocatedOperand {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    MachineRepresentation,
                    __map_value_compare<
                        MachineRepresentation,
                        PairMachineRepresentationConstAllocatedOperand,
                        LessVoid,
                    >,
                    MachineRepresentation,
                    LazySynthThreeWayComparatorAllocatedOperandVector,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrMachineRepresentationTreeNodeAllocatedOperand,
                        h = Self::__construct_node_move::<MachineRepresentation, *mut MachineRepresentation>(
                            this, __args2, __args2_2
                        )
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
                            __tree_node_base,
                        >(UniquePtrMachineRepresentationTreeNodeAllocatedOperand::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrMachineRepresentationTreeNodeAllocatedOperand::release(&raw mut h);
                    inserted = true;
                }
                PairMachineRepresentationValueTypeAllocatedOperand::with_u1(
                    __tree_iterator::<
                        ValueTypeAllocatedOperand,
                        *mut __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut MachineRepresentation,
                  __args2_2: *mut vector<AllocatedOperand, allocator<AllocatedOperand>>|
                  -> PairMachineRepresentationValueTypeAllocatedOperand {
                rt::scoped!(
                    UniquePtrMachineRepresentationTreeNodeAllocatedOperand,
                    h = Self::__construct_node_move::<MachineRepresentation, *mut MachineRepresentation>(
                        this, __args2, __args2_2
                    )
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<PairMachineRepresentationConstAllocatedOperand, __map_value_compare<MachineRepresentation, PairMachineRepresentationConstAllocatedOperand, LessVoid>, MachineRepresentation, LazySynthThreeWayComparatorAllocatedOperandVectorPair>(this, __tree_node::<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>::__get_value(UniquePtrMachineRepresentationTreeNodeAllocatedOperand::arrow(&raw const h)));
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
                            __tree_node_base,
                        >(UniquePtrMachineRepresentationTreeNodeAllocatedOperand::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrMachineRepresentationTreeNodeAllocatedOperand::release(&raw mut h);
                    inserted = true;
                }
                PairMachineRepresentationValueTypeAllocatedOperand::with_u1(
                    __tree_iterator::<
                        ValueTypeAllocatedOperand,
                        *mut __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
                    >::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }
}

impl TreeConstantOperand {
    #[inline]
    pub unsafe fn __emplace_unique_machine_representation(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const MachineRepresentation>,
        __args_3: *mut tuple_0,
    ) -> PairMachineRepresentationValueTypeConstantOperand {
        __try_key_extraction_piecewise_construct_t_machine_representation(
            move |__key: *const MachineRepresentation,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const MachineRepresentation>,
                  __args2_3: *mut tuple_0|
                  -> PairMachineRepresentationValueTypeConstantOperand {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    MachineRepresentation,
                    __map_value_compare<MachineRepresentation, PairMachineRepresentationConstConstantOperand, LessVoid>,
                    MachineRepresentation,
                    LazySynthThreeWayComparatorConstantOperand,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrMachineRepresentationTreeNodeConstantOperand,
                        h = Self::__construct_node_tuple_tuple_2::<
                            tuple_1<*const MachineRepresentation>,
                            UniquePtrMachineRepresentationTreeNodeConstantOperand,
                            (),
                        >(this, __args2, __args2_2, __args2_3)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
                            __tree_node_base,
                        >(UniquePtrMachineRepresentationTreeNodeConstantOperand::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrMachineRepresentationTreeNodeConstantOperand::release(&raw mut h);
                    inserted = true;
                }
                PairMachineRepresentationValueTypeConstantOperand::with_u1(
                    __tree_iterator::<
                        ValueTypeConstantOperand,
                        *mut __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const MachineRepresentation>,
                  __args2_3: *mut tuple_0|
                  -> PairMachineRepresentationValueTypeConstantOperand {
                rt::scoped!(
                    UniquePtrMachineRepresentationTreeNodeConstantOperand,
                    h = Self::__construct_node_tuple_tuple_2::<
                        tuple_1<*const MachineRepresentation>,
                        UniquePtrMachineRepresentationTreeNodeConstantOperand,
                        (),
                    >(this, __args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    PairMachineRepresentationConstConstantOperand,
                    __map_value_compare<MachineRepresentation, PairMachineRepresentationConstConstantOperand, LessVoid>,
                    MachineRepresentation,
                    LazySynthThreeWayComparatorConstantOperandPair,
                >(
                    this,
                    __tree_node::<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>::__get_value(
                        UniquePtrMachineRepresentationTreeNodeConstantOperand::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
                            __tree_node_base,
                        >(UniquePtrMachineRepresentationTreeNodeConstantOperand::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrMachineRepresentationTreeNodeConstantOperand::release(&raw mut h);
                    inserted = true;
                }
                PairMachineRepresentationValueTypeConstantOperand::with_u1(
                    __tree_iterator::<
                        ValueTypeConstantOperand,
                        *mut __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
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
    pub unsafe fn __emplace_unique_constant_operand(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *mut vector<ConstantOperand, allocator<ConstantOperand>>,
    ) -> PairMachineRepresentationValueTypeConstantOperand {
        __try_key_extraction_machine_representation_ref_constant_operand(
            move |__key: *const MachineRepresentation,
                  __args2: *mut MachineRepresentation,
                  __args2_2: *mut vector<ConstantOperand, allocator<ConstantOperand>>|
                  -> PairMachineRepresentationValueTypeConstantOperand {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    MachineRepresentation,
                    __map_value_compare<MachineRepresentation, PairMachineRepresentationConstConstantOperand, LessVoid>,
                    MachineRepresentation,
                    LazySynthThreeWayComparatorConstantOperand,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrMachineRepresentationTreeNodeConstantOperand,
                        h = Self::__construct_node_move::<MachineRepresentation, *mut MachineRepresentation>(
                            this, __args2, __args2_2
                        )
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
                            __tree_node_base,
                        >(UniquePtrMachineRepresentationTreeNodeConstantOperand::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrMachineRepresentationTreeNodeConstantOperand::release(&raw mut h);
                    inserted = true;
                }
                PairMachineRepresentationValueTypeConstantOperand::with_u1(
                    __tree_iterator::<
                        ValueTypeConstantOperand,
                        *mut __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut MachineRepresentation,
                  __args2_2: *mut vector<ConstantOperand, allocator<ConstantOperand>>|
                  -> PairMachineRepresentationValueTypeConstantOperand {
                rt::scoped!(
                    UniquePtrMachineRepresentationTreeNodeConstantOperand,
                    h = Self::__construct_node_move::<MachineRepresentation, *mut MachineRepresentation>(
                        this, __args2, __args2_2
                    )
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    PairMachineRepresentationConstConstantOperand,
                    __map_value_compare<MachineRepresentation, PairMachineRepresentationConstConstantOperand, LessVoid>,
                    MachineRepresentation,
                    LazySynthThreeWayComparatorConstantOperandPair,
                >(
                    this,
                    __tree_node::<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>::__get_value(
                        UniquePtrMachineRepresentationTreeNodeConstantOperand::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
                            __tree_node_base,
                        >(UniquePtrMachineRepresentationTreeNodeConstantOperand::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrMachineRepresentationTreeNodeConstantOperand::release(&raw mut h);
                    inserted = true;
                }
                PairMachineRepresentationValueTypeConstantOperand::with_u1(
                    __tree_iterator::<
                        ValueTypeConstantOperand,
                        *mut __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
                    >::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }
}

impl TreeMachineRepresentation {
    #[inline]
    pub unsafe fn __emplace_unique_instruction_operand_value_type(
        this: *mut Self,
        __args: *mut pair<InstructionOperand, MachineRepresentation>,
    ) -> PairInstructionOperandValueTypeMachineRepresentation {
        __try_key_extraction_instruction_operand(move |__key: *const InstructionOperand, __args2: *mut pair<InstructionOperand, MachineRepresentation>| -> PairInstructionOperandValueTypeMachineRepresentation {
            let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<InstructionOperand, LazySynthThreeWayComparatorMachineRepresentation, CompareOperandModuloType, InstructionOperand>(this, __key);
            let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeMachineRepresentation>(*__child);
            let mut inserted = false;
            if (*__child).is_null() {
                rt::scoped!(unique_ptr_2<TreeNodeMachineRepresentation, __tree_node_destructor<allocator<TreeNodeMachineRepresentation>>>, h = Self::__construct_node_pair_move::<pair<InstructionOperand, MachineRepresentation>>(this, *__args2));
                Self::__insert_node_at(this, __parent, __child, __static_fancy_pointer_cast::<TreeNodeMachineRepresentation, __tree_node_base>(<unique_ptr_2<TreeNodeMachineRepresentation, __tree_node_destructor<allocator<TreeNodeMachineRepresentation>>>>::get(&raw const h)));
                r = <unique_ptr_2<TreeNodeMachineRepresentation, __tree_node_destructor<allocator<TreeNodeMachineRepresentation>>>>::release(&raw mut h);
                inserted = true;
            }
            PairInstructionOperandValueTypeMachineRepresentation::with_u1(__tree_iterator::<__value_type<InstructionOperand, MachineRepresentation>, *mut TreeNodeMachineRepresentation>::with_p(r), inserted)
        }, move |__args2: pair<InstructionOperand, MachineRepresentation>| -> PairInstructionOperandValueTypeMachineRepresentation {
            rt::scoped!(unique_ptr_2<TreeNodeMachineRepresentation, __tree_node_destructor<allocator<TreeNodeMachineRepresentation>>>, h = Self::__construct_node_pair_move::<pair<InstructionOperand, MachineRepresentation>>(this, __args2));
            let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<pair<InstructionOperand, MachineRepresentation>, LazySynthThreeWayComparatorMachineRepresentationPair, CompareOperandModuloType, InstructionOperand>(this, TreeNodeMachineRepresentation::__get_value(<unique_ptr_2<TreeNodeMachineRepresentation, __tree_node_destructor<allocator<TreeNodeMachineRepresentation>>>>::arrow(&raw const h)));
            let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeMachineRepresentation>(*__child);
            let mut inserted = false;
            if (*__child).is_null() {
                Self::__insert_node_at(this, __parent, __child, __static_fancy_pointer_cast::<TreeNodeMachineRepresentation, __tree_node_base>(<unique_ptr_2<TreeNodeMachineRepresentation, __tree_node_destructor<allocator<TreeNodeMachineRepresentation>>>>::get(&raw const h)));
                r = <unique_ptr_2<TreeNodeMachineRepresentation, __tree_node_destructor<allocator<TreeNodeMachineRepresentation>>>>::release(&raw mut h);
                inserted = true;
            }
            PairInstructionOperandValueTypeMachineRepresentation::with_u1(__tree_iterator::<__value_type<InstructionOperand, MachineRepresentation>, *mut TreeNodeMachineRepresentation>::with_p(r), inserted)
        }, __args)
    }
}

impl TreeInterpreterStateKey {
    #[inline]
    pub unsafe fn __emplace_unique_interpreter_state_key(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut InterpreterStateKey>,
        __args_3: tuple_0,
    ) -> PairInterpreterStateKey {
        __try_key_extraction_piecewise_construct_t_interpreter_state_key(
            move |__key: *const InterpreterStateKey,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut InterpreterStateKey>,
                  __args2_3: tuple_0|
                  -> PairInterpreterStateKey {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                    InterpreterStateKey,
                    MapValueCompareInterpreterStateKeyVoid,
                    InterpreterStateKey,
                    LazySynthThreeWayComparatorInterpreterStateKey,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeInterpreterStateKey>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeInterpreterStateKey, __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1_2<*mut InterpreterStateKey>, TreeNodeInterpreterStateKey>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeInterpreterStateKey, __tree_node_base>(<unique_ptr_2<
                            TreeNodeInterpreterStateKey,
                            __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeInterpreterStateKey,
                        __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairInterpreterStateKey::with_u1(
                    __tree_iterator::<
                        __value_type<InterpreterStateKey, InterpreterStateKey>,
                        *mut TreeNodeInterpreterStateKey,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1_2<*mut InterpreterStateKey>,
                  __args2_3: tuple_0|
                  -> PairInterpreterStateKey {
                rt::scoped!(unique_ptr_2<TreeNodeInterpreterStateKey, __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1_2<*mut InterpreterStateKey>, TreeNodeInterpreterStateKey>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                    pair<InterpreterStateKey, InterpreterStateKey>,
                    MapValueCompareInterpreterStateKeyVoid,
                    InterpreterStateKey,
                    LazySynthThreeWayComparatorInterpreterStateKeyPair,
                >(
                    this,
                    TreeNodeInterpreterStateKey::__get_value(<unique_ptr_2<
                        TreeNodeInterpreterStateKey,
                        __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeInterpreterStateKey>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeInterpreterStateKey, __tree_node_base>(<unique_ptr_2<
                            TreeNodeInterpreterStateKey,
                            __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeInterpreterStateKey,
                        __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairInterpreterStateKey::with_u1(
                    __tree_iterator::<
                        __value_type<InterpreterStateKey, InterpreterStateKey>,
                        *mut TreeNodeInterpreterStateKey,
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
            return std::ptr::null_mut::<TreeNodeInterpreterStateKey>();
        }
        rt::scoped!(unique_ptr_2<TreeNodeInterpreterStateKey, __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>>, new_node = __construct(TreeNodeInterpreterStateKey::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeInterpreterStateKey, TreeDeleterInterpreterStateKey>, left = <unique_ptr_2<TreeNodeInterpreterStateKey, TreeDeleterInterpreterStateKey>>::with_p_move(Self::__construct_from_tree_interpreter_state_key(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeInterpreterStateKey>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterInterpreterStateKey::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeInterpreterStateKey>)));
        let right = Self::__construct_from_tree_interpreter_state_key(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeInterpreterStateKey>((*__src).__right),
            __construct,
        );
        let new_node_ptr = <unique_ptr_2<
            TreeNodeInterpreterStateKey,
            __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>,
        >>::release(&raw mut new_node);
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<
            TreeNodeInterpreterStateKey,
            __tree_node_base,
        >(<unique_ptr_2<
            TreeNodeInterpreterStateKey,
            TreeDeleterInterpreterStateKey,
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
            move |__val: *const pair<InterpreterStateKey, InterpreterStateKey>| {
                Self::__construct_node_pair(this, __val)
            },
        )
    }
}

impl TreeI8Array {
    #[inline]
    pub unsafe fn __emplace_unique_shuffle_key(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut ShuffleKey>,
        __args_3: tuple_0,
    ) -> pair<TreeIteratorI8, bool> {
        __try_key_extraction_piecewise_construct_t_shuffle_key(
            move |__key: *const ShuffleKey,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut ShuffleKey>,
                  __args2_3: tuple_0|
                  -> pair<TreeIteratorI8, bool> {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                    ShuffleKey,
                    MapValueCompareI8ArrayVoid,
                    ShuffleKey,
                    LazySynthThreeWayComparatorI8Array,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8Array>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI8Array, __tree_node_destructor<allocator<TreeNodeI8Array>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1_2<*mut ShuffleKey>, TreeNodeI8Array>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI8Array, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI8Array,
                            __tree_node_destructor<allocator<TreeNodeI8Array>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI8Array, __tree_node_destructor<allocator<TreeNodeI8Array>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                pair::<TreeIteratorI8, bool>::with_u1(TreeIteratorI8::with_p(r), inserted)
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1_2<*mut ShuffleKey>,
                  __args2_3: tuple_0|
                  -> pair<TreeIteratorI8, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeI8Array, __tree_node_destructor<allocator<TreeNodeI8Array>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1_2<*mut ShuffleKey>, TreeNodeI8Array>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                    pair<ShuffleKey, array<i8, 16>>,
                    MapValueCompareI8ArrayVoid,
                    ShuffleKey,
                    LazySynthThreeWayComparatorI8ArrayPair,
                >(
                    this,
                    TreeNodeI8Array::__get_value(<unique_ptr_2<
                        TreeNodeI8Array,
                        __tree_node_destructor<allocator<TreeNodeI8Array>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8Array>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI8Array, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI8Array,
                            __tree_node_destructor<allocator<TreeNodeI8Array>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI8Array, __tree_node_destructor<allocator<TreeNodeI8Array>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                pair::<TreeIteratorI8, bool>::with_u1(TreeIteratorI8::with_p(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }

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
                __static_fancy_pointer_cast::<TreeNodeI8Array, __tree_node_base>(<unique_ptr_2<
                    TreeNodeI8Array,
                    __tree_node_destructor<allocator<TreeNodeI8Array>>,
                >>::release(
                    &mut rt::scoped(Self::__construct_node_pair(this, __first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8Array>(__tree_max(
            __static_fancy_pointer_cast::<TreeNodeI8Array, __tree_node_base>(Self::__root::<TreeNodeI8Array>(this)),
        ));
        while __first != __last {
            __try_key_extraction_shuffle_key(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const ShuffleKey, __val: *const pair<ShuffleKey, array<i8, 16>>| {
                        if (*Self::value_comp_mut(this)).call_y(TreeNodeI8Array::__get_value(*max_node), *__key) {
                            // __key > __max_node
                            rt::scoped!(unique_ptr_2<TreeNodeI8Array, __tree_node_destructor<allocator<TreeNodeI8Array>>>, nd = Self::__construct_node_pair(this, __val));
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<TreeNodeI8Array, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<TreeNodeI8Array, __tree_node_base>(<unique_ptr_2<
                                    TreeNodeI8Array,
                                    __tree_node_destructor<allocator<TreeNodeI8Array>>,
                                >>::get(
                                    &raw const nd
                                )),
                            );
                            *max_node = <unique_ptr_2<
                                TreeNodeI8Array,
                                __tree_node_destructor<allocator<TreeNodeI8Array>>,
                            >>::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                                ShuffleKey,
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
                                    __static_fancy_pointer_cast::<TreeNodeI8Array, __tree_node_base>(<unique_ptr_2<
                                        TreeNodeI8Array,
                                        __tree_node_destructor<allocator<TreeNodeI8Array>>,
                                    >>::release(
                                        &raw mut nd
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
                        if (*Self::value_comp_mut(this)).call(
                            TreeNodeI8Array::__get_value(*max_node),
                            TreeNodeI8Array::__get_value(<unique_ptr_2<
                                TreeNodeI8Array,
                                __tree_node_destructor<allocator<TreeNodeI8Array>>,
                            >>::arrow(&raw const nd)),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<TreeNodeI8Array, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<TreeNodeI8Array, __tree_node_base>(<unique_ptr_2<
                                    TreeNodeI8Array,
                                    __tree_node_destructor<allocator<TreeNodeI8Array>>,
                                >>::get(
                                    &raw const nd
                                )),
                            );
                            *max_node = <unique_ptr_2<
                                TreeNodeI8Array,
                                __tree_node_destructor<allocator<TreeNodeI8Array>>,
                            >>::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                                pair<ShuffleKey, array<i8, 16>>,
                                MapValueCompareI8ArrayVoid,
                                ShuffleKey,
                                LazySynthThreeWayComparatorI8ArrayPair,
                            >(
                                this,
                                TreeNodeI8Array::__get_value(<unique_ptr_2<
                                    TreeNodeI8Array,
                                    __tree_node_destructor<allocator<TreeNodeI8Array>>,
                                >>::arrow(&raw const nd)),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<TreeNodeI8Array, __tree_node_base>(<unique_ptr_2<
                                        TreeNodeI8Array,
                                        __tree_node_destructor<allocator<TreeNodeI8Array>>,
                                    >>::release(
                                        &raw mut nd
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
    pub unsafe fn __emplace_unique_string_basic_string_length_then_lex(
        this: *mut Self,
        __args: *mut string,
    ) -> PairStringTreeIterator {
        __try_key_extraction_string_move(
            move |__key: *const string, __args2: *mut string| -> PairStringTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                    string,
                    __lazy_synth_three_way_comparator_2<LengthThenLex, string>,
                    LengthThenLex,
                    string,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(UniquePtrStringTreeNode, h = Self::__construct_node_5::<*mut string>(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                            UniquePtrStringTreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrStringTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairStringTreeIterator::with_u1(
                    __tree_iterator::<string, *mut __tree_node<string, string>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut string| -> PairStringTreeIterator {
                rt::scoped!(UniquePtrStringTreeNode, h = Self::__construct_node_5::<*mut string>(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                    string,
                    __lazy_synth_three_way_comparator_2<LengthThenLex, string>,
                    LengthThenLex,
                    string,
                >(
                    this,
                    __tree_node::<string, string>::__get_value(UniquePtrStringTreeNode::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                            UniquePtrStringTreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrStringTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairStringTreeIterator::with_u1(
                    __tree_iterator::<string, *mut __tree_node<string, string>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_string_tree_const_iterator(
        this: *mut Self,
        mut __first: __tree_const_iterator<string, *mut __tree_node<string, string>>,
        __last: __tree_const_iterator<string, *mut __tree_node<string, string>>,
    ) {
        if eq_tree_const_iterator::<string, __tree_node<string, string>>(__first, __last) {
            return;
        }
        if Self::__root::<__tree_node<string, string>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                    UniquePtrStringTreeNode::release(
                        &mut rt::scoped(Self::__construct_node_5::<*const string>(
                            this,
                            __tree_const_iterator::<string, *mut __tree_node<string, string>>::deref::<string>(
                                &raw const __first,
                            ),
                        ))
                        .0,
                    ),
                ),
            );
            __tree_const_iterator::<string, *mut __tree_node<string, string>>::inc(&raw mut __first);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(__tree_max(
            __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(Self::__root::<
                __tree_node<string, string>,
            >(this)),
        ));
        while ne_tree_const_iterator::<string, __tree_node<string, string>>(__first, __last) {
            crate::lib::utility::__try_key_extraction_string(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const string, __val: *const string| {
                        if (*Self::value_comp_mut(this))
                            .call(__tree_node::<string, string>::__get_value(*max_node), __key)
                        {
                            // __key > __max_node
                            rt::scoped!(
                                UniquePtrStringTreeNode,
                                nd = Self::__construct_node_5::<*const string>(this, __val)
                            );
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                                    UniquePtrStringTreeNode::get(&raw const nd),
                                ),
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
                                rt::scoped!(
                                    UniquePtrStringTreeNode,
                                    nd = Self::__construct_node_5::<*const string>(this, __val)
                                );
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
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
                        rt::scoped!(
                            UniquePtrStringTreeNode,
                            nd = Self::__construct_node_5::<*const string>(this, __val)
                        );
                        if (*Self::value_comp_mut(this)).call(
                            __tree_node::<string, string>::__get_value(*max_node),
                            __tree_node::<string, string>::__get_value(UniquePtrStringTreeNode::arrow(&raw const nd)),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                                    UniquePtrStringTreeNode::get(&raw const nd),
                                ),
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
                                __tree_node::<string, string>::__get_value(UniquePtrStringTreeNode::arrow(
                                    &raw const nd,
                                )),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                                        UniquePtrStringTreeNode::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                __tree_const_iterator::<string, *mut __tree_node<string, string>>::deref::<string>(&raw const __first),
            );
            __tree_const_iterator::<string, *mut __tree_node<string, string>>::inc(&raw mut __first);
        }
    }
}

impl TreeU8 {
    #[inline]
    pub unsafe fn __emplace_unique_u8(this: *mut Self, __args: *const u8) -> PairU8TreeIterator {
        __try_key_extraction_u8(
            move |__key: *const u8, __args2: *const u8| -> PairU8TreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<u8>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(UniquePtrU8TreeNode, h = Self::__construct_node_2(this, *__args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<u8>, __tree_node_base>(UniquePtrU8TreeNode::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrU8TreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairU8TreeIterator::with_u1(__tree_iterator::<u8, *mut __tree_node_2<u8>>::with_p(r), inserted)
            },
            move |__args2: u8| -> PairU8TreeIterator {
                rt::scoped!(UniquePtrU8TreeNode, h = Self::__construct_node_2(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(
                    this,
                    <__tree_node_2<u8>>::__get_value(UniquePtrU8TreeNode::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<u8>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<u8>, __tree_node_base>(UniquePtrU8TreeNode::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrU8TreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairU8TreeIterator::with_u1(__tree_iterator::<u8, *mut __tree_node_2<u8>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl TreeU32U32Allocator {
    #[inline]
    pub unsafe fn __emplace_unique_u32_move(this: *mut Self, __args: *mut u32) -> PairU32TreeIterator {
        __try_key_extraction_u32_move::<u32>(
            move |__key: *const u32, __args2: *mut u32| -> PairU32TreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<u32>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrU32TreeNodeAllocator,
                        h = Self::__construct_node::<__tree_node_2<u32>, u32>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_node_base>(
                            UniquePtrU32TreeNodeAllocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrU32TreeNodeAllocator::release(&raw mut h);
                    inserted = true;
                }
                PairU32TreeIterator::with_u1(__tree_iterator::<u32, *mut __tree_node_2<u32>>::with_p(r), inserted)
            },
            move |__args2: u32| -> PairU32TreeIterator {
                rt::scoped!(
                    UniquePtrU32TreeNodeAllocator,
                    h = Self::__construct_node::<__tree_node_2<u32>, u32>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(
                    this,
                    <__tree_node_2<u32>>::__get_value(UniquePtrU32TreeNodeAllocator::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<u32>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_node_base>(
                            UniquePtrU32TreeNodeAllocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrU32TreeNodeAllocator::release(&raw mut h);
                    inserted = true;
                }
                PairU32TreeIterator::with_u1(__tree_iterator::<u32, *mut __tree_node_2<u32>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl TreeU64 {
    #[inline]
    pub unsafe fn __emplace_unique_u64(this: *mut Self, __args: *const u64) -> PairU64TreeIterator {
        __try_key_extraction_u64(
            move |__key: *const u64, __args2: *const u64| -> PairU64TreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<u64, u64>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrU64,
                        h = Self::__construct_node::<__tree_node<u64, u64>, *const u64>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<u64, u64>, __tree_node_base>(UniquePtrU64::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrU64::release(&raw mut h);
                    inserted = true;
                }
                PairU64TreeIterator::with_u1(__tree_iterator::<u64, *mut __tree_node<u64, u64>>::with_p(r), inserted)
            },
            move |__args2: u64| -> PairU64TreeIterator {
                rt::scoped!(
                    UniquePtrU64,
                    h = Self::__construct_node::<__tree_node<u64, u64>, *const u64>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(
                    this,
                    __tree_node::<u64, u64>::__get_value(UniquePtrU64::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<u64, u64>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<u64, u64>, __tree_node_base>(UniquePtrU64::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrU64::release(&raw mut h);
                    inserted = true;
                }
                PairU64TreeIterator::with_u1(__tree_iterator::<u64, *mut __tree_node<u64, u64>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl TreeUsizeUsize {
    #[inline]
    pub unsafe fn __emplace_unique_usize_move(this: *mut Self, __args: *mut usize) -> PairUsizeTreeIterator {
        __try_key_extraction_usize(
            move |__key: *const usize, __args2: *mut usize| -> PairUsizeTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<usize, usize>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrUsizeTreeNodeAllocator,
                        h = Self::__construct_node::<__tree_node<usize, usize>, usize>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(
                            UniquePtrUsizeTreeNodeAllocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrUsizeTreeNodeAllocator::release(&raw mut h);
                    inserted = true;
                }
                PairUsizeTreeIterator::with_u1(
                    __tree_iterator::<usize, *mut __tree_node<usize, usize>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: usize| -> PairUsizeTreeIterator {
                rt::scoped!(
                    UniquePtrUsizeTreeNodeAllocator,
                    h = Self::__construct_node::<__tree_node<usize, usize>, usize>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(
                    this,
                    __tree_node::<usize, usize>::__get_value(UniquePtrUsizeTreeNodeAllocator::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<usize, usize>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(
                            UniquePtrUsizeTreeNodeAllocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrUsizeTreeNodeAllocator::release(&raw mut h);
                    inserted = true;
                }
                PairUsizeTreeIterator::with_u1(
                    __tree_iterator::<usize, *mut __tree_node<usize, usize>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_usize_ptr(this: *mut Self, mut __first: *const usize, __last: *const usize) {
        if __first == __last {
            return;
        }
        if Self::__root::<__tree_node<usize, usize>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(
                    UniquePtrUsizeTreeNodeAllocator::release(
                        &mut rt::scoped(Self::__construct_node::<__tree_node<usize, usize>, *const usize>(
                            this, *__first,
                        ))
                        .0,
                    ),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<usize, usize>>(__tree_max(
            __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(Self::__root::<
                __tree_node<usize, usize>,
            >(this)),
        ));
        while __first != __last {
            utility::__try_key_extraction_usize(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const usize, __val: *const usize| {
                        if (*Self::value_comp_mut(this))
                            .call(*__tree_node::<usize, usize>::__get_value(*max_node), *__key)
                        {
                            // __key > __max_node
                            rt::scoped!(
                                UniquePtrUsizeTreeNodeAllocator,
                                nd = Self::__construct_node::<__tree_node<usize, usize>, *const usize>(this, *__val)
                            );
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(
                                    UniquePtrUsizeTreeNodeAllocator::get(&raw const nd),
                                ),
                            );
                            *max_node = UniquePtrUsizeTreeNodeAllocator::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(
                                    UniquePtrUsizeTreeNodeAllocator,
                                    nd =
                                        Self::__construct_node::<__tree_node<usize, usize>, *const usize>(this, *__val)
                                );
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(
                                        UniquePtrUsizeTreeNodeAllocator::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: usize| {
                        rt::scoped!(
                            UniquePtrUsizeTreeNodeAllocator,
                            nd = Self::__construct_node::<__tree_node<usize, usize>, *const usize>(this, __val)
                        );
                        if (*Self::value_comp_mut(this)).call(
                            *__tree_node::<usize, usize>::__get_value(*max_node),
                            *__tree_node::<usize, usize>::__get_value(UniquePtrUsizeTreeNodeAllocator::arrow(
                                &raw const nd,
                            )),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(
                                    UniquePtrUsizeTreeNodeAllocator::get(&raw const nd),
                                ),
                            );
                            *max_node = UniquePtrUsizeTreeNodeAllocator::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_4(
                                this,
                                __tree_node::<usize, usize>::__get_value(UniquePtrUsizeTreeNodeAllocator::arrow(
                                    &raw const nd,
                                )),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(
                                        UniquePtrUsizeTreeNodeAllocator::release(&raw mut nd),
                                    ),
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

    pub unsafe fn __erase_unique_usize(this: *mut Self, __k: *const usize) -> usize {
        let i = Self::find_mut::<usize, __tree_node<usize, usize>, (), ()>(this, __k);
        if eq::<usize, __tree_node<usize, usize>>(i, Self::end_mut::<__tree_node<usize, usize>>(this)) {
            return 0;
        }
        Self::erase::<__tree_node<usize, usize>, allocator<__tree_node<usize, usize>>>(
            this,
            __tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::from___tree_iterator(i),
        );
        1
    }
}

impl TreeU16 {
    #[inline]
    pub unsafe fn __emplace_unique_u16(this: *mut Self, __args: *const u16) -> PairU16TreeIterator {
        __try_key_extraction_u16(
            move |__key: *const u16, __args2: *const u16| -> PairU16TreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<u16>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(UniquePtrU16Allocator, h = Self::__construct_node_2(this, *__args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<u16>, __tree_node_base>(
                            UniquePtrU16Allocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrU16Allocator::release(&raw mut h);
                    inserted = true;
                }
                PairU16TreeIterator::with_u1(__tree_iterator::<u16, *mut __tree_node_2<u16>>::with_p(r), inserted)
            },
            move |__args2: u16| -> PairU16TreeIterator {
                rt::scoped!(UniquePtrU16Allocator, h = Self::__construct_node_2(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(
                    this,
                    <__tree_node_2<u16>>::__get_value(UniquePtrU16Allocator::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<u16>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<u16>, __tree_node_base>(
                            UniquePtrU16Allocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrU16Allocator::release(&raw mut h);
                    inserted = true;
                }
                PairU16TreeIterator::with_u1(__tree_iterator::<u16, *mut __tree_node_2<u16>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl TreeNormalPage {
    #[inline]
    pub unsafe fn __emplace_unique_normal_page(
        this: *mut Self,
        __args: *mut *mut NormalPage,
    ) -> PairNormalPageTreeIterator {
        __try_key_extraction_normal_page(
            move |__key: *const *mut NormalPage, __args2: *mut *mut NormalPage| -> PairNormalPageTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *mut NormalPage,
                    LessVoid,
                    *mut NormalPage,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut NormalPage>,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*mut NormalPage, *mut NormalPage>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrNormalPage,
                        h = Self::__construct_node::<__tree_node<*mut NormalPage, *mut NormalPage>, *mut NormalPage>(
                            this, *__args2
                        )
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<*mut NormalPage, *mut NormalPage>, __tree_node_base>(
                            UniquePtrNormalPage::get(&raw const h),
                        ),
                    );
                    r = UniquePtrNormalPage::release(&raw mut h);
                    inserted = true;
                }
                PairNormalPageTreeIterator::with_u1(
                    __tree_iterator::<*mut NormalPage, *mut __tree_node<*mut NormalPage, *mut NormalPage>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut NormalPage| -> PairNormalPageTreeIterator {
                rt::scoped!(
                    UniquePtrNormalPage,
                    h = Self::__construct_node::<__tree_node<*mut NormalPage, *mut NormalPage>, *mut NormalPage>(
                        this, __args2
                    )
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *mut NormalPage,
                    LessVoid,
                    *mut NormalPage,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut NormalPage>,
                >(
                    this,
                    __tree_node::<*mut NormalPage, *mut NormalPage>::__get_value(UniquePtrNormalPage::arrow(
                        &raw const h,
                    )),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*mut NormalPage, *mut NormalPage>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<*mut NormalPage, *mut NormalPage>, __tree_node_base>(
                            UniquePtrNormalPage::get(&raw const h),
                        ),
                    );
                    r = UniquePtrNormalPage::release(&raw mut h);
                    inserted = true;
                }
                PairNormalPageTreeIterator::with_u1(
                    __tree_iterator::<*mut NormalPage, *mut __tree_node<*mut NormalPage, *mut NormalPage>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

impl TreeSmi {
    #[inline]
    pub unsafe fn __emplace_unique_smi(this: *mut Self, __args: *mut TaggedSmi) -> PairSmiTreeIterator {
        __try_key_extraction_smi(
            move |__key: *const TaggedSmi, __args2: *mut TaggedSmi| -> PairSmiTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    TaggedSmi,
                    LessVoid,
                    TaggedSmi,
                    __lazy_synth_three_way_comparator_2<LessVoid, TaggedSmi>,
                >(this, __key);
                let mut r =
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node<TaggedSmi, TaggedSmi>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrSmi,
                        h = Self::__construct_node::<__tree_node<TaggedSmi, TaggedSmi>, TaggedSmi>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<TaggedSmi, TaggedSmi>, __tree_node_base>(
                            UniquePtrSmi::get(&raw const h),
                        ),
                    );
                    r = UniquePtrSmi::release(&raw mut h);
                    inserted = true;
                }
                PairSmiTreeIterator::with_u1(
                    __tree_iterator::<TaggedSmi, *mut __tree_node<TaggedSmi, TaggedSmi>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: TaggedSmi| -> PairSmiTreeIterator {
                rt::scoped!(
                    UniquePtrSmi,
                    h = Self::__construct_node::<__tree_node<TaggedSmi, TaggedSmi>, TaggedSmi>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    TaggedSmi,
                    LessVoid,
                    TaggedSmi,
                    __lazy_synth_three_way_comparator_2<LessVoid, TaggedSmi>,
                >(
                    this,
                    __tree_node::<TaggedSmi, TaggedSmi>::__get_value(UniquePtrSmi::arrow(&raw const h)),
                );
                let mut r =
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node<TaggedSmi, TaggedSmi>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<TaggedSmi, TaggedSmi>, __tree_node_base>(
                            UniquePtrSmi::get(&raw const h),
                        ),
                    );
                    r = UniquePtrSmi::release(&raw mut h);
                    inserted = true;
                }
                PairSmiTreeIterator::with_u1(
                    __tree_iterator::<TaggedSmi, *mut __tree_node<TaggedSmi, TaggedSmi>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

impl __tree<InstructionOperand, CompareOperandModuloType, allocator<InstructionOperand>> {
    #[inline]
    pub unsafe fn __emplace_unique_instruction_operand(
        this: *mut Self,
        __args: *const InstructionOperand,
    ) -> PairInstructionOperandTreeIterator {
        crate::lib::utility::__try_key_extraction_instruction_operand::<InstructionOperand>(
            move |__key: *const InstructionOperand,
                  __args2: *const InstructionOperand|
                  -> PairInstructionOperandTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                    InstructionOperand,
                    __lazy_synth_three_way_comparator_2<CompareOperandModuloType, InstructionOperand>,
                    CompareOperandModuloType,
                    InstructionOperand,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<InstructionOperand, InstructionOperand>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrInstructionOperandAllocator,
                        h = Self::__construct_node::<
                            __tree_node<InstructionOperand, InstructionOperand>,
                            *const InstructionOperand,
                        >(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<InstructionOperand, InstructionOperand>,
                            __tree_node_base,
                        >(UniquePtrInstructionOperandAllocator::get(&raw const h)),
                    );
                    r = UniquePtrInstructionOperandAllocator::release(&raw mut h);
                    inserted = true;
                }
                PairInstructionOperandTreeIterator::with_u1(__tree_iterator::<InstructionOperand, *mut __tree_node<InstructionOperand, InstructionOperand>>::with_p(r), inserted)
            },
            move |__args2: InstructionOperand| -> PairInstructionOperandTreeIterator {
                rt::scoped!(
                    UniquePtrInstructionOperandAllocator,
                    h = Self::__construct_node::<
                        __tree_node<InstructionOperand, InstructionOperand>,
                        *const InstructionOperand,
                    >(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                    InstructionOperand,
                    __lazy_synth_three_way_comparator_2<CompareOperandModuloType, InstructionOperand>,
                    CompareOperandModuloType,
                    InstructionOperand,
                >(
                    this,
                    __tree_node::<InstructionOperand, InstructionOperand>::__get_value(
                        UniquePtrInstructionOperandAllocator::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<InstructionOperand, InstructionOperand>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<InstructionOperand, InstructionOperand>,
                            __tree_node_base,
                        >(UniquePtrInstructionOperandAllocator::get(&raw const h)),
                    );
                    r = UniquePtrInstructionOperandAllocator::release(&raw mut h);
                    inserted = true;
                }
                PairInstructionOperandTreeIterator::with_u1(__tree_iterator::<InstructionOperand, *mut __tree_node<InstructionOperand, InstructionOperand>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl TreeOpIndexAllocator {
    #[inline]
    pub unsafe fn __emplace_unique_op_index(this: *mut Self, __args: *const OpIndex) -> PairOpIndexTreeIterator {
        __try_key_extraction_op_index::<OpIndex>(
            move |__key: *const OpIndex, __args2: *const OpIndex| -> PairOpIndexTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                    OpIndex,
                    LessVoid,
                    OpIndex,
                    __lazy_synth_three_way_comparator_2<LessVoid, OpIndex>,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<OpIndex>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrOpIndexTreeNodeAllocator,
                        h = Self::__construct_node::<__tree_node_2<OpIndex>, *const OpIndex>(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<OpIndex>, __tree_node_base>(
                            UniquePtrOpIndexTreeNodeAllocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrOpIndexTreeNodeAllocator::release(&raw mut h);
                    inserted = true;
                }
                PairOpIndexTreeIterator::with_u1(
                    __tree_iterator::<OpIndex, *mut __tree_node_2<OpIndex>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: OpIndex| -> PairOpIndexTreeIterator {
                rt::scoped!(
                    UniquePtrOpIndexTreeNodeAllocator,
                    h = Self::__construct_node::<__tree_node_2<OpIndex>, *const OpIndex>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                    OpIndex,
                    LessVoid,
                    OpIndex,
                    __lazy_synth_three_way_comparator_2<LessVoid, OpIndex>,
                >(
                    this,
                    <__tree_node_2<OpIndex>>::__get_value(UniquePtrOpIndexTreeNodeAllocator::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<OpIndex>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<OpIndex>, __tree_node_base>(
                            UniquePtrOpIndexTreeNodeAllocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrOpIndexTreeNodeAllocator::release(&raw mut h);
                    inserted = true;
                }
                PairOpIndexTreeIterator::with_u1(
                    __tree_iterator::<OpIndex, *mut __tree_node_2<OpIndex>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_op_index(this: *mut Self, mut __first: *const OpIndex, __last: *const OpIndex) {
        if __first == __last {
            return;
        }
        if Self::__root::<__tree_node_2<OpIndex>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<__tree_node_2<OpIndex>, __tree_node_base>(
                    UniquePtrOpIndexTreeNodeAllocator::release(
                        &mut rt::scoped(Self::__construct_node::<__tree_node_2<OpIndex>, *const OpIndex>(
                            this, *__first,
                        ))
                        .0,
                    ),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<OpIndex>>(__tree_max(
            __static_fancy_pointer_cast::<__tree_node_2<OpIndex>, __tree_node_base>(Self::__root::<
                __tree_node_2<OpIndex>,
            >(this)),
        ));
        while __first != __last {
            utility::__try_key_extraction_op_index(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const OpIndex, __val: *const OpIndex| {
                        if (*Self::value_comp_mut(this)).call(*<__tree_node_2<OpIndex>>::__get_value(*max_node), *__key)
                        {
                            // __key > __max_node
                            rt::scoped!(
                                UniquePtrOpIndexTreeNodeAllocator,
                                nd = Self::__construct_node::<__tree_node_2<OpIndex>, *const OpIndex>(this, *__val)
                            );
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<__tree_node_2<OpIndex>, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<__tree_node_2<OpIndex>, __tree_node_base>(
                                    UniquePtrOpIndexTreeNodeAllocator::get(&raw const nd),
                                ),
                            );
                            *max_node = UniquePtrOpIndexTreeNodeAllocator::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                                OpIndex,
                                LessVoid,
                                OpIndex,
                                __lazy_synth_three_way_comparator_2<LessVoid, OpIndex>,
                            >(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(
                                    UniquePtrOpIndexTreeNodeAllocator,
                                    nd = Self::__construct_node::<__tree_node_2<OpIndex>, *const OpIndex>(this, *__val)
                                );
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<__tree_node_2<OpIndex>, __tree_node_base>(
                                        UniquePtrOpIndexTreeNodeAllocator::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: OpIndex| {
                        rt::scoped!(
                            UniquePtrOpIndexTreeNodeAllocator,
                            nd = Self::__construct_node::<__tree_node_2<OpIndex>, *const OpIndex>(this, __val)
                        );
                        if (*Self::value_comp_mut(this)).call(
                            *<__tree_node_2<OpIndex>>::__get_value(*max_node),
                            *<__tree_node_2<OpIndex>>::__get_value(UniquePtrOpIndexTreeNodeAllocator::arrow(
                                &raw const nd,
                            )),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<__tree_node_2<OpIndex>, __tree_end_node>(*max_node),
                                &raw mut (**max_node).__right,
                                __static_fancy_pointer_cast::<__tree_node_2<OpIndex>, __tree_node_base>(
                                    UniquePtrOpIndexTreeNodeAllocator::get(&raw const nd),
                                ),
                            );
                            *max_node = UniquePtrOpIndexTreeNodeAllocator::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                                OpIndex,
                                LessVoid,
                                OpIndex,
                                __lazy_synth_three_way_comparator_2<LessVoid, OpIndex>,
                            >(
                                this,
                                <__tree_node_2<OpIndex>>::__get_value(UniquePtrOpIndexTreeNodeAllocator::arrow(
                                    &raw const nd,
                                )),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<__tree_node_2<OpIndex>, __tree_node_base>(
                                        UniquePtrOpIndexTreeNodeAllocator::release(&raw mut nd),
                                    ),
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

impl TreeNodeNodeAllocator_2 {
    #[inline]
    pub unsafe fn __emplace_unique_node(this: *mut Self, __args: *const *mut Node) -> PairNodeTreeIterator_2 {
        __try_key_extraction_node(
            move |__key: *const *mut Node, __args2: *const *mut Node| -> PairNodeTreeIterator_2 {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *mut Node,
                    LessVoid,
                    *mut Node,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
                >(this, __key);
                let mut r =
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut Node, *mut Node>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrNodeTreeNodeAllocator_2,
                        h = Self::__construct_node::<__tree_node<*mut Node, *mut Node>, *const *mut Node>(
                            this, *__args2
                        )
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<*mut Node, *mut Node>, __tree_node_base>(
                            UniquePtrNodeTreeNodeAllocator_2::get(&raw const h),
                        ),
                    );
                    r = UniquePtrNodeTreeNodeAllocator_2::release(&raw mut h);
                    inserted = true;
                }
                PairNodeTreeIterator_2::with_u1(
                    __tree_iterator::<*mut Node, *mut __tree_node<*mut Node, *mut Node>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut Node| -> PairNodeTreeIterator_2 {
                rt::scoped!(
                    UniquePtrNodeTreeNodeAllocator_2,
                    h = Self::__construct_node::<__tree_node<*mut Node, *mut Node>, *const *mut Node>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *mut Node,
                    LessVoid,
                    *mut Node,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
                >(
                    this,
                    __tree_node::<*mut Node, *mut Node>::__get_value(UniquePtrNodeTreeNodeAllocator_2::arrow(
                        &raw const h,
                    )),
                );
                let mut r =
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut Node, *mut Node>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<*mut Node, *mut Node>, __tree_node_base>(
                            UniquePtrNodeTreeNodeAllocator_2::get(&raw const h),
                        ),
                    );
                    r = UniquePtrNodeTreeNodeAllocator_2::release(&raw mut h);
                    inserted = true;
                }
                PairNodeTreeIterator_2::with_u1(
                    __tree_iterator::<*mut Node, *mut __tree_node<*mut Node, *mut Node>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

impl TreeVoid {
    #[inline]
    pub unsafe fn __emplace_unique_void_move(this: *mut Self, __args: *mut *mut rt::c_void) -> PairVoidTreeIterator {
        __try_key_extraction_void_move(
            move |__key: *const *mut rt::c_void, __args2: *mut *mut rt::c_void| -> PairVoidTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *mut rt::c_void,
                    LessVoid,
                    *mut rt::c_void,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut rt::c_void>,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*mut rt::c_void, *mut rt::c_void>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrVoidTreeNode,
                        h = Self::__construct_node::<__tree_node<*mut rt::c_void, *mut rt::c_void>, *mut rt::c_void>(
                            this, *__args2
                        )
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<*mut rt::c_void, *mut rt::c_void>, __tree_node_base>(
                            UniquePtrVoidTreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrVoidTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairVoidTreeIterator::with_u1(
                    __tree_iterator::<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut rt::c_void| -> PairVoidTreeIterator {
                rt::scoped!(
                    UniquePtrVoidTreeNode,
                    h = Self::__construct_node::<__tree_node<*mut rt::c_void, *mut rt::c_void>, *mut rt::c_void>(
                        this, __args2
                    )
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *mut rt::c_void,
                    LessVoid,
                    *mut rt::c_void,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut rt::c_void>,
                >(
                    this,
                    __tree_node::<*mut rt::c_void, *mut rt::c_void>::__get_value(UniquePtrVoidTreeNode::arrow(
                        &raw const h,
                    )),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*mut rt::c_void, *mut rt::c_void>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node<*mut rt::c_void, *mut rt::c_void>, __tree_node_base>(
                            UniquePtrVoidTreeNode::get(&raw const h),
                        ),
                    );
                    r = UniquePtrVoidTreeNode::release(&raw mut h);
                    inserted = true;
                }
                PairVoidTreeIterator::with_u1(
                    __tree_iterator::<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_void(
        this: *mut Self,
        mut __first: *const *mut rt::c_void,
        __last: *const *mut rt::c_void,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__tree_node<*mut rt::c_void, *mut rt::c_void>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<__tree_node<*mut rt::c_void, *mut rt::c_void>, __tree_node_base>(
                    UniquePtrVoidTreeNode::release(
                        &mut rt::scoped(Self::__construct_node::<
                            __tree_node<*mut rt::c_void, *mut rt::c_void>,
                            *const *mut rt::c_void,
                        >(this, *__first))
                        .0,
                    ),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut rt::c_void, *mut rt::c_void>>(
            __tree_max(__static_fancy_pointer_cast::<__tree_node<*mut rt::c_void, *mut rt::c_void>, __tree_node_base>(
                Self::__root::<__tree_node<*mut rt::c_void, *mut rt::c_void>>(this),
            )),
        );
        while __first != __last {
            __try_key_extraction_void(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const *mut rt::c_void, __val: *const *mut rt::c_void| {
                        if (*Self::value_comp_mut(this))
                            .call(*__tree_node::<*mut rt::c_void, *mut rt::c_void>::__get_value(*max_node), *__key)
                        {
                            // __key > __max_node
                            rt::scoped!(
                                UniquePtrVoidTreeNode,
                                nd = Self::__construct_node::<
                                    __tree_node<*mut rt::c_void, *mut rt::c_void>,
                                    *const *mut rt::c_void,
                                >(this, *__val)
                            );
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<
                                    __tree_node<*mut rt::c_void, *mut rt::c_void>,
                                    __tree_end_node,
                                >(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<
                                    __tree_node<*mut rt::c_void, *mut rt::c_void>,
                                    __tree_node_base,
                                >(UniquePtrVoidTreeNode::get(&raw const nd)),
                            );
                            *max_node = UniquePtrVoidTreeNode::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                                *mut rt::c_void,
                                LessVoid,
                                *mut rt::c_void,
                                __lazy_synth_three_way_comparator_2<LessVoid, *mut rt::c_void>,
                            >(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(
                                    UniquePtrVoidTreeNode,
                                    nd = Self::__construct_node::<
                                        __tree_node<*mut rt::c_void, *mut rt::c_void>,
                                        *const *mut rt::c_void,
                                    >(this, *__val)
                                );
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<
                                        __tree_node<*mut rt::c_void, *mut rt::c_void>,
                                        __tree_node_base,
                                    >(UniquePtrVoidTreeNode::release(&raw mut nd)),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: *mut rt::c_void| {
                        rt::scoped!(
                            UniquePtrVoidTreeNode,
                            nd = Self::__construct_node::<
                                __tree_node<*mut rt::c_void, *mut rt::c_void>,
                                *const *mut rt::c_void,
                            >(this, __val)
                        );
                        if (*Self::value_comp_mut(this)).call(
                            *__tree_node::<*mut rt::c_void, *mut rt::c_void>::__get_value(*max_node),
                            *__tree_node::<*mut rt::c_void, *mut rt::c_void>::__get_value(
                                UniquePtrVoidTreeNode::arrow(&raw const nd),
                            ),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<
                                    __tree_node<*mut rt::c_void, *mut rt::c_void>,
                                    __tree_end_node,
                                >(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<
                                    __tree_node<*mut rt::c_void, *mut rt::c_void>,
                                    __tree_node_base,
                                >(UniquePtrVoidTreeNode::get(&raw const nd)),
                            );
                            *max_node = UniquePtrVoidTreeNode::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                                *mut rt::c_void,
                                LessVoid,
                                *mut rt::c_void,
                                __lazy_synth_three_way_comparator_2<LessVoid, *mut rt::c_void>,
                            >(
                                this,
                                __tree_node::<*mut rt::c_void, *mut rt::c_void>::__get_value(
                                    UniquePtrVoidTreeNode::arrow(&raw const nd),
                                ),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<
                                        __tree_node<*mut rt::c_void, *mut rt::c_void>,
                                        __tree_node_base,
                                    >(UniquePtrVoidTreeNode::release(&raw mut nd)),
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

impl __tree<AddressRegion, StartAddressLess, allocator<AddressRegion>> {
    #[inline]
    pub unsafe fn __insert_range_unique_address_region(
        this: *mut Self,
        mut __first: *const AddressRegion,
        __last: *const AddressRegion,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__tree_node<AddressRegion, AddressRegion>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<__tree_node<AddressRegion, AddressRegion>, __tree_node_base>(
                    UniquePtrAddressRegion::release(
                        &mut rt::scoped(Self::__construct_node::<
                            __tree_node<AddressRegion, AddressRegion>,
                            *const AddressRegion,
                        >(this, *__first))
                        .0,
                    ),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<AddressRegion, AddressRegion>>(
            __tree_max(__static_fancy_pointer_cast::<__tree_node<AddressRegion, AddressRegion>, __tree_node_base>(
                Self::__root::<__tree_node<AddressRegion, AddressRegion>>(this),
            )),
        );
        while __first != __last {
            __try_key_extraction_address_region(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const AddressRegion, __val: *const AddressRegion| {
                        if (*Self::value_comp_mut(this))
                            .call(*__tree_node::<AddressRegion, AddressRegion>::__get_value(*max_node), *__key)
                        {
                            // __key > __max_node
                            rt::scoped!(
                                UniquePtrAddressRegion,
                                nd = Self::__construct_node::<
                                    __tree_node<AddressRegion, AddressRegion>,
                                    *const AddressRegion,
                                >(this, *__val)
                            );
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<__tree_node<AddressRegion, AddressRegion>, __tree_end_node>(
                                    *max_node,
                                ),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<
                                    __tree_node<AddressRegion, AddressRegion>,
                                    __tree_node_base,
                                >(UniquePtrAddressRegion::get(&raw const nd)),
                            );
                            *max_node = UniquePtrAddressRegion::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                                AddressRegion,
                                __lazy_synth_three_way_comparator_2<StartAddressLess, AddressRegion>,
                                StartAddressLess,
                                AddressRegion,
                            >(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(
                                    UniquePtrAddressRegion,
                                    nd = Self::__construct_node::<
                                        __tree_node<AddressRegion, AddressRegion>,
                                        *const AddressRegion,
                                    >(this, *__val)
                                );
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<
                                        __tree_node<AddressRegion, AddressRegion>,
                                        __tree_node_base,
                                    >(UniquePtrAddressRegion::release(&raw mut nd)),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: AddressRegion| {
                        rt::scoped!(
                            UniquePtrAddressRegion,
                            nd = Self::__construct_node::<
                                __tree_node<AddressRegion, AddressRegion>,
                                *const AddressRegion,
                            >(this, __val)
                        );
                        if (*Self::value_comp_mut(this)).call(
                            *__tree_node::<AddressRegion, AddressRegion>::__get_value(*max_node),
                            *__tree_node::<AddressRegion, AddressRegion>::__get_value(UniquePtrAddressRegion::arrow(
                                &raw const nd,
                            )),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<__tree_node<AddressRegion, AddressRegion>, __tree_end_node>(
                                    *max_node,
                                ),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<
                                    __tree_node<AddressRegion, AddressRegion>,
                                    __tree_node_base,
                                >(UniquePtrAddressRegion::get(&raw const nd)),
                            );
                            *max_node = UniquePtrAddressRegion::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                                AddressRegion,
                                __lazy_synth_three_way_comparator_2<StartAddressLess, AddressRegion>,
                                StartAddressLess,
                                AddressRegion,
                            >(
                                this,
                                __tree_node::<AddressRegion, AddressRegion>::__get_value(
                                    UniquePtrAddressRegion::arrow(&raw const nd),
                                ),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<
                                        __tree_node<AddressRegion, AddressRegion>,
                                        __tree_node_base,
                                    >(UniquePtrAddressRegion::release(&raw mut nd)),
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
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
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
            __try_key_extraction_position_table_entry(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const PositionTableEntry, __val: *const PositionTableEntry| {
                        if (*Self::value_comp_mut(this)).call(
                            *__tree_node::<PositionTableEntry, PositionTableEntry>::__get_value(*max_node),
                            *__key,
                        ) {
                            // __key > __max_node
                            rt::scoped!(
                                UniquePtrPositionTableEntry,
                                nd = Self::__construct_node::<
                                    __tree_node<PositionTableEntry, PositionTableEntry>,
                                    *const PositionTableEntry,
                                >(this, *__val)
                            );
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<
                                    __tree_node<PositionTableEntry, PositionTableEntry>,
                                    __tree_end_node,
                                >(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<
                                    __tree_node<PositionTableEntry, PositionTableEntry>,
                                    __tree_node_base,
                                >(UniquePtrPositionTableEntry::get(&raw const nd)),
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
                                        __tree_node<PositionTableEntry, PositionTableEntry>,
                                        *const PositionTableEntry,
                                    >(this, *__val)
                                );
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<
                                        __tree_node<PositionTableEntry, PositionTableEntry>,
                                        __tree_node_base,
                                    >(UniquePtrPositionTableEntry::release(
                                        &raw mut nd,
                                    )),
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
                                __tree_node<PositionTableEntry, PositionTableEntry>,
                                *const PositionTableEntry,
                            >(this, __val)
                        );
                        if (*Self::value_comp_mut(this)).call(
                            *__tree_node::<PositionTableEntry, PositionTableEntry>::__get_value(*max_node),
                            *__tree_node::<PositionTableEntry, PositionTableEntry>::__get_value(
                                UniquePtrPositionTableEntry::arrow(&raw const nd),
                            ),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<
                                    __tree_node<PositionTableEntry, PositionTableEntry>,
                                    __tree_end_node,
                                >(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<
                                    __tree_node<PositionTableEntry, PositionTableEntry>,
                                    __tree_node_base,
                                >(UniquePtrPositionTableEntry::get(&raw const nd)),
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
                                __tree_node::<PositionTableEntry, PositionTableEntry>::__get_value(
                                    UniquePtrPositionTableEntry::arrow(&raw const nd),
                                ),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<
                                        __tree_node<PositionTableEntry, PositionTableEntry>,
                                        __tree_node_base,
                                    >(UniquePtrPositionTableEntry::release(
                                        &raw mut nd,
                                    )),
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
            return std::ptr::null_mut::<__tree_node<string, string>>();
        }
        rt::scoped!(UniquePtrStringTreeNode, new_node = __construct(__tree_node::<string, string>::__get_value(__src)));
        rt::scoped!(
            unique_ptr_2<__tree_node<string, string>, TreeDeleterI8CharTraitsString>,
            left = <unique_ptr_2<__tree_node<string, string>, TreeDeleterI8CharTraitsString>>::with_p_move(
                Self::__construct_from_tree_string_less(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(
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
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(
                (*(__src as *mut __tree_node_base)).__right,
            ),
            __construct,
        );
        let new_node_ptr = UniquePtrStringTreeNode::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<
            __tree_node<string, string>,
            __tree_node_base,
        >(<unique_ptr_2<
            __tree_node<string, string>,
            TreeDeleterI8CharTraitsString,
        >>::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right =
            __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree_i8(
        this: *mut Self,
        __src: *mut __tree_node<string, string>,
    ) -> *mut __tree_node<string, string> {
        Self::__construct_from_tree_string_less(this, __src, move |__val: *const string| {
            Self::__construct_node_5::<*const string>(this, __val)
        })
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
            Self::destroy_with_nd::<__tree_node<string, string>, ()>(this, __dest);
            return std::ptr::null_mut::<__tree_node<string, string>>();
        }
        __assign(__tree_node::<string, string>::__get_value(__dest), __tree_node::<string, string>::__get_value(__src));
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut __tree_node<string, string> =
                __construct_subtree(__static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(
                        (*(__dest as *mut __tree_node_base)).__right,
                    ),
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(
                        (*(__src as *mut __tree_node_base)).__right,
                    ),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right: *mut __tree_node<string, string> =
                __construct_subtree(__static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(
                    (*(__src as *mut __tree_node_base)).__right,
                ));
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_end_node>(__dest);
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
            move |__nd: *mut __tree_node<string, string>| Self::__copy_construct_tree_i8(this, __nd),
        )
    }

    pub unsafe fn assign(this: *mut Self, __t: *const Self) -> *mut Self {
        if this as *const Self == __t {
            return this;
        }
        less::<string>::assign(Self::value_comp_mut(this), *Self::value_comp(__t));
        if (*this).__size != 0 {
            *Self::__root_ptr(this) =
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(Self::__copy_assign_tree(
                    this,
                    Self::__root::<__tree_node<string, string>>(this),
                    Self::__root::<__tree_node<string, string>>(__t),
                ));
        } else {
            *Self::__root_ptr(this) = __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                Self::__copy_construct_tree_i8(this, Self::__root::<__tree_node<string, string>>(__t)),
            );
            if !Self::__root::<__tree_node<string, string>>(this).is_null() {
                (*(Self::__root::<__tree_node<string, string>>(this) as *mut __tree_node_base)).__parent =
                    Self::__end_node_mut(this);
            }
        }
        (*this).__begin_node = if !(*Self::__end_node_mut(this)).__left.is_null() {
            __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(
                (*Self::__end_node_mut(this)).__left,
            ))
        } else {
            Self::__end_node_mut(this)
        };
        (*this).__size = Self::size(__t);
        this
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
            return std::ptr::null_mut::<TreeNodeI32U32>();
        }
        rt::scoped!(unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>>, new_node = __construct(*TreeNodeI32U32::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeI32U32, TreeDeleterI32U32>, left = <unique_ptr_2<TreeNodeI32U32, TreeDeleterI32U32>>::with_p_move(Self::__construct_from_tree_u32(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32U32>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterI32U32::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeI32U32>)));
        let right = Self::__construct_from_tree_u32(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32U32>((*__src).__right),
            __construct,
        );
        let new_node_ptr = <unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>>>::release(
            &raw mut new_node,
        );
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<TreeNodeI32U32, __tree_node_base>(<unique_ptr_2<
                TreeNodeI32U32,
                TreeDeleterI32U32,
            >>::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<TreeNodeI32U32, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<TreeNodeI32U32, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent =
                __static_fancy_pointer_cast::<TreeNodeI32U32, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree_i32(this: *mut Self, __src: *mut TreeNodeI32U32) -> *mut TreeNodeI32U32 {
        Self::__construct_from_tree_u32(this, __src, move |__val: pair<u32, i32>| {
            Self::__construct_node::<TreeNodeI32U32, *const pair<u32, i32>>(this, __val)
        })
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
            Self::destroy_with_nd::<TreeNodeI32U32, ()>(this, __dest);
            return std::ptr::null_mut::<TreeNodeI32U32>();
        }
        __assign(TreeNodeI32U32::__get_value(__dest), TreeNodeI32U32::__get_value(__src));
        (*__dest).__is_black = (*__src).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<TreeNodeI32U32, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32U32>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32U32>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeI32U32 =
                __construct_subtree(__static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32U32>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<TreeNodeI32U32, __tree_node_base>(new_left);
            (*new_left).__parent = __static_fancy_pointer_cast::<TreeNodeI32U32, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).__right.is_null() {
            (*__dest).__right =
                __static_fancy_pointer_cast::<TreeNodeI32U32, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32U32>((*__dest).__right),
                    __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32U32>((*__src).__right),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*__src).__right.is_null() {
            let new_right: *mut TreeNodeI32U32 =
                __construct_subtree(__static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32U32>((*__src).__right));
            (*__dest).__right = __static_fancy_pointer_cast::<TreeNodeI32U32, __tree_node_base>(new_right);
            (*new_right).__parent = __static_fancy_pointer_cast::<TreeNodeI32U32, __tree_end_node>(__dest);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut TreeNodeI32U32,
        __src: *mut TreeNodeI32U32,
    ) -> *mut TreeNodeI32U32 {
        Self::__assign_from_tree(
            this,
            __dest,
            __src,
            |__lhs: *mut pair<u32, i32>, __rhs: *const pair<u32, i32>| {
                Self::__assign_value(__lhs, __rhs);
            },
            move |__nd: *mut TreeNodeI32U32| Self::__copy_construct_tree_i32(this, __nd),
        )
    }
}

impl TreeStringBasicStringCrashKeyId {
    /// Find upper_bound place to insert
    /// Set __parent to parent of null leaf
    /// Return reference to null leaf
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node,
        __v: *const pair<CrashKeyId, string>,
    ) -> *mut *mut __tree_node_base {
        let mut nd = Self::__root::<TreeNodeStringBasicStringCrashKeyId>(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp_mut(this)).call(__v, TreeNodeStringBasicStringCrashKeyId::__get_value(nd)) {
                    if !(*(nd as *mut __tree_end_node)).__left.is_null() {
                        nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringBasicStringCrashKeyId>(
                            (*(nd as *mut __tree_end_node)).__left,
                        );
                    } else {
                        *__parent =
                            __static_fancy_pointer_cast::<TreeNodeStringBasicStringCrashKeyId, __tree_end_node>(nd);
                        return &raw mut (**__parent).__left;
                    }
                } else if !(*(nd as *mut __tree_node_base)).__right.is_null() {
                    nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeStringBasicStringCrashKeyId>(
                        (*(nd as *mut __tree_node_base)).__right,
                    );
                } else {
                    *__parent = __static_fancy_pointer_cast::<TreeNodeStringBasicStringCrashKeyId, __tree_end_node>(nd);
                    return &raw mut (*(nd as *mut __tree_node_base)).__right;
                }
            }
        }
        *__parent = Self::__end_node_mut(this);
        &raw mut (**__parent).__left
    }

    pub unsafe fn __emplace_multi(
        this: *mut Self,
        __args: *mut pair<CrashKeyId, string>,
    ) -> __tree_iterator<__value_type<CrashKeyId, string>, *mut TreeNodeStringBasicStringCrashKeyId> {
        rt::scoped!(unique_ptr_2<TreeNodeStringBasicStringCrashKeyId, __tree_node_destructor<allocator<TreeNodeStringBasicStringCrashKeyId>>>, h = Self::__construct_node_5::<*mut pair<CrashKeyId, string>>(this, __args));
        let mut parent = std::ptr::null_mut::<__tree_end_node>();
        let child = Self::__find_leaf_high(
            this,
            &raw mut parent,
            TreeNodeStringBasicStringCrashKeyId::__get_value(<unique_ptr_2<
                TreeNodeStringBasicStringCrashKeyId,
                __tree_node_destructor<allocator<TreeNodeStringBasicStringCrashKeyId>>,
            >>::arrow(&raw const h)),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast::<TreeNodeStringBasicStringCrashKeyId, __tree_node_base>(<unique_ptr_2<
                TreeNodeStringBasicStringCrashKeyId,
                __tree_node_destructor<allocator<TreeNodeStringBasicStringCrashKeyId>>,
            >>::get(
                &raw const h
            )),
        );
        __tree_iterator::with_p(__static_fancy_pointer_cast_2::<TreeNodeStringBasicStringCrashKeyId>(<unique_ptr_2<
            TreeNodeStringBasicStringCrashKeyId,
            __tree_node_destructor<allocator<TreeNodeStringBasicStringCrashKeyId>>,
        >>::release(
            &raw mut h
        )))
    }
}

impl TreeNodeNodeAllocator {
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node,
        __v: *const *mut node::Node,
    ) -> *mut *mut __tree_node_base {
        let mut nd = Self::__root::<__tree_node<*mut node::Node, *mut node::Node>>(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp_mut(this))
                    .call(*__v, *__tree_node::<*mut node::Node, *mut node::Node>::__get_value(nd))
                {
                    if !(*(nd as *mut __tree_end_node)).__left.is_null() {
                        nd = __static_fancy_pointer_cast::<
                            __tree_node_base,
                            __tree_node<*mut node::Node, *mut node::Node>,
                        >((*(nd as *mut __tree_end_node)).__left);
                    } else {
                        *__parent = __static_fancy_pointer_cast::<
                            __tree_node<*mut node::Node, *mut node::Node>,
                            __tree_end_node,
                        >(nd);
                        return &raw mut (**__parent).__left;
                    }
                } else if !(*(nd as *mut __tree_node_base)).__right.is_null() {
                    nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut node::Node, *mut node::Node>>(
                        (*(nd as *mut __tree_node_base)).__right,
                    );
                } else {
                    *__parent = __static_fancy_pointer_cast::<
                        __tree_node<*mut node::Node, *mut node::Node>,
                        __tree_end_node,
                    >(nd);
                    return &raw mut (*(nd as *mut __tree_node_base)).__right;
                }
            }
        }
        *__parent = Self::__end_node_mut(this);
        &raw mut (**__parent).__left
    }

    pub unsafe fn __count_multi(this: *const Self, __k: *const *mut node::Node) -> usize {
        let mut result = Self::__end_node(this);
        let mut rt_ = Self::__root::<__tree_node<*mut node::Node, *mut node::Node>>(this);
        let comp =
            __lazy_synth_three_way_comparator_2::<less<*mut node::Node>, *mut node::Node>::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_2::<less<*mut node::Node>, *mut node::Node>::call(
                &raw const comp,
                __k,
                __tree_node::<*mut node::Node, *mut node::Node>::__get_value(rt_),
            );
            if __lazy_compare_result::<less<*mut node::Node>, *mut node::Node>::__less(&raw const comp_res) {
                result =
                    __static_fancy_pointer_cast::<__tree_node<*mut node::Node, *mut node::Node>, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut node::Node, *mut node::Node>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if __lazy_compare_result::<less<*mut node::Node>, *mut node::Node>::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut node::Node, *mut node::Node>>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return distance_tree_const_iterator::<*mut node::Node, __tree_node<*mut node::Node, *mut node::Node>>(
                    Self::__lower_bound_multi_node(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut node::Node, *mut node::Node>>(
                            (*(rt_ as *mut __tree_end_node)).__left,
                        ),
                        __static_fancy_pointer_cast::<__tree_node<*mut node::Node, *mut node::Node>, __tree_end_node>(
                            rt_,
                        ),
                    ),
                    Self::__upper_bound_multi_node(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut node::Node, *mut node::Node>>(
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
        __v: *const *mut node::Node,
        mut __root: *mut __tree_node<*mut node::Node, *mut node::Node>,
        mut __result: *mut __tree_end_node,
    ) -> __tree_const_iterator<*mut node::Node, *mut __tree_node<*mut node::Node, *mut node::Node>> {
        while !__root.is_null() {
            if !(*Self::value_comp(this))
                .call(*__tree_node::<*mut node::Node, *mut node::Node>::__get_value(__root), *__v)
            {
                __result = __static_fancy_pointer_cast::<__tree_node<*mut node::Node, *mut node::Node>, __tree_end_node>(
                    __root,
                );
                __root = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut node::Node, *mut node::Node>>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut node::Node, *mut node::Node>>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        __tree_const_iterator::with_p_void(__result)
    }

    pub unsafe fn __upper_bound_multi_node(
        this: *const Self,
        __v: *const *mut node::Node,
        mut __root: *mut __tree_node<*mut node::Node, *mut node::Node>,
        mut __result: *mut __tree_end_node,
    ) -> __tree_const_iterator<*mut node::Node, *mut __tree_node<*mut node::Node, *mut node::Node>> {
        while !__root.is_null() {
            if (*Self::value_comp(this))
                .call(*__v, *__tree_node::<*mut node::Node, *mut node::Node>::__get_value(__root))
            {
                __result = __static_fancy_pointer_cast::<__tree_node<*mut node::Node, *mut node::Node>, __tree_end_node>(
                    __root,
                );
                __root = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut node::Node, *mut node::Node>>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut node::Node, *mut node::Node>>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        __tree_const_iterator::with_p_void(__result)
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
    ) -> __tree_const_iterator<
        __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry_2,
    > {
        while !__root.is_null() {
            if !MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2::call_y(
                Self::value_comp(this),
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
        __tree_const_iterator::with_p_void(__result)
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
            if MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2::call_x(
                Self::value_comp(this),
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
        __tree_const_iterator::with_p_void(__result)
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
                return PairAstRawStringTreeConstIterator::with_u1(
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
        PairAstRawStringTreeConstIterator::with_u1(
            __tree_const_iterator::<
                __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
                *mut TreeNodeSourceTextModuleDescriptorEntry_2,
            >::with_p_void(result),
            __tree_const_iterator::<
                __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
                *mut TreeNodeSourceTextModuleDescriptorEntry_2,
            >::with_p_void(result),
        )
    }
}
