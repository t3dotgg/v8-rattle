// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::lib::iterator::{__wrap_iter, begin_mut_vector, end_mut_vector, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::utility::{integer_sequence_2, pair};
use crate::src::base::hashing::{
    Hasher, hash, hash_value, hash_value_i32, hash_value_pair, hash_value_u16, hash_value_u32, hash_value_u8,
    hash_value_v_2,
};
use crate::src::base::vector::ConstVector;
use crate::src::codegen::signature;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::{BranchHint, ExternalArrayType, MaybeAssignedFlag, SilenceNanMode, TypedArrayAccessMode};
use crate::src::common::operation::Operation;
use crate::src::compiler::machine_operator;
use crate::src::compiler::common_operator::{BranchSemantics, RelocatablePtrConstantInfoType};
use crate::src::compiler::compilation_dependencies::CompilationDependencyKind;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::OutputFrameStateCombine;
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::heap_refs::{AccessMode, MapRef, NameRef, OptionalMapRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::machine_operator::{S128ImmediateParameter, StorePairRepresentation, StoreRepresentation};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::simplified_operator::ConstFieldInfo;
use crate::src::compiler::turboshaft::{index, representations};
use crate::src::compiler::turboshaft::index::{V, Word32};
use crate::src::compiler::turboshaft::representations::{FloatRepresentation, RegisterRepresentation, WordRepresentation};
use crate::src::compiler::use_info::{IdentifyZeros, Truncation, TruncationKind, TypeCheckKind};
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, SubtypeCheckExactness};
use crate::src::copies::lib::tuple::{TupleValueNode, get_copy_value_node_0, get_copy_value_node_1};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::maglev::maglev_ir::{
    AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckType, Float64Ieee754BinaryIeee754Function,
    Float64Ieee754UnaryIeee754Function, Float64RoundKind, IsArrayLength, LoadType, NumberConversionMode, Opcode,
    StringEqualInputMode, ValueNode,
};
use crate::src::objects::contexts::ContextCellState;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::objects::ObjectConversion;
use crate::src::objects::property_details::{PropertyConstness, RepresentationKind};
use crate::src::objects::scope_info::ScopeInfoFlags;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;

impl Hasher {
    /// Hash a value {t} and combine its hash into this hasher's hash.
    #[inline]
    pub unsafe fn add_i8(this: *mut Self, t: i8) -> *mut Self {
        Self::add_hash(this, hash::<i8> { _empty: 0, _of: std::marker::PhantomData }.call_i8(t))
    }

    #[inline]
    pub unsafe fn add_i32(this: *mut Self, t: i32) -> *mut Self {
        Self::add_hash(this, hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_i32(t))
    }

