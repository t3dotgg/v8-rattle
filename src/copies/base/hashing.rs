// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use std::marker::PhantomData;
use crate::lib::tuple::{get_copy_i32_0, get_copy_i32_1, tuple_3};
use crate::lib::utility::{integer_sequence_2, pair};
use crate::src::base::hashing::{
    Hasher, hash, hash_value, hash_value_i32, hash_value_pair, hash_value_u16, hash_value_u32, hash_value_u8,
};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::{BranchHint, MaybeAssignedFlag, SilenceNanMode, TypedArrayAccessMode};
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
use crate::src::wasm::canonical_types::{CanonicalGroup, CanonicalSingletonGroup};
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use rt::{Place as _, Ptr, Text as _};

impl Hasher {
    /// Hash a value {t} and combine its hash into this hasher's hash.
    #[inline]
    pub unsafe fn add_i8(&self, t: i8) -> Ptr<Self> {
        self.add_hash(hash::<i8> { _empty: 0, _of: PhantomData }.call_i8(t))
    }

    #[inline]
    pub unsafe fn add_i32(&self, t: i32) -> Ptr<Self> {
        self.add_hash(hash::<i32> { _empty: 0, _of: PhantomData }.call_i32(t))
    }

    #[inline]
    pub unsafe fn add_u8(&self, t: u8) -> Ptr<Self> {
        self.add_hash(hash::<u8> { _empty: 0, _of: PhantomData }.call_u8(t))
    }

    #[inline]
    pub unsafe fn add_scope_info_flags(&self, t: ScopeInfoFlags) -> Ptr<Self> {
        self.add_hash(hash::<ScopeInfoFlags> { _empty: 0, _of: PhantomData }.call_scope_info_flags(t))
    }

