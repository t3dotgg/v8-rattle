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

use crate::experimental::fuzztests::modules_fuzztest::ExportSnapshot;
use crate::include::v8_callbacks::CrashKeyId;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::array::array;
use crate::lib::functional::less;
use crate::lib::json::value::Value;
use crate::lib::map::{
    CompilationPriorities, JsonObject, LazySynthThreeWayComparatorInterpreterStateKey, MapAllocatedOperandVector,
    MapBlock, MapBoolUsize, MapCanonicalTypeIndex, MapCapturedOperation, MapConstIteratorI32MachineRepresentation,
    MapConstIteratorSourceTextModuleDescriptorEntry_2, MapConstIteratorValue, MapConstant, MapConstantOperand,
    MapExportSnapshot, MapGcHistogram, MapI32I32Allocator, MapI32MachineRepresentation, MapI32MoveOnlyType,
    MapI32String, MapI32UseCounterFeature, MapI32VectorUniquePtr, MapInterpreterStateKey, MapIteratorBlock,
    MapIteratorCanonicalTypeIndex, MapIteratorCapturedOperation, MapIteratorConstant, MapIteratorExportSnapshot,
    MapIteratorI32I32, MapIteratorI32String, MapIteratorMachineRepresentation, MapIteratorStringBasicStringCrashKeyId,
    MapIteratorValue, MapMachineRepresentation, MapModuleStringBasicString, MapStringBasicStringI32,
    MapUsizeMoveOnlyType, MapValueCompareI32I32, MapValueCompareI32MachineRepresentation,
    MapValueCompareI8ArrayShuffleKey, MapValueCompareI8CharTraitsValueString, MapValueCompareInterpreterStateKeyVoid,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2, MapValueCompareStringCrashKeyId,
    MapValueString, MultimapSourceTextModuleDescriptorEntry, MultimapString, ShuffleMap, __map_iterator,
};
use crate::lib::memory::{UniquePtrI32VectorDefaultDelete, allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeAllocatedOperandVector, TreeBlock_2, TreeCanonicalTypeIndex, TreeCapturedOperation, TreeCompilationPriority,
    TreeConstant, TreeConstantOperand, TreeExportSnapshot, TreeGcHistogram, TreeI32I32Allocator_2, TreeI32MoveOnlyType,
    TreeI32String, TreeI32VectorUniquePtr, TreeI8Array, TreeInterpreterStateKey, TreeIteratorI32MoveOnlyType,
    TreeIteratorI8, TreeIteratorModule, TreeIteratorUsizeMoveOnlyType, TreeJsonValue, TreeMachineRepresentation,
    TreeModule, TreeNodeBlock, TreeNodeBoolUsizeValueType, TreeNodeCanonicalTypeIndex, TreeNodeCapturedOperation,
    TreeNodeCompilationPriority, TreeNodeConstant, TreeNodeExportSnapshot, TreeNodeI32I32ValueType,
    TreeNodeI32MachineRepresentation, TreeNodeI32String, TreeNodeI32UseCounterFeature, TreeNodeI32Vector,
    TreeNodeI8Array, TreeNodeJsonValue, TreeNodeMachineRepresentation, TreeNodeSourceTextModuleDescriptorEntry_2,
    TreeNodeStringBasicStringCrashKeyId, TreeNodeStringBasicStringI32, TreeNodeValue,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2, TreeStringBasicStringCrashKeyId,
    TreeStringBasicStringI32, TreeUsizeMoveOnlyType, TreeValueCZString, TreeValueString, __tree_const_iterator,
    __tree_iterator, __tree_node,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_9, forward_as_tuple_move, tuple_1, tuple_1_2};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT, PIECEWISE_CONSTRUCT_STATIC, PairMachineRepresentationConstAllocatedOperand,
    PairMachineRepresentationConstConstantOperand, PairStringBasicStringGcHistogram, pair,
};
use crate::lib::vector::vector;
use crate::opaque::{ValueTypeAllocatedOperand, ValueTypeConstantOperand, ValueTypeGcHistogram, __value_type};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstRawStringComparer, SourceTextModuleDescriptorEntry};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::backend::instruction::{AllocatedOperand, Constant, ConstantOperand, InstructionOperand};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::torque::ls::json::JsonValue;
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::src::wasm::wasm_module::CompilationPriority;
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;
use crate::test_::unittests::copies::lib::algorithm::equal_interpreter_state_key;
use crate::test_::unittests::heap::gc_tracer_unittest::GcHistogram;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;

