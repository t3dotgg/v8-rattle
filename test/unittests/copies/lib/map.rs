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

use crate::include::v8_callbacks::CrashKeyId;
use crate::lib::array::array;
use crate::lib::functional::less;
use crate::lib::map::{
    LazySynthThreeWayComparatorMachineRepresentation, MapBoolUsize, MapCanonicalTypeIndex, MapCompilationPriority,
    MapGcHistogram, MapI32I32PairAllocator, MapI32MachineRepresentation, MapI32UseCounterFeature,
    MapI32VectorUniquePtr, MapI8ArrayConst, MapInterpreterStateKey, MapJsonValue, MapMachineRepresentation,
    MapUsizeMoveOnlyType, MapValueCompareI32I32, MapValueCompareI32MachineRepresentation,
    MapValueCompareI8ArrayConstShuffleKey, MapValueCompareI8CharTraitsValueString,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2, MapValueCompareStringCrashKeyId,
    MapValueString, MultimapSourceTextModuleDescriptorEntry, MultimapString, __map_const_iterator, __map_iterator,
};
use crate::lib::memory::{UniquePtrUsizeValueTypeTreeNodeUsizeMoveOnlyType, allocator};
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeCompilationPriority, TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2,
    TreeConstIteratorMachineRepresentation, TreeConstIteratorStringValueTypeValue, TreeI32I32PairAllocator,
    TreeI8ArrayConst, TreeIteratorCompilationPriority, TreeIteratorI32I32ValueType, TreeIteratorI8ArrayConst,
    TreeIteratorMachineRepresentation, TreeIteratorStringBasicStringCrashKeyId, TreeIteratorUsizeMoveOnlyType,
    TreeIteratorValue, TreeJsonValue, TreeMachineRepresentation, TreeNodeBoolUsize, TreeNodeCompilationPriority,
    TreeNodeI32I32, TreeNodeI32MachineRepresentation, TreeNodeI32UseCounterFeature, TreeNodeMachineRepresentation,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2, TreeStringBasicStringCrashKeyId, TreeUsizeMoveOnlyType,
    TreeValueCZString, TreeValueString, __tree_node, __tree_node_2,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_10, forward_as_tuple_2, tuple, tuple_5};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT, PairAstRawStringPtrValueTypeTreeConstIteratorMapConstIterator, PairCrashKeyId,
    PairI32ValueTypeTreeIteratorMapIteratorI32, PairShuffleKey, PairStringBasicStringConstValue,
    PairUsizeConstUsizeMoveOnlyType, PairUsizeValueTypeTreeIteratorMapIteratorUsizeMoveOnlyType, pair,
    piecewise_construct_t,
};
use crate::opaque::{ValueTypeI8, ValueTypeStringBasicStringCrashKeyId, ValueTypeUsizeMoveOnlyType};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstRawStringComparer, SourceTextModuleDescriptorEntry};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::wasm::wasm_module::CompilationPriority;
use crate::test_::unittests::copies::lib::algorithm::equal_interpreter_state_key;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;

impl MapValueCompareStringCrashKeyId {
    #[inline]
    pub unsafe fn call(self, __x: *const PairCrashKeyId, __y: *const PairCrashKeyId) -> bool {
        less::<CrashKeyId> { _empty: 0, _of: std::marker::PhantomData }.call_crash_key_id((*__x).first, (*__y).first)
    }
}

impl MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2 {
    #[inline]
    pub unsafe fn call_y_ast_raw_string(
        this: *const Self,
        __x: pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        __y: *const AstRawString,
    ) -> bool {
        AstRawStringComparer::call(this as *const AstRawStringComparer, __x.first, __y)
    }

    #[inline]
    pub unsafe fn call_x_ast_raw_string(
        this: *const Self,
        __x: *const AstRawString,
        __y: pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
    ) -> bool {
        AstRawStringComparer::call(this as *const AstRawStringComparer, __x, __y.first)
    }
}

impl MapValueCompareI32I32 {
    #[inline]
    pub unsafe fn call_y_i32(self, __x: pair<i32, i32>, __y: i32) -> bool {
        less::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_i32(__x.first, __y)
    }
}

impl MapValueCompareI8CharTraitsValueString {
    #[inline]
    pub unsafe fn call_y_string(
        self,
        __x: *const PairStringBasicStringConstValue,
        __y: *const basic_string<i8>,
    ) -> bool {
        less::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData }
            .call_string_2(&raw const (*__x).first, __y)
    }

    #[inline]
    pub unsafe fn call_x_string(
        self,
        __x: *const basic_string<i8>,
        __y: *const PairStringBasicStringConstValue,
    ) -> bool {
        less::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData }
            .call_string_2(__x, &raw const (*__y).first)
    }
}

impl MapValueCompareI32MachineRepresentation {
    #[inline]
    pub unsafe fn call_y_machine_representation(
        self,
        __x: pair<MachineRepresentation, i32>,
        __y: MachineRepresentation,
    ) -> bool {
        less::<MachineRepresentation> { _empty: 0, _of: std::marker::PhantomData }
            .call_machine_representation(__x.first, __y)
    }
}

