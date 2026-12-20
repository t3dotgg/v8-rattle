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

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{OpIndex, V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTable_Snapshot};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevGraphBuilder_MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::SubgraphBase_Variable;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::Context;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::wasm::compilation_environment::CompilationEvent;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_value::WasmValue;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list<_Ep> {
    pub __begin_: *const _Ep,
    pub __size_: usize,
}

pub type initializer_list_array_f64_8 = initializer_list<__Cr_array_b7f31<f64, 8>>;

pub type initializer_list_array_f32_16 = initializer_list<__Cr_array_b7f31<f32, 16>>;

pub type initializer_list_array_f32_8 = initializer_list<__Cr_array_b7f31<f32, 8>>;

pub type initializer_list_array_i16_16 = initializer_list<__Cr_array_b7f31<i16, 16>>;

pub type initializer_list_array_i8_32 = initializer_list<__Cr_array_b7f31<i8, 32>>;

pub type initializer_list_array_u8_32 = initializer_list<__Cr_array_b7f31<u8, 32>>;

pub type initializer_list_array_usize_12 = initializer_list<__Cr_array_b7f31<usize, 12>>;

pub type initializer_list_array_usize_4 = initializer_list<__Cr_array_b7f31<usize, 4>>;

pub type initializer_list_array_usize_8 = initializer_list<__Cr_array_b7f31<usize, 8>>;

pub type initializer_list_array_u16_16 = initializer_list<__Cr_array_b7f31<u16, 16>>;

pub type initializer_list_pair_const_i8_ptr_const_i8_ptr = initializer_list<pair<*const i8, *const i8>>;

pub type initializer_list_pair_const_i32_i32 = initializer_list<pair<i32, i32>>;

pub type initializer_list_pair_const_string_string = initializer_list<pair<string, string>>;

pub type initializer_list_pair_const_UseCounterFeature_i32 = initializer_list<pair<u32, i32>>;

pub type initializer_list_51ba = initializer_list<pair<u8, i32>>;

pub type initializer_list_pair_string_usize = initializer_list<pair<string, usize>>;

pub type initializer_list_pair_vector_i32_vector_i32 = initializer_list<pair<vector_i32, vector_i32>>;

pub type initializer_list_pair_u32_f64 = initializer_list<pair<u32, f64>>;

pub type initializer_list_pair_u32_u8 = initializer_list<pair<u32, u8>>;

pub type initializer_list_pair_u32_u32 = initializer_list<pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type initializer_list_a159 = initializer_list<pair<InstanceType, *mut CodeAssemblerLabel>>;

#[cfg(feature = "v8")]
pub type initializer_list_pair_InstanceType_MapRef = initializer_list<pair<InstanceType, MapRef>>;

#[cfg(feature = "v8")]
pub type initializer_list_pair_MachineType_Node_ptr = initializer_list<pair<MachineType, *mut Node>>;

#[cfg(feature = "v8")]
pub type initializer_list_eefb = initializer_list<pair<OpIndex, MemoryRepresentation>>;

#[cfg(feature = "v8")]
pub type initializer_list_13e5 = initializer_list<pair<CompilationEvent, *const i8>>;

#[cfg(feature = "unittests")]
pub type initializer_list_pair_ValueType_bool = initializer_list<pair<ValueType, bool>>;

#[cfg(feature = "testing")]
pub type initializer_list_pair_WasmValue_WasmValue = initializer_list<pair<WasmValue, WasmValue>>;

pub type initializer_list_string_view = initializer_list<basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type initializer_list_SharedFlag = initializer_list<StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type initializer_list_Tagged_Context = initializer_list<internal_Tagged_c3d49<Context, Tagged_HeapObject>>;

#[cfg(feature = "unittests")]
pub type std__initializer_list_Snapshot_6f237 =
    initializer_list<SnapshotTable_Snapshot<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>>;

#[cfg(feature = "v8")]
pub type std__initializer_list_Snapshot_a381a = initializer_list<SnapshotTable_Snapshot<bool, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type std__initializer_list_Snapshot_fd8be = initializer_list<SnapshotTable_Snapshot<i32, NoKeyData>>;

#[cfg(feature = "v8")]
pub type std__initializer_list_Snapshot_947fb = initializer_list<SnapshotTable_Snapshot<MapMaskAndOr, NoKeyData>>;

#[cfg(feature = "v8")]
pub type std__initializer_list_Snapshot_0004d = initializer_list<SnapshotTable_Snapshot<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type std__initializer_list_Snapshot_cb2d3 = initializer_list<SnapshotTable_Snapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type std__initializer_list_Snapshot_25195 = initializer_list<
    SnapshotTable_Snapshot<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type std__initializer_list_Snapshot_a8170 =
    initializer_list<SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type std__initializer_list_Snapshot_7f4a8 = initializer_list<SnapshotTable_Snapshot<*mut ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type std__initializer_list_Snapshot_5658b = initializer_list<SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type std__initializer_list_Snapshot_e85c6 = initializer_list<SnapshotTable_Snapshot<ValueType, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type initializer_list_V_Word32 = initializer_list<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type std__initializer_list_Variable_ptr_efc17 =
    initializer_list<*mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>>;

#[cfg(feature = "v8")]
pub type std__initializer_list_Variable_ptr_ba084 =
    initializer_list<*mut SubgraphBase_Variable<Subgraph_MaglevGraphOptimizer, MaglevGraphOptimizer>>;

impl<_Ep: Copy> initializer_list<_Ep> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<_Ep>(), __size_: 0 } }

    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }

    #[inline]
    pub unsafe fn begin(self) -> *const _Ep { self.__begin_ }

    #[inline]
    pub unsafe fn end(self) -> *const _Ep { self.__begin_.add(self.__size_) }
}