    #[inline]
    pub unsafe fn add_u8(this: *mut Self, t: u8) -> *mut Self {
        Self::add_hash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_u8(t))
    }

    #[inline]
    pub unsafe fn add_scope_info_flags(this: *mut Self, t: ScopeInfoFlags) -> *mut Self {
        Self::add_hash(
            this,
            hash::<ScopeInfoFlags> { _empty: 0, _of: std::marker::PhantomData }.call_scope_info_flags(t),
        )
    }

    /// Hash a range of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range_with_last_str(this: *mut Self, mut first: *const i8, last: *const i8) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::add_i8(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn add_range_with_last_str_2(this: *mut Self, mut first: *const u8, last: *const u8) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::add_u8(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn add_range_with_last_str_wrap_iter(
        this: *mut Self,
        mut first: __wrap_iter<*const u8>,
        last: __wrap_iter<*const u8>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter_wrap_iter::<u8>(first, last) {
            Self::add_u8(this, *first.deref());
            __wrap_iter::<*const u8>::inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn add_range_with_last_u8_wrap_iter(
        this: *mut Self,
        mut first: __wrap_iter<*mut u8>,
        last: __wrap_iter<*mut u8>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter::<u8>(first, last) {
            Self::add_u8(this, *first.deref());
            __wrap_iter::<*mut u8>::inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn add_range_with_last_u8(this: *mut Self, mut first: *mut u8, last: *mut u8) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::add_u8(this, *first);
            first = first.add(1);
        }
        this
    }

    /// Hash a collection of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range_vector(this: *mut Self, collection: ConstVector<u8>) -> *mut Self {
        Self::add_range_with_last_str_2(this, begin_mut_vector::<u8>(collection), end_mut_vector::<u8>(collection))
    }

    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn combine_i8_i32(ts: i32, ts_2: *const i8) -> usize {
        let mut hasher = Self::new();
        Self::add_i32(&raw mut hasher, ts);
        Self::add_i8(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_struct_type(
        ts: i32,
        ts_2: *const *const StructType,
        ts_3: *const bool,
        ts_4: *const CheckForNull,
    ) -> usize {
        let mut hasher = Self::new();
        Self::add_i32(&raw mut hasher, ts);
        Self::add_2::<*const StructType, StructType>(&raw mut hasher, *ts_2);
        Self::add::<bool>(&raw mut hasher, *ts_3);
        Self::add_2::<CheckForNull, CheckForNull>(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_i32_i32_i32_2(ts: i32, ts_2: *const i32, ts_3: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::add_i32(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        Self::add_i32(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_i32_branch_hint(ts: i32, ts_2: *const i32, ts_3: *const BranchHint) -> usize {
        let mut hasher = Self::new();
        Self::add_i32(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        Self::add_2::<BranchHint, BranchHint>(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_i32_i32_i32_3(ts: i32, ts_2: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::add_i32(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_bytecode_offset(
        ts: i32,
        ts_2: *const BytecodeOffset,
        ts_3: *const OutputFrameStateCombine,
    ) -> usize {
        let mut hasher = Self::new();
        Self::add_i32(&raw mut hasher, ts);
        Self::add::<BytecodeOffset>(&raw mut hasher, *ts_2);
        Self::add_3::<OutputFrameStateCombine>(&raw mut hasher, ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_i8_isize(ts: isize, ts_2: *const i8) -> usize {
        let mut hasher = Self::new();
        Self::add::<isize>(&raw mut hasher, ts);
        Self::add_i8(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_map_ref(ts: u8, ts_2: *const MapRef, ts_3: *const MapRef) -> usize {
        let mut hasher = Self::new();
        Self::add_u8(&raw mut hasher, ts);
        Self::add_4::<MapRef>(&raw mut hasher, ts_2);
        Self::add_4::<MapRef>(&raw mut hasher, ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_canonical_type_index(ts: u8, ts_2: CanonicalTypeIndex, ts_3: i32) -> usize {
        let mut hasher = Self::new();
        Self::add_u8(&raw mut hasher, ts);
        Self::add_2::<CanonicalTypeIndex, CanonicalTypeIndex>(&raw mut hasher, ts_2);
        Self::add_i32(&raw mut hasher, ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_usize_usize(ts: *mut usize, ts_2: *const usize, ts_3: *const i32, ts_4: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::add_2::<*mut usize, usize>(&raw mut hasher, ts);
        Self::add::<usize>(&raw mut hasher, *ts_2);
        Self::add_i32(&raw mut hasher, *ts_3);
        Self::add_i32(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_i32_bool(ts: usize, ts_2: *const i32, ts_3: *const bool, ts_4: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::add::<usize>(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        Self::add::<bool>(&raw mut hasher, *ts_3);
        Self::add::<usize>(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_u32(
        ts: usize,
        ts_2: *const u32,
        ts_3: *const i32,
        ts_4: *const i32,
        ts_5: *const i32,
    ) -> usize {
        let mut hasher = Self::new();
        Self::add::<usize>(&raw mut hasher, ts);
        Self::add::<u32>(&raw mut hasher, *ts_2);
        Self::add_i32(&raw mut hasher, *ts_3);
        Self::add_i32(&raw mut hasher, *ts_4);
        Self::add_i32(&raw mut hasher, *ts_5);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_name_ref(ts: usize, ts_2: *const NameRef, ts_3: *const usize, ts_4: *const bool) -> usize {
        let mut hasher = Self::new();
        Self::add::<usize>(&raw mut hasher, ts);
        Self::add_4::<NameRef>(&raw mut hasher, ts_2);
        Self::add::<usize>(&raw mut hasher, *ts_3);
        Self::add::<bool>(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_truncation(
        ts: MachineRepresentation,
        ts_2: Truncation,
        ts_3: TypeCheckKind,
        ts_4: *const FeedbackSource,
    ) -> usize {
        let mut hasher = Self::new();
        Self::add::<MachineRepresentation>(&raw mut hasher, ts);
        Self::add::<Truncation>(&raw mut hasher, ts_2);
        Self::add_2::<TypeCheckKind, TypeCheckKind>(&raw mut hasher, ts_3);
        Self::add_3::<FeedbackSource>(&raw mut hasher, ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_i32_machine_type(
        ts: BaseTaggedness,
        ts_2: *const i32,
        ts_3: *const MachineType,
        ts_4: *const ConstFieldInfo,
        ts_5: *const bool,
    ) -> usize {
        let mut hasher = Self::new();
        Self::add::<BaseTaggedness>(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        Self::add::<MachineType>(&raw mut hasher, *ts_3);
        Self::add_3::<ConstFieldInfo>(&raw mut hasher, ts_4);
        Self::add::<bool>(&raw mut hasher, *ts_5);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_weak_homomorphic_fixed_array_ref(
        ts: *const NameRef,
        ts_2: *const WeakHomomorphicFixedArrayRef,
        ts_3: *const i32,
        ts_4: *const bool,
        ts_5: *const usize,
    ) -> usize {
        let mut hasher = Self::new();
        Self::add_4::<NameRef>(&raw mut hasher, ts);
        Self::add_4::<WeakHomomorphicFixedArrayRef>(&raw mut hasher, ts_2);
        Self::add_i32(&raw mut hasher, *ts_3);
        Self::add::<bool>(&raw mut hasher, *ts_4);
        Self::add::<usize>(&raw mut hasher, *ts_5);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_i32_usize(
        ts: *mut NativeModule,
        ts_2: *const i32,
        ts_3: *const *mut usize,
        ts_4: *const usize,
        ts_5: *const *mut usize,
    ) -> usize {
        let mut hasher = Self::new();
        Self::add_2::<*mut NativeModule, NativeModule>(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        Self::add_2::<*mut usize, usize>(&raw mut hasher, *ts_3);
        Self::add::<usize>(&raw mut hasher, *ts_4);
        Self::add_2::<*mut usize, usize>(&raw mut hasher, *ts_5);
        hasher.hash()
    }
}

#[inline(always)]
pub unsafe fn hash_value_i32_i8(v: *const pair<i32, i8>) -> usize {
    Hasher::combine_i8_i32((*v).first, &raw const (*v).second)
}

#[inline(always)]
pub unsafe fn hash_value_i32_i32(v: *const pair<i32, i32>) -> usize {
    Hasher::combine_i32_i32_i32_3((*v).first, &raw const (*v).second)
}

#[inline(always)]
pub unsafe fn hash_value_isize(v: *const pair<isize, i8>) -> usize {
    Hasher::combine_i8_isize((*v).first, &raw const (*v).second)
}

#[inline(always)]
pub unsafe fn hash_value_impl(v: *const TupleValueNode, p2: integer_sequence_2<usize>) -> usize {
    Hasher::combine_i32_4::<*mut ValueNode>(*get_copy_value_node_0(v), get_copy_value_node_1(v))
}

#[inline(always)]
pub unsafe fn hash_value_value_node(v: *const TupleValueNode) -> usize {
    hash_value_impl(v, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline(always)]
pub unsafe fn hash_value_v_operation(v: Operation) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_abort_reason(v: AbortReason) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_branch_hint(v: BranchHint) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_context_cell_state(v: ContextCellState) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_v_deoptimize_reason(v: DeoptimizeReason) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_elements_kind(v: ElementsKind) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_maybe_assigned_flag(v: MaybeAssignedFlag) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_object_conversion(v: ObjectConversion) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_v_property_constness(v: PropertyConstness) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_v_representation_kind(v: RepresentationKind) -> usize { hash_value_u32(v as u32) }

#[inline(always)]
pub unsafe fn hash_value_v_function_id(v: FunctionId) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_v_silence_nan_mode(v: SilenceNanMode) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_v_typed_array_access_mode(v: TypedArrayAccessMode) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_v_compilation_dependency_kind(v: CompilationDependencyKind) -> usize {
    hash_value_u32(v as u32)
}

#[inline(always)]
pub unsafe fn hash_value_v_access_mode(v: AccessMode) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_branch_semantics(v: BranchSemantics) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_v_check_for_null(v: CheckForNull) -> usize {
    hash_value(!matches!(v, CheckForNull::WithoutNullCheck))
}

#[inline(always)]
pub unsafe fn hash_value_v_identify_zeros(v: IdentifyZeros) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_ir_opcode_value(v: IrOpcodeValue) -> usize { hash_value_u32(v as u32) }

#[inline(always)]
pub unsafe fn hash_value_v_relocatable_ptr_constant_info_type(v: RelocatablePtrConstantInfoType) -> usize {
    hash_value_u32(v as u32)
}

#[inline(always)]
pub unsafe fn hash_value_v_subtype_check_exactness(v: SubtypeCheckExactness) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_truncation_kind(v: TruncationKind) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_type_check_kind(v: TypeCheckKind) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_literal_flag(v: LiteralFlag) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_assert_condition(v: AssertCondition) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_v_builtin_string_prototype_char_code_or_code_point_at_mode(
    v: BuiltinStringPrototypeCharCodeOrCodePointAtMode,
) -> usize {
    hash_value_u32(v as u32)
}

#[inline(always)]
pub unsafe fn hash_value_v_check_type(v: CheckType) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_v_ieee754_function(v: Float64Ieee754BinaryIeee754Function) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_ieee754_function_2(v: Float64Ieee754UnaryIeee754Function) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_v_float64_round_kind(v: Float64RoundKind) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_v_is_array_length(v: IsArrayLength) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_v_load_type(v: LoadType) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_v_number_conversion_mode(v: NumberConversionMode) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_v_opcode(v: Opcode) -> usize { hash_value_u16(v as u16) }

#[inline(always)]
pub unsafe fn hash_value_v_string_equal_input_mode(v: StringEqualInputMode) -> usize { hash_value_i32(v as i32) }

/// Provide a hash_value function for each T with a hash_value member function.
#[inline(always)]
pub unsafe fn hash_value_v_float64(v: Float64) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_v_optional_map_ref(v: OptionalMapRef) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_v_canonical_type_index(v: CanonicalTypeIndex) -> usize { v.base.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_v_canonical_value_type(v: CanonicalValueType) -> usize { v.base.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_v_module_type_index(v: ModuleTypeIndex) -> usize { v.base.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_v_value_type(v: ValueType) -> usize { v.base.hash_value() }

impl hash<i8> {
    #[inline(always)]
    pub unsafe fn call_i8(self, v: i8) -> usize { hash_value_i32(v as i32) }
}

impl hash<i32> {
    #[inline(always)]
    pub unsafe fn call_i32(self, v: i32) -> usize { hash_value_i32(v) }
}

impl hash<pair<i32, i8>> {
    #[inline(always)]
    pub unsafe fn call_i32_pair(self, v: *const pair<i32, i8>) -> usize { hash_value_i32_i8(v) }
}

impl hash<pair<i32, i32>> {
    #[inline(always)]
    pub unsafe fn call_i32_pair(self, v: *const pair<i32, i32>) -> usize { hash_value_i32_i32(v) }
}

impl hash<pair<isize, i8>> {
    #[inline(always)]
    pub unsafe fn call_isize(self, v: *const pair<isize, i8>) -> usize { hash_value_isize(v) }
}

impl hash<u8> {
    #[inline(always)]
    pub unsafe fn call_u8(self, v: u8) -> usize { hash_value_u8(v) }
}

impl hash<u32> {
    #[inline(always)]
    pub unsafe fn call_external_array_type(self, v: ExternalArrayType) -> usize {
        hash_value_v_2::<ExternalArrayType>(v)
    }
}

impl hash<ScopeInfoFlags> {
    #[inline(always)]
    pub unsafe fn call_scope_info_flags(self, v: ScopeInfoFlags) -> usize { hash_value_u32(v.base.to_u32()) }
}

impl hash<FunctionSig> {
    #[inline(always)]
    pub unsafe fn call_function_sig(self, v: *const FunctionSig) -> usize { signature::hash_value(v) }
}

impl hash<S128ImmediateParameter> {
    #[inline(always)]
    pub unsafe fn call_s128_immediate_parameter(self, v: *const S128ImmediateParameter) -> usize {
        machine_operator::hash_value(v)
    }
}

impl hash<StorePairRepresentation> {
    #[inline(always)]
    pub unsafe fn call_store_pair_representation(self, v: *const StorePairRepresentation) -> usize {
        hash_value_pair::<StoreRepresentation, StoreRepresentation>(
            v as *const pair<StoreRepresentation, StoreRepresentation>,
        )
    }
}

impl hash<FloatRepresentation> {
    #[inline(always)]
    pub unsafe fn call_float_representation(self, v: FloatRepresentation) -> usize {
        representations::hash_value(v.base.base)
    }
}

impl hash<RegisterRepresentation> {
    #[inline(always)]
    pub unsafe fn call_register_representation(self, v: RegisterRepresentation) -> usize {
        representations::hash_value(v.base)
    }
}

impl hash<V<Word32>> {
    #[inline(always)]
    pub unsafe fn call_word32(self, v: V<Word32>) -> usize { index::hash_value(v.base) }
}

impl hash<WordRepresentation> {
    #[inline(always)]
    pub unsafe fn call_word_representation(self, v: WordRepresentation) -> usize {
        representations::hash_value(v.base.base)
    }
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine_i32(vs: i32, vs_2: *const i32, vs_3: *const BranchHint) -> usize {
    Hasher::combine_i32_branch_hint(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine(vs: i32, vs_2: *const i32) -> usize { Hasher::combine_i32_i32_i32_3(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_bytecode_offset(
    vs: i32,
    vs_2: *const BytecodeOffset,
    vs_3: *const OutputFrameStateCombine,
) -> usize {
    Hasher::combine_bytecode_offset(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_map_ref(vs: u8, vs_2: *const MapRef, vs_3: *const MapRef) -> usize {
    Hasher::combine_map_ref(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_canonical_type_index(vs: u8, vs_2: CanonicalTypeIndex, vs_3: i32) -> usize {
    Hasher::combine_canonical_type_index(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_ptr(vs: *mut usize, vs_2: *const usize, vs_3: *const i32, vs_4: *const i32) -> usize {
    Hasher::combine_usize_usize(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_i32(vs: usize, vs_2: *const i32, vs_3: *const bool, vs_4: *const usize) -> usize {
    Hasher::combine_i32_bool(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_name_ref(
    vs: usize,
    vs_2: *const NameRef,
    vs_3: *const usize,
    vs_4: *const bool,
) -> usize {
    Hasher::combine_name_ref(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_bool(
    vs: BaseTaggedness,
    vs_2: *const i32,
    vs_3: *const MachineType,
    vs_4: *const ConstFieldInfo,
    vs_5: *const bool,
) -> usize {
    Hasher::combine_i32_machine_type(vs, vs_2, vs_3, vs_4, vs_5)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_weak_homomorphic_fixed_array_ref(
    vs: *const NameRef,
    vs_2: *const WeakHomomorphicFixedArrayRef,
    vs_3: *const i32,
    vs_4: *const bool,
    vs_5: *const usize,
) -> usize {
    Hasher::combine_weak_homomorphic_fixed_array_ref(vs, vs_2, vs_3, vs_4, vs_5)
}

/// TODO(clemensb): Switch users to {Hasher{}.add_range(first, last).hash()}.
#[inline(always)]
pub unsafe fn hash_range(first: *const i8, last: *const i8) -> usize {
    (*Hasher::add_range_with_last_str(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_wrap_iter(first: __wrap_iter<*const u8>, last: __wrap_iter<*const u8>) -> usize {
    (*Hasher::add_range_with_last_str_wrap_iter(&mut Hasher::new(), first, last)).hash()
}