impl MapValueCompareI8ArrayConstShuffleKey {
    #[inline]
    pub unsafe fn call_y_shuffle_key(self, __x: *const PairShuffleKey, __y: ShuffleKey) -> bool {
        less::<ShuffleKey> { _empty: 0, _of: std::marker::PhantomData }.call_shuffle_key((*__x).first, __y)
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
    pub unsafe fn insert_string(
        this: *mut Self,
        __pos: __map_const_iterator<TreeConstIteratorStringValueTypeValue>,
        __p: *mut PairStringBasicStringConstValue,
    ) -> __map_iterator<TreeIteratorValue> {
        __map_iterator::<TreeIteratorValue>::from___value_type(
            TreeValueString::__emplace_hint_unique_string(&raw mut (*this).__tree, __pos.__i, __p).first,
        )
    }
}

impl MapI32MachineRepresentation {
    #[inline]
    pub unsafe fn cbegin_machine_representation(
        this: *const Self,
    ) -> __map_const_iterator<TreeConstIteratorMachineRepresentation> {
        Self::begin_const_3(this)
    }
}

impl MapUsizeMoveOnlyType {
    #[inline]
    pub unsafe fn emplace_usize(
        this: *mut Self,
        __args: *mut PairUsizeConstUsizeMoveOnlyType,
    ) -> PairUsizeValueTypeTreeIteratorMapIteratorUsizeMoveOnlyType {
        PairUsizeValueTypeTreeIteratorMapIteratorUsizeMoveOnlyType::from_pair_move::<TreeIteratorUsizeMoveOnlyType>(
            TreeUsizeMoveOnlyType::__emplace_unique::<
                *mut PairUsizeConstUsizeMoveOnlyType,
                __tree_node<ValueTypeUsizeMoveOnlyType, PairUsizeConstUsizeMoveOnlyType>,
                PairUsizeConstUsizeMoveOnlyType,
                usize,
                (),
                (),
                UniquePtrUsizeValueTypeTreeNodeUsizeMoveOnlyType,
            >(&raw mut (*this).__tree, __args),
        )
    }
}

impl MapI8ArrayConst {
    #[inline]
    pub unsafe fn insert_first_shuffle_key(
        this: *mut Self,
        __first: *const PairShuffleKey,
        __last: *const PairShuffleKey,
    ) {
        TreeI8ArrayConst::__insert_range_unique::<__tree_node_2<ValueTypeI8, PairShuffleKey>, ShuffleKey>(
            &raw mut (*this).__tree,
            __first,
            __last,
        );
    }

    pub unsafe fn index_move_i8(this: *mut Self, __k: *mut ShuffleKey) -> *const array<i8, 16> {
        &raw const (*TreeIteratorI8ArrayConst::arrow(
            &TreeI8ArrayConst::__emplace_unique_piecewise_construct_t_tuple_3::<
                piecewise_construct_t,
                *mut ShuffleKey,
                tuple_5,
                __tree_node_2<ValueTypeI8, PairShuffleKey>,
                tuple_5,
                (),
                (),
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple::<*mut ShuffleKey>(__k),
                forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }
}

impl MapI32I32PairAllocator {
    #[inline]
    pub unsafe fn try_emplace_i32(
        this: *mut Self,
        __k: *const i32,
        __args: *mut i32,
    ) -> PairI32ValueTypeTreeIteratorMapIteratorI32 {
        PairI32ValueTypeTreeIteratorMapIteratorI32::from_pair_move::<TreeIteratorI32I32ValueType>(
            TreeI32I32PairAllocator::__emplace_unique_piecewise_construct_t_tuple_3::<
                piecewise_construct_t,
                *const i32,
                *mut tuple<*mut i32>,
                TreeNodeI32I32,
                tuple<*mut i32>,
                (),
                (),
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple_10::<*const i32>(__k),
                &mut forward_as_tuple_10::<*mut i32>(__args),
            ),
        )
    }

    #[inline]
    pub unsafe fn try_emplace_move(
        this: *mut Self,
        __k: *mut i32,
        __args: *const i32,
    ) -> PairI32ValueTypeTreeIteratorMapIteratorI32 {
        PairI32ValueTypeTreeIteratorMapIteratorI32::from_pair_move::<TreeIteratorI32I32ValueType>(
            TreeI32I32PairAllocator::__emplace_unique_piecewise_construct_t_tuple_3::<
                piecewise_construct_t,
                *mut i32,
                *mut tuple<*const i32>,
                TreeNodeI32I32,
                tuple<*const i32>,
                (),
                (),
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple::<*mut i32>(__k),
                &mut forward_as_tuple_10::<*const i32>(__args),
            ),
        )
    }

