// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::lib::iterator::{__wrap_iter, begin_mut, end_mut_2, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::span::{span, span_2};
use crate::lib::utility::pair;
use crate::src::base::flags::Flags;
use crate::src::base::macros::bit_cast;
use crate::src::common::globals::{
    BranchHint, ConvertReceiverMode, CreateArgumentsType, LanguageMode, MaybeAssignedFlag, SilenceNanMode,
    TypedArrayAccessMode,
};
use crate::third_party::rapidhash_v8::rapidhash::rapid_mix;
use std::marker::PhantomData;
#[cfg(feature = "torque_base")]
use crate::lib::vector::TypeVector;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, Symbol};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{BuiltinPointerType, UnionType};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::hashing;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::hashing::{hash_range_i32, hash_range_u8};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
#[cfg(feature = "v8")]
use crate::src::codegen::bailout_reason::AbortReason;
#[cfg(feature = "v8")]
use crate::src::codegen::external_reference::ExternalReference;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(feature = "v8")]
use crate::src::common::operation::Operation;
#[cfg(feature = "v8")]
use crate::src::compiler::common_operator::{
    AssertParameters, BranchParameters, BranchSemantics, DeoptimizeParameters, ExitMachineGraphParameters,
    IfValueParameters, LoadTrustedPointerParameters, ObjectStateInfo, ParameterInfo, RegionObservability,
    RelocatablePtrConstantInfo, RelocatablePtrConstantInfoType, SLVerifierHintParameters, SelectParameters,
    SparseInputMask, TrapId, TypedObjectStateInfo, TypedStateValueInfo,
};
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::CompilationDependencyKind;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::Variable;
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::frame_states::{FrameStateInfo, OutputFrameStateCombine};
#[cfg(feature = "v8")]
use crate::src::compiler::globals::{BaseTaggedness, CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{AccessMode, ObjectRef, ScopeInfoRef};
#[cfg(feature = "v8")]
use crate::src::compiler::js_operator::{
    CallForwardVarargsParameters, CallFrequency, CallParameters, CallRuntimeParameters, CloneObjectParameters,
    ConstructForwardVarargsParameters, ConstructParameters, ContextAccess, CreateArrayIteratorParameters,
    CreateArrayParameters, CreateBoundFunctionParameters, CreateCollectionIteratorParameters,
    CreateFunctionContextParameters, CreateGeneratorObjectParameters, CreateLiteralParameters,
    DefineNamedOwnPropertyParameters, EmbeddedHintParameter, FeedbackParameter, ForInMode, ForInParameters,
    ForOfNextParameters, GetIteratorParameters, GetTemplateObjectParameters, JSWasmCallParameters,
    LoadGlobalParameters, NamedAccess, PropertyAccess, SetPrototypePropertiesParameters, StoreGlobalParameters,
    ToObjectMode,
};
#[cfg(feature = "v8")]
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicOpParameters, AtomicStoreParameters, LoadLaneParameters, LoadTransformParameters,
    LoadTransformation, ShiftKind, StackSlotRepresentation, StoreLaneParameters, StoreRepresentation, TruncateKind,
};
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::opcodes::IrOpcodeValue;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::{
    AllocateParameters, AssertNotNullParameters, BigIntOperationHint, BigIntOperationParameters, CheckBoundsParameters,
    CheckFloat64HoleMode, CheckFloat64HoleParameters, CheckHomomorphicParameters, CheckIfParameters,
    CheckMapsParameters, CheckMinusZeroParameters, CheckParameters, CheckTaggedInputMode, CheckTaggedInputParameters,
    ConstFieldInfo, ElementAccess, ElementsTransition, ElementsTransitionWithMultipleSources, FastApiCallParameters,
    FieldAccess, GrowFastElementsMode, GrowFastElementsParameters, LoadDictionaryFieldParameters,
    NewArgumentsElementsParameters, NumberOperationHint, NumberOperationParameters, ObjectAccess,
    SpeculativeBigIntAsNParameters, TransitionAndStoreElementParameters, TransitionAndStoreNonNumberElementParameters,
    TransitionAndStoreNumberElementParameters, WasmElementInfo, WasmFieldInfo,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turbofan_types::Type;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{OpIndex, V, Word32};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{LoadOpKind, OpEffects};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
#[cfg(feature = "v8")]
use crate::src::compiler::use_info::{IdentifyZeros, Truncation, TruncationKind, TypeCheckKind, UseInfo};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, SubtypeCheckExactness, WasmTypeCheckConfig};
#[cfg(feature = "v8")]
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
#[cfg(feature = "v8")]
use crate::src::copies::base::hashing::{
    hash_value_node, hash_value_value_abort_reason, hash_value_value_access_mode, hash_value_value_assert_condition,
    hash_value_value_branch_hint, hash_value_value_branch_semantics,
    hash_value_value_builtin_string_prototype_char_code_or_code_point_at_mode, hash_value_value_canonical_type_index,
    hash_value_value_canonical_value_type, hash_value_value_check_for_null, hash_value_value_check_type,
    hash_value_value_compilation_dependency_kind, hash_value_value_context_cell_state,
    hash_value_value_deoptimize_reason, hash_value_value_elements_kind, hash_value_value_float64_round_kind,
    hash_value_value_function_id, hash_value_value_identify_zeros, hash_value_value_ieee754_function,
    hash_value_value_ieee754_function_2, hash_value_value_ir_opcode_value, hash_value_value_is_array_length,
    hash_value_value_literal_flag, hash_value_value_load_type, hash_value_value_maybe_assigned_flag,
    hash_value_value_module_type_index, hash_value_value_node, hash_value_value_number_conversion_mode,
    hash_value_value_object_conversion, hash_value_value_operation, hash_value_value_property_constness,
    hash_value_value_relocatable_ptr_constant_info_type, hash_value_value_representation_kind,
    hash_value_value_silence_nan_mode, hash_value_value_string_equal_input_mode,
    hash_value_value_subtype_check_exactness, hash_value_value_truncation_kind, hash_value_value_type_check_kind,
    hash_value_value_typed_array_access_mode, hash_value_value_value_type,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::TupleValueNode;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckType, Float64Ieee754BinaryIeee754Function,
    Float64Ieee754UnaryIeee754Function, Float64RoundKind, IsArrayLength, LoadType, NumberConversionMode,
    StringEqualInputMode, ValueNode,
};
#[cfg(feature = "v8")]
use crate::src::objects::contexts::ContextCellState;
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::objects::ObjectConversion;
#[cfg(feature = "v8")]
use crate::src::objects::property_details::{PropertyConstness, RepresentationKind};
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfoFlags;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime::FunctionId;
#[cfg(feature = "v8")]
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
#[cfg(feature = "v8")]
use crate::src::wasm::struct_types::StructType;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::test_::unittests::base::hashing_unittest;
#[cfg(feature = "v8")]
use crate::test_::unittests::base::hashing_unittest::CallWithLhs;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::base::hashing_unittest::{Foo, HashRange};

/// Combine two hash values together. This code was taken from MurmurHash.
#[inline(always)]
pub unsafe fn hash_combine_usize_2(mut seed: usize, mut hash: usize) -> usize {
    let m: usize = 0xC6A4A7935BD1E995;
    let r: u32 = 47;
    hash = hash.wrapping_mul(m);
    hash ^= hash >> r;
    hash = hash.wrapping_mul(m);
    seed ^= hash;
    seed = seed.wrapping_mul(m);
    seed
}

pub const COLLIDING_HASH: i32 = 1234;

/// base::Hasher makes it easier to combine multiple fields into one hash and
/// avoids the ambiguity of the different {hash_combine} methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hasher {
    pub hash: usize,
}

impl Hasher {
    #[inline]
    pub unsafe fn new() -> Self { Self { hash: 0 } }

    #[inline]
    pub unsafe fn with_seed(seed: usize) -> Self { Self { hash: seed } }

    /// Retrieve the current hash.
    #[inline]
    pub unsafe fn hash(self) -> usize { self.hash }

    /// Combine an existing hash value into this hasher's hash.
    #[inline]
    pub unsafe fn add_hash(this: *mut Self, other_hash: usize) -> *mut Self {
        (*this).hash = hash_combine_usize_2((*this).hash, other_hash);
        this
    }

    /// Hash a value {t} and combine its hash into this hasher's hash.
    #[inline]
    pub unsafe fn add<T_2: Copy, T: Copy, U: Copy>(this: *mut Self, t: T) -> *mut Self
    where
        hash<T_2>: Call<T, U>,
    {
        Self::add_hash(this, <hash<T_2> as Call<T, U>>::call(hash::<T_2> { _empty: 0, _of: PhantomData }, t))
    }