    /// Hash a range of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range_with_last_str(&self, mut first: Ptr<i8>, last: Ptr<i8>) -> Ptr<Self> {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            self.add_i8(*first);
            first = first.add(1);
        }
        self.p()
    }

    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn combine_i8_i32(ts: i32, ts_2: Ptr<i8>) -> usize {
        let hasher = Self::new();
        hasher.add_i32(ts);
        hasher.add_i8(*ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_struct_type(
        ts: i32,
        ts_2: Ptr<Ptr<StructType>>,
        ts_3: Ptr<bool>,
        ts_4: Ptr<CheckForNull>,
    ) -> usize {
        let hasher = Self::new();
        hasher.add_i32(ts);
        hasher.add_2::<Ptr<StructType>, _, _>(*ts_2);
        hasher.add(*ts_3);
        hasher.add_2::<CheckForNull, _, _>(*ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_3_args_3(ts: i32, ts_2: Ptr<i32>, ts_3: Ptr<i32>) -> usize {
        let hasher = Self::new();
        hasher.add_i32(ts);
        hasher.add_i32(*ts_2);
        hasher.add_i32(*ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_i32_branch_hint(ts: i32, ts_2: Ptr<i32>, ts_3: Ptr<BranchHint>) -> usize {
        let hasher = Self::new();
        hasher.add_i32(ts);
        hasher.add_i32(*ts_2);
        hasher.add_2::<BranchHint, _, _>(*ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_2_args_3(ts: i32, ts_2: Ptr<i32>) -> usize {
        let hasher = Self::new();
        hasher.add_i32(ts);
        hasher.add_i32(*ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_bytecode_offset(
        ts: i32,
        ts_2: Ptr<BytecodeOffset>,
        ts_3: Ptr<OutputFrameStateCombine>,
    ) -> usize {
        let hasher = Self::new();
        hasher.add_i32(ts);
        hasher.add(*ts_2);
        hasher.add_3(ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_i8_isize(ts: isize, ts_2: Ptr<i8>) -> usize {
        let hasher = Self::new();
        hasher.add(ts);
        hasher.add_i8(*ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_map_ref(ts: u8, ts_2: Ptr<MapRef>, ts_3: Ptr<MapRef>) -> usize {
        let hasher = Self::new();
        hasher.add_u8(ts);
        hasher.add_2::<MapRef, _, _>(ts_2);
        hasher.add_2::<MapRef, _, _>(ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_canonical_type_index(ts: u8, ts_2: CanonicalTypeIndex, ts_3: i32) -> usize {
        let hasher = Self::new();
        hasher.add_u8(ts);
        hasher.add_2::<CanonicalTypeIndex, _, _>(ts_2);
        hasher.add_i32(ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_usize_usize(ts: Ptr<usize>, ts_2: Ptr<usize>, ts_3: Ptr<i32>, ts_4: Ptr<i32>) -> usize {
        let hasher = Self::new();
        hasher.add_2::<Ptr<usize>, _, _>(ts);
        hasher.add(*ts_2);
        hasher.add_i32(*ts_3);
        hasher.add_i32(*ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_i32_bool(ts: usize, ts_2: Ptr<i32>, ts_3: Ptr<bool>, ts_4: Ptr<usize>) -> usize {
        let hasher = Self::new();
        hasher.add(ts);
        hasher.add_i32(*ts_2);
        hasher.add(*ts_3);
        hasher.add(*ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_u32(ts: usize, ts_2: Ptr<u32>, ts_3: Ptr<i32>, ts_4: Ptr<i32>, ts_5: Ptr<i32>) -> usize {
        let hasher = Self::new();
        hasher.add(ts);
        hasher.add(*ts_2);
        hasher.add_i32(*ts_3);
        hasher.add_i32(*ts_4);
        hasher.add_i32(*ts_5);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_name_ref(ts: usize, ts_2: Ptr<NameRef>, ts_3: Ptr<usize>, ts_4: Ptr<bool>) -> usize {
        let hasher = Self::new();
        hasher.add(ts);
        hasher.add_2::<NameRef, _, _>(ts_2);
        hasher.add(*ts_3);
        hasher.add(*ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_truncation(
        ts: MachineRepresentation,
        ts_2: Truncation,
        ts_3: TypeCheckKind,
        ts_4: Ptr<FeedbackSource>,
    ) -> usize {
        let hasher = Self::new();
        hasher.add(ts);
        hasher.add(ts_2);
        hasher.add_2::<TypeCheckKind, _, _>(ts_3);
        hasher.add_3(ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_i32_machine_type(
        ts: BaseTaggedness,
        ts_2: Ptr<i32>,
        ts_3: Ptr<MachineType>,
        ts_4: Ptr<ConstFieldInfo>,
        ts_5: Ptr<bool>,
    ) -> usize {
        let hasher = Self::new();
        hasher.add(ts);
        hasher.add_i32(*ts_2);
        hasher.add(*ts_3);
        hasher.add_3(ts_4);
        hasher.add(*ts_5);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_weak_homomorphic_fixed_array_ref(
        ts: Ptr<NameRef>,
        ts_2: Ptr<WeakHomomorphicFixedArrayRef>,
        ts_3: Ptr<i32>,
        ts_4: Ptr<bool>,
        ts_5: Ptr<usize>,
    ) -> usize {
        let hasher = Self::new();
        hasher.add_2::<NameRef, _, _>(ts);
        hasher.add_2::<WeakHomomorphicFixedArrayRef, _, _>(ts_2);
        hasher.add_i32(*ts_3);
        hasher.add(*ts_4);
        hasher.add(*ts_5);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_i32_usize(
        ts: Ptr<NativeModule>,
        ts_2: Ptr<i32>,
        ts_3: Ptr<Ptr<usize>>,
        ts_4: Ptr<usize>,
        ts_5: Ptr<Ptr<usize>>,
    ) -> usize {
        let hasher = Self::new();
        hasher.add_2::<Ptr<NativeModule>, _, _>(ts);
        hasher.add_i32(*ts_2);
        hasher.add_2::<Ptr<usize>, _, _>(*ts_3);
        hasher.add(*ts_4);
        hasher.add_2::<Ptr<usize>, _, _>(*ts_5);
        hasher.hash()
    }
}

#[inline(always)]
pub unsafe fn hash_value_i32_i8(v: Ptr<pair<i32, i8>>) -> usize { Hasher::combine_i8_i32(v.first, v.second.p()) }

#[inline(always)]
pub unsafe fn hash_value_i32_i32(v: Ptr<pair<i32, i32>>) -> usize {
    Hasher::combine_with_2_args_3(v.first, v.second.p())
}

#[inline(always)]
pub unsafe fn hash_value_isize(v: Ptr<pair<isize, i8>>) -> usize { Hasher::combine_i8_isize(v.first, v.second.p()) }

#[inline(always)]
pub unsafe fn hash_value_impl(v: Ptr<tuple_3<Ptr<ValueNode>>>, p2: integer_sequence_2<usize>) -> usize {
    Hasher::combine(*get_copy_i32_0(v), get_copy_i32_1(v))
}

#[inline(always)]
pub unsafe fn hash_value_value_node(v: Ptr<tuple_3<Ptr<ValueNode>>>) -> usize {
    hash_value_impl(v, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline(always)]
pub unsafe fn hash_value_value_operation(v: Operation) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_value_abort_reason(v: AbortReason) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_value_branch_hint(v: BranchHint) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_value_context_cell_state(v: ContextCellState) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_value_deoptimize_reason(v: DeoptimizeReason) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_value_elements_kind(v: ElementsKind) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_value_maybe_assigned_flag(v: MaybeAssignedFlag) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_value_object_conversion(v: ObjectConversion) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_value_property_constness(v: PropertyConstness) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_value_representation_kind(v: RepresentationKind) -> usize { hash_value_u32(v as u32) }

#[inline(always)]
pub unsafe fn hash_value_value_function_id(v: FunctionId) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_value_silence_nan_mode(v: SilenceNanMode) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_value_typed_array_access_mode(v: TypedArrayAccessMode) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_value_compilation_dependency_kind(v: CompilationDependencyKind) -> usize {
    hash_value_u32(v as u32)
}

#[inline(always)]
pub unsafe fn hash_value_value_access_mode(v: AccessMode) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_value_branch_semantics(v: BranchSemantics) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_value_check_for_null(v: CheckForNull) -> usize {
    hash_value(!matches!(v, CheckForNull::WithoutNullCheck))
}

#[inline(always)]
pub unsafe fn hash_value_value_identify_zeros(v: IdentifyZeros) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_value_ir_opcode_value(v: IrOpcodeValue) -> usize { hash_value_u32(v as u32) }

#[inline(always)]
pub unsafe fn hash_value_value_relocatable_ptr_constant_info_type(v: RelocatablePtrConstantInfoType) -> usize {
    hash_value_u32(v as u32)
}

#[inline(always)]
pub unsafe fn hash_value_value_subtype_check_exactness(v: SubtypeCheckExactness) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_value_truncation_kind(v: TruncationKind) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_value_type_check_kind(v: TypeCheckKind) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_value_literal_flag(v: LiteralFlag) -> usize { hash_value_u8(v as u8) }

#[inline(always)]
pub unsafe fn hash_value_value_assert_condition(v: AssertCondition) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_value_builtin_string_prototype_char_code_or_code_point_at_mode(
    v: BuiltinStringPrototypeCharCodeOrCodePointAtMode,
) -> usize {
    hash_value_u32(v as u32)
}

#[inline(always)]
pub unsafe fn hash_value_value_check_type(v: CheckType) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_value_ieee754_function(v: Float64Ieee754BinaryIeee754Function) -> usize {
    hash_value_u8(v as u8)
}

#[inline(always)]
pub unsafe fn hash_value_value_ieee754_function_2(v: Float64Ieee754UnaryIeee754Function) -> usize {
    hash_value_u8(v as u8)
}

#[inline(always)]
pub unsafe fn hash_value_value_float64_round_kind(v: Float64RoundKind) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_value_is_array_length(v: IsArrayLength) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_value_load_type(v: LoadType) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_value_number_conversion_mode(v: NumberConversionMode) -> usize { hash_value_i32(v as i32) }

#[inline(always)]
pub unsafe fn hash_value_value_opcode(v: Opcode) -> usize { hash_value_u16(v as u16) }

#[inline(always)]
pub unsafe fn hash_value_value_string_equal_input_mode(v: StringEqualInputMode) -> usize { hash_value_i32(v as i32) }

/// Provide a hash_value function for each T with a hash_value member function.
#[inline(always)]
pub unsafe fn hash_value_value_float64(v: Float64) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_value_optional_map_ref(v: OptionalMapRef) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_value_canonical_type_index(v: CanonicalTypeIndex) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_value_canonical_value_type(v: CanonicalValueType) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_value_module_type_index(v: ModuleTypeIndex) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_value_canonical_group(v: Ptr<CanonicalGroup>) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_value_canonical_singleton_group(v: Ptr<CanonicalSingletonGroup>) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_value_value_type(v: ValueType) -> usize { v.hash_value() }

impl hash<i8> {
    #[inline(always)]
    pub unsafe fn call_i8(self, v: i8) -> usize { hash_value_i32(v as i32) }
}

impl hash<i32> {
    #[inline(always)]
    pub unsafe fn call_i32(self, v: i32) -> usize { hash_value_i32(v) }
}

impl hash<u8> {
    #[inline(always)]
    pub unsafe fn call_u8(self, v: u8) -> usize { hash_value_u8(v) }
}

impl hash<ScopeInfoFlags> {
    #[inline(always)]
    pub unsafe fn call_scope_info_flags(self, v: ScopeInfoFlags) -> usize { hash_value_u32(v.to_value()) }
}

impl hash<S128ImmediateParameter> {
    #[inline(always)]
    pub unsafe fn call_s128_immediate_parameter(self, v: Ptr<S128ImmediateParameter>) -> usize {
        machine_operator::hash_value(v)
    }
}

impl hash<StorePairRepresentation> {
    #[inline(always)]
    pub unsafe fn call_store_pair_representation(self, v: Ptr<StorePairRepresentation>) -> usize {
        hash_value_pair::<StoreRepresentation, StoreRepresentation>(v.cast())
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
pub unsafe fn hash_combine_i32(vs: i32, vs_2: Ptr<i32>, vs_3: Ptr<BranchHint>) -> usize {
    Hasher::combine_i32_branch_hint(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine(vs: i32, vs_2: Ptr<i32>) -> usize { Hasher::combine_with_2_args_3(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_bytecode_offset(
    vs: i32,
    vs_2: Ptr<BytecodeOffset>,
    vs_3: Ptr<OutputFrameStateCombine>,
) -> usize {
    Hasher::combine_bytecode_offset(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_map_ref(vs: u8, vs_2: Ptr<MapRef>, vs_3: Ptr<MapRef>) -> usize {
    Hasher::combine_map_ref(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_canonical_type_index(vs: u8, vs_2: CanonicalTypeIndex, vs_3: i32) -> usize {
    Hasher::combine_canonical_type_index(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_ptr(vs: Ptr<usize>, vs_2: Ptr<usize>, vs_3: Ptr<i32>, vs_4: Ptr<i32>) -> usize {
    Hasher::combine_usize_usize(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_i32(vs: usize, vs_2: Ptr<i32>, vs_3: Ptr<bool>, vs_4: Ptr<usize>) -> usize {
    Hasher::combine_i32_bool(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_name_ref(vs: usize, vs_2: Ptr<NameRef>, vs_3: Ptr<usize>, vs_4: Ptr<bool>) -> usize {
    Hasher::combine_name_ref(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_bool(
    vs: BaseTaggedness,
    vs_2: Ptr<i32>,
    vs_3: Ptr<MachineType>,
    vs_4: Ptr<ConstFieldInfo>,
    vs_5: Ptr<bool>,
) -> usize {
    Hasher::combine_i32_machine_type(vs, vs_2, vs_3, vs_4, vs_5)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_weak_homomorphic_fixed_array_ref(
    vs: Ptr<NameRef>,
    vs_2: Ptr<WeakHomomorphicFixedArrayRef>,
    vs_3: Ptr<i32>,
    vs_4: Ptr<bool>,
    vs_5: Ptr<usize>,
) -> usize {
    Hasher::combine_weak_homomorphic_fixed_array_ref(vs, vs_2, vs_3, vs_4, vs_5)
}

/// TODO(clemensb): Switch users to {Hasher{}.AddRange(first, last).hash()}.
#[inline(always)]
pub unsafe fn hash_range(first: Ptr<i8>, last: Ptr<i8>) -> usize {
    Ptr::to(&mut Hasher::new()).add_range_with_last_str(first, last).hash()
}
