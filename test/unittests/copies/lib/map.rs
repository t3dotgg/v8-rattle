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
use crate::lib::functional::less;
use crate::lib::json::value::Value;
use crate::lib::map::{
    MapBoolUsize, MapCanonicalTypeIndex, MapConstIteratorSourceTextModuleDescriptorEntry, MapConstIteratorValue,
    MapGcHistogram, MapI32I32Allocator, MapI32MachineRepresentation, MapI32MoveOnlyType, MapI32Pair,
    MapI32UseCounterFeature, MapI32VectorUniquePtr, MapIteratorI32I32, MapIteratorStringBasicStringCrashKeyId,
    MapIteratorValue, MapMachineRepresentation, MapUsizeMoveOnlyType, MapValueCompareI8CharTraitsValueString,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer, MapValueString,
    MultimapSourceTextModuleDescriptorEntry, MultimapString, ShuffleMap, __map_iterator,
};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tree::{
    TreeIteratorI32MoveOnlyType, TreeIteratorUsizeMoveOnlyType, TreeNodeBoolUsizeValueType, TreeNodeI32I32ValueType,
    TreeNodeMachineRepresentation, TreeNodeStringBasicStringCrashKeyId, TreeValueCZString,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_with_arg};
use crate::lib::utility::{PIECEWISE_CONSTRUCT, pair};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstRawStringComparer, SourceTextModuleDescriptorEntry};
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use rt::{Place as _, Ptr, Text as _};

impl MapValueCompareI8CharTraitsValueString {
    #[inline]
    pub unsafe fn call_string(self, __x: Ptr<pair<string, Value>>, __y: Ptr<pair<string, Value>>) -> bool {
        less::<string> { _empty: 0, _of: PhantomData }.call_string(__x.first.p(), __y.first.p())
    }

    #[inline]
    pub unsafe fn call_value_string(self, __x: Ptr<pair<string, Value>>, __y: Ptr<string>) -> bool {
        less::<string> { _empty: 0, _of: PhantomData }.call_string(__x.first.p(), __y)
    }

    #[inline]
    pub unsafe fn call_value_value(self, __x: Ptr<string>, __y: Ptr<pair<string, Value>>) -> bool {
        less::<string> { _empty: 0, _of: PhantomData }.call_string(__x, __y.first.p())
    }
}

impl MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer {
    #[inline]
    pub unsafe fn call_value(
        &self,
        __x: pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
        __y: Ptr<AstRawString>,
    ) -> bool {
        self.p().cast::<AstRawStringComparer>().call(__x.first, __y)
    }

    #[inline]
    pub unsafe fn call_value_value(
        &self,
        __x: Ptr<AstRawString>,
        __y: pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
    ) -> bool {
        self.p().cast::<AstRawStringComparer>().call(__x, __y.first)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapValueCZString {
    pub __tree: TreeValueCZString,
}

impl MapUsizeMoveOnlyType {
    #[inline]
    pub unsafe fn emplace_usize_pair(
        &self,
        __args: Ptr<pair<usize, MoveOnlyType<usize>>>,
    ) -> pair<__map_iterator<TreeIteratorUsizeMoveOnlyType>, bool> {
        pair::<__map_iterator<TreeIteratorUsizeMoveOnlyType>, bool>::from_pair(
            self.__tree.__emplace_unique::<pair<usize, MoveOnlyType<usize>>, usize>(__args),
        )
    }
}

impl MapValueString {
    #[inline]
    pub unsafe fn insert_string(
        &self,
        __pos: MapConstIteratorValue,
        __p: Ptr<pair<string, Value>>,
    ) -> MapIteratorValue {
        MapIteratorValue::from___value_type(
            self.__tree.__emplace_hint_unique_tree_const_iterator::<pair<string, Value>, string>(__pos.__i, __p).first,
        )
    }
}

impl MapI32MoveOnlyType {
    #[inline]
    pub unsafe fn insert_i32(
        &self,
        __v: Ptr<pair<i32, MoveOnlyType<i32>>>,
    ) -> pair<__map_iterator<TreeIteratorI32MoveOnlyType>, bool> {
        pair::<__map_iterator<TreeIteratorI32MoveOnlyType>, bool>::from_pair(
            self.__tree.__emplace_unique_i32_value_type(__v),
        )
    }
}

impl MapI32I32Allocator {
    #[inline]
    pub unsafe fn try_emplace_copy_i32(&self, __k: Ptr<i32>, __args: Ptr<i32>) -> pair<MapIteratorI32I32, bool> {
        pair::<MapIteratorI32I32, bool>::from_pair(self.__tree.__emplace_unique_tuple_tuple(
            PIECEWISE_CONSTRUCT,
            Ptr::to(&mut forward_as_tuple_with_arg(__k)),
            Ptr::to(&mut forward_as_tuple_with_arg(__args)),
        ))
    }

    #[inline]
    pub unsafe fn try_emplace(&self, __k: Ptr<i32>, __args: Ptr<i32>) -> pair<MapIteratorI32I32, bool> {
        pair::<MapIteratorI32I32, bool>::from_pair(self.__tree.__emplace_unique_tuple_tuple(
            PIECEWISE_CONSTRUCT,
            Ptr::to(&mut forward_as_tuple(__k)),
            Ptr::to(&mut forward_as_tuple_with_arg(__args)),
        ))
    }

    #[inline]
    pub unsafe fn find_mut_i32(&self, __k: Ptr<i32>) -> MapIteratorI32I32 {
        MapIteratorI32I32::from___value_type(self.__tree.find_mut::<_, TreeNodeI32I32ValueType>(__k))
    }

    #[inline]
    pub unsafe fn count_i32(&self, __k: Ptr<i32>) -> usize { self.__tree.__count_unique_i32(__k) }
}

impl rt::Destroy for MapI32I32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32I32Allocator) { MapI32I32Allocator::destroy_5(&*this) }
}