impl MapValueCompareI8CharTraitsValueString {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<string, Value>, __y: *const pair<string, Value>) -> bool {
        less::<string> { _empty: 0, _of: std::marker::PhantomData }
            .call_string(&raw const (*__x).first, &raw const (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: *const pair<string, Value>, __y: *const string) -> bool {
        less::<string> { _empty: 0, _of: std::marker::PhantomData }.call_string(&raw const (*__x).first, __y)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: *const string, __y: *const pair<string, Value>) -> bool {
        less::<string> { _empty: 0, _of: std::marker::PhantomData }.call_string(__x, &raw const (*__y).first)
    }
}

impl MapValueCompareStringCrashKeyId {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<CrashKeyId, string>, __y: *const pair<CrashKeyId, string>) -> bool {
        less::<CrashKeyId> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, (*__y).first)
    }
}

impl MapValueCompareI32MachineRepresentation {
    #[inline]
    pub unsafe fn call(self, __x: pair<MachineRepresentation, i32>, __y: pair<MachineRepresentation, i32>) -> bool {
        less::<MachineRepresentation> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: pair<MachineRepresentation, i32>, __y: MachineRepresentation) -> bool {
        less::<MachineRepresentation> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y)
    }
}

impl MapValueCompareI8ArrayShuffleKey {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<ShuffleKey, array<i8, 16>>,
        __y: *const pair<ShuffleKey, array<i8, 16>>,
    ) -> bool {
        less::<ShuffleKey> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: *const pair<ShuffleKey, array<i8, 16>>, __y: ShuffleKey) -> bool {
        less::<ShuffleKey> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, __y)
    }
}

impl MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2 {
    #[inline]
    pub unsafe fn call_y(
        this: *const Self,
        __x: pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        __y: *const AstRawString,
    ) -> bool {
        AstRawStringComparer::call(this as *const AstRawStringComparer, __x.first, __y)
    }

    #[inline]
    pub unsafe fn call_x(
        this: *const Self,
        __x: *const AstRawString,
        __y: pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
    ) -> bool {
        AstRawStringComparer::call(this as *const AstRawStringComparer, __x, __y.first)
    }
}

