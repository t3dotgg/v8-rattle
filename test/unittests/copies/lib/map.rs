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

use std::marker::PhantomData;
use crate::include::v8_callbacks::CrashKeyId;
use crate::lib::array::array;
use crate::lib::functional::less;
use crate::lib::json::value::Value;
use crate::lib::map::{
    CompilationPriorities, LazySynthThreeWayComparatorMachineRepresentation, LazySynthThreeWayComparatorValue,
    MapBoolUsize, MapCanonicalTypeIndex, MapConstIteratorI32MachineRepresentation,
    MapConstIteratorSourceTextModuleDescriptorEntry_2, MapConstIteratorValue, MapGcHistogram, MapI32I32Allocator,
    MapI32MachineRepresentation, MapI32UseCounterFeature, MapI32VectorUniquePtr, MapInterpreterStateKey,
    MapIteratorI32I32, MapIteratorMachineRepresentation, MapIteratorStringBasicStringCrashKeyId, MapIteratorValue,
    MapMachineRepresentation, MapStringBasicStringI32, MapUsizeMoveOnlyType, MapValueCompareI8CharTraitsValueString,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2, MapValueString,
    MultimapSourceTextModuleDescriptorEntry, MultimapString, ShuffleMap, __map_iterator,
};
use crate::lib::memory::{allocator, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeCompilationPriority, TreeI32I32Allocator_2, TreeI8Array, TreeIteratorI8, TreeIteratorUsizeMoveOnlyType,
    TreeMachineRepresentation, TreeNodeBoolUsizeValueType, TreeNodeCompilationPriority, TreeNodeI32I32ValueType,
    TreeNodeI32MachineRepresentation, TreeNodeI32UseCounterFeature, TreeNodeI8Array, TreeNodeMachineRepresentation,
    TreeNodeStringBasicStringCrashKeyId, TreeNodeStringBasicStringI32, TreeNodeUsizeMoveOnlyType,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2, TreeStringBasicStringCrashKeyId,
    TreeStringBasicStringI32, TreeUsizeMoveOnlyType, TreeValueCZString, TreeValueString, __tree_iterator,
    __tree_node_destructor,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_arg, tuple_1, tuple_1_2};
use crate::lib::utility::{PIECEWISE_CONSTRUCT, PIECEWISE_CONSTRUCT_STATIC, pair};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstRawStringComparer, SourceTextModuleDescriptorEntry};
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::wasm::wasm_module::CompilationPriority;
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use crate::test_::unittests::copies::lib::algorithm::equal_interpreter_state_key;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;

impl MapValueCompareI8CharTraitsValueString {
    #[inline]
    pub unsafe fn call_string(self, __x: *const pair<string, Value>, __y: *const pair<string, Value>) -> bool {
        less::<string> { _empty: 0, _of: PhantomData }.call_string_2(&raw const (*__x).first, &raw const (*__y).first)
    }

    #[inline]
    pub unsafe fn call_value_string(self, __x: *const pair<string, Value>, __y: *const string) -> bool {
        less::<string> { _empty: 0, _of: PhantomData }.call_string_2(&raw const (*__x).first, __y)
    }

    #[inline]
    pub unsafe fn call_value_value(self, __x: *const string, __y: *const pair<string, Value>) -> bool {
        less::<string> { _empty: 0, _of: PhantomData }.call_string_2(__x, &raw const (*__y).first)
    }
}

impl MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2 {
    #[inline]
    pub unsafe fn call_value(
        this: *const Self,
        __x: pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        __y: *const AstRawString,
    ) -> bool {
        AstRawStringComparer::call(this as *const AstRawStringComparer, __x.first, __y)
    }

    #[inline]
    pub unsafe fn call_value_value(
        this: *const Self,
        __x: *const AstRawString,
        __y: pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
    ) -> bool {
        AstRawStringComparer::call(this as *const AstRawStringComparer, __x, __y.first)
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
    pub unsafe fn insert_string_2(
        this: *mut Self,
        __pos: MapConstIteratorValue,
        __p: *mut pair<string, Value>,
    ) -> MapIteratorValue {
        MapIteratorValue::from___value_type(
            TreeValueString::__emplace_hint_unique::<
                pair<string, Value>,
                _,
                string,
                (),
                (),
                LazySynthThreeWayComparatorValue,
            >(&raw mut (*this).__tree, __pos.__i, __p)
            .first,
        )
    }
}

impl MapI32MachineRepresentation {
    #[inline]
    pub unsafe fn cbegin_machine_representation(this: *const Self) -> MapConstIteratorI32MachineRepresentation {
        Self::begin_3(this)
    }
}

impl MapUsizeMoveOnlyType {
    #[inline]
    pub unsafe fn emplace_usize(
        this: *mut Self,
        __args: *mut pair<usize, MoveOnlyType<usize>>,
    ) -> pair<__map_iterator<TreeIteratorUsizeMoveOnlyType>, bool> {
        pair::<__map_iterator<TreeIteratorUsizeMoveOnlyType>, bool>::from_pair(
            TreeUsizeMoveOnlyType::__emplace_unique_4::<
                pair<usize, MoveOnlyType<usize>>,
                _,
                TreeNodeUsizeMoveOnlyType,
                usize,
                (),
                (),
                unique_ptr_2<TreeNodeUsizeMoveOnlyType, __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>>,
                (),
            >(&raw mut (*this).__tree, __args),
        )
    }
}

impl ShuffleMap {
    #[inline]
    pub unsafe fn insert_first(
        this: *mut Self,
        __first: *const pair<ShuffleKey, array<i8, 16>>,
        __last: *const pair<ShuffleKey, array<i8, 16>>,
    ) {
        TreeI8Array::__insert_range_unique_shuffle_key(&raw mut (*this).__tree, __first, __last);
    }

