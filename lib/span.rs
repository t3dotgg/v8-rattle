// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/span

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string_view::basic_string_view;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer_a72d;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_relaxed_simd_unittest::FMOperation;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalVector, MaybeLocal};
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String_;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::lib::__fwd::span::dynamic_extent;
#[cfg(feature = "v8")]
use crate::lib::__ranges::data::data;
#[cfg(feature = "v8")]
use crate::lib::__ranges::size::size;
#[cfg(feature = "v8")]
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer_KnownCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, FloatWithBits, OpIndex, V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMap_Entry;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTable_Snapshot};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducer_7c92;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_Entry;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, Handle};
#[cfg(feature = "v8")]
use crate::src::maglev::hamt::HAMT;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc_node_info::InputLocation;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instruction_stream::InstructionStream;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Boolean;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::string::InternalizedString;
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfo;
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::ExposedTrustedObject;
#[cfg(feature = "v8")]
use crate::src::objects::union::Union_Smi_HeapNumber_Undefined;
#[cfg(feature = "v8")]
use crate::src::regexp::experimental::experimental_interpreter::NfaInterpreter_LastInputIndex;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::InliningTree;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmFuncRef;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_a3ba1<_Tp, const _Extent: usize, T> {
    pub __data_: T,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type span_const_f64_128 = __Cr_span_a3ba1<f64, 128, *const f64>;

pub type span_const_f32_128 = __Cr_span_a3ba1<f32, 128, *const f32>;

pub type span_const_i32_128 = __Cr_span_a3ba1<i32, 128, *const i32>;

pub type span_const_i32_3 = __Cr_span_a3ba1<i32, 3, *const i32>;

pub type span_const_i64_128 = __Cr_span_a3ba1<i64, 128, *const i64>;

pub type span_const_isize_128 = __Cr_span_a3ba1<isize, 128, *const isize>;

pub type span_const_i16_128 = __Cr_span_a3ba1<i16, 128, *const i16>;

pub type span_const_i8_128 = __Cr_span_a3ba1<i8, 128, *const i8>;

pub type span_const_u8_128 = __Cr_span_a3ba1<u8, 128, *const u8>;

pub type span_const_u32_128 = __Cr_span_a3ba1<u32, 128, *const u32>;

pub type span_const_u64_128 = __Cr_span_a3ba1<u64, 128, *const u64>;

pub type span_const_usize_128 = __Cr_span_a3ba1<usize, 128, *const usize>;

pub type span_const_u16_128 = __Cr_span_a3ba1<u16, 128, *const u16>;

pub type span_f64_0 = __Cr_span_a3ba1<f64, 0, *mut f64>;

pub type span_f64_128 = __Cr_span_a3ba1<f64, 128, *mut f64>;

pub type span_f32_0 = __Cr_span_a3ba1<f32, 0, *mut f32>;

pub type span_f32_128 = __Cr_span_a3ba1<f32, 128, *mut f32>;

pub type span_i32_0 = __Cr_span_a3ba1<i32, 0, *mut i32>;

pub type span_i32_128 = __Cr_span_a3ba1<i32, 128, *mut i32>;

pub type span_i32_3 = __Cr_span_a3ba1<i32, 3, *mut i32>;

pub type span_i64_0 = __Cr_span_a3ba1<i64, 0, *mut i64>;

pub type span_i64_128 = __Cr_span_a3ba1<i64, 128, *mut i64>;

pub type span_isize_0 = __Cr_span_a3ba1<isize, 0, *mut isize>;

pub type span_isize_128 = __Cr_span_a3ba1<isize, 128, *mut isize>;

pub type span_i16_0 = __Cr_span_a3ba1<i16, 0, *mut i16>;

pub type span_i16_128 = __Cr_span_a3ba1<i16, 128, *mut i16>;

pub type span_i8_0 = __Cr_span_a3ba1<i8, 0, *mut i8>;

pub type span_i8_128 = __Cr_span_a3ba1<i8, 128, *mut i8>;

pub type span_u8_0 = __Cr_span_a3ba1<u8, 0, *mut u8>;

pub type span_u8_128 = __Cr_span_a3ba1<u8, 128, *mut u8>;

pub type span_u32_0 = __Cr_span_a3ba1<u32, 0, *mut u32>;

pub type span_u32_128 = __Cr_span_a3ba1<u32, 128, *mut u32>;

pub type span_u64_0 = __Cr_span_a3ba1<u64, 0, *mut u64>;

pub type span_u64_128 = __Cr_span_a3ba1<u64, 128, *mut u64>;

pub type span_usize_0 = __Cr_span_a3ba1<usize, 0, *mut usize>;

pub type span_usize_128 = __Cr_span_a3ba1<usize, 128, *mut usize>;

pub type span_u16_0 = __Cr_span_a3ba1<u16, 0, *mut u16>;

pub type span_u16_128 = __Cr_span_a3ba1<u16, 128, *mut u16>;

impl<_Tp: Copy> __Cr_span_a3ba1<_Tp, 0, *mut _Tp> {
    #[inline]
    pub unsafe fn new_usize(__first: *mut _Tp, __count: usize) -> Self {
        let this = Self { __data_: __first, _of: std::marker::PhantomData };
        rt::check!(0 == __count, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl<_Tp: Copy, const _Extent: usize> __Cr_span_a3ba1<_Tp, _Extent, *const _Tp> {
    #[inline]
    pub unsafe fn __Cr_new_T_240b5(__arr: *const [_Tp; _Extent]) -> Self {
        Self { __data_: __arr as *const _Tp, _of: std::marker::PhantomData }
    }
}

impl<_Tp: Copy, const _Extent: usize> __Cr_span_a3ba1<_Tp, _Extent, *mut _Tp> {
    #[inline]
    pub unsafe fn __Cr_new_T_dfc59(__arr: *mut [_Tp; _Extent]) -> Self {
        Self { __data_: __arr as *mut _Tp, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_end_const_8b7bd(self) -> __wrap_iter<*mut _Tp> {
        __wrap_iter::<*mut _Tp>::new_T(self.data().add(self.size()))
    }
}

impl<_Tp: Copy, const _Extent: usize, T: Copy> __Cr_span_a3ba1<_Tp, _Extent, T> {
    #[inline]
    pub unsafe fn size(self) -> usize { _Extent }

    #[inline]
    pub unsafe fn data(self) -> T { self.__data_ }

    /// [span.iter], span iterator support
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<T> { __wrap_iter::<T>::new_T(self.data()) }
}

impl<_Tp: Copy> __Cr_span_a3ba1<_Tp, 128, *const _Tp> {
    #[inline]
    pub unsafe fn __Cr_end_const_45147(self) -> __wrap_iter<*const _Tp> {
        __wrap_iter::<*const _Tp>::new_T(self.data().add(self.size()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_af3c9<_Tp, T> {
    pub __data_: T,
    pub __size_: usize,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type span_const_optional_Value = __Cr_span_af3c9<__Cr_optional_15d95<u32>, *const __Cr_optional_15d95<u32>>;

pub type span_const_string_view =
    __Cr_span_af3c9<basic_string_view<i8, char_traits_i8>, *const basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "v8")]
pub type span_const_Local_Context = __Cr_span_af3c9<Local<Context>, *const Local<Context>>;

#[cfg(feature = "v8")]
pub type span_const_Local_String_ = __Cr_span_af3c9<Local<String_>, *const Local<String_>>;

#[cfg(feature = "v8")]
pub type span_const_Local_Value = __Cr_span_af3c9<Local<Value>, *const Local<Value>>;

#[cfg(feature = "v8")]
pub type span_const_DirectHandle_AccessorInfo =
    __Cr_span_af3c9<DirectHandle<AccessorInfo>, *const DirectHandle<AccessorInfo>>;

#[cfg(feature = "v8")]
pub type span_ab9c = __Cr_span_af3c9<DirectHandle<ExposedTrustedObject>, *const DirectHandle<ExposedTrustedObject>>;

#[cfg(feature = "v8")]
pub type span_c866 = __Cr_span_af3c9<DirectHandle<FunctionTemplateInfo>, *const DirectHandle<FunctionTemplateInfo>>;

#[cfg(feature = "v8")]
pub type span_2ee4 = __Cr_span_af3c9<DirectHandle<InstructionStream>, *const DirectHandle<InstructionStream>>;

#[cfg(feature = "v8")]
pub type span_5f51 = __Cr_span_af3c9<DirectHandle<InterceptorInfo>, *const DirectHandle<InterceptorInfo>>;

#[cfg(feature = "v8")]
pub type span_const_DirectHandle_Map = __Cr_span_af3c9<DirectHandle<Map>, *const DirectHandle<Map>>;

#[cfg(feature = "v8")]
pub type span_const_DirectHandle_Object = __Cr_span_af3c9<DirectHandle<Object>, *const DirectHandle<Object>>;

#[cfg(feature = "v8")]
pub type span_const_DirectHandle_Script = __Cr_span_af3c9<DirectHandle<Script>, *const DirectHandle<Script>>;

#[cfg(feature = "v8")]
pub type span_const_DirectHandle_String_ = __Cr_span_af3c9<
    DirectHandle<crate::src::objects::string::String_>,
    *const DirectHandle<crate::src::objects::string::String_>,
>;

#[cfg(feature = "v8")]
pub type span_const_Handle_Map = __Cr_span_af3c9<Handle<Map>, *const Handle<Map>>;

#[cfg(feature = "unittests")]
pub type __Cr_span_const_Snapshot_3c66b = __Cr_span_af3c9<
    SnapshotTable_Snapshot<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
    *const SnapshotTable_Snapshot<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_const_Snapshot_6377f =
    __Cr_span_af3c9<SnapshotTable_Snapshot<bool, NoKeyData>, *const SnapshotTable_Snapshot<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_span_const_Snapshot_e7664 = __Cr_span_af3c9<
    SnapshotTable_Snapshot<*const ValueNode, NoKeyData>,
    *const SnapshotTable_Snapshot<*const ValueNode, NoKeyData>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_span_const_Snapshot_a62bf =
    __Cr_span_af3c9<SnapshotTable_Snapshot<i32, NoKeyData>, *const SnapshotTable_Snapshot<i32, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_span_const_Snapshot_bdf5d = __Cr_span_af3c9<
    SnapshotTable_Snapshot<MapMaskAndOr, NoKeyData>,
    *const SnapshotTable_Snapshot<MapMaskAndOr, NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_const_Snapshot_bb8c1 =
    __Cr_span_af3c9<SnapshotTable_Snapshot<OpIndex, KeyData>, *const SnapshotTable_Snapshot<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_span_const_Snapshot_f18bf = __Cr_span_af3c9<
    SnapshotTable_Snapshot<OpIndex, VariableData>,
    *const SnapshotTable_Snapshot<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_const_Snapshot_f416d = __Cr_span_af3c9<
    SnapshotTable_Snapshot<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
    *const SnapshotTable_Snapshot<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_const_Snapshot_caab5 = __Cr_span_af3c9<
    SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>,
    *const SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_const_Snapshot_9bb75 =
    __Cr_span_af3c9<SnapshotTable_Snapshot<Type, NoKeyData>, *const SnapshotTable_Snapshot<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_span_const_Snapshot_73a51 = __Cr_span_af3c9<
    SnapshotTable_Snapshot<*mut ValueNode, NoKeyData>,
    *const SnapshotTable_Snapshot<*mut ValueNode, NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_const_Snapshot_2ee18 = __Cr_span_af3c9<
    SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    *const SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_const_Snapshot_a8ff6 =
    __Cr_span_af3c9<SnapshotTable_Snapshot<ValueType, NoKeyData>, *const SnapshotTable_Snapshot<ValueType, NoKeyData>>;

#[cfg(feature = "v8")]
pub type span_const_V_Any = __Cr_span_af3c9<V<Any>, *const V<Any>>;

#[cfg(feature = "unittests")]
pub type span_const_V_Word32 = __Cr_span_af3c9<V<WordWithBits<32>>, *const V<WordWithBits<32>>>;

#[cfg(feature = "unittests")]
pub type span_const_FMOperation_f64 = __Cr_span_af3c9<FMOperation<f64>, *const FMOperation<f64>>;

#[cfg(feature = "unittests")]
pub type span_const_FMOperation_f32 = __Cr_span_af3c9<FMOperation<f32>, *const FMOperation<f32>>;

#[cfg(feature = "v8")]
pub type span_pair_ValueNode_ptr_InputLocation =
    __Cr_span_af3c9<pair<*mut ValueNode, InputLocation>, *mut pair<*mut ValueNode, InputLocation>>;

pub type span_string_view =
    __Cr_span_af3c9<basic_string_view<i8, char_traits_i8>, *mut basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "v8")]
pub type span_Local_Value = __Cr_span_af3c9<Local<Value>, *mut Local<Value>>;

#[cfg(feature = "v8")]
pub type span_MaybeLocal_Value = __Cr_span_af3c9<MaybeLocal<Value>, *mut MaybeLocal<Value>>;

#[cfg(feature = "v8")]
pub type span_Vector_InliningTree_ptr =
    __Cr_span_af3c9<base_Vector_02473<*mut InliningTree>, *mut base_Vector_02473<*mut InliningTree>>;

#[cfg(feature = "v8")]
pub type span_DirectHandle_InternalizedString =
    __Cr_span_af3c9<DirectHandle<InternalizedString>, *mut DirectHandle<InternalizedString>>;

#[cfg(feature = "v8")]
pub type span_DirectHandle_Map = __Cr_span_af3c9<DirectHandle<Map>, *mut DirectHandle<Map>>;

#[cfg(feature = "v8")]
pub type span_DirectHandle_Object = __Cr_span_af3c9<DirectHandle<Object>, *mut DirectHandle<Object>>;

#[cfg(feature = "v8")]
pub type span_DirectHandle_String_ = __Cr_span_af3c9<
    DirectHandle<crate::src::objects::string::String_>,
    *mut DirectHandle<crate::src::objects::string::String_>,
>;

#[cfg(feature = "v8")]
pub type span_Handle_Map = __Cr_span_af3c9<Handle<Map>, *mut Handle<Map>>;

#[cfg(feature = "unittests")]
pub type __Cr_span_Entry_58b61 = __Cr_span_af3c9<
    LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>,
    *mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_Snapshot_2e24b =
    __Cr_span_af3c9<SnapshotTable_Snapshot<bool, NoKeyData>, *mut SnapshotTable_Snapshot<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_span_Snapshot_e3dd7 = __Cr_span_af3c9<
    SnapshotTable_Snapshot<*const ValueNode, NoKeyData>,
    *mut SnapshotTable_Snapshot<*const ValueNode, NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_Snapshot_09cc1 = __Cr_span_af3c9<
    SnapshotTable_Snapshot<MapMaskAndOr, NoKeyData>,
    *mut SnapshotTable_Snapshot<MapMaskAndOr, NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_Snapshot_25613 =
    __Cr_span_af3c9<SnapshotTable_Snapshot<OpIndex, KeyData>, *mut SnapshotTable_Snapshot<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_span_Snapshot_ed584 =
    __Cr_span_af3c9<SnapshotTable_Snapshot<OpIndex, VariableData>, *mut SnapshotTable_Snapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __Cr_span_Snapshot_30603 = __Cr_span_af3c9<
    SnapshotTable_Snapshot<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
    *mut SnapshotTable_Snapshot<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_Snapshot_a76ea = __Cr_span_af3c9<
    SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_Snapshot_81775 =
    __Cr_span_af3c9<SnapshotTable_Snapshot<Type, NoKeyData>, *mut SnapshotTable_Snapshot<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_span_Snapshot_4d395 = __Cr_span_af3c9<
    SnapshotTable_Snapshot<*mut ValueNode, NoKeyData>,
    *mut SnapshotTable_Snapshot<*mut ValueNode, NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_Snapshot_5da88 = __Cr_span_af3c9<
    SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type __Cr_span_Snapshot_2565c =
    __Cr_span_af3c9<SnapshotTable_Snapshot<ValueType, NoKeyData>, *mut SnapshotTable_Snapshot<ValueType, NoKeyData>>;

#[cfg(feature = "v8")]
pub type span_V_BigInt = __Cr_span_af3c9<V<BigInt>, *mut V<BigInt>>;

#[cfg(feature = "v8")]
pub type span_V_Boolean = __Cr_span_af3c9<V<Boolean>, *mut V<Boolean>>;

#[cfg(feature = "v8")]
pub type span_V_HeapObject = __Cr_span_af3c9<V<HeapObject>, *mut V<HeapObject>>;

#[cfg(feature = "v8")]
pub type span_V_InternalizedString = __Cr_span_af3c9<V<InternalizedString>, *mut V<InternalizedString>>;

#[cfg(feature = "v8")]
pub type span_V_Map = __Cr_span_af3c9<V<Map>, *mut V<Map>>;

#[cfg(feature = "v8")]
pub type span_V_Object = __Cr_span_af3c9<V<Object>, *mut V<Object>>;

#[cfg(feature = "v8")]
pub type span_V_Smi = __Cr_span_af3c9<V<Smi>, *mut V<Smi>>;

#[cfg(feature = "v8")]
pub type span_V_String_ =
    __Cr_span_af3c9<V<crate::src::objects::string::String_>, *mut V<crate::src::objects::string::String_>>;

#[cfg(feature = "v8")]
pub type span_V_Union_Smi_HeapNumber_Undefined =
    __Cr_span_af3c9<V<Union_Smi_HeapNumber_Undefined>, *mut V<Union_Smi_HeapNumber_Undefined>>;

#[cfg(feature = "v8")]
pub type span_V_WasmFuncRef = __Cr_span_af3c9<V<WasmFuncRef>, *mut V<WasmFuncRef>>;

#[cfg(feature = "v8")]
pub type span_V_Any = __Cr_span_af3c9<V<Any>, *mut V<Any>>;

#[cfg(feature = "v8")]
pub type span_V_Float64 = __Cr_span_af3c9<V<FloatWithBits<64>>, *mut V<FloatWithBits<64>>>;

#[cfg(feature = "v8")]
pub type span_V_Word32 = __Cr_span_af3c9<V<WordWithBits<32>>, *mut V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type span_V_Word64 = __Cr_span_af3c9<V<WordWithBits<64>>, *mut V<WordWithBits<64>>>;

#[cfg(feature = "v8")]
pub type __Cr_span_Entry_ace6a = __Cr_span_af3c9<
    ValueNumberingReducer_Entry<TypeInferenceReducer_7c92>,
    *mut ValueNumberingReducer_Entry<TypeInferenceReducer_7c92>,
>;

#[cfg(feature = "v8")]
pub type span_HAMT_ValueNode_ptr_Range = __Cr_span_af3c9<HAMT<*mut ValueNode, Range>, *mut HAMT<*mut ValueNode, Range>>;

#[cfg(feature = "v8")]
pub type __Cr_span_LastInputIndex_c837c =
    __Cr_span_af3c9<NfaInterpreter_LastInputIndex<u8>, *mut NfaInterpreter_LastInputIndex<u8>>;

#[cfg(feature = "v8")]
pub type __Cr_span_LastInputIndex_22c5e =
    __Cr_span_af3c9<NfaInterpreter_LastInputIndex<u16>, *mut NfaInterpreter_LastInputIndex<u16>>;

impl<_Tp: Copy> __Cr_span_af3c9<_Tp, *mut _Tp> {
    /// [span.cons], span constructors, copy, assignment, and destructor
    #[inline]
    pub unsafe fn __Cr_new_eeca1() -> Self {
        Self { __data_: std::ptr::null_mut::<_Tp>(), __size_: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_usize_439_06eeb(__first: *mut _Tp, __count: usize) -> Self {
        let this = Self { __data_: __first, __size_: __count, _of: std::marker::PhantomData };
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_T_452_e3f5f<const _Sz: usize>(__arr: *mut [_Tp; _Sz]) -> Self {
        Self { __data_: __arr as *mut _Tp, __size_: _Sz, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_456_04e8d<const _Sz: usize>(__arr: *mut __Cr_array_b7f31<_Tp, _Sz>) -> Self {
        Self { __data_: __Cr_array_b7f31::<_Tp, _Sz>::data(__arr), __size_: _Sz, _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_new_T_465_20c53(__r: base_Vector_02473<_Tp>) -> Self {
        Self {
            __data_: data.__data_call_T_const_54_80faf::<_Tp>(__r),
            __size_: size.__size_call_T_const_83_e57df::<_Tp>(__r),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_first_usize_const_55157(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:485: libc++ Hardening assertion __count <= size() failed: span<T>::first(count): count out of range\n".as_ptr()));
        Self::__Cr_new_T_usize_439_06eeb(self.data(), __count)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_subspan_usize_usize_const_0928d(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::__Cr_new_T_usize_439_06eeb(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::__Cr_new_T_usize_439_06eeb(self.data().add(__offset), __count)
    }

    #[inline]
    pub unsafe fn __Cr_op_index_usize_const_83f89(self, __idx: usize) -> *mut _Tp {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }

    #[inline]
    pub unsafe fn __Cr_front_const_ff6f1(self) -> *mut _Tp {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }

    #[inline]
    pub unsafe fn __Cr_back_const_946b1(self) -> *mut _Tp {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:538: libc++ Hardening assertion !empty() failed: span<T>::back() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(self.size().wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn __Cr_end_const_0c91f(self) -> __wrap_iter<*mut _Tp> {
        __wrap_iter::<*mut _Tp>::new_T(self.data().add(self.size()))
    }
}

impl<_Tp: Copy> __Cr_span_af3c9<_Tp, *const _Tp> {
    #[inline]
    pub unsafe fn __Cr_new_3936d() -> Self {
        Self { __data_: std::ptr::null::<_Tp>(), __size_: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_usize_439_c8865(__first: *const _Tp, __count: usize) -> Self {
        let this = Self { __data_: __first, __size_: __count, _of: std::marker::PhantomData };
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_T_usize_439_87c3f(__first: *mut _Tp, __count: usize) -> Self {
        let this = Self { __data_: __first, __size_: __count, _of: std::marker::PhantomData };
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_T_452_73aef<const _Sz: usize>(__arr: *const [_Tp; _Sz]) -> Self {
        Self { __data_: __arr as *const _Tp, __size_: _Sz, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_456_96da9<const _Sz: usize>(__arr: *mut __Cr_array_b7f31<_Tp, _Sz>) -> Self {
        Self { __data_: __Cr_array_b7f31::<_Tp, _Sz>::data(__arr), __size_: _Sz, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_T_461<const _Sz: usize>(__arr: *const __Cr_array_b7f31<_Tp, _Sz>) -> Self {
        Self { __data_: __Cr_array_b7f31::<_Tp, _Sz>::data_const(__arr), __size_: _Sz, _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_new_T_465_dbea9(__r: base_Vector_d161b<_Tp>) -> Self {
        Self {
            __data_: data.__data_call_T_const_54_67c95::<_Tp>(__r),
            __size_: size.__size_call_T_const_83_a25c1::<_Tp>(__r),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_new_T_465_db797(__r: base_Vector_02473<_Tp>) -> Self {
        Self {
            __data_: data.__data_call_T_const_54_80faf::<_Tp>(__r),
            __size_: size.__size_call_T_const_83_e57df::<_Tp>(__r),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_new_T_465_12c53(__r: *mut __Cr_vector_a38e9<_Tp, allocator<_Tp>>) -> Self {
        Self {
            __data_: data.__data_call_T_const_54_2b195::<_Tp>(__r),
            __size_: size.__size_call_T_const_83_1567f::<_Tp>(__r),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_468_fc02b(__other: __Cr_span_af3c9<_Tp, *mut _Tp>) -> Self {
        Self { __data_: __other.data(), __size_: __other.size(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_first_usize_const_df221(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:485: libc++ Hardening assertion __count <= size() failed: span<T>::first(count): count out of range\n".as_ptr()));
        Self::__Cr_new_T_usize_439_c8865(self.data(), __count)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_subspan_usize_usize_const_b53e7(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::__Cr_new_T_usize_439_c8865(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::__Cr_new_T_usize_439_c8865(self.data().add(__offset), __count)
    }

    #[inline]
    pub unsafe fn size_bytes(self) -> usize { self.__size_.wrapping_mul(size_of::<_Tp>()) }

    #[inline]
    pub unsafe fn __Cr_op_index_usize_const_0f167(self, __idx: usize) -> *const _Tp {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }

    #[inline]
    pub unsafe fn __Cr_front_const_a7c59(self) -> *const _Tp {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }

    #[inline]
    pub unsafe fn __Cr_back_const_067c5(self) -> *const _Tp {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:538: libc++ Hardening assertion !empty() failed: span<T>::back() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(self.size().wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn __Cr_end_const_2c54d(self) -> __wrap_iter<*const _Tp> {
        __wrap_iter::<*const _Tp>::new_T(self.data().add(self.size()))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_span_af3c9<Local<T>, *const Local<T>> {
    #[inline]
    pub unsafe fn __Cr_new_T_465_33ddd(__r: *mut LocalVector<T>) -> Self {
        Self {
            __data_: data.__data_call_T_const_54_618d7::<T>(__r),
            __size_: size.__size_call_T_const_83_43025::<T>(__r),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> __Cr_span_af3c9<i32, T> {
    #[inline]
    pub unsafe fn __Cr_new_T_468_d3d23(__other: __Cr_span_a3ba1<i32, 3, T>) -> Self {
        Self { __data_: __other.data(), __size_: __other.size(), _of: std::marker::PhantomData }
    }
}

impl<_Tp: Copy, T: Copy> __Cr_span_af3c9<_Tp, T> {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }

    #[inline]
    pub unsafe fn data(self) -> T { self.__data_ }

    /// [span.iter], span iterator support
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<T> { __wrap_iter::<T>::new_T(self.data()) }
}