impl MapValueCompareI32I32 {
    #[inline]
    pub unsafe fn call_y(self, __x: pair<i32, i32>, __y: i32) -> bool {
        less::<i32> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapValueCZString {
    pub __tree: TreeValueCZString,
}

impl MapValueString {
    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) { TreeValueString::destroy_value(&raw mut (*this).__tree); }

    #[inline]
    pub unsafe fn insert_pair(this: *mut Self, __p: *mut pair<string, Value>) -> pair<MapIteratorValue, bool> {
        pair::<MapIteratorValue, bool>::from_pair::<__tree_iterator<__value_type<string, Value>, *mut TreeNodeValue>>(
            TreeValueString::__emplace_unique_string_value_type_value(&raw mut (*this).__tree, __p),
        )
    }

    #[inline]
    pub unsafe fn insert_string(
        this: *mut Self,
        __pos: MapConstIteratorValue,
        __p: *mut pair<string, Value>,
    ) -> MapIteratorValue {
        MapIteratorValue::from___value_type(
            TreeValueString::__emplace_hint_unique_string(&raw mut (*this).__tree, __pos.__i, __p).first,
        )
    }
}

impl MapI32MachineRepresentation {
    #[inline]
    pub unsafe fn cbegin_machine_representation(this: *const Self) -> MapConstIteratorI32MachineRepresentation {
        Self::begin_3(this)
    }
}

impl MapExportSnapshot {
    #[inline]
    pub unsafe fn emplace_export_snapshot(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut ExportSnapshot,
    ) -> pair<MapIteratorExportSnapshot, bool> {
        pair::<MapIteratorExportSnapshot, bool>::from_pair::<
            __tree_iterator<__value_type<string, ExportSnapshot>, *mut TreeNodeExportSnapshot>,
        >(TreeExportSnapshot::__emplace_unique_export_snapshot(&raw mut (*this).__tree, __args, __args_2))
    }
}

impl MapModuleStringBasicString {
    #[inline]
    pub unsafe fn emplace_module(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut Global<Module>,
    ) -> pair<__map_iterator<TreeIteratorModule>, bool> {
        pair::<__map_iterator<TreeIteratorModule>, bool>::from_pair::<TreeIteratorModule>(
            TreeModule::__emplace_unique_module(&raw mut (*this).__tree, __args, __args_2),
        )
    }
}

impl MapUsizeMoveOnlyType {
    #[inline]
    pub unsafe fn emplace_usize(
        this: *mut Self,
        __args: *mut pair<usize, MoveOnlyType<usize>>,
    ) -> pair<__map_iterator<TreeIteratorUsizeMoveOnlyType>, bool> {
        pair::<__map_iterator<TreeIteratorUsizeMoveOnlyType>, bool>::from_pair::<TreeIteratorUsizeMoveOnlyType>(
            TreeUsizeMoveOnlyType::__emplace_unique_usize_value_type(&raw mut (*this).__tree, __args),
        )
    }

    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __v: *mut pair<usize, MoveOnlyType<usize>>,
    ) -> pair<__map_iterator<TreeIteratorUsizeMoveOnlyType>, bool> {
        pair::<__map_iterator<TreeIteratorUsizeMoveOnlyType>, bool>::from_pair::<TreeIteratorUsizeMoveOnlyType>(
            TreeUsizeMoveOnlyType::__emplace_unique_usize_value_type(&raw mut (*this).__tree, __v),
        )
    }
}

impl MapConstant {
    #[inline]
    pub unsafe fn insert_pair(this: *mut Self, __p: *mut pair<i32, Constant>) -> pair<MapIteratorConstant, bool> {
        pair::<MapIteratorConstant, bool>::from_pair::<
            __tree_iterator<__value_type<i32, Constant>, *mut TreeNodeConstant>,
        >(TreeConstant::__emplace_unique_i32_value_type(&raw mut (*this).__tree, __p))
    }
}

impl MapCanonicalTypeIndex {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __p: *mut pair<string, CanonicalTypeIndex>,
    ) -> pair<MapIteratorCanonicalTypeIndex, bool> {
        pair::<MapIteratorCanonicalTypeIndex, bool>::from_pair::<
            __tree_iterator<__value_type<string, CanonicalTypeIndex>, *mut TreeNodeCanonicalTypeIndex>,
        >(TreeCanonicalTypeIndex::__emplace_unique_string_value_type_canonical_type_index(
            &raw mut (*this).__tree,
            __p,
        ))
    }
}

impl MapMachineRepresentation {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __p: *mut pair<InstructionOperand, MachineRepresentation>,
    ) -> pair<MapIteratorMachineRepresentation, bool> {
        pair::<MapIteratorMachineRepresentation, bool>::from_pair::<
            __tree_iterator<
                __value_type<InstructionOperand, MachineRepresentation>,
                *mut TreeNodeMachineRepresentation,
            >,
        >(TreeMachineRepresentation::__emplace_unique_instruction_operand_value_type(
            &raw mut (*this).__tree,
            __p,
        ))
    }
}