impl rt::Destroy for MapI32Pair {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32Pair) { MapI32Pair::destroy_4(&*this) }
}

impl rt::Destroy for MapValueString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapValueString) { MapValueString::destroy(&*this) }
}

impl rt::Destroy for MapI32VectorUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32VectorUniquePtr) { MapI32VectorUniquePtr::destroy(&*this) }
}

impl rt::Destroy for MapGcHistogram {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapGcHistogram) { MapGcHistogram::destroy(&*this) }
}

impl rt::Destroy for MapCanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapCanonicalTypeIndex) { MapCanonicalTypeIndex::destroy(&*this) }
}

impl rt::Destroy for MapBoolUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapBoolUsize) {
        MapBoolUsize::destroy_3::<allocator<TreeNodeBoolUsizeValueType>>(&*this)
    }
}

impl rt::Destroy for MapI32UseCounterFeature {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32UseCounterFeature) { MapI32UseCounterFeature::destroy_4(&*this) }
}

impl rt::Destroy for MapI32MachineRepresentation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32MachineRepresentation) { MapI32MachineRepresentation::destroy_4(&*this) }
}

impl rt::Destroy for MapMachineRepresentation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapMachineRepresentation) {
        MapMachineRepresentation::destroy_3::<allocator<TreeNodeMachineRepresentation>>(&*this)
    }
}

impl rt::Destroy for ShuffleMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShuffleMap) { ShuffleMap::destroy_4(&*this) }
}

impl MultimapString {
    #[inline]
    pub unsafe fn insert_crash_key_id(
        &self,
        __v: Ptr<pair<CrashKeyId, string>>,
    ) -> MapIteratorStringBasicStringCrashKeyId {
        MapIteratorStringBasicStringCrashKeyId::from___value_type(
            self.__tree.__emplace_multi::<pair<CrashKeyId, string>, _>(__v),
        )
    }

    #[inline]
    pub unsafe fn clear(&self) { self.__tree.clear::<TreeNodeStringBasicStringCrashKeyId>(); }
}

impl MultimapSourceTextModuleDescriptorEntry {
    #[inline]
    pub unsafe fn find_ast_raw_string(
        &self,
        __k: Ptr<Ptr<AstRawString>>,
    ) -> MapConstIteratorSourceTextModuleDescriptorEntry {
        MapConstIteratorSourceTextModuleDescriptorEntry::from___value_type(self.__tree.find(__k))
    }

    #[inline]
    pub unsafe fn count(&self, __k: Ptr<Ptr<AstRawString>>) -> usize { self.__tree.__count_multi(__k) }

    #[inline]
    pub unsafe fn equal_range_ast_raw_string(
        &self,
        __k: Ptr<Ptr<AstRawString>>,
    ) -> pair<MapConstIteratorSourceTextModuleDescriptorEntry, MapConstIteratorSourceTextModuleDescriptorEntry> {
        pair::from_pair_4(self.__tree.__equal_range_multi(__k))
    }
}

impl rt::Destroy for MultimapString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultimapString) { MultimapString::destroy(&*this) }
}