    pub unsafe fn index_i8(this: *mut Self, __k: *mut ShuffleKey) -> *const array<i8, 16> {
        &raw const (*TreeIteratorI8::arrow(
            &TreeI8Array::__emplace_unique_tuple_tuple_2::<tuple_1_2<*mut ShuffleKey>, TreeNodeI8Array>(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple_2::<ShuffleKey, _, tuple_1_2<*mut ShuffleKey>>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapI32I32Allocator {
    #[inline]
    pub unsafe fn try_emplace_copy_i32(
        this: *mut Self,
        __k: *const i32,
        __args: *mut i32,
    ) -> pair<MapIteratorI32I32, bool> {
        pair::<MapIteratorI32I32, bool>::from_pair(TreeI32I32Allocator_2::__emplace_unique_tuple_tuple(
            &raw mut (*this).__tree,
            PIECEWISE_CONSTRUCT,
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const i32>>(__k),
            &mut forward_as_tuple_with_arg::<_, tuple_1_2<*mut i32>>(__args),
        ))
    }

    #[inline]
    pub unsafe fn try_emplace(this: *mut Self, __k: *mut i32, __args: *const i32) -> pair<MapIteratorI32I32, bool> {
        pair::<MapIteratorI32I32, bool>::from_pair(TreeI32I32Allocator_2::__emplace_unique_tuple_tuple(
            &raw mut (*this).__tree,
            PIECEWISE_CONSTRUCT,
            &mut forward_as_tuple_2::<i32, _, tuple_1_2<*mut i32>>(__k),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const i32>>(__args),
        ))
    }

    #[inline]
    pub unsafe fn find_mut_i32(this: *mut Self, __k: *const i32) -> MapIteratorI32I32 {
        MapIteratorI32I32::from___value_type(TreeI32I32Allocator_2::find_mut::<_, TreeNodeI32I32ValueType, (), ()>(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn count_i32(this: *const Self, __k: *const i32) -> usize {
        TreeI32I32Allocator_2::__count_unique_i32(&raw const (*this).__tree, __k)
    }
}

impl MapMachineRepresentation {
    #[inline]
    pub unsafe fn find_mut_instruction_operand(
        this: *mut Self,
        __k: *const InstructionOperand,
    ) -> MapIteratorMachineRepresentation {
        MapIteratorMachineRepresentation::from___value_type(TreeMachineRepresentation::find_mut::<
            _,
            TreeNodeMachineRepresentation,
            LazySynthThreeWayComparatorMachineRepresentation,
            (),
        >(&raw mut (*this).__tree, __k))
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
    pub unsafe fn index_copy_i32(this: *mut Self, __k: *const i32) -> *mut string {
        &raw mut (*__tree_iterator::arrow(
            &TreeStringBasicStringI32::__emplace_unique_tuple::<
                _,
                _,
                (),
                (),
                unique_ptr_2<
                    TreeNodeStringBasicStringI32,
                    __tree_node_destructor<allocator<TreeNodeStringBasicStringI32>>,
                >,
                *const i32,
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const i32>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl CompilationPriorities {
    pub unsafe fn index_compilation_priority(this: *mut Self, __k: *mut u32) -> *mut CompilationPriority {
        &raw mut (*__tree_iterator::arrow(&TreeCompilationPriority::__emplace_unique_tuple_tuple_2::<tuple_1_2<*mut u32>, TreeNodeCompilationPriority>(&raw mut (*this).__tree, PIECEWISE_CONSTRUCT, &mut forward_as_tuple_2::<u32, _, tuple_1_2<*mut u32>>(__k), forward_as_tuple()).first)).second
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
        MapIteratorStringBasicStringCrashKeyId::from___value_type(TreeStringBasicStringCrashKeyId::__emplace_multi::<
            pair<CrashKeyId, string>,
            _,
        >(&raw mut (*this).__tree, __v))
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
            TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2::find::<_, (), ()>(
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
        pair::from_pair_4(
            TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2::__equal_range_multi_ast_raw_string(
                &raw const (*this).__tree,
                __k,
            ),
        )
    }
}

impl rt::Destroy for MultimapString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultimapString) { MultimapString::destroy(this) }
}