impl MapI32I32Allocator {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair<i32, i32>) -> pair<MapIteratorI32I32, bool> {
        pair::<MapIteratorI32I32, bool>::from_pair::<
            __tree_iterator<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>,
        >(TreeI32I32Allocator_2::__emplace_unique_i32_value_type(&raw mut (*this).__tree, __v))
    }

    #[inline]
    pub unsafe fn try_emplace_copy_i32(
        this: *mut Self,
        __k: *const i32,
        __args: *mut i32,
    ) -> pair<MapIteratorI32I32, bool> {
        pair::<MapIteratorI32I32, bool>::from_pair::<
            __tree_iterator<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>,
        >(TreeI32I32Allocator_2::__emplace_unique_i32_tuple_i32_i32(
            &raw mut (*this).__tree,
            PIECEWISE_CONSTRUCT,
            &mut forward_as_tuple_9::<*const i32, tuple_1<*const i32>>(__k),
            &mut forward_as_tuple_9::<*mut i32, tuple_1_2<*mut i32>>(__args),
        ))
    }

    #[inline]
    pub unsafe fn try_emplace(this: *mut Self, __k: *mut i32, __args: *const i32) -> pair<MapIteratorI32I32, bool> {
        pair::<MapIteratorI32I32, bool>::from_pair::<
            __tree_iterator<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>,
        >(TreeI32I32Allocator_2::__emplace_unique_i32_move_i32_i32(
            &raw mut (*this).__tree,
            PIECEWISE_CONSTRUCT,
            &mut forward_as_tuple_move::<*mut i32, tuple_1_2<*mut i32>, i32>(__k),
            &mut forward_as_tuple_9::<*const i32, tuple_1<*const i32>>(__args),
        ))
    }

    #[inline]
    pub unsafe fn erase_k_i32_i32(this: *mut Self, __k: *const i32) -> usize {
        TreeI32I32Allocator_2::__erase_unique_i32_value_type(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn count_i32(this: *const Self, __k: *const i32) -> usize {
        TreeI32I32Allocator_2::__count_unique_i32(&raw const (*this).__tree, __k)
    }
}

impl MapI32MoveOnlyType {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __v: *mut pair<i32, MoveOnlyType<i32>>,
    ) -> pair<__map_iterator<TreeIteratorI32MoveOnlyType>, bool> {
        pair::<__map_iterator<TreeIteratorI32MoveOnlyType>, bool>::from_pair::<TreeIteratorI32MoveOnlyType>(
            TreeI32MoveOnlyType::__emplace_unique_i32_value_type(&raw mut (*this).__tree, __v),
        )
    }
}

impl MapBlock {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair<i32, *mut Block>) -> pair<MapIteratorBlock, bool> {
        pair::<MapIteratorBlock, bool>::from_pair::<__tree_iterator<__value_type<i32, *mut Block>, *mut TreeNodeBlock>>(
            TreeBlock_2::__emplace_unique_i32_value_type(&raw mut (*this).__tree, __v),
        )
    }
}

impl MapI32String {
    #[inline]
    pub unsafe fn insert_i32(this: *mut Self, __v: *mut pair<string, i32>) -> pair<MapIteratorI32String, bool> {
        pair::<MapIteratorI32String, bool>::from_pair::<
            __tree_iterator<__value_type<string, i32>, *mut TreeNodeI32String>,
        >(TreeI32String::__emplace_unique_string_value_type_i32_string(&raw mut (*this).__tree, __v))
    }