    #[inline]
    pub unsafe fn find_i32(this: *mut Self, __k: *const i32) -> __map_iterator<TreeIteratorI32I32ValueType> {
        __map_iterator::<TreeIteratorI32I32ValueType>::from___value_type(TreeI32I32PairAllocator::find::<
            i32,
            TreeNodeI32I32,
            (),
            (),
        >(&raw mut (*this).__tree, __k))
    }

    #[inline]
    pub unsafe fn count_i32(this: *const Self, __k: *const i32) -> usize {
        TreeI32I32PairAllocator::__count_unique_i32(&raw const (*this).__tree, __k)
    }
}

impl MapMachineRepresentation {
    #[inline]
    pub unsafe fn find_instruction_operand(
        this: *mut Self,
        __k: *const InstructionOperand,
    ) -> __map_iterator<TreeIteratorMachineRepresentation> {
        __map_iterator::<TreeIteratorMachineRepresentation>::from___value_type(TreeMachineRepresentation::find::<
            InstructionOperand,
            TreeNodeMachineRepresentation,
            LazySynthThreeWayComparatorMachineRepresentation,
            (),
        >(&raw mut (*this).__tree, __k))
    }
}

impl MapJsonValue {
    #[inline]
    pub unsafe fn count_json_value(this: *const Self, __k: *const basic_string<i8>) -> usize {
        TreeJsonValue::__count_unique_string___value_type(&raw const (*this).__tree, __k)
    }
}

impl rt::Destroy for MapI32I32PairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32I32PairAllocator) { MapI32I32PairAllocator::destroy::<TreeNodeI32I32, ()>(this) }
}

impl rt::Destroy for MapValueString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapValueString) { MapValueString::destroy_value(this) }
}

impl rt::Destroy for MapI32VectorUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32VectorUniquePtr) { MapI32VectorUniquePtr::destroy_11(this) }
}

impl rt::Destroy for MapGcHistogram {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapGcHistogram) { MapGcHistogram::destroy_11(this) }
}

impl rt::Destroy for MapCanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapCanonicalTypeIndex) { MapCanonicalTypeIndex::destroy_7(this) }
}

impl rt::Destroy for MapBoolUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapBoolUsize) { MapBoolUsize::destroy_4::<allocator<TreeNodeBoolUsize>>(this) }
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
        MapMachineRepresentation::destroy_4::<allocator<TreeNodeMachineRepresentation>>(this)
    }
}

impl rt::Destroy for MapI8ArrayConst {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI8ArrayConst) {
        MapI8ArrayConst::destroy::<__tree_node_2<ValueTypeI8, PairShuffleKey>, ()>(this)
    }
}

impl MapCompilationPriority {
    pub unsafe fn index_move_compilation_priority(this: *mut Self, __k: *mut u32) -> *mut CompilationPriority {
        &raw mut (*TreeIteratorCompilationPriority::arrow(
            &TreeCompilationPriority::__emplace_unique_piecewise_construct_t_tuple_3::<
                piecewise_construct_t,
                *mut u32,
                tuple_5,
                TreeNodeCompilationPriority,
                tuple_5,
                (),
                (),
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple::<*mut u32>(__k),
                forward_as_tuple_2(),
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
            MapInterpreterStateKey::begin_const_2(__x),
            MapInterpreterStateKey::end_const_2(__x),
            MapInterpreterStateKey::begin_const_2(__y),
        )
}

impl MultimapString {
    #[inline]
    pub unsafe fn insert_crash_key_id(
        this: *mut Self,
        __v: *mut PairCrashKeyId,
    ) -> __map_iterator<TreeIteratorStringBasicStringCrashKeyId> {
        __map_iterator::<TreeIteratorStringBasicStringCrashKeyId>::from___value_type(
            TreeStringBasicStringCrashKeyId::__emplace_multi::<*mut PairCrashKeyId, PairCrashKeyId>(
                &raw mut (*this).__tree,
                __v,
            ),
        )
    }

    #[inline]
    pub unsafe fn clear_crash_key_id(this: *mut Self) {
        TreeStringBasicStringCrashKeyId::clear_2::<__tree_node<ValueTypeStringBasicStringCrashKeyId, PairCrashKeyId>>(
            &raw mut (*this).__tree,
        );
    }
}

impl MultimapSourceTextModuleDescriptorEntry {
    #[inline]
    pub unsafe fn find_ast_raw_string(
        this: *const Self,
        __k: *const *const AstRawString,
    ) -> __map_const_iterator<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2> {
        __map_const_iterator::<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2>::from___value_type(
            TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2::find_const::<*const AstRawString, (), ()>(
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
    ) -> PairAstRawStringPtrValueTypeTreeConstIteratorMapConstIterator {
        PairAstRawStringPtrValueTypeTreeConstIteratorMapConstIterator::from_pair_move_5::<
            TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2,
        >(TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2::__equal_range_multi_ast_raw_string(
            &raw const (*this).__tree,
            __k,
        ))
    }
}

impl rt::Destroy for MultimapString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultimapString) { MultimapString::destroy(this) }
}