    #[inline]
    pub unsafe fn add_2<T: Copy, U: Copy>(this: *mut Self, t: T) -> *mut Self
    where
        T: HashValueWithCStr<U>,
    {
        Self::add_hash(this, hash::<T> { _empty: 0, _of: PhantomData }.call_3::<U>(t))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn add_3<T: Copy>(this: *mut Self, t: *const T) -> *mut Self {
        Self::add_hash(this, hash::<T> { _empty: 0, _of: PhantomData }.call_7(t))
    }

    /// Hash a range of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range_with_last<T: Copy>(this: *mut Self, mut first: *mut T, last: *mut T) -> *mut Self
    where
        hash<T>: Call<T, ()>,
    {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::add::<T, T, ()>(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn add_range_with_last_wrap_iter<T: Copy>(
        this: *mut Self,
        mut first: __wrap_iter<*const T>,
        last: __wrap_iter<*const T>,
    ) -> *mut Self
    where
        hash<T>: Call<T, ()>,
    {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter_wrap_iter(first, last) {
            Self::add::<T, T, ()>(this, *first.deref());
            __wrap_iter::<*const T>::inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn add_range_with_last_ptr<T: Copy>(
        this: *mut Self,
        mut first: __wrap_iter<*mut T>,
        last: __wrap_iter<*mut T>,
    ) -> *mut Self
    where
        hash<T>: Call<T, ()>,
    {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter(first, last) {
            Self::add::<T, T, ()>(this, *first.deref());
            __wrap_iter::<*mut T>::inc(&raw mut first);
        }
        this
    }

    /// Hash a collection of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range<C: Copy, T: Copy>(this: *mut Self, collection: C) -> *mut Self
    where
        Self: AddRangeBool<T, *const T>,
        C: Begin<*const T> + End<*const T>,
    {
        <Self as AddRangeBool<T, *const T>>::add_range(
            this,
            begin_mut::<_, *const T>(collection),
            end_mut_2::<_, *const T>(collection),
        )
    }

    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn combine_usize_2<T0: Copy>(ts: T0, ts_2: *mut usize, ts_3: *const usize) -> usize
    where
        hash<T0>: Call<T0, ()>,
    {
        let mut hasher = Self::new();
        Self::add::<T0, T0, ()>(&raw mut hasher, ts);
        Self::add_2(&raw mut hasher, ts_2);
        Self::add::<usize, usize, ()>(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_2_args_5<T0: Copy, T1: Copy, T: Copy, U: Copy>(ts: T0, ts_2: T) -> usize
    where
        T0: HashValueWithCStr<U>,
        hash<T1>: Call<T, ()>,
    {
        let mut hasher = Self::new();
        Self::add_2::<_, U>(&raw mut hasher, ts);
        Self::add::<T1, T, ()>(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_2_args_2<T0: Copy, T1: Copy, T: Copy>(ts: T0, ts_2: *const T1) -> usize
    where
        T0: HashValueWithCStr<T>,
        hash<T1>: Call<T1, ()>,
    {
        let mut hasher = Self::new();
        Self::add_2::<_, T>(&raw mut hasher, ts);
        Self::add::<T1, T1, ()>(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_2<T1: Copy>(ts: i32, ts_2: *const T1) -> usize
    where
        hash<T1>: Call<T1, ()>,
    {
        let mut hasher = Self::new();
        Self::add_i32(&raw mut hasher, ts);
        Self::add::<T1, T1, ()>(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_3_args<T0: Copy, T1: Copy, T2: Copy, T: Copy>(
        ts: T0,
        ts_2: *const T1,
        ts_3: *const T2,
    ) -> usize
    where
        hash<T0>: Call<T0, ()>,
        hash<T1>: Call<T1, ()>,
        T2: HashValueWithCStr<T>,
    {
        let mut hasher = Self::new();
        Self::add::<T0, T0, ()>(&raw mut hasher, ts);
        Self::add::<T1, T1, ()>(&raw mut hasher, *ts_2);
        Self::add_2::<_, T>(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_arg<T0: Copy, T: Copy>(ts: T0) -> usize
    where
        hash<T0>: Call<T0, T>,
    {
        let mut hasher = Self::new();
        Self::add::<T0, T0, T>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_2_args_4<T0: Copy, T1: Copy, T: Copy>(ts: T0, ts_2: *const T1) -> usize
    where
        hash<T0>: Call<T0, ()>,
        T1: HashValueWithCStr<T>,
    {
        let mut hasher = Self::new();
        Self::add::<T0, T0, ()>(&raw mut hasher, ts);
        Self::add_2::<_, T>(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_2<T0: Copy>(ts: T0, ts_2: *const i32) -> usize
    where
        hash<T0>: Call<T0, ()>,
    {
        let mut hasher = Self::new();
        Self::add::<T0, T0, ()>(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_2_args<T0: Copy, T1: Copy>(ts: T0, ts_2: *const T1) -> usize
    where
        hash<T0>: Call<T0, ()>,
        hash<T1>: Call<T1, ()>,
    {
        let mut hasher = Self::new();
        Self::add::<T0, T0, ()>(&raw mut hasher, ts);
        Self::add::<T1, T1, ()>(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine<T: Copy>(ts: *mut T, ts_2: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::add_2(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_ptr<T1: Copy, T: Copy>(ts: usize, ts_2: *const T1) -> usize
    where
        T1: HashValueWithCStr<T>,
    {
        let mut hasher: Self = Self::new();
        Self::add::<usize, usize, ()>(&raw mut hasher, ts);
        Self::add_2::<_, T>(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32<T0: Copy, T2: Copy>(ts: T0, ts_2: *const i32, ts_3: *const T2) -> usize
    where
        hash<T0>: Call<T0, ()>,
        hash<T2>: Call<T2, ()>,
    {
        let mut hasher = Self::new();
        Self::add::<T0, T0, ()>(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        Self::add::<T2, T2, ()>(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_usize_3<T1: Copy, T2: Copy>(ts: usize, ts_2: *const T1, ts_3: *const T2) -> usize
    where
        hash<T1>: Call<T1, ()>,
        hash<T2>: Call<T2, ()>,
    {
        let mut hasher = Self::new();
        Self::add::<usize, usize, ()>(&raw mut hasher, ts);
        Self::add::<T1, T1, ()>(&raw mut hasher, *ts_2);
        Self::add::<T2, T2, ()>(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_usize_usize_usize<T1: Copy>(
        ts: usize,
        ts_2: *const T1,
        ts_3: *const usize,
        ts_4: *const usize,
    ) -> usize
    where
        hash<T1>: Call<T1, ()>,
    {
        let mut hasher = Self::new();
        Self::add::<usize, usize, ()>(&raw mut hasher, ts);
        Self::add::<T1, T1, ()>(&raw mut hasher, *ts_2);
        Self::add::<usize, usize, ()>(&raw mut hasher, *ts_3);
        Self::add::<usize, usize, ()>(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_2_args_3<T0: Copy, T1: Copy, T: Copy>(ts: T0, ts_2: T) -> usize
    where
        hash<T0>: Call<T0, ()>,
        hash<T1>: Call<T, ()>,
    {
        let mut hasher = Self::new();
        Self::add::<T0, T0, ()>(&raw mut hasher, ts);
        Self::add::<T1, T, ()>(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_3<T0: Copy>(ts: T0, ts_2: i32) -> usize
    where
        hash<T0>: Call<T0, ()>,
    {
        let mut hasher = Self::new();
        Self::add::<T0, T0, ()>(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_memory_access_kind<T1: Copy>(ts: MemoryAccessKind, ts_2: *const T1, ts_3: *const u8) -> usize
    where
        hash<T1>: Call<T1, ()>,
    {
        let mut hasher = Self::new();
        Self::add::<MemoryAccessKind, MemoryAccessKind, ()>(&raw mut hasher, ts);
        Self::add::<T1, T1, ()>(&raw mut hasher, *ts_2);
        Self::add_u8(&raw mut hasher, *ts_3);
        hasher.hash()
    }
}

pub trait Call<T, U>: Sized {
    unsafe fn call(this: Self, v: T) -> usize;
}

#[cfg(feature = "v8")]
rt::forward!(Hasher as AddRangeBool<bool, *const bool>: add_range(this: *mut Self, first: *const bool, last: *const bool) -> *mut Self = Self::add_range_with_last_bool);
#[cfg(feature = "v8")]
rt::forward!(Hasher as AddRangeBool<ValueType, *const ValueType>: add_range(this: *mut Self, first: *const ValueType, last: *const ValueType) -> *mut Self = Self::add_range_with_last_value_type);

impl<T: Copy> AddRange<*const T, __wrap_iter<*const T>> for Hasher
where
    hash<T>: Call<T, ()>,
{
    #[inline(always)]
    unsafe fn add_range(this: *mut Self, first: __wrap_iter<*const T>, last: __wrap_iter<*const T>) -> *mut Self {
        Hasher::add_range_with_last_wrap_iter::<T>(this, first, last)
    }
}

impl<T: Copy> AddRange<*mut T, __wrap_iter<*mut T>> for Hasher
where
    hash<T>: Call<T, ()>,
{
    #[inline(always)]
    unsafe fn add_range(this: *mut Self, first: __wrap_iter<*mut T>, last: __wrap_iter<*mut T>) -> *mut Self {
        Hasher::add_range_with_last_ptr::<T>(this, first, last)
    }
}

pub trait AddRangeBool<T, Iterator_>: Sized {
    unsafe fn add_range(this: *mut Hasher, first: Iterator_, last: Iterator_) -> *mut Hasher;
}

#[cfg(feature = "v8")]
rt::forward!(Hasher as CombineUsize<i32, *const *const StructType, *const bool, CheckForNull, *const StructType, bool>: combine(ts: i32, ts_2: *const *const StructType, ts_3: *const bool, ts_4: *const CheckForNull) -> usize = Self::combine_check_for_null);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Combine<*mut usize, *mut usize, usize>: combine(ts: *mut usize, ts_2: *const *mut usize, ts_3: *const usize) -> usize = Self::combine_usize_ptr_usize);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Combine<*mut usize, LanguageMode, usize>: combine(ts: *mut usize, ts_2: *const LanguageMode, ts_3: *const usize) -> usize = Self::combine_usize_ptr_language_mode);
#[cfg(feature = "v8")]
rt::forward!(Hasher as CombineI32<usize, u32, i32, i32>: combine(ts: usize, ts_2: *const u32, ts_3: *const i32, ts_4: *const i32, ts_5: *const i32) -> usize = Self::combine_i32_i32);

impl<T1: Copy, T2: Copy> Combine<usize, T1, T2> for Hasher
where
    hash<T1>: Call<T1, ()>,
    hash<T2>: Call<T2, ()>,
{
    #[inline(always)]
    unsafe fn combine(ts: usize, ts_2: *const T1, ts_3: *const T2) -> usize {
        Hasher::combine_usize_3::<T1, T2>(ts, ts_2, ts_3)
    }
}

impl<T1: Copy> CombineUsize<usize, *const T1, *const usize, usize, T1, usize> for Hasher
where
    hash<T1>: Call<T1, ()>,
{
    #[inline(always)]
    unsafe fn combine(ts: usize, ts_2: *const T1, ts_3: *const usize, ts_4: *const usize) -> usize {
        Hasher::combine_usize_usize_usize::<T1>(ts, ts_2, ts_3, ts_4)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Hasher as CombineUsize<usize, *const u32, *const IrOpcodeValue, i32, u32, IrOpcodeValue>: combine(ts: usize, ts_2: *const u32, ts_3: *const IrOpcodeValue, ts_4: *const i32) -> usize = Self::combine_i32_ir_opcode_value);
#[cfg(feature = "v8")]
rt::forward!(Hasher as CombineUsize<usize, *const usize, *const usize, i32, usize, usize>: combine(ts: usize, ts_2: *const usize, ts_3: *const usize, ts_4: *const i32) -> usize = Self::combine_i32_usize_usize);
#[cfg(feature = "v8")]
rt::forward!(Hasher as CombineUsize<MachineRepresentation, Truncation, TypeCheckKind, FeedbackSource, Truncation, TypeCheckKind>: combine(ts: MachineRepresentation, ts_2: Truncation, ts_3: TypeCheckKind, ts_4: *const FeedbackSource) -> usize = Self::combine_feedback_source);
#[cfg(feature = "v8")]
rt::forward!(Hasher as CombineUsize<BranchSemantics, *const usize, *const usize, i32, usize, usize>: combine(ts: BranchSemantics, ts_2: *const usize, ts_3: *const usize, ts_4: *const i32) -> usize = Self::combine_i32_usize_branch_semantics);
#[cfg(feature = "v8")]
rt::forward!(Hasher as CombineI32<*mut NativeModule, i32, *mut usize, usize>: combine(ts: *mut NativeModule, ts_2: *const i32, ts_3: *const *mut usize, ts_4: *const usize, ts_5: *const *mut usize) -> usize = Self::combine_usize_usize_ptr);

/// rapidhash "mum" mixer secrets. Shared with the CSA / Turboshaft
/// integer-hash emitters in builtins-collections-gen.cc and
/// machine-lowering-reducer-inl.h; all implementations must agree
/// bit-for-bit per-target so Map/Set and Dictionary lookups stay consistent
/// between C++ and generated code. Aliased from the vendored rapidhash
/// default secret so there is a single source of truth.
pub const RAPIDHASH_SECRET1: usize = 3257665815644502181;

pub const RAPIDHASH_SECRET2: usize = 10067880064238660809;

/// Canonical integer hash. Uses the rapidhash "mum" mixer
/// ((key ^ s1) * (key ^ s2) -> high64 ^ low64) on 64-bit targets. On 32-bit
/// targets we fall back to Thomas Wang's integer hash functions to avoid a
/// software 64x64->128 multiply. Distinct names per input width so the
/// caller picks deliberately and no implicit-widening overload binding can
/// silently change the mixer. The CSA mirror in
/// CollectionsBuiltinsAssembler::compute_unseeded_hash and the Turboshaft mirror
/// in MachineLoweringReducer::compute_unseeded_hash must stay in sync with
/// hash32 followed by the SMI_HASH_MASK mask (see smi_hash32 in utils.h).
#[inline(always)]
pub unsafe fn hash64(key: usize) -> usize { rapid_mix(key ^ RAPIDHASH_SECRET1, key ^ RAPIDHASH_SECRET2) }

#[inline(always)]
pub unsafe fn hash32(key: u32) -> u32 { hash64(key as usize) as u32 }

#[inline(always)]
pub unsafe fn hash_value(v: bool) -> usize { v as usize }

rt::forward!(bool as HashValueWithId: hash_value(v: Self) -> usize = hash_value);

#[inline(always)]
pub unsafe fn hash_value_u8(v: u8) -> usize { v as usize }

/// NOLINT(runtime/int)
#[inline(always)]
pub unsafe fn hash_value_u16(v: u16) -> usize {
    // NOLINT(runtime/int)
    v as usize
}

rt::forward!(u16 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_u16);

#[inline(always)]
pub unsafe fn hash_value_u32(v: u32) -> usize { hash32(v) as usize }

rt::forward!(u32 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_u32);

#[inline(always)]
pub unsafe fn hash_value_usize(v: usize) -> usize {
    // NOLINT(runtime/int)
    hash64(v)
}

rt::forward!(usize as HashValueWithId: hash_value(v: Self) -> Self = hash_value_usize);

#[inline(always)]
pub unsafe fn hash_value_u64(v: u64) -> usize {
    // NOLINT(runtime/int)
    hash64(v as usize)
}

rt::forward!(u64 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_u64);

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_value_i8(v: i8) -> usize { hash_value_u8(bit_cast::<u8, _>(&raw const v)) }

#[cfg(feature = "v8")]
rt::forward!(i8 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_i8);

/// NOLINT(runtime/int)
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_i16(v: i16) -> usize {
    // NOLINT(runtime/int)
    hash_value_u16(bit_cast::<u16, _>(&raw const v))
}

#[cfg(feature = "unittests")]
rt::forward!(i16 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_i16);

/// NOLINT(runtime/int)
#[inline(always)]
pub unsafe fn hash_value_i32(v: i32) -> usize {
    // NOLINT(runtime/int)
    hash_value_u32(bit_cast::<u32, _>(&raw const v))
}

/// NOLINT(runtime/int)
#[inline(always)]
pub unsafe fn hash_value_isize(v: isize) -> usize {
    // NOLINT(runtime/int)
    hash_value_usize(bit_cast::<usize, _>(&raw const v))
}

rt::forward!(isize as HashValueWithId: hash_value(v: Self) -> usize = hash_value_isize);

/// NOLINT(runtime/int)
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_i64(v: i64) -> usize {
    // NOLINT(runtime/int)
    hash_value_u64(bit_cast::<u64, _>(&raw const v))
}

#[cfg(feature = "unittests")]
rt::forward!(i64 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_i64);

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_f32(v: f32) -> usize {
    // 0 and -0 both hash to zero.
    if v != 0.0 { hash_value_u32(bit_cast::<u32, _>(&raw const v)) } else { 0 }
}

#[cfg(feature = "unittests")]
rt::forward!(f32 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_f32);

#[inline(always)]
pub unsafe fn hash_value_f64(v: f64) -> usize {
    // 0 and -0 both hash to zero.
    if v != 0.0 { hash_value_usize(bit_cast::<usize, _>(&raw const v)) } else { 0 }
}

rt::forward!(f64 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_f64);

#[inline(always)]
pub unsafe fn hash_value_array<T: Copy>(v: *mut [T; 128]) -> usize
where
    hash<T>: Call<T, ()>,
{
    (*Hasher::add_range_with_last::<T>(&mut Hasher::new(), v as *mut T, (v as *mut T).add(128))).hash()
}

#[cfg(feature = "unittests")]
rt::forward!(*mut [f64; 128] as hashing_unittest::HashValue: hash_value(v: Self) -> usize = hash_value_array::<f64>);
#[cfg(feature = "unittests")]
rt::forward!(*mut [f32; 128] as hashing_unittest::HashValue: hash_value(v: Self) -> usize = hash_value_array::<f32>);
#[cfg(feature = "unittests")]
rt::forward!(*mut [i64; 128] as hashing_unittest::HashValue: hash_value(v: Self) -> usize = hash_value_array::<i64>);
#[cfg(feature = "unittests")]
rt::forward!(*mut [isize; 128] as hashing_unittest::HashValue: hash_value(v: Self) -> usize = hash_value_array::<isize>);
#[cfg(feature = "unittests")]
rt::forward!(*mut [i16; 128] as hashing_unittest::HashValue: hash_value(v: Self) -> usize = hash_value_array::<i16>);
#[cfg(feature = "unittests")]
rt::forward!(*mut [i8; 128] as hashing_unittest::HashValue: hash_value(v: Self) -> usize = hash_value_array::<i8>);
#[cfg(feature = "unittests")]
rt::forward!(*mut [u32; 128] as hashing_unittest::HashValue: hash_value(v: Self) -> usize = hash_value_array::<u32>);
#[cfg(feature = "unittests")]
rt::forward!(*mut [u64; 128] as hashing_unittest::HashValue: hash_value(v: Self) -> usize = hash_value_array::<u64>);
#[cfg(feature = "unittests")]
rt::forward!(*mut [usize; 128] as hashing_unittest::HashValue: hash_value(v: Self) -> usize = hash_value_array::<usize>);
#[cfg(feature = "unittests")]
rt::forward!(*mut [u16; 128] as hashing_unittest::HashValue: hash_value(v: Self) -> usize = hash_value_array::<u16>);
#[cfg(feature = "unittests")]
rt::forward!(*mut [i32; 128] as hashing_unittest::HashValue: hash_value(v: Self) -> usize = hashing::hash_value_i32);
#[cfg(feature = "unittests")]
rt::forward!(*mut [u8; 128] as hashing_unittest::HashValue: hash_value(v: Self) -> usize = hashing::hash_value_u8);

pub trait AddRange<T, Iterator_>: Sized {
    unsafe fn add_range(this: *mut Hasher, first: Iterator_, last: Iterator_) -> *mut Hasher;
}

#[inline(always)]
pub unsafe fn hash_value_span<T: Copy, U: Copy>(v: T) -> usize
where
    Hasher: AddRange<U, __wrap_iter<U>>,
    T: Begin<__wrap_iter<U>> + End<__wrap_iter<U>>,
{
    (*<Hasher as AddRange<U, __wrap_iter<U>>>::add_range(
        &mut Hasher::new(),
        <T as Begin<__wrap_iter<U>>>::begin(v),
        <T as End<__wrap_iter<U>>>::end(v),
    ))
    .hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_span_i32_const<T: Copy>(v: T) -> usize
where
    T: Begin<__wrap_iter<*const i32>> + End<__wrap_iter<*const i32>>,
{
    (*Hasher::add_range_with_last_i32_wrap_iter(
        &mut Hasher::new(),
        <T as Begin<__wrap_iter<*const i32>>>::begin(v),
        <T as End<__wrap_iter<*const i32>>>::end(v),
    ))
    .hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_span_u8_const<T: Copy>(v: T) -> usize
where
    T: Begin<__wrap_iter<*const u8>> + End<__wrap_iter<*const u8>>,
{
    (*Hasher::add_range_with_last_str_wrap_iter(
        &mut Hasher::new(),
        <T as Begin<__wrap_iter<*const u8>>>::begin(v),
        <T as End<__wrap_iter<*const u8>>>::end(v),
    ))
    .hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_span_i32<T: Copy>(v: T) -> usize
where
    T: Begin<__wrap_iter<*mut i32>> + End<__wrap_iter<*mut i32>>,
{
    (*Hasher::add_range_with_last_i32_wrap_iter_2(
        &mut Hasher::new(),
        <T as Begin<__wrap_iter<*mut i32>>>::begin(v),
        <T as End<__wrap_iter<*mut i32>>>::end(v),
    ))
    .hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_span_u8<T: Copy>(v: T) -> usize
where
    T: Begin<__wrap_iter<*mut u8>> + End<__wrap_iter<*mut u8>>,
{
    (*Hasher::add_range_with_last_u8_wrap_iter(
        &mut Hasher::new(),
        <T as Begin<__wrap_iter<*mut u8>>>::begin(v),
        <T as End<__wrap_iter<*mut u8>>>::end(v),
    ))
    .hash()
}

pub trait Begin<T>: Sized {
    unsafe fn begin(this: Self) -> T;
}

pub trait End<T>: Sized {
    unsafe fn end(this: Self) -> T;
}

impl<const N: usize, T: Copy, U: Copy> HashValueWithF64<f64, N, U> for T
where
    Hasher: AddRange<U, __wrap_iter<U>>,
    Self: Begin<__wrap_iter<U>> + End<__wrap_iter<U>>,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<T, U>(v) }
}

impl<const N: usize, T: Copy, U: Copy> HashValueWithF64<f32, N, U> for T
where
    Hasher: AddRange<U, __wrap_iter<U>>,
    Self: Begin<__wrap_iter<U>> + End<__wrap_iter<U>>,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<T, U>(v) }
}

impl<const N: usize, T: Copy, U: Copy> HashValueWithF64<i64, N, U> for T
where
    Hasher: AddRange<U, __wrap_iter<U>>,
    Self: Begin<__wrap_iter<U>> + End<__wrap_iter<U>>,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<T, U>(v) }
}

impl<const N: usize, T: Copy, U: Copy> HashValueWithF64<isize, N, U> for T
where
    Hasher: AddRange<U, __wrap_iter<U>>,
    Self: Begin<__wrap_iter<U>> + End<__wrap_iter<U>>,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<T, U>(v) }
}

impl<const N: usize, T: Copy, U: Copy> HashValueWithF64<i16, N, U> for T
where
    Hasher: AddRange<U, __wrap_iter<U>>,
    Self: Begin<__wrap_iter<U>> + End<__wrap_iter<U>>,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<T, U>(v) }
}

impl<const N: usize, T: Copy, U: Copy> HashValueWithF64<i8, N, U> for T
where
    Hasher: AddRange<U, __wrap_iter<U>>,
    Self: Begin<__wrap_iter<U>> + End<__wrap_iter<U>>,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<T, U>(v) }
}

impl<const N: usize, T: Copy, U: Copy> HashValueWithF64<u32, N, U> for T
where
    Hasher: AddRange<U, __wrap_iter<U>>,
    Self: Begin<__wrap_iter<U>> + End<__wrap_iter<U>>,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<T, U>(v) }
}

impl<const N: usize, T: Copy, U: Copy> HashValueWithF64<u64, N, U> for T
where
    Hasher: AddRange<U, __wrap_iter<U>>,
    Self: Begin<__wrap_iter<U>> + End<__wrap_iter<U>>,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<T, U>(v) }
}

impl<const N: usize, T: Copy, U: Copy> HashValueWithF64<usize, N, U> for T
where
    Hasher: AddRange<U, __wrap_iter<U>>,
    Self: Begin<__wrap_iter<U>> + End<__wrap_iter<U>>,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<T, U>(v) }
}

impl<const N: usize, T: Copy, U: Copy> HashValueWithF64<u16, N, U> for T
where
    Hasher: AddRange<U, __wrap_iter<U>>,
    Self: Begin<__wrap_iter<U>> + End<__wrap_iter<U>>,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<T, U>(v) }
}

#[cfg(feature = "unittests")]
rt::forward!(span_2<i32, 128, *const i32> as HashValueWithF64<i32, 128, ()>: hash_value(v: Self) -> usize = hash_value_span_i32_const::<span_2<i32, 128, *const i32>>);
#[cfg(feature = "unittests")]
rt::forward!(span<i32, *const i32> as HashValueWithF64<i32, { usize::MAX }, ()>: hash_value(v: Self) -> usize = hash_value_span_i32_const::<span<i32, *const i32>>);
#[cfg(feature = "unittests")]
rt::forward!(span_2<u8, 128, *const u8> as HashValueWithF64<u8, 128, ()>: hash_value(v: Self) -> usize = hash_value_span_u8_const::<span_2<u8, 128, *const u8>>);
#[cfg(feature = "unittests")]
rt::forward!(span<u8, *const u8> as HashValueWithF64<u8, { usize::MAX }, ()>: hash_value(v: Self) -> usize = hash_value_span_u8_const::<span<u8, *const u8>>);

#[cfg(feature = "unittests")]
impl<const N: usize> HashValueWithF64<i32, N, ()> for span_2<i32, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span_i32::<span_2<i32, N>>(v) }
}

#[cfg(feature = "unittests")]
rt::forward!(span<i32> as HashValueWithF64<i32, { usize::MAX }, ()>: hash_value(v: Self) -> usize = hash_value_span_i32::<span<i32>>);

#[cfg(feature = "unittests")]
impl<const N: usize> HashValueWithF64<u8, N, ()> for span_2<u8, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span_u8::<span_2<u8, N>>(v) }
}

#[cfg(feature = "unittests")]
rt::forward!(span<u8> as HashValueWithF64<u8, { usize::MAX }, ()>: hash_value(v: Self) -> usize = hash_value_span_u8::<span<u8>>);

#[inline(always)]
pub unsafe fn hash_value_value_const<T: Copy>(v: *const T) -> usize { hash_value_usize(v as usize) }

#[inline(always)]
pub unsafe fn hash_value_value<T: Copy>(v: *mut T) -> usize { hash_value_usize(v as usize) }

impl<T: Copy> HashValueWithCStr<T> for *const T {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_value_const::<T>(v) }
}

impl<T: Copy> HashValueWithCStr<T> for *mut T {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_value::<T>(v) }
}

#[cfg(feature = "v8")]
rt::forward!(*const pair<*mut Node, usize> as HashValueWithSharedFlag<*mut Node, usize>: hash_value(v: Self) -> usize = hash_value_node);
#[cfg(feature = "v8")]
rt::forward!(*const TupleValueNode as HashValueWithSharedFlag<*mut ValueNode, i32>: hash_value(v: Self) -> usize = hash_value_value_node);

pub trait HashValueWithId: Sized {
    unsafe fn hash_value(id: Self) -> usize;
}

#[inline(always)]
pub unsafe fn hash_value_value_2<T: Copy>(v: T) -> usize
where
    T: HashValueWithId,
{
    <T as HashValueWithId>::hash_value(v)
}

#[cfg(feature = "v8")]
rt::forward!(Operation as HashValueWithCStr<Operation>: hash_value(v: Self) -> usize = hash_value_value_operation);
#[cfg(feature = "v8")]
rt::forward!(AbortReason as HashValueWithCStr<AbortReason>: hash_value(v: Self) -> usize = hash_value_value_abort_reason);
#[cfg(feature = "v8")]
rt::forward!(BranchHint as HashValueWithCStr<BranchHint>: hash_value(v: Self) -> usize = hash_value_value_branch_hint);
#[cfg(feature = "v8")]
rt::forward!(ContextCellState as HashValueWithCStr<ContextCellState>: hash_value(v: Self) -> usize = hash_value_value_context_cell_state);
#[cfg(feature = "v8")]
rt::forward!(DeoptimizeReason as HashValueWithCStr<DeoptimizeReason>: hash_value(v: Self) -> usize = hash_value_value_deoptimize_reason);
#[cfg(feature = "v8")]
rt::forward!(ElementsKind as HashValueWithCStr<ElementsKind>: hash_value(v: Self) -> usize = hash_value_value_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(MaybeAssignedFlag as HashValueWithCStr<MaybeAssignedFlag>: hash_value(v: Self) -> usize = hash_value_value_maybe_assigned_flag);
#[cfg(feature = "v8")]
rt::forward!(ObjectConversion as HashValueWithCStr<ObjectConversion>: hash_value(v: Self) -> usize = hash_value_value_object_conversion);
#[cfg(feature = "v8")]
rt::forward!(PropertyConstness as HashValueWithCStr<PropertyConstness>: hash_value(v: Self) -> usize = hash_value_value_property_constness);
#[cfg(feature = "v8")]
rt::forward!(RepresentationKind as HashValueWithCStr<RepresentationKind>: hash_value(v: Self) -> usize = hash_value_value_representation_kind);
#[cfg(feature = "v8")]
rt::forward!(FunctionId as HashValueWithCStr<FunctionId>: hash_value(v: Self) -> usize = hash_value_value_function_id);
#[cfg(feature = "v8")]
rt::forward!(SilenceNanMode as HashValueWithCStr<SilenceNanMode>: hash_value(v: Self) -> usize = hash_value_value_silence_nan_mode);
#[cfg(feature = "v8")]
rt::forward!(TypedArrayAccessMode as HashValueWithCStr<TypedArrayAccessMode>: hash_value(v: Self) -> usize = hash_value_value_typed_array_access_mode);
#[cfg(feature = "v8")]
rt::forward!(CompilationDependencyKind as HashValueWithCStr<CompilationDependencyKind>: hash_value(v: Self) -> usize = hash_value_value_compilation_dependency_kind);
#[cfg(feature = "v8")]
rt::forward!(AccessMode as HashValueWithCStr<AccessMode>: hash_value(v: Self) -> usize = hash_value_value_access_mode);
#[cfg(feature = "v8")]
rt::forward!(BranchSemantics as HashValueWithCStr<BranchSemantics>: hash_value(v: Self) -> usize = hash_value_value_branch_semantics);
#[cfg(feature = "v8")]
rt::forward!(CheckForNull as HashValueWithCStr<CheckForNull>: hash_value(v: Self) -> usize = hash_value_value_check_for_null);
#[cfg(feature = "v8")]
rt::forward!(IdentifyZeros as HashValueWithCStr<IdentifyZeros>: hash_value(v: Self) -> usize = hash_value_value_identify_zeros);
#[cfg(feature = "v8")]
rt::forward!(IrOpcodeValue as HashValueWithCStr<IrOpcodeValue>: hash_value(v: Self) -> usize = hash_value_value_ir_opcode_value);
#[cfg(feature = "v8")]
rt::forward!(RelocatablePtrConstantInfoType as HashValueWithCStr<RelocatablePtrConstantInfoType>: hash_value(v: Self) -> usize = hash_value_value_relocatable_ptr_constant_info_type);
#[cfg(feature = "v8")]
rt::forward!(SubtypeCheckExactness as HashValueWithCStr<SubtypeCheckExactness>: hash_value(v: Self) -> usize = hash_value_value_subtype_check_exactness);
#[cfg(feature = "v8")]
rt::forward!(TruncationKind as HashValueWithCStr<TruncationKind>: hash_value(v: Self) -> usize = hash_value_value_truncation_kind);
#[cfg(feature = "v8")]
rt::forward!(TypeCheckKind as HashValueWithCStr<TypeCheckKind>: hash_value(v: Self) -> usize = hash_value_value_type_check_kind);
#[cfg(feature = "v8")]
rt::forward!(LiteralFlag as HashValueWithCStr<LiteralFlag>: hash_value(v: Self) -> usize = hash_value_value_literal_flag);
#[cfg(feature = "v8")]
rt::forward!(AssertCondition as HashValueWithCStr<AssertCondition>: hash_value(v: Self) -> usize = hash_value_value_assert_condition);
#[cfg(feature = "v8")]
rt::forward!(BuiltinStringPrototypeCharCodeOrCodePointAtMode as HashValueWithCStr<BuiltinStringPrototypeCharCodeOrCodePointAtMode>: hash_value(v: Self) -> usize = hash_value_value_builtin_string_prototype_char_code_or_code_point_at_mode);
#[cfg(feature = "v8")]
rt::forward!(CheckType as HashValueWithCStr<CheckType>: hash_value(v: Self) -> usize = hash_value_value_check_type);
#[cfg(feature = "v8")]
rt::forward!(Float64Ieee754BinaryIeee754Function as HashValueWithCStr<Float64Ieee754BinaryIeee754Function>: hash_value(v: Self) -> usize = hash_value_value_ieee754_function);
#[cfg(feature = "v8")]
rt::forward!(Float64Ieee754UnaryIeee754Function as HashValueWithCStr<Float64Ieee754UnaryIeee754Function>: hash_value(v: Self) -> usize = hash_value_value_ieee754_function_2);
#[cfg(feature = "v8")]
rt::forward!(Float64RoundKind as HashValueWithCStr<Float64RoundKind>: hash_value(v: Self) -> usize = hash_value_value_float64_round_kind);
#[cfg(feature = "v8")]
rt::forward!(IsArrayLength as HashValueWithCStr<IsArrayLength>: hash_value(v: Self) -> usize = hash_value_value_is_array_length);
#[cfg(feature = "v8")]
rt::forward!(LoadType as HashValueWithCStr<LoadType>: hash_value(v: Self) -> usize = hash_value_value_load_type);
#[cfg(feature = "v8")]
rt::forward!(NumberConversionMode as HashValueWithCStr<NumberConversionMode>: hash_value(v: Self) -> usize = hash_value_value_number_conversion_mode);
#[cfg(feature = "v8")]
rt::forward!(StringEqualInputMode as HashValueWithCStr<StringEqualInputMode>: hash_value(v: Self) -> usize = hash_value_value_string_equal_input_mode);

pub trait HashValue_2: Sized {
    unsafe fn hash_value(this: Self) -> usize;
}

/// Provide a hash_value function for each T with a hash_value member function.
#[inline(always)]
pub unsafe fn hash_value_value_4<T: Copy>(v: T) -> usize
where
    T: HashValue_2,
{
    <T as HashValue_2>::hash_value(v)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_value_value_3<T: Copy>(v: *const T) -> usize { ObjectRef::hash_value(v as *const ObjectRef) }

#[inline(always)]
pub unsafe fn hash_value_value_5<T: Copy>(v: *const T) -> usize
where
    T: HashValue,
{
    <T as HashValue>::hash_value(v)
}

pub trait HashValue: Sized {
    unsafe fn hash_value(this: *const Self) -> usize;
}

#[cfg(feature = "v8")]
rt::forward!(CanonicalTypeIndex as HashValueWithCStr<CanonicalTypeIndex>: hash_value(v: Self) -> usize = hash_value_value_canonical_type_index);
#[cfg(feature = "v8")]
rt::forward!(CanonicalValueType as HashValueWithCStr<CanonicalValueType>: hash_value(v: Self) -> usize = hash_value_value_canonical_value_type);
#[cfg(feature = "v8")]
rt::forward!(ModuleTypeIndex as HashValueWithCStr<ModuleTypeIndex>: hash_value(v: Self) -> usize = hash_value_value_module_type_index);
#[cfg(feature = "v8")]
rt::forward!(ValueType as HashValueWithCStr<ValueType>: hash_value(v: Self) -> usize = hash_value_value_value_type);

/// Define base::hash to call the hash_value function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash<A0> {
    pub _empty: u8,
    pub _of: PhantomData<A0>,
}

impl<A0: Copy> hash<A0> {
    #[inline(always)]
    pub unsafe fn call(self, v: A0) -> usize
    where
        A0: HashValueWithId,
    {
        <A0 as HashValueWithId>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_3<T: Copy>(self, v: A0) -> usize
    where
        A0: HashValueWithCStr<T>,
    {
        <A0 as HashValueWithCStr<T>>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_4<T: Copy, U: Copy>(self, v: *const A0) -> usize
    where
        *const A0: HashValueWithSharedFlag<T, U>,
    {
        <*const A0 as HashValueWithSharedFlag<T, U>>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_span<T: Copy, const N: usize, U: Copy>(self, v: A0) -> usize
    where
        A0: HashValueWithF64<T, N, U>,
    {
        <A0 as HashValueWithF64<T, N, U>>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_2(self, v: *const A0) -> usize
    where
        *const A0: HashValueWithCreateArrayParameters,
    {
        <*const A0 as HashValueWithCreateArrayParameters>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_8(self, v: A0) -> usize
    where
        A0: HashValue_2,
    {
        hash_value_value_4(v)
    }

    #[inline(always)]
    pub unsafe fn call_5(self, v: *const A0) -> usize
    where
        A0: HashValueWithTransition,
    {
        <A0 as HashValueWithTransition>::hash_value(*v)
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call_7(self, v: *const A0) -> usize { hash_value_value_3(v) }

    #[inline(always)]
    pub unsafe fn call_6(self, v: *const A0) -> usize
    where
        A0: HashValue,
    {
        hash_value_value_5(v)
    }
}

impl<T: Copy, U: Copy> hash<Flags<T, U, U>> {
    #[inline(always)]
    pub unsafe fn call_9(self, v: Flags<T, U, U>) -> usize
    where
        Flags<T, U, U>: HashValueWithFlags,
    {
        <Flags<T, U, U> as HashValueWithFlags>::hash_value(v)
    }
}

pub trait HashValueWithFlags: Sized {
    unsafe fn hash_value(flags: Self) -> usize;
}

pub trait HashValueWithF64<T, const N: usize, U>: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

pub trait HashValueWithCStr<T>: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

pub trait HashValueWithSharedFlag<TagType, UnderlyingType>: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

pub trait HashValueWithCreateArrayParameters: Sized {
    unsafe fn hash_value(p: Self) -> usize;
}

pub trait HashValueWithTransition: Sized {
    unsafe fn hash_value(transition: Self) -> usize;
}

rt::forward!(hash<bool> as Call<bool, ()>: call(this: Self, v: bool) -> usize = Self::call);
rt::forward!(hash<f64> as Call<f64, ()>: call(this: Self, v: f64) -> usize = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(hash<f32> as Call<f32, ()>: call(this: Self, v: f32) -> usize = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(hash<i64> as Call<i64, ()>: call(this: Self, v: i64) -> usize = Self::call);
rt::forward!(hash<isize> as Call<isize, ()>: call(this: Self, v: isize) -> usize = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(hash<i16> as Call<i16, ()>: call(this: Self, v: i16) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<i8> as Call<i8, ()>: call(this: Self, v: i8) -> usize = Self::call);
rt::forward!(hash<u32> as Call<u32, ()>: call(this: Self, v: u32) -> usize = Self::call);
rt::forward!(hash<u64> as Call<u64, ()>: call(this: Self, v: u64) -> usize = Self::call);
rt::forward!(hash<usize> as Call<usize, ()>: call(this: Self, v: usize) -> usize = Self::call);
rt::forward!(hash<u16> as Call<u16, ()>: call(this: Self, v: u16) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<u8> as Call<AtomicMemoryOrder, ()>: call(this: Self, v: AtomicMemoryOrder) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<BytecodeOffset> as Call<BytecodeOffset, ()>: call(this: Self, v: BytecodeOffset) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<ConvertReceiverMode> as Call<ConvertReceiverMode, ()>: call(this: Self, v: ConvertReceiverMode) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<CreateArgumentsType> as Call<CreateArgumentsType, ()>: call(this: Self, v: CreateArgumentsType) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<DeoptimizeReason> as Call<DeoptimizeReason, ()>: call(this: Self, v: DeoptimizeReason) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<ExternalReference> as Call<ExternalReference, ()>: call(this: Self, v: ExternalReference) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<FeedbackSlot> as Call<FeedbackSlot, ()>: call(this: Self, v: FeedbackSlot) -> usize = Self::call);
rt::forward!(hash<LanguageMode> as Call<LanguageMode, ()>: call(this: Self, v: LanguageMode) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<MachineRepresentation> as Call<MachineRepresentation, ()>: call(this: Self, v: MachineRepresentation) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<MachineType> as Call<MachineType, ()>: call(this: Self, v: MachineType) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<TransitionAndStoreElementParameters> as Call<TransitionAndStoreElementParameters, ()>: call(this: Self, v: TransitionAndStoreElementParameters) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<TransitionAndStoreNonNumberElementParameters> as Call<TransitionAndStoreNonNumberElementParameters, ()>: call(this: Self, v: TransitionAndStoreNonNumberElementParameters) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<TransitionAndStoreNumberElementParameters> as Call<TransitionAndStoreNumberElementParameters, ()>: call(this: Self, v: TransitionAndStoreNumberElementParameters) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<AllocateParameters> as Call<AllocateParameters, ()>: call(this: Self, v: AllocateParameters) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<AtomicLoadParameters> as Call<AtomicLoadParameters, ()>: call(this: Self, v: AtomicLoadParameters) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<AtomicOpParameters> as Call<AtomicOpParameters, ()>: call(this: Self, v: AtomicOpParameters) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<AtomicStoreParameters> as Call<AtomicStoreParameters, ()>: call(this: Self, v: AtomicStoreParameters) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<BaseTaggedness> as Call<BaseTaggedness, ()>: call(this: Self, v: BaseTaggedness) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<BigIntOperationHint> as Call<BigIntOperationHint, ()>: call(this: Self, v: BigIntOperationHint) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<CallForwardVarargsParameters> as Call<CallForwardVarargsParameters, ()>: call(this: Self, v: CallForwardVarargsParameters) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<CheckFloat64HoleMode> as Call<CheckFloat64HoleMode, ()>: call(this: Self, v: CheckFloat64HoleMode) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<CheckForMinusZeroMode> as Call<CheckForMinusZeroMode, ()>: call(this: Self, v: CheckForMinusZeroMode) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<CheckTaggedInputMode> as Call<CheckTaggedInputMode, ()>: call(this: Self, v: CheckTaggedInputMode) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<ConstructForwardVarargsParameters> as Call<ConstructForwardVarargsParameters, ()>: call(this: Self, v: ConstructForwardVarargsParameters) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<GrowFastElementsMode> as Call<GrowFastElementsMode, ()>: call(this: Self, v: GrowFastElementsMode) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<LoadLaneParameters> as Call<LoadLaneParameters, ()>: call(this: Self, v: LoadLaneParameters) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<LoadTransformParameters> as Call<LoadTransformParameters, ()>: call(this: Self, v: LoadTransformParameters) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<LoadTransformation> as Call<LoadTransformation, ()>: call(this: Self, v: LoadTransformation) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<MemoryAccessKind> as Call<MemoryAccessKind, ()>: call(this: Self, v: MemoryAccessKind) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<NumberOperationHint> as Call<NumberOperationHint, ()>: call(this: Self, v: NumberOperationHint) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<RegionObservability> as Call<RegionObservability, ()>: call(this: Self, v: RegionObservability) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<ScopeInfoRef> as Call<ScopeInfoRef, ()>: call(this: Self, v: ScopeInfoRef) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<ShiftKind> as Call<ShiftKind, ()>: call(this: Self, v: ShiftKind) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<StackCheckKind> as Call<StackCheckKind, ()>: call(this: Self, v: StackCheckKind) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<StackSlotRepresentation> as Call<StackSlotRepresentation, ()>: call(this: Self, v: StackSlotRepresentation) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<StoreLaneParameters> as Call<StoreLaneParameters, ()>: call(this: Self, v: StoreLaneParameters) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<StoreRepresentation> as Call<StoreRepresentation, ()>: call(this: Self, v: StoreRepresentation) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<ToObjectMode> as Call<ToObjectMode, ()>: call(this: Self, v: ToObjectMode) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<i32> as Call<TrapId, ()>: call(this: Self, v: TrapId) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<TruncateKind> as Call<TruncateKind, ()>: call(this: Self, v: TruncateKind) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<Truncation> as Call<Truncation, ()>: call(this: Self, v: Truncation) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<Type> as Call<Type, ()>: call(this: Self, v: Type) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<Variable> as Call<Variable, ()>: call(this: Self, v: Variable) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<WriteBarrierKind> as Call<WriteBarrierKind, ()>: call(this: Self, v: WriteBarrierKind) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<LoadOpKind> as Call<LoadOpKind, ()>: call(this: Self, v: LoadOpKind) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<MemoryRepresentation> as Call<MemoryRepresentation, ()>: call(this: Self, v: MemoryRepresentation) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<OpEffects> as Call<OpEffects, ()>: call(this: Self, v: OpEffects) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<OpIndex> as Call<OpIndex, ()>: call(this: Self, v: OpIndex) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(hash<pair<i32, i8>> as Call<*const pair<i32, i8>, ()>: call(this: Self, v: *const pair<i32, i8>) -> usize = Self::call_i32_pair);
#[cfg(feature = "v8")]
rt::forward!(hash<pair<i32, i32>> as Call<*const pair<i32, i32>, ()>: call(this: Self, v: *const pair<i32, i32>) -> usize = Self::call_i32_pair);
#[cfg(feature = "v8")]
rt::forward!(hash<pair<isize, i8>> as Call<*const pair<isize, i8>, ()>: call(this: Self, v: *const pair<isize, i8>) -> usize = Self::call_isize);
#[cfg(feature = "torque_base")]
rt::forward!(hash<pair<usize, *mut Symbol>> as Call<*const pair<usize, *mut Symbol>, ()>: call(this: Self, v: *const pair<usize, *mut Symbol>) -> usize = Self::call_usize);
#[cfg(feature = "v8")]
rt::forward!(hash<pair<*mut Node, usize>> as Call<*const pair<*mut Node, usize>, ()>: call(this: Self, v: *const pair<*mut Node, usize>) -> usize = Self::call_4::<*mut Node, usize>);
#[cfg(feature = "v8")]
rt::forward!(hash<TupleValueNode> as Call<*const TupleValueNode, ()>: call(this: Self, v: *const TupleValueNode) -> usize = Self::call_4::<*mut ValueNode, i32>);

#[cfg(feature = "v8")]
impl<T: Copy> Call<*const StrongAlias<T, bool>, ()> for hash<StrongAlias<T, bool>> {
    #[inline(always)]
    unsafe fn call(this: Self, v: *const StrongAlias<T, bool>) -> usize {
        hash::<StrongAlias<T, bool>>::call_4::<T, bool>(this, v)
    }
}

impl<T: Copy, const N: usize, U: Copy, V: Copy> Call<span_2<T, N, U>, V> for hash<span_2<T, N, U>>
where
    span_2<T, N, U>: HashValueWithF64<T, N, V>,
{
    #[inline(always)]
    unsafe fn call(this: Self, v: span_2<T, N, U>) -> usize { hash::<span_2<T, N, U>>::call_span::<T, N, V>(this, v) }
}

impl<T: Copy, U: Copy, V: Copy> Call<span<T, U>, V> for hash<span<T, U>>
where
    span<T, U>: HashValueWithF64<T, { usize::MAX }, V>,
{
    #[inline(always)]
    unsafe fn call(this: Self, v: span<T, U>) -> usize {
        hash::<span<T, U>>::call_span::<T, { usize::MAX }, V>(this, v)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(hash<TypeVector> as Call<*const TypeVector, ()>: call(this: Self, v: *const TypeVector) -> usize = Self::call_2);
#[cfg(feature = "unittests")]
rt::forward!(hash<Foo> as Call<*const Foo, ()>: call(this: Self, v: *const Foo) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<AssertNotNullParameters> as Call<*const AssertNotNullParameters, ()>: call(this: Self, v: *const AssertNotNullParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<AssertParameters> as Call<*const AssertParameters, ()>: call(this: Self, v: *const AssertParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<BigIntOperationParameters> as Call<*const BigIntOperationParameters, ()>: call(this: Self, v: *const BigIntOperationParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<BranchParameters> as Call<*const BranchParameters, ()>: call(this: Self, v: *const BranchParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CallFrequency> as Call<*const CallFrequency, ()>: call(this: Self, v: *const CallFrequency) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CallParameters> as Call<*const CallParameters, ()>: call(this: Self, v: *const CallParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CallRuntimeParameters> as Call<*const CallRuntimeParameters, ()>: call(this: Self, v: *const CallRuntimeParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CheckBoundsParameters> as Call<*const CheckBoundsParameters, ()>: call(this: Self, v: *const CheckBoundsParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CheckFloat64HoleParameters> as Call<*const CheckFloat64HoleParameters, ()>: call(this: Self, v: *const CheckFloat64HoleParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CheckHomomorphicParameters> as Call<*const CheckHomomorphicParameters, ()>: call(this: Self, v: *const CheckHomomorphicParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CheckIfParameters> as Call<*const CheckIfParameters, ()>: call(this: Self, v: *const CheckIfParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CheckMapsParameters> as Call<*const CheckMapsParameters, ()>: call(this: Self, v: *const CheckMapsParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CheckMinusZeroParameters> as Call<*const CheckMinusZeroParameters, ()>: call(this: Self, v: *const CheckMinusZeroParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CheckParameters> as Call<*const CheckParameters, ()>: call(this: Self, v: *const CheckParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CheckTaggedInputParameters> as Call<*const CheckTaggedInputParameters, ()>: call(this: Self, v: *const CheckTaggedInputParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CloneObjectParameters> as Call<*const CloneObjectParameters, ()>: call(this: Self, v: *const CloneObjectParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<ConstFieldInfo> as Call<*const ConstFieldInfo, ()>: call(this: Self, v: *const ConstFieldInfo) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<ConstructParameters> as Call<*const ConstructParameters, ()>: call(this: Self, v: *const ConstructParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<ContextAccess> as Call<*const ContextAccess, ()>: call(this: Self, v: *const ContextAccess) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CreateArrayIteratorParameters> as Call<*const CreateArrayIteratorParameters, ()>: call(this: Self, v: *const CreateArrayIteratorParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CreateArrayParameters> as Call<*const CreateArrayParameters, ()>: call(this: Self, v: *const CreateArrayParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CreateBoundFunctionParameters> as Call<*const CreateBoundFunctionParameters, ()>: call(this: Self, v: *const CreateBoundFunctionParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CreateCollectionIteratorParameters> as Call<*const CreateCollectionIteratorParameters, ()>: call(this: Self, v: *const CreateCollectionIteratorParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CreateFunctionContextParameters> as Call<*const CreateFunctionContextParameters, ()>: call(this: Self, v: *const CreateFunctionContextParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CreateGeneratorObjectParameters> as Call<*const CreateGeneratorObjectParameters, ()>: call(this: Self, v: *const CreateGeneratorObjectParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<CreateLiteralParameters> as Call<*const CreateLiteralParameters, ()>: call(this: Self, v: *const CreateLiteralParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<DefineNamedOwnPropertyParameters> as Call<*const DefineNamedOwnPropertyParameters, ()>: call(this: Self, v: *const DefineNamedOwnPropertyParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<ElementAccess> as Call<*const ElementAccess, ()>: call(this: Self, v: *const ElementAccess) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<EmbeddedHintParameter> as Call<*const EmbeddedHintParameter, ()>: call(this: Self, v: *const EmbeddedHintParameter) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<ExitMachineGraphParameters> as Call<*const ExitMachineGraphParameters, ()>: call(this: Self, v: *const ExitMachineGraphParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<FastApiCallParameters> as Call<*const FastApiCallParameters, ()>: call(this: Self, v: *const FastApiCallParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<FeedbackParameter> as Call<*const FeedbackParameter, ()>: call(this: Self, v: *const FeedbackParameter) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<FeedbackSource> as Call<*const FeedbackSource, ()>: call(this: Self, v: *const FeedbackSource) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<FieldAccess> as Call<*const FieldAccess, ()>: call(this: Self, v: *const FieldAccess) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<ForInMode> as Call<*const ForInMode, ()>: call(this: Self, v: *const ForInMode) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<ForInParameters> as Call<*const ForInParameters, ()>: call(this: Self, v: *const ForInParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<ForOfNextParameters> as Call<*const ForOfNextParameters, ()>: call(this: Self, v: *const ForOfNextParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<FrameStateInfo> as Call<*const FrameStateInfo, ()>: call(this: Self, v: *const FrameStateInfo) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<GetIteratorParameters> as Call<*const GetIteratorParameters, ()>: call(this: Self, v: *const GetIteratorParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<GetTemplateObjectParameters> as Call<*const GetTemplateObjectParameters, ()>: call(this: Self, v: *const GetTemplateObjectParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<GrowFastElementsParameters> as Call<*const GrowFastElementsParameters, ()>: call(this: Self, v: *const GrowFastElementsParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<IfValueParameters> as Call<*const IfValueParameters, ()>: call(this: Self, v: *const IfValueParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<JSWasmCallParameters> as Call<*const JSWasmCallParameters, ()>: call(this: Self, v: *const JSWasmCallParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<LoadDictionaryFieldParameters> as Call<*const LoadDictionaryFieldParameters, ()>: call(this: Self, v: *const LoadDictionaryFieldParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<LoadGlobalParameters> as Call<*const LoadGlobalParameters, ()>: call(this: Self, v: *const LoadGlobalParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<LoadTrustedPointerParameters> as Call<*const LoadTrustedPointerParameters, ()>: call(this: Self, v: *const LoadTrustedPointerParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<NamedAccess> as Call<*const NamedAccess, ()>: call(this: Self, v: *const NamedAccess) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<NewArgumentsElementsParameters> as Call<*const NewArgumentsElementsParameters, ()>: call(this: Self, v: *const NewArgumentsElementsParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<NumberOperationParameters> as Call<*const NumberOperationParameters, ()>: call(this: Self, v: *const NumberOperationParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<ObjectAccess> as Call<*const ObjectAccess, ()>: call(this: Self, v: *const ObjectAccess) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<ObjectStateInfo> as Call<*const ObjectStateInfo, ()>: call(this: Self, v: *const ObjectStateInfo) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<OutputFrameStateCombine> as Call<*const OutputFrameStateCombine, ()>: call(this: Self, v: *const OutputFrameStateCombine) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<ParameterInfo> as Call<*const ParameterInfo, ()>: call(this: Self, v: *const ParameterInfo) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<PropertyAccess> as Call<*const PropertyAccess, ()>: call(this: Self, v: *const PropertyAccess) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<RelocatablePtrConstantInfo> as Call<*const RelocatablePtrConstantInfo, ()>: call(this: Self, v: *const RelocatablePtrConstantInfo) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<SLVerifierHintParameters> as Call<*const SLVerifierHintParameters, ()>: call(this: Self, v: *const SLVerifierHintParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<SelectParameters> as Call<*const SelectParameters, ()>: call(this: Self, v: *const SelectParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<SetPrototypePropertiesParameters> as Call<*const SetPrototypePropertiesParameters, ()>: call(this: Self, v: *const SetPrototypePropertiesParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<SparseInputMask> as Call<*const SparseInputMask, ()>: call(this: Self, v: *const SparseInputMask) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<SpeculativeBigIntAsNParameters> as Call<*const SpeculativeBigIntAsNParameters, ()>: call(this: Self, v: *const SpeculativeBigIntAsNParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<StoreGlobalParameters> as Call<*const StoreGlobalParameters, ()>: call(this: Self, v: *const StoreGlobalParameters) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<TypedObjectStateInfo> as Call<*const TypedObjectStateInfo, ()>: call(this: Self, v: *const TypedObjectStateInfo) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<TypedStateValueInfo> as Call<*const TypedStateValueInfo, ()>: call(this: Self, v: *const TypedStateValueInfo) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<UseInfo> as Call<*const UseInfo, ()>: call(this: Self, v: *const UseInfo) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<WasmElementInfo> as Call<*const WasmElementInfo, ()>: call(this: Self, v: *const WasmElementInfo) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<WasmFieldInfo> as Call<*const WasmFieldInfo, ()>: call(this: Self, v: *const WasmFieldInfo) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<WasmTypeCheckConfig> as Call<*const WasmTypeCheckConfig, ()>: call(this: Self, v: *const WasmTypeCheckConfig) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(hash<WasmMemoryAddress> as Call<*const WasmMemoryAddress, ()>: call(this: Self, v: *const WasmMemoryAddress) -> usize = Self::call_2);
#[cfg(feature = "torque_base")]
rt::forward!(hash<BuiltinPointerType> as Call<*const BuiltinPointerType, ()>: call(this: Self, v: *const BuiltinPointerType) -> usize = Self::call_2);
#[cfg(feature = "torque_base")]
rt::forward!(hash<Item> as Call<*const Item, ()>: call(this: Self, v: *const Item) -> usize = Self::call_2);
#[cfg(feature = "torque_base")]
rt::forward!(hash<UnionType> as Call<*const UnionType, ()>: call(this: Self, v: *const UnionType) -> usize = Self::call_2);

impl<T: Copy, U: Copy> Call<Flags<T, U, U>, ()> for hash<Flags<T, U, U>>
where
    Flags<T, U, U>: HashValueWithFlags,
{
    #[inline(always)]
    unsafe fn call(this: Self, v: Flags<T, U, U>) -> usize { hash::<Flags<T, U, U>>::call_9(this, v) }
}

#[cfg(feature = "v8")]
rt::forward!(hash<ScopeInfoFlags> as Call<ScopeInfoFlags, ()>: call(this: Self, v: ScopeInfoFlags) -> usize = Self::call_scope_info_flags);
#[cfg(feature = "v8")]
rt::forward!(hash<DeoptimizeParameters> as Call<*const DeoptimizeParameters, ()>: call(this: Self, v: *const DeoptimizeParameters) -> usize = Self::call_5);
#[cfg(feature = "v8")]
rt::forward!(hash<ElementsTransition> as Call<*const ElementsTransition, ()>: call(this: Self, v: *const ElementsTransition) -> usize = Self::call_5);
#[cfg(feature = "v8")]
rt::forward!(hash<ElementsTransitionWithMultipleSources> as Call<*const ElementsTransitionWithMultipleSources, ()>: call(this: Self, v: *const ElementsTransitionWithMultipleSources) -> usize = Self::call_5);
#[cfg(feature = "v8")]
rt::forward!(hash<FloatRepresentation> as Call<FloatRepresentation, ()>: call(this: Self, v: FloatRepresentation) -> usize = Self::call_float_representation);
#[cfg(feature = "v8")]
rt::forward!(hash<RegisterRepresentation> as Call<RegisterRepresentation, ()>: call(this: Self, v: RegisterRepresentation) -> usize = Self::call_register_representation);
#[cfg(feature = "v8")]
rt::forward!(hash<V<Word32>> as Call<V<Word32>, ()>: call(this: Self, v: V<Word32>) -> usize = Self::call_word32);
#[cfg(feature = "v8")]
rt::forward!(hash<WordRepresentation> as Call<WordRepresentation, ()>: call(this: Self, v: WordRepresentation) -> usize = Self::call_word_representation);

pub trait CombineUsize<T0, T, U, T3, T1, T2>: Sized {
    unsafe fn combine(ts: T0, ts_2: T, ts_3: U, ts_4: *const T3) -> usize;
}

pub trait Combine<T0, T1, T2>: Sized {
    unsafe fn combine(ts: T0, ts_2: *const T1, ts_3: *const T2) -> usize;
}

pub trait CombineI32<T0, T1, T2, T3>: Sized {
    unsafe fn combine(ts: T0, ts_2: *const T1, ts_3: *const T2, ts_4: *const T3, ts_5: *const T2) -> usize;
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine_usize<Ts0: Copy>(vs: Ts0, vs_2: *mut usize, vs_3: *const usize) -> usize
where
    hash<Ts0>: Call<Ts0, ()>,
{
    Hasher::combine_usize_2::<Ts0>(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_with_2_args_5<Ts0: Copy, Ts1: Copy, T: Copy, U: Copy>(vs: Ts0, vs_2: T) -> usize
where
    Ts0: HashValueWithCStr<U>,
    hash<Ts1>: Call<T, ()>,
{
    Hasher::combine_with_2_args_5::<Ts0, Ts1, T, U>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_with_2_args_3<Ts0: Copy, Ts1: Copy, T: Copy>(vs: Ts0, vs_2: *const Ts1) -> usize
where
    Ts0: HashValueWithCStr<T>,
    hash<Ts1>: Call<Ts1, ()>,
{
    Hasher::combine_with_2_args_2::<Ts0, Ts1, T>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_with_4_args<Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy, T: Copy, U: Copy>(
    vs: Ts0,
    vs_2: T,
    vs_3: U,
    vs_4: *const Ts3,
) -> usize
where
    Hasher: CombineUsize<Ts0, T, U, Ts3, Ts1, Ts2>,
{
    <Hasher as CombineUsize<Ts0, T, U, Ts3, Ts1, Ts2>>::combine(vs, vs_2, vs_3, vs_4)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_i32<Ts1: Copy>(vs: i32, vs_2: *const Ts1) -> usize
where
    hash<Ts1>: Call<Ts1, ()>,
{
    Hasher::combine_2::<Ts1>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_with_3_args_2<Ts0: Copy, Ts1: Copy, Ts2: Copy, T: Copy>(
    vs: Ts0,
    vs_2: *const Ts1,
    vs_3: *const Ts2,
) -> usize
where
    hash<Ts0>: Call<Ts0, ()>,
    hash<Ts1>: Call<Ts1, ()>,
    Ts2: HashValueWithCStr<T>,
{
    Hasher::combine_with_3_args::<Ts0, Ts1, Ts2, T>(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_with_2_args_4<Ts0: Copy, Ts1: Copy, T: Copy>(vs: Ts0, vs_2: *const Ts1) -> usize
where
    hash<Ts0>: Call<Ts0, ()>,
    Ts1: HashValueWithCStr<T>,
{
    Hasher::combine_with_2_args_4::<Ts0, Ts1, T>(vs, vs_2)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine<Ts0: Copy>(vs: Ts0, vs_2: *const i32) -> usize
where
    hash<Ts0>: Call<Ts0, ()>,
{
    Hasher::combine_i32_2::<Ts0>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_with_2_args_2<Ts0: Copy, Ts1: Copy>(vs: Ts0, vs_2: *const Ts1) -> usize
where
    hash<Ts0>: Call<Ts0, ()>,
    hash<Ts1>: Call<Ts1, ()>,
{
    Hasher::combine_with_2_args::<Ts0, Ts1>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_with_arg<Ts0: Copy>(vs: Ts0) -> usize
where
    hash<Ts0>: Call<Ts0, ()>,
{
    Hasher::combine_with_arg::<Ts0, ()>(vs)
}

#[inline(always)]
pub unsafe fn hash_combine_with_3_args<Ts0: Copy, Ts1: Copy, Ts2: Copy>(
    vs: Ts0,
    vs_2: *const Ts1,
    vs_3: *const Ts2,
) -> usize
where
    Hasher: Combine<Ts0, Ts1, Ts2>,
{
    <Hasher as Combine<Ts0, Ts1, Ts2>>::combine(vs, vs_2, vs_3)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_2<Ts0: Copy, Ts2: Copy>(vs: Ts0, vs_2: *const i32, vs_3: *const Ts2) -> usize
where
    hash<Ts0>: Call<Ts0, ()>,
    hash<Ts2>: Call<Ts2, ()>,
{
    Hasher::combine_i32::<Ts0, Ts2>(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_with_5_args<Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy>(
    vs: Ts0,
    vs_2: *const Ts1,
    vs_3: *const Ts2,
    vs_4: *const Ts3,
    vs_5: *const Ts2,
) -> usize
where
    Hasher: CombineI32<Ts0, Ts1, Ts2, Ts3>,
{
    <Hasher as CombineI32<Ts0, Ts1, Ts2, Ts3>>::combine(vs, vs_2, vs_3, vs_4, vs_5)
}

#[inline(always)]
pub unsafe fn hash_combine_with_2_args<Ts0: Copy, Ts1: Copy, T: Copy>(vs: Ts0, vs_2: T) -> usize
where
    hash<Ts0>: Call<Ts0, ()>,
    hash<Ts1>: Call<T, ()>,
{
    Hasher::combine_with_2_args_3::<Ts0, Ts1, T>(vs, vs_2)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_3<Ts0: Copy>(vs: Ts0, vs_2: i32) -> usize
where
    hash<Ts0>: Call<Ts0, ()>,
{
    Hasher::combine_i32_3::<Ts0>(vs, vs_2)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_u8<Ts1: Copy>(vs: MemoryAccessKind, vs_2: *const Ts1, vs_3: *const u8) -> usize
where
    hash<Ts1>: Call<Ts1, ()>,
{
    Hasher::combine_memory_access_kind::<Ts1>(vs, vs_2, vs_3)
}

/// TODO(clemensb): Switch users to {Hasher{}.AddRange(first, last).hash()}.
#[inline(always)]
pub unsafe fn hash_range<T: Copy>(first: *mut T, last: *mut T) -> usize
where
    hash<T>: Call<T, ()>,
{
    (*Hasher::add_range_with_last::<T>(&mut Hasher::new(), first, last)).hash()
}

#[cfg(feature = "unittests")]
rt::forward!(*mut f64 as HashRange: hash_range(first: Self, last: Self) -> usize = hash_range::<f64>);
#[cfg(feature = "unittests")]
rt::forward!(*mut f32 as HashRange: hash_range(first: Self, last: Self) -> usize = hash_range::<f32>);
#[cfg(feature = "unittests")]
rt::forward!(*mut isize as HashRange: hash_range(first: Self, last: Self) -> usize = hash_range::<isize>);
#[cfg(feature = "unittests")]
rt::forward!(*mut i64 as HashRange: hash_range(first: Self, last: Self) -> usize = hash_range::<i64>);
#[cfg(feature = "unittests")]
rt::forward!(*mut i16 as HashRange: hash_range(first: Self, last: Self) -> usize = hash_range::<i16>);
#[cfg(feature = "unittests")]
rt::forward!(*mut i8 as HashRange: hash_range(first: Self, last: Self) -> usize = hash_range::<i8>);
#[cfg(feature = "unittests")]
rt::forward!(*mut u32 as HashRange: hash_range(first: Self, last: Self) -> usize = hash_range::<u32>);
#[cfg(feature = "unittests")]
rt::forward!(*mut usize as HashRange: hash_range(first: Self, last: Self) -> usize = hash_range::<usize>);
#[cfg(feature = "unittests")]
rt::forward!(*mut u64 as HashRange: hash_range(first: Self, last: Self) -> usize = hash_range::<u64>);
#[cfg(feature = "unittests")]
rt::forward!(*mut u16 as HashRange: hash_range(first: Self, last: Self) -> usize = hash_range::<u16>);
#[cfg(feature = "unittests")]
rt::forward!(*mut i32 as HashRange: hash_range(first: Self, last: Self) -> usize = hash_range_i32);
#[cfg(feature = "unittests")]
rt::forward!(*mut u8 as HashRange: hash_range(first: Self, last: Self) -> usize = hash_range_u8);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqualToI8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitHashI8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqualToU8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitHashU8 {
    pub _empty: u8,
}

/// NOLINT(runtime/int)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqualToI16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitHashI16 {
    pub _empty: u8,
}

/// NOLINT(runtime/int)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqualToU16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitHashU16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqualToI32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitHashI32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqualToU32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitHashU32 {
    pub _empty: u8,
}

/// NOLINT(runtime/int)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqualToIsize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitHashIsize {
    pub _empty: u8,
}

/// NOLINT(runtime/int)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqualToUsize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitHashUsize {
    pub _empty: u8,
}

/// NOLINT(runtime/int)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqualToI64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitHashI64 {
    pub _empty: u8,
}

/// NOLINT(runtime/int)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqualToU64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitHashU64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqualToF32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitHashF32 {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
rt::forward!(BitEqualToF32 as CallWithLhs<f32>: call(this: Self, lhs: f32, rhs: f32) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(BitHashF32 as hashing_unittest::Call<f32>: call(this: Self, v: f32) -> usize = Self::call);

impl BitEqualToF32 {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call(self, lhs: f32, rhs: f32) -> bool {
        bit_cast::<u32, _>(&raw const lhs) == bit_cast::<u32, _>(&raw const rhs)
    }
}

impl BitHashF32 {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call(self, v: f32) -> usize {
        let h = rt::room!(hash<u32>);
        h.call(bit_cast::<u32, _>(&raw const v))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqualToF64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitHashF64 {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
rt::forward!(BitEqualToF64 as CallWithLhs<f64>: call(this: Self, lhs: f64, rhs: f64) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(BitHashF64 as hashing_unittest::Call<f64>: call(this: Self, v: f64) -> usize = Self::call);

impl BitEqualToF64 {
    #[inline(always)]
    pub unsafe fn call(self, lhs: f64, rhs: f64) -> bool {
        bit_cast::<usize, _>(&raw const lhs) == bit_cast::<usize, _>(&raw const rhs)
    }
}

impl BitHashF64 {
    #[inline(always)]
    pub unsafe fn call(self, v: f64) -> usize {
        let h = rt::room!(hash<usize>);
        h.call(bit_cast::<usize, _>(&raw const v))
    }
}