    pub unsafe fn index_i32(this: *mut Self, __k: *mut string) -> *mut i32 {
        &raw mut (*__tree_iterator::<__value_type<string, i32>, *mut TreeNodeI32String>::arrow(
            &TreeI32String::__emplace_unique_string_move(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_move::<*mut string, tuple_1_2<*mut string>, string>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapCapturedOperation {
    #[inline]
    pub unsafe fn insert_captured_operation(
        this: *mut Self,
        __v: *mut pair<string, CapturedOperation>,
    ) -> pair<MapIteratorCapturedOperation, bool> {
        pair::<MapIteratorCapturedOperation, bool>::from_pair::<
            __tree_iterator<__value_type<string, CapturedOperation>, *mut TreeNodeCapturedOperation>,
        >(TreeCapturedOperation::__emplace_unique_string_value_type_captured_operation(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    pub unsafe fn index_copy_captured_operation(this: *mut Self, __k: *const string) -> *mut CapturedOperation {
        &raw mut (*__tree_iterator::<__value_type<string, CapturedOperation>, *mut TreeNodeCapturedOperation>::arrow(
            &TreeCapturedOperation::__emplace_unique_string_tuple_captured_operation(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapInterpreterStateKey {
    #[inline]
    pub unsafe fn erase_k_interpreter_state_key(this: *mut Self, __k: *const InterpreterStateKey) -> usize {
        TreeInterpreterStateKey::__erase_unique_2::<
            InterpreterStateKey,
            MapValueCompareInterpreterStateKeyVoid,
            LazySynthThreeWayComparatorInterpreterStateKey,
        >(&raw mut (*this).__tree, __k)
    }
}

impl rt::Destroy for MapI32I32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32I32Allocator) {
        MapI32I32Allocator::destroy::<TreeNodeI32I32ValueType, ()>(this)
    }
}

impl rt::Destroy for MapValueString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapValueString) { MapValueString::destroy_value(this) }
}

impl rt::Destroy for MapI32VectorUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32VectorUniquePtr) { MapI32VectorUniquePtr::destroy_9(this) }
}

impl rt::Destroy for MapGcHistogram {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapGcHistogram) { MapGcHistogram::destroy_9(this) }
}

impl rt::Destroy for MapCanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapCanonicalTypeIndex) { MapCanonicalTypeIndex::destroy_3(this) }
}

impl rt::Destroy for MapBoolUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapBoolUsize) {
        MapBoolUsize::destroy_2::<allocator<TreeNodeBoolUsizeValueType>>(this)
    }
}

impl rt::Destroy for MapI32UseCounterFeature {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32UseCounterFeature) {
        MapI32UseCounterFeature::destroy::<TreeNodeI32UseCounterFeature, ()>(this)
    }
}

impl rt::Destroy for MapI32MachineRepresentation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32MachineRepresentation) {
        MapI32MachineRepresentation::destroy::<TreeNodeI32MachineRepresentation, ()>(this)
    }
}

impl rt::Destroy for MapMachineRepresentation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapMachineRepresentation) {
        MapMachineRepresentation::destroy_2::<allocator<TreeNodeMachineRepresentation>>(this)
    }
}

impl rt::Destroy for ShuffleMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShuffleMap) { ShuffleMap::destroy::<TreeNodeI8Array, ()>(this) }
}

