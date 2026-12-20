// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::include::v8_local_handle::{Local, LocalVector};
use crate::include::v8_value::Value;
use crate::lib::__algorithm::equal::{
    __Cr_equal_T_T_T_T_315_1a62f, __Cr_equal_T_T_T_T_315_5e23b, __Cr_equal_T_T_T_T_315_943d9,
};
use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::__iterator::data::{
    __Cr_data_T_25_37cc3, __Cr_data_T_25_39683, __Cr_data_T_25_42f5f, __Cr_data_T_25_7f2cf, __Cr_data_T_25_b71a5,
    __Cr_data_T_25_cb493, __Cr_data_T_25_f162d, __Cr_data_T_31_1abc7, __Cr_data_T_31_2a697, __Cr_data_T_31_4bc01,
    __Cr_data_T_31_57bb3, __Cr_data_T_31_670ef, __Cr_data_T_31_cfca7, __Cr_data_T_31_d8397, __Cr_data_T_31_f04cd,
    __Cr_data_T_37_2c34d, __Cr_data_T_37_40e5b, data_DirectHandleVector_Object, data_LocalVector_Value,
    data_ResizableBuffer_u8, data_UseIntervalVector, data_UsePositionVector, data_Vector_ValueNode_ptr,
    data_Vector_const_OpIndex, data_span_const_u8, data_string, data_string_31, data_string_view,
};
use crate::lib::__iterator::reverse_iterator::{make_reverse_iterator, reverse_iterator};
use crate::lib::__iterator::size::{
    __Cr_size_T_29_0350b, __Cr_size_T_29_1840f, __Cr_size_T_29_1b741, __Cr_size_T_29_20b03, __Cr_size_T_29_462f9,
    __Cr_size_T_29_4e249, __Cr_size_T_29_5ec93, __Cr_size_T_29_60165, __Cr_size_T_29_8d5b5, __Cr_size_T_29_9d331,
    __Cr_size_T_29_aa825, __Cr_size_T_29_b1df7, __Cr_size_T_29_d889f, size_34,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::array::{__Cr_array_8103f, __Cr_array_b7f31};
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::algorithm::Copy_;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::base_SmallVector_fb147;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::backend::register_allocator::{DoubleEndedSplitVector, UseInterval, UsePosition};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer_KnownCondition;
use crate::src::compiler::turboshaft::index::{Any, FloatWithBits, OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMap_Entry;
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTable_LogEntry, SnapshotTable_Snapshot};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::copies::base::logging::CmpGEImpl_i32_usize;
use crate::src::copies::lib::__algorithm::equal::{equal_777b, equal_MachineType_ptr_MachineType_ptr, equal_b95a};
use crate::src::copies::lib::__iterator::size::{
    size_DirectHandleVector_Object, size_LocalVector_Value, size_ResizableBuffer_u8, size_string, size_string_view,
};
use crate::src::handles::handles::{DirectHandle, DirectHandleSmallVector, DirectHandleVector, Handle};
use crate::src::maglev::hamt::HAMT;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_regalloc_node_info::InputLocation;
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::regexp::experimental::experimental_bytecode::Instruction;
use crate::src::regexp::regexp_ast::{CharacterRange, Tree};
use crate::src::strings::uri::ResizableBuffer_u8;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::wasm::canonical_types::TypeCanonicalizer_CanonicalType;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_deopt_data::WasmDeoptEntry;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneVector};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer_a72d;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_02473<T> {
    pub span_: __Cr_span_af3c9<T, *mut T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_d161b<T> {
    pub span_: __Cr_span_af3c9<T, *const T>,
}

#[cfg(feature = "unittests")]
pub type base_Vector_const_Snapshot_1e005 = base_Vector_d161b<
    SnapshotTable_Snapshot<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

pub type base_Vector_const_Snapshot_16db9 = base_Vector_d161b<SnapshotTable_Snapshot<bool, NoKeyData>>;

pub type base_Vector_const_Snapshot_08047 = base_Vector_d161b<SnapshotTable_Snapshot<*const ValueNode, NoKeyData>>;

pub type base_Vector_const_Snapshot_da176 = base_Vector_d161b<SnapshotTable_Snapshot<i32, NoKeyData>>;

pub type base_Vector_const_Snapshot_413f4 = base_Vector_d161b<SnapshotTable_Snapshot<MapMaskAndOr, NoKeyData>>;

pub type base_Vector_const_Snapshot_e95c6 = base_Vector_d161b<SnapshotTable_Snapshot<OpIndex, KeyData>>;

pub type base_Vector_const_Snapshot_d349a = base_Vector_d161b<SnapshotTable_Snapshot<OpIndex, VariableData>>;

pub type base_Vector_const_Snapshot_c0b00 = base_Vector_d161b<
    SnapshotTable_Snapshot<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

pub type base_Vector_const_Snapshot_7996d =
    base_Vector_d161b<SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type base_Vector_const_Snapshot_dcefe = base_Vector_d161b<SnapshotTable_Snapshot<Type, NoKeyData>>;

pub type base_Vector_const_Snapshot_f9634 = base_Vector_d161b<SnapshotTable_Snapshot<*mut ValueNode, NoKeyData>>;

pub type base_Vector_const_Snapshot_df2df = base_Vector_d161b<SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>;

pub type base_Vector_const_Snapshot_215e4 = base_Vector_d161b<SnapshotTable_Snapshot<ValueType, NoKeyData>>;

pub type Vector_const_V_Word32 = base_Vector_d161b<V<WordWithBits<32>>>;

pub type Vector_pair_ValueNode_ptr_InputLocation = base_Vector_02473<pair<*mut ValueNode, InputLocation>>;

#[cfg(feature = "unittests")]
pub type Vector_Entry =
    base_Vector_02473<LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>>;

pub type base_Vector_Snapshot_39308 = base_Vector_02473<SnapshotTable_Snapshot<bool, NoKeyData>>;

pub type base_Vector_Snapshot_e525a = base_Vector_02473<SnapshotTable_Snapshot<*const ValueNode, NoKeyData>>;

pub type base_Vector_Snapshot_4ef60 = base_Vector_02473<SnapshotTable_Snapshot<MapMaskAndOr, NoKeyData>>;

pub type base_Vector_Snapshot_3fbed = base_Vector_02473<SnapshotTable_Snapshot<OpIndex, KeyData>>;

pub type base_Vector_Snapshot_76ed7 = base_Vector_02473<SnapshotTable_Snapshot<OpIndex, VariableData>>;

pub type base_Vector_Snapshot_d45b5 = base_Vector_02473<
    SnapshotTable_Snapshot<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

pub type base_Vector_Snapshot_d75dc =
    base_Vector_02473<SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type base_Vector_Snapshot_cdd58 = base_Vector_02473<SnapshotTable_Snapshot<Type, NoKeyData>>;

pub type base_Vector_Snapshot_ce224 = base_Vector_02473<SnapshotTable_Snapshot<*mut ValueNode, NoKeyData>>;

pub type base_Vector_Snapshot_169c0 = base_Vector_02473<SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>;

pub type base_Vector_Snapshot_8b07d = base_Vector_02473<SnapshotTable_Snapshot<ValueType, NoKeyData>>;

pub type Vector_V_Float64 = base_Vector_02473<V<FloatWithBits<64>>>;

pub type Vector_V_Word32 = base_Vector_02473<V<WordWithBits<32>>>;

pub type Vector_V_Word64 = base_Vector_02473<V<WordWithBits<64>>>;

pub type Vector_HAMT_ValueNode_ptr_Range = base_Vector_02473<HAMT<*mut ValueNode, Range>>;

impl<T: Copy> base_Vector_02473<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: __Cr_span_af3c9::<T, *mut T>::__Cr_new_eeca1() } }

    #[inline]
    pub unsafe fn new_T_usize(data: *mut T, length: usize) -> Self {
        Self { span_: __Cr_span_af3c9::<T, *mut T>::__Cr_new_T_usize_439_06eeb(data, length) }
    }

    #[inline]
    pub unsafe fn new_T_59(span: __Cr_span_af3c9<T, *mut T>) -> Self { Self { span_: span } }

    #[inline]
    pub unsafe fn new_T_64<const N: usize>(arr: *mut __Cr_array_b7f31<T, N>) -> Self {
        Self { span_: __Cr_span_af3c9::<T, *mut T>::__Cr_new_T_456_04e8d::<N>(arr) }
    }

    /// Returns a vector using the same backing storage as this one,
    /// spanning from and including 'from', to but not including 'to'.
    #[inline]
    pub unsafe fn SubVector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }

    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }

    /// Returns the length of the vector. Only use this if you really need an
    /// integer return value. Use {size()} otherwise.
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }

    /// Returns the length of the vector as a size_t.
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }

    /// Returns whether or not the vector is empty.
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }

    /// Access individual vector elements - checks bounds in debug mode.
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut T { self.span_.__Cr_op_index_usize_const_83f89(index) }

    #[inline]
    pub unsafe fn at(self, index: usize) -> *const T { self.op_index(index) }

    #[inline]
    pub unsafe fn front(self) -> *mut T { self.span_.__Cr_front_const_ff6f1() }

    #[inline]
    pub unsafe fn back(self) -> *mut T { self.span_.__Cr_back_const_946b1() }

    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_T_59(self.span_.__Cr_subspan_usize_usize_const_0928d(offset, count))
    }

    /// Returns a pointer to the start of the data in the vector.
    #[inline]
    pub unsafe fn begin(self) -> *mut T { self.span_.data() }

    /// For consistency with other containers, do also provide a {data} accessor.
    #[inline]
    pub unsafe fn data(self) -> *mut T { self.span_.data() }

    /// Returns a pointer past the end of the data in the vector.
    #[inline]
    pub unsafe fn end(self) -> *mut T { self.span_.data().add(self.span_.size()) }

    #[inline]
    pub unsafe fn Truncate(this: *mut Self, length: usize) {
        (*this).span_ = (*this).span_.__Cr_first_usize_const_55157(length);
    }

    #[inline]
    pub unsafe fn op_add(self, offset: usize) -> Self { self.SubVectorFrom(offset) }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span_ = (*this).span_.__Cr_subspan_usize_usize_const_0928d(offset, dynamic_extent);
        *this
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        __Cr_equal_T_T_T_T_315_1a62f::<T>(self.begin(), self.end(), other.begin(), other.end())
    }

    #[inline]
    pub unsafe fn op_eq_206(self, other: base_Vector_d161b<T>) -> bool {
        __Cr_equal_T_T_T_T_315_5e23b::<T>(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl<T: Copy> base_Vector_d161b<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: __Cr_span_af3c9::<T, *const T>::__Cr_new_3936d() } }

    #[inline]
    pub unsafe fn new_T_usize(data: *const T, length: usize) -> Self {
        Self { span_: __Cr_span_af3c9::<T, *const T>::__Cr_new_T_usize_439_c8865(data, length) }
    }

    #[inline]
    pub unsafe fn base_new_T_59_857cb(span: __Cr_span_af3c9<T, *const T>) -> Self { Self { span_: span } }

    #[inline]
    pub unsafe fn base_new_T_59_166bb(span: __Cr_span_af3c9<T, *mut T>) -> Self {
        Self { span_: __Cr_span_af3c9::<T, *const T>::__Cr_new_T_468_fc02b(span) }
    }

    #[inline]
    pub unsafe fn new_T_64<const N: usize>(arr: *mut __Cr_array_b7f31<T, N>) -> Self {
        Self { span_: __Cr_span_af3c9::<T, *const T>::__Cr_new_T_456_96da9::<N>(arr) }
    }

    #[inline]
    pub unsafe fn SubVector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }

    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }

    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }

    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }

    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const T { self.span_.__Cr_op_index_usize_const_0f167(index) }

    #[inline]
    pub unsafe fn at(self, index: usize) -> *const T { self.op_index(index) }

    #[inline]
    pub unsafe fn front(self) -> *const T { self.span_.__Cr_front_const_a7c59() }

    #[inline]
    pub unsafe fn back(self) -> *const T { self.span_.__Cr_back_const_067c5() }

    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::base_new_T_59_857cb(self.span_.__Cr_subspan_usize_usize_const_b53e7(offset, count))
    }

    #[inline]
    pub unsafe fn begin(self) -> *const T { self.span_.data() }

    #[inline]
    pub unsafe fn data(self) -> *const T { self.span_.data() }

    #[inline]
    pub unsafe fn end(self) -> *const T { self.span_.data().add(self.span_.size()) }

    #[inline]
    pub unsafe fn rbegin(self) -> reverse_iterator<*const T> { make_reverse_iterator::<*const T>(self.end()) }

    #[inline]
    pub unsafe fn rend(self) -> reverse_iterator<*const T> { make_reverse_iterator::<*const T>(self.begin()) }

    #[inline]
    pub unsafe fn op_add(self, offset: usize) -> Self { self.SubVectorFrom(offset) }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span_ = (*this).span_.__Cr_subspan_usize_usize_const_b53e7(offset, dynamic_extent);
        *this
    }

    #[inline]
    pub unsafe fn base_cast_T_189_0723f<S: Copy>(input: base_Vector_d161b<S>) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_T_usize(input.begin() as *const T, input.size().wrapping_mul(size_of::<S>()))
    }

    #[inline]
    pub unsafe fn base_cast_T_189_b8b93<S: Copy>(input: base_Vector_d161b<S>) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_T_usize(input.begin() as *const T, input.size().wrapping_mul(size_of::<S>()) / size_of::<T>())
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        __Cr_equal_T_T_T_T_315_943d9::<T>(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl base_Vector_02473<OpIndex> {
    #[inline]
    pub unsafe fn OverwriteWith_const_OpIndex(this: *mut Self, other: base_Vector_d161b<OpIndex>) {
        Copy_::<OpIndex>(other.begin(), other.end(), (*this).begin());
    }

    /// Implicit conversion from Vector<T> to Vector<const U> if
    /// - T* is convertible to const U*, and
    /// - U and T have the same size.
    /// Note that this conversion is only safe for `*const* U`; writes would
    /// violate covariance.
    #[inline]
    pub unsafe fn to_Vector_const_OpIndex_OpIndex(self) -> base_Vector_d161b<OpIndex> {
        base_Vector_d161b::<OpIndex>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<*mut UsePosition> {
    #[inline]
    pub unsafe fn cbegin(self) -> *const *mut UsePosition { self.span_.data() }

    #[inline]
    pub unsafe fn cend(self) -> *const *mut UsePosition { self.span_.data().add(self.span_.size()) }
}

impl<T: Copy, U: Copy, V: Copy> base_Vector_02473<SnapshotTable_LogEntry<T, U, V>> {
    #[inline]
    pub unsafe fn rbegin(self) -> reverse_iterator<*mut SnapshotTable_LogEntry<T, U, V>> {
        make_reverse_iterator::<*mut SnapshotTable_LogEntry<T, U, V>>(self.end())
    }

    #[inline]
    pub unsafe fn rend(self) -> reverse_iterator<*mut SnapshotTable_LogEntry<T, U, V>> {
        make_reverse_iterator::<*mut SnapshotTable_LogEntry<T, U, V>>(self.begin())
    }
}

impl base_Vector_02473<bool> {
    #[inline]
    pub unsafe fn to_Vector_const_bool_bool(self) -> base_Vector_d161b<bool> {
        base_Vector_d161b::<bool>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<i8> {
    #[inline]
    pub unsafe fn to_Vector_const_i8_i8(self) -> base_Vector_d161b<i8> {
        base_Vector_d161b::<i8>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<*const AstRawString> {
    #[inline]
    pub unsafe fn to_Vector_const_AstRawString_ptr_const_AstRawString_ptr(
        self,
    ) -> base_Vector_d161b<*const AstRawString> {
        base_Vector_d161b::<*const AstRawString>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl<T: Copy> base_Vector_d161b<V<T>> {
    #[inline]
    pub unsafe fn to_Vector_const_OpIndex(self) -> base_Vector_d161b<OpIndex> {
        base_Vector_d161b::<OpIndex>::new_T_usize(self.span_.data() as *const OpIndex, self.span_.size())
    }
}

impl base_Vector_02473<i32> {
    #[inline]
    pub unsafe fn to_Vector_const_i32_i32(self) -> base_Vector_d161b<i32> {
        base_Vector_d161b::<i32>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<u8> {
    #[inline]
    pub unsafe fn to_Vector_const_u8_u8(self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize(self.span_.data(), self.span_.size())
    }

    #[inline]
    pub unsafe fn to_Vector_const_Instr_Instr(self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize(self.span_.data(), self.span_.size())
    }

    #[inline]
    pub unsafe fn to_Vector_const_WellKnownImport_WellKnownImport(self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize(self.span_.data(), self.span_.size())
    }

    #[inline]
    pub unsafe fn cast_TrappingInstructionData(input: base_Vector_02473<TrappingInstructionData>) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_T_usize(input.begin() as *mut u8, input.size().wrapping_mul(size_of::<TrappingInstructionData>()))
    }
}

impl base_Vector_02473<u32> {
    #[inline]
    pub unsafe fn to_Vector_const_u32_u32(self) -> base_Vector_d161b<u32> {
        base_Vector_d161b::<u32>::new_T_usize(self.span_.data(), self.span_.size())
    }

    #[inline]
    pub unsafe fn to_Vector_const_UseCounterFeature_UseCounterFeature(self) -> base_Vector_d161b<u32> {
        base_Vector_d161b::<u32>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<usize> {
    #[inline]
    pub unsafe fn to_Vector_const_usize_usize(self) -> base_Vector_d161b<usize> {
        base_Vector_d161b::<usize>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<u16> {
    #[inline]
    pub unsafe fn to_Vector_const_u16_u16(self) -> base_Vector_d161b<u16> {
        base_Vector_d161b::<u16>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<DirectHandle<Object>> {
    #[inline]
    pub unsafe fn to_Vector_const_DirectHandle_Object_DirectHandle_Object(
        self,
    ) -> base_Vector_d161b<DirectHandle<Object>> {
        base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<DirectHandle<String_>> {
    #[inline]
    pub unsafe fn to_Vector_const_DirectHandle_String__DirectHandle_String_(
        self,
    ) -> base_Vector_d161b<DirectHandle<String_>> {
        base_Vector_d161b::<DirectHandle<String_>>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<Handle<Map>> {
    #[inline]
    pub unsafe fn to_Vector_const_Handle_Map_Handle_Map(self) -> base_Vector_d161b<Handle<Map>> {
        base_Vector_d161b::<Handle<Map>>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<*mut Label> {
    #[inline]
    pub unsafe fn to_Vector_const_Label_ptr_Label_ptr(self) -> base_Vector_d161b<*mut Label> {
        base_Vector_d161b::<*mut Label>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<MachineType> {
    #[inline]
    pub unsafe fn to_Vector_const_MachineType_MachineType(self) -> base_Vector_d161b<MachineType> {
        base_Vector_d161b::<MachineType>::new_T_usize(self.span_.data(), self.span_.size())
    }

    #[inline]
    pub unsafe fn op_eq_Vector_MachineType_ref(self, other: Self) -> bool {
        equal_MachineType_ptr_MachineType_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl base_Vector_02473<LoopInfo> {
    #[inline]
    pub unsafe fn to_Vector_const_LoopInfo_LoopInfo(self) -> base_Vector_d161b<LoopInfo> {
        base_Vector_d161b::<LoopInfo>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<MapRef> {
    #[inline]
    pub unsafe fn to_Vector_const_MapRef_MapRef(self) -> base_Vector_d161b<MapRef> {
        base_Vector_d161b::<MapRef>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<MaybeRegisterRepresentation> {
    #[inline]
    pub unsafe fn to_Vector_561c_MaybeRegisterRepresentation(self) -> base_Vector_d161b<MaybeRegisterRepresentation> {
        base_Vector_d161b::<MaybeRegisterRepresentation>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<RegisterRepresentation> {
    #[inline]
    pub unsafe fn to_Vector_const_RegisterRepresentation_RegisterRepresentation(
        self,
    ) -> base_Vector_d161b<RegisterRepresentation> {
        base_Vector_d161b::<RegisterRepresentation>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl<T: Copy, U: Copy> base_Vector_02473<SnapshotTable_Snapshot<T, U>> {
    #[inline]
    pub unsafe fn to_Vector_const_Snapshot(self) -> base_Vector_d161b<SnapshotTable_Snapshot<T, U>> {
        base_Vector_d161b::<SnapshotTable_Snapshot<T, U>>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<V<Any>> {
    #[inline]
    pub unsafe fn to_Vector_const_V_Any_V_Any(self) -> base_Vector_d161b<V<Any>> {
        base_Vector_d161b::<V<Any>>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<*mut ValueNode> {
    #[inline]
    pub unsafe fn to_Vector_const_ValueNode_ptr_ValueNode_ptr(self) -> base_Vector_d161b<*mut ValueNode> {
        base_Vector_d161b::<*mut ValueNode>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<CharacterRange> {
    #[inline]
    pub unsafe fn to_Vector_const_CharacterRange_CharacterRange(self) -> base_Vector_d161b<CharacterRange> {
        base_Vector_d161b::<CharacterRange>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<Instruction> {
    #[inline]
    pub unsafe fn to_Vector_const_Instruction_Instruction(self) -> base_Vector_d161b<Instruction> {
        base_Vector_d161b::<Instruction>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<*mut Tree> {
    #[inline]
    pub unsafe fn to_Vector_const_Tree_ptr_Tree_ptr(self) -> base_Vector_d161b<*mut Tree> {
        base_Vector_d161b::<*mut Tree>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<TypeCanonicalizer_CanonicalType> {
    #[inline]
    pub unsafe fn to_Vector_const_CanonicalType_CanonicalType(
        self,
    ) -> base_Vector_d161b<TypeCanonicalizer_CanonicalType> {
        base_Vector_d161b::<TypeCanonicalizer_CanonicalType>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<ValueType> {
    #[inline]
    pub unsafe fn to_Vector_const_ValueType_ValueType(self) -> base_Vector_d161b<ValueType> {
        base_Vector_d161b::<ValueType>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<*mut WasmCode> {
    #[inline]
    pub unsafe fn to_Vector_const_WasmCode_ptr_WasmCode_ptr(self) -> base_Vector_d161b<*mut WasmCode> {
        base_Vector_d161b::<*mut WasmCode>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_d161b<u8> {
    #[inline]
    pub unsafe fn cast_const_u8(input: Self) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_T_usize(input.begin(), input.size().wrapping_mul(size_of::<u8>()))
    }
}

impl base_Vector_d161b<u16> {
    #[inline]
    pub unsafe fn cast_const_u16(input: Self) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_T_usize(input.begin(), input.size().wrapping_mul(size_of::<u16>()) / size_of::<u16>())
    }
}

impl base_Vector_d161b<OpIndex> {
    #[inline]
    pub unsafe fn op_eq_Vector_const_OpIndex_ref(self, other: Self) -> bool {
        equal_777b(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl base_Vector_d161b<ValueType> {
    #[inline]
    pub unsafe fn op_eq_Vector_const_ValueType_ref(self, other: Self) -> bool {
        equal_b95a(self.begin(), self.end(), other.begin(), other.end())
    }
}

// The vectors returned by {OneByteVector} or {StaticOneByteVector} do not
// contain a null-termination byte. If you want the null byte, use
// {ArrayVector}.

/// OneByteVector is never constexpr because the data pointer is
/// {reinterpret_cast}ed.
#[inline]
pub unsafe fn OneByteVector_usize(data: *const i8, length: usize) -> base_Vector_d161b<u8> {
    base_Vector_d161b::<u8>::new_T_usize(data as *const u8, length)
}

#[inline]
pub unsafe fn OneByteVector(data: *const i8) -> base_Vector_d161b<u8> { OneByteVector_usize(data, rt::strlen(data)) }

pub unsafe fn StaticOneByteVector<const N: usize>(array: *const [i8; N]) -> base_Vector_d161b<u8> {
    OneByteVector_usize(array as *const i8, N - 1)
}

/// For string literals, ArrayVector("foo") returns a vector ['f', 'o', 'o', \0]
/// with length 4 and null-termination.
#[inline]
pub unsafe fn base_ArrayVector_T_243_ac2ff<T: Copy, const N: usize>(arr: *mut [T; N]) -> base_Vector_02473<T> {
    base_Vector_02473::<T>::new_T_usize(arr as *mut T, N)
}

#[inline]
pub unsafe fn base_ArrayVector_T_243_66e3b<T: Copy, const N: usize>(arr: *const [T; N]) -> base_Vector_d161b<T> {
    base_Vector_d161b::<T>::new_T_usize(arr as *const T, N)
}

/// Construct a Vector from a start pointer and a size.
#[inline]
pub unsafe fn base_VectorOf_T_usize_249_a1b3f<T: Copy>(start: *mut T, size: usize) -> base_Vector_02473<T> {
    base_Vector_02473::<T>::new_T_usize(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_T_usize_249_128b5<T: Copy>(start: *const T, size: usize) -> base_Vector_d161b<T> {
    base_Vector_d161b::<T>::new_T_usize(start, size)
}

/// Construct a Vector from anything compatible with std::data and std::size (ie,
/// an array, or a container providing a {data()} and {size()} accessor).
#[inline]
pub unsafe fn base_VectorOf_T_256_a7b35<T: Copy>(c: __Cr_array_8103f<T, 1>) -> base_Vector_d161b<T> {
    base_VectorOf_T_usize_249_128b5::<T>(__Cr_data_T_31_2a697::<T>(c), __Cr_size_T_29_0350b::<T>(c))
}

#[inline]
pub unsafe fn base_VectorOf_T_256_b3ee3<T: Copy, const N: usize>(
    c: *const __Cr_array_b7f31<T, N>,
) -> base_Vector_d161b<T> {
    base_VectorOf_T_usize_249_128b5::<T>(__Cr_data_T_31_57bb3::<T, N>(c), __Cr_size_T_29_5ec93::<T, N>(*c))
}

#[inline]
pub unsafe fn base_VectorOf_T_256_83507<const N: usize>(
    c: *const __Cr_array_b7f31<rt::MemberFn, N>,
) -> base_Vector_d161b<rt::MemberFn> {
    base_VectorOf_T_usize_249_128b5::<rt::MemberFn>(
        __Cr_data_T_31_57bb3::<rt::MemberFn, N>(c),
        __Cr_size_T_29_1b741::<rt::MemberFn, N>(c),
    )
}

#[inline]
pub unsafe fn base_VectorOf_string_ref_string_ref_256_1bdf2(c: *const string) -> base_Vector_d161b<i8> {
    base_VectorOf_T_usize_249_128b5::<i8>(data_string_31(c), size_string(c))
}

#[inline]
pub unsafe fn VectorOf_string_view_ref(c: basic_string_view<i8, char_traits_i8>) -> base_Vector_d161b<i8> {
    base_VectorOf_T_usize_249_128b5::<i8>(data_string_view(c), size_string_view(c))
}

#[inline]
pub unsafe fn base_VectorOf_T_256_0bc23<T: Copy>(c: *const __Cr_vector_a38e9<T, allocator<T>>) -> base_Vector_d161b<T> {
    base_VectorOf_T_usize_249_128b5::<T>(__Cr_data_T_31_f04cd::<T>(c), __Cr_size_T_29_8d5b5::<T>(c))
}

#[inline]
pub unsafe fn base_VectorOf_T_256_28c37<T: Copy, const N: usize>(c: *const [T; N]) -> base_Vector_d161b<T> {
    base_VectorOf_T_usize_249_128b5::<T>(__Cr_data_T_37_40e5b::<T, N>(c), size_34::<T, N>(c))
}

#[inline]
pub unsafe fn base_VectorOf_T_256_63da7<T: Copy, const N: usize, const M: usize>(
    c: *const base_SmallVector_fb147<T, N, M>,
) -> base_Vector_d161b<T> {
    base_VectorOf_T_usize_249_128b5::<T>(__Cr_data_T_31_d8397::<T, N, M>(c), __Cr_size_T_29_462f9::<T, N, M>(c))
}

#[inline]
pub unsafe fn VectorOf_4b45(
    c: *const UniqueArray<WasmCodeRange, *const WasmCodeRange>,
) -> base_Vector_d161b<WasmCodeRange> {
    base_VectorOf_T_usize_249_128b5::<WasmCodeRange>(
        __Cr_data_T_31_670ef::<WasmCodeRange, *const WasmCodeRange>(c),
        __Cr_size_T_29_4e249::<WasmCodeRange, *const WasmCodeRange>(c),
    )
}

#[inline]
pub unsafe fn VectorOf_UniqueArray_u32_ref(c: *const UniqueArray<u32, *mut u32>) -> base_Vector_02473<u32> {
    base_VectorOf_T_usize_249_a1b3f::<u32>(
        __Cr_data_T_31_670ef::<u32, *mut u32>(c),
        __Cr_size_T_29_4e249::<u32, *mut u32>(c),
    )
}

#[inline]
pub unsafe fn VectorOf_Vector_const_WellKnownImport_ref(c: base_Vector_d161b<u8>) -> base_Vector_d161b<u8> {
    base_VectorOf_T_usize_249_128b5::<WellKnownImport>(
        __Cr_data_T_31_1abc7::<WellKnownImport>(c),
        __Cr_size_T_29_b1df7::<WellKnownImport>(c),
    )
}

#[inline]
pub unsafe fn VectorOf_Vector_OpIndex_ref(c: base_Vector_02473<OpIndex>) -> base_Vector_02473<OpIndex> {
    base_VectorOf_T_usize_249_a1b3f::<OpIndex>(__Cr_data_T_31_cfca7::<OpIndex>(c), __Cr_size_T_29_d889f::<OpIndex>(c))
}

#[inline]
pub unsafe fn base_VectorOf_T_256_aec57<T: Copy>(c: *const ZoneVector<T>) -> base_Vector_d161b<T> {
    base_VectorOf_T_usize_249_128b5::<T>(__Cr_data_T_31_4bc01::<T>(c), __Cr_size_T_29_9d331::<T>(c))
}

#[inline]
pub unsafe fn VectorOf_UseIntervalVector_ref(
    c: *const DoubleEndedSplitVector<UseInterval>,
) -> base_Vector_d161b<UseInterval> {
    base_VectorOf_T_usize_249_128b5::<UseInterval>(data_UseIntervalVector(c), __Cr_size_T_29_20b03::<UseInterval>(c))
}

#[inline]
pub unsafe fn base_VectorOf_T_256_260ef<T: Copy, const N: usize>(c: *mut [T; N]) -> base_Vector_02473<T> {
    base_VectorOf_T_usize_249_a1b3f::<T>(__Cr_data_T_37_2c34d::<T, N>(c), size_34::<T, N>(c))
}

#[inline]
pub unsafe fn base_VectorOf_T_256_59981<T: Copy, const N: usize>(
    c: *mut __Cr_array_b7f31<T, N>,
) -> base_Vector_02473<T> {
    base_VectorOf_T_usize_249_a1b3f::<T>(__Cr_data_T_25_b71a5::<T, N>(c), __Cr_size_T_29_1b741::<T, N>(c))
}

#[inline]
pub unsafe fn base_VectorOf_T_256_72a91<const N: usize>(
    c: *mut __Cr_array_b7f31<DirectHandle<Object>, N>,
) -> base_Vector_02473<DirectHandle<Object>> {
    base_VectorOf_T_usize_249_a1b3f::<DirectHandle<Object>>(
        __Cr_data_T_25_b71a5::<DirectHandle<Object>, N>(c),
        __Cr_size_T_29_5ec93::<DirectHandle<Object>, N>(*c),
    )
}

#[inline]
pub unsafe fn VectorOf_span_const_u8_ref(c: __Cr_span_af3c9<u8, *const u8>) -> base_Vector_d161b<u8> {
    base_VectorOf_T_usize_249_128b5::<u8>(data_span_const_u8(c), __Cr_size_T_29_1840f::<u8>(c))
}

#[inline]
pub unsafe fn base_VectorOf_string_ref_string_ref_256_4704a(c: *mut string) -> base_Vector_02473<i8> {
    base_VectorOf_T_usize_249_a1b3f::<i8>(data_string(c), size_string(c))
}

#[inline]
pub unsafe fn base_VectorOf_T_256_c0fd9<T: Copy>(c: *mut __Cr_vector_a38e9<T, allocator<T>>) -> base_Vector_02473<T> {
    base_VectorOf_T_usize_249_a1b3f::<T>(__Cr_data_T_25_39683::<T>(c), __Cr_size_T_29_8d5b5::<T>(c))
}

#[inline]
pub unsafe fn VectorOf_LocalVector_Value_ref(c: *mut LocalVector<Value>) -> base_Vector_02473<Local<Value>> {
    base_VectorOf_T_usize_249_a1b3f::<Local<Value>>(data_LocalVector_Value(c), size_LocalVector_Value(c))
}

#[inline]
pub unsafe fn base_VectorOf_T_256_5c07f<T: Copy, const N: usize, const M: usize>(
    c: *mut base_SmallVector_fb147<T, N, M>,
) -> base_Vector_02473<T> {
    base_VectorOf_T_usize_249_a1b3f::<T>(__Cr_data_T_25_42f5f::<T, N, M>(c), __Cr_size_T_29_462f9::<T, N, M>(c))
}

#[inline]
pub unsafe fn VectorOf_UniqueArray_const_u8_ref(c: *mut UniqueArray<u8, *const u8>) -> base_Vector_d161b<u8> {
    base_VectorOf_T_usize_249_128b5::<u8>(
        __Cr_data_T_25_cb493::<u8, *const u8>(c),
        __Cr_size_T_29_4e249::<u8, *const u8>(c),
    )
}

#[inline]
pub unsafe fn VectorOf_UniqueArray_WasmDeoptEntry_ref(
    c: *mut UniqueArray<WasmDeoptEntry, *mut WasmDeoptEntry>,
) -> base_Vector_02473<WasmDeoptEntry> {
    base_VectorOf_T_usize_249_a1b3f::<WasmDeoptEntry>(
        __Cr_data_T_25_cb493::<WasmDeoptEntry, *mut WasmDeoptEntry>(c),
        __Cr_size_T_29_4e249::<WasmDeoptEntry, *mut WasmDeoptEntry>(c),
    )
}

#[inline]
pub unsafe fn VectorOf_Vector_const_OpIndex_ref(c: base_Vector_d161b<OpIndex>) -> base_Vector_d161b<OpIndex> {
    base_VectorOf_T_usize_249_128b5::<OpIndex>(data_Vector_const_OpIndex(c), __Cr_size_T_29_b1df7::<OpIndex>(c))
}

#[inline]
pub unsafe fn VectorOf_Vector_ValueNode_ptr_ref(
    c: base_Vector_02473<*mut ValueNode>,
) -> base_Vector_02473<*mut ValueNode> {
    base_VectorOf_T_usize_249_a1b3f::<*mut ValueNode>(
        data_Vector_ValueNode_ptr(c),
        __Cr_size_T_29_d889f::<*mut ValueNode>(c),
    )
}

#[inline]
pub unsafe fn VectorOf_ResizableBuffer_u8_ref(c: *mut ResizableBuffer_u8) -> base_Vector_d161b<u8> {
    base_VectorOf_T_usize_249_128b5::<u8>(data_ResizableBuffer_u8(c), size_ResizableBuffer_u8(c))
}

#[inline]
pub unsafe fn base_VectorOf_T_256_3829b<T: Copy, const N: usize, const M: usize>(
    c: *mut DirectHandleSmallVector<T, N, M>,
) -> base_Vector_02473<DirectHandle<T>> {
    base_VectorOf_T_usize_249_a1b3f::<DirectHandle<T>>(
        __Cr_data_T_25_7f2cf::<T, N, M>(c),
        __Cr_size_T_29_aa825::<T, N, M>(c),
    )
}

#[inline]
pub unsafe fn VectorOf_DirectHandleVector_Object_ref(
    c: *mut DirectHandleVector<Object>,
) -> base_Vector_02473<DirectHandle<Object>> {
    base_VectorOf_T_usize_249_a1b3f::<DirectHandle<Object>>(
        data_DirectHandleVector_Object(c),
        size_DirectHandleVector_Object(c),
    )
}

#[inline]
pub unsafe fn base_VectorOf_T_256_6f4f1<T: Copy, const N: usize, const M: usize>(
    c: *mut SmallZoneVector<T, N, M>,
) -> base_Vector_02473<T> {
    base_VectorOf_T_usize_249_a1b3f::<T>(__Cr_data_T_25_f162d::<T, N, M>(c), __Cr_size_T_29_60165::<T, N, M>(c))
}

#[inline]
pub unsafe fn base_VectorOf_T_256_de741<T: Copy>(c: *mut ZoneVector<T>) -> base_Vector_02473<T> {
    base_VectorOf_T_usize_249_a1b3f::<T>(__Cr_data_T_25_37cc3::<T>(c), __Cr_size_T_29_9d331::<T>(c))
}

#[inline]
pub unsafe fn VectorOf_UsePositionVector_ref(
    c: *mut DoubleEndedSplitVector<*mut UsePosition>,
) -> base_Vector_02473<*mut UsePosition> {
    base_VectorOf_T_usize_249_a1b3f::<*mut UsePosition>(
        data_UsePositionVector(c),
        __Cr_size_T_29_20b03::<*mut UsePosition>(c),
    )
}

/// Construct a Vector from an initializer list. The vector can obviously only be
/// used as long as the initializer list is live. Valid uses include direct use
/// in parameter lists: F(VectorOf({1, 2, 3}));
#[inline]
pub unsafe fn VectorOf_265<T: Copy>(list: initializer_list<T>) -> base_Vector_d161b<T> {
    base_VectorOf_T_usize_249_128b5::<T>(list.begin(), list.size())
}
