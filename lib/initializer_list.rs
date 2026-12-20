// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/initializer_list

use crate::lib::array::array;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_2;
use crate::lib::utility::pair;
use crate::lib::vector::VectorI32Allocator;
use crate::opaque::SharedFlagTag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::TestBodyKeyData;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::UseCounterFeature;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{OpIndex, V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::KeyData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableSnapshot;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::SubgraphBaseVariable;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::wasm::compilation_environment::CompilationEvent;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_value::WasmValue;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list<_Ep> {
    pub __begin: *const _Ep,
    pub __size: usize,
}

pub type InitializerListF64 = initializer_list<array<f64, 8>>;

pub type InitializerListF32_16 = initializer_list<array<f32, 16>>;

pub type InitializerListF32_8 = initializer_list<array<f32, 8>>;

pub type InitializerListI16 = initializer_list<array<i16, 16>>;

pub type InitializerListI8 = initializer_list<array<i8, 32>>;

pub type InitializerListU8 = initializer_list<array<u8, 32>>;

pub type InitializerListUsize12 = initializer_list<array<usize, 12>>;

pub type InitializerListUsize4 = initializer_list<array<usize, 4>>;

pub type InitializerListUsize8 = initializer_list<array<usize, 8>>;

pub type InitializerListU16 = initializer_list<array<u16, 16>>;

pub type InitializerListStrPair = initializer_list<pair<*const i8, *const i8>>;

pub type InitializerListI32Pair = initializer_list<pair<i32, i32>>;

#[cfg(feature = "unittests")]
pub type InitializerListUseCounterFeature = initializer_list<pair<UseCounterFeature, i32>>;

#[cfg(feature = "unittests")]
pub type InitializerListMachineRepresentation = initializer_list<pair<MachineRepresentation, i32>>;

pub type InitializerListI32VectorPair = initializer_list<pair<VectorI32Allocator, VectorI32Allocator>>;

pub type InitializerListU32F64 = initializer_list<pair<u32, f64>>;

pub type InitializerListU32I32 = initializer_list<pair<u32, i32>>;

pub type InitializerListU32U8 = initializer_list<pair<u32, u8>>;

pub type InitializerListU32U32 = initializer_list<pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type InitializerListInstanceTypeCodeAssemblerLabel = initializer_list<pair<InstanceType, *mut CodeAssemblerLabel>>;

#[cfg(feature = "v8")]
pub type InitializerListInstanceTypeMapRef = initializer_list<pair<InstanceType, MapRef>>;

#[cfg(feature = "v8")]
pub type InitializerListMachineType = initializer_list<pair<MachineType, *mut Node>>;

#[cfg(feature = "v8")]
pub type InitializerListOpIndex = initializer_list<pair<OpIndex, MemoryRepresentation>>;

#[cfg(feature = "v8")]
pub type InitializerListCompilationEvent = initializer_list<pair<CompilationEvent, *const i8>>;

#[cfg(feature = "unittests")]
pub type InitializerListValueType = initializer_list<pair<ValueType, bool>>;

#[cfg(feature = "testing")]
pub type InitializerListWasmValue = initializer_list<pair<WasmValue, WasmValue>>;

pub type InitializerListStringView = initializer_list<basic_string_view<i8, CharTraitsI8>>;

pub type InitializerListStrTuple = initializer_list<tuple_2<*const i8, i32>>;

#[cfg(feature = "unittests")]
pub type InitializerListSharedFlag = initializer_list<StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "unittests")]
pub type InitializerListSnapshotTableSnapshot = initializer_list<SnapshotTableSnapshot<bool, TestBodyKeyData>>;

#[cfg(feature = "v8")]
pub type InitializerListSnapshotTableSnapshot_2 = initializer_list<SnapshotTableSnapshot<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type InitializerListSnapshotTableSnapshot_3 = initializer_list<SnapshotTableSnapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type InitializerListSnapshotTableSnapshot_4 =
    initializer_list<SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>>;

#[cfg(feature = "v8")]
pub type InitializerListSnapshotTableSnapshot_5 =
    initializer_list<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type InitializerListSnapshotTableSnapshot_6 = initializer_list<SnapshotTableSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type InitializerListWord32 = initializer_list<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type InitializerListSubgraphBaseVariable =
    initializer_list<*mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>;

#[cfg(feature = "v8")]
pub type InitializerListSubgraphBaseVariable_2 =
    initializer_list<*mut SubgraphBaseVariable<SubgraphMaglevGraphOptimizer, MaglevGraphOptimizer>>;

impl<_Ep: Copy> initializer_list<_Ep> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin: std::ptr::null::<_Ep>(), __size: 0 } }

    #[inline]
    pub unsafe fn size(self) -> usize { self.__size }

    #[inline]
    pub unsafe fn begin(self) -> *const _Ep { self.__begin }

    #[inline]
    pub unsafe fn end(self) -> *const _Ep { self.__begin.add(self.__size) }
}