impl MapStringBasicStringI32 {
    pub unsafe fn index_copy_string_basic_string_i32(this: *mut Self, __k: *const i32) -> *mut string {
        &raw mut (*__tree_iterator::<__value_type<i32, string>, *mut TreeNodeStringBasicStringI32>::arrow(
            &TreeStringBasicStringI32::__emplace_unique_i32_tuple_string(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const i32, tuple_1<*const i32>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn index_string(this: *mut Self, __k: *mut i32) -> *mut string {
        &raw mut (*__tree_iterator::<__value_type<i32, string>, *mut TreeNodeStringBasicStringI32>::arrow(
            &TreeStringBasicStringI32::__emplace_unique_i32_move_string(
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

impl MapAllocatedOperandVector {
    pub unsafe fn index_copy_allocated_operand(
        this: *mut Self,
        __k: *const MachineRepresentation,
    ) -> *mut vector<AllocatedOperand, allocator<AllocatedOperand>> {
        &raw mut (*__tree_iterator::<
            ValueTypeAllocatedOperand,
            *mut __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
        >::arrow(
            &TreeAllocatedOperandVector::__emplace_unique_machine_representation(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const MachineRepresentation, tuple_1<*const MachineRepresentation>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapConstantOperand {
    pub unsafe fn index_copy_constant_operand(
        this: *mut Self,
        __k: *const MachineRepresentation,
    ) -> *mut vector<ConstantOperand, allocator<ConstantOperand>> {
        &raw mut (*__tree_iterator::<
            ValueTypeConstantOperand,
            *mut __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
        >::arrow(
            &TreeConstantOperand::__emplace_unique_machine_representation(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const MachineRepresentation, tuple_1<*const MachineRepresentation>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapI32VectorUniquePtr {
    pub unsafe fn index_i32_vector(this: *mut Self, __k: *mut string) -> *mut UniquePtrI32VectorDefaultDelete {
        &raw mut (*__tree_iterator::<__value_type<string, UniquePtrI32VectorDefaultDelete>, *mut TreeNodeI32Vector>::arrow(&TreeI32VectorUniquePtr::__emplace_unique_string_move(&raw mut (*this).__tree, PIECEWISE_CONSTRUCT_STATIC.p(), &mut forward_as_tuple_move::<*mut string, tuple_1_2<*mut string>, string>(__k), &mut forward_as_tuple()).first)).second
    }
}

impl MapGcHistogram {
    pub unsafe fn index_gc_histogram(
        this: *mut Self,
        __k: *mut string,
    ) -> *mut unique_ptr<GcHistogram, default_delete<GcHistogram>> {
        &raw mut (*__tree_iterator::<
            ValueTypeGcHistogram,
            *mut __tree_node<ValueTypeGcHistogram, PairStringBasicStringGcHistogram>,
        >::arrow(
            &TreeGcHistogram::__emplace_unique_string_move(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_move::<*mut string, tuple_1_2<*mut string>, string>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl JsonObject {
    pub unsafe fn index_json_value_2(this: *mut Self, __k: *mut string) -> *mut JsonValue {
        &raw mut (*__tree_iterator::<__value_type<string, JsonValue>, *mut TreeNodeJsonValue>::arrow(
            &TreeJsonValue::__emplace_unique_string_move(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_move::<*mut string, tuple_1_2<*mut string>, string>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl CompilationPriorities {
    pub unsafe fn index_compilation_priority(this: *mut Self, __k: *mut u32) -> *mut CompilationPriority {
        &raw mut (*__tree_iterator::<__value_type<u32, CompilationPriority>, *mut TreeNodeCompilationPriority>::arrow(
            &TreeCompilationPriority::__emplace_unique_u32_move(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple_move::<*mut u32, tuple_1_2<*mut u32>, u32>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl ShuffleMap {
    pub unsafe fn index_i8(this: *mut Self, __k: *mut ShuffleKey) -> *const array<i8, 16> {
        &raw const (*TreeIteratorI8::arrow(
            &TreeI8Array::__emplace_unique_shuffle_key(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple_move::<*mut ShuffleKey, tuple_1_2<*mut ShuffleKey>, ShuffleKey>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

#[inline]
pub unsafe fn eq(__x: *const MapInterpreterStateKey, __y: *const MapInterpreterStateKey) -> bool {
    MapInterpreterStateKey::size(__x) == MapInterpreterStateKey::size(__y)
        && equal_interpreter_state_key(
            MapInterpreterStateKey::begin_2(__x),
            MapInterpreterStateKey::end_3(__x),
            MapInterpreterStateKey::begin_2(__y),
        )
}

impl MultimapString {
    #[inline]
    pub unsafe fn insert_crash_key_id(
        this: *mut Self,
        __v: *mut pair<CrashKeyId, string>,
    ) -> MapIteratorStringBasicStringCrashKeyId {
        MapIteratorStringBasicStringCrashKeyId::from___value_type(TreeStringBasicStringCrashKeyId::__emplace_multi(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        TreeStringBasicStringCrashKeyId::clear_2::<TreeNodeStringBasicStringCrashKeyId>(&raw mut (*this).__tree);
    }
}

impl MultimapSourceTextModuleDescriptorEntry {
    #[inline]
    pub unsafe fn find_ast_raw_string(
        this: *const Self,
        __k: *const *const AstRawString,
    ) -> MapConstIteratorSourceTextModuleDescriptorEntry_2 {
        MapConstIteratorSourceTextModuleDescriptorEntry_2::from___value_type(
            TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2::find::<*const AstRawString, (), ()>(
                &raw const (*this).__tree,
                __k,
            ),
        )
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *const AstRawString) -> usize {
        TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2::__count_multi(&raw const (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn equal_range_ast_raw_string(
        this: *const Self,
        __k: *const *const AstRawString,
    ) -> pair<MapConstIteratorSourceTextModuleDescriptorEntry_2, MapConstIteratorSourceTextModuleDescriptorEntry_2>
    {
        pair::<MapConstIteratorSourceTextModuleDescriptorEntry_2, MapConstIteratorSourceTextModuleDescriptorEntry_2>::from_pair_4::<__tree_const_iterator<__value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>, *mut TreeNodeSourceTextModuleDescriptorEntry_2>>(TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2::__equal_range_multi_ast_raw_string(&raw const (*this).__tree, __k))
    }
}

impl rt::Destroy for MultimapString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultimapString) { MultimapString::destroy(this) }
}
