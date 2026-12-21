// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use std::marker::PhantomData;
use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::span::{span, span_2};
use crate::lib::tuple::tuple_3;
use crate::lib::utility::pair;
use crate::src::base::flags::Flags;
use crate::src::base::macros::bit_cast;
use crate::src::common::globals::{
    BranchHint, CreateArgumentsType, LanguageMode, MaybeAssignedFlag, SilenceNanMode, TypedArrayAccessMode,
};
use crate::third_party::rapidhash_v8::rapidhash::rapid_mix;
#[cfg(feature = "torque_base")]
use crate::src::torque::types;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Rule, Symbol};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::hashing_unittest::Foo;
#[cfg(feature = "v8")]
use crate::include::v8_fast_api_calls::CFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::ast::scopes::Scope;
#[cfg(feature = "v8")]
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
#[cfg(feature = "v8")]
use crate::src::codegen::bailout_reason::AbortReason;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(feature = "v8")]
use crate::src::common::operation;
#[cfg(feature = "v8")]
use crate::src::compiler::common_operator::{
    BranchSemantics, DeoptimizeParameters, RelocatablePtrConstantInfoType, SparseInputMask, TrapId,
};
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::CompilationDependencyKind;
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::frame_states::OutputFrameStateCombine;
#[cfg(feature = "v8")]
use crate::src::compiler::globals::{BaseTaggedness, CheckForMinusZeroMode, MemoryAccessKind};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{
    AccessMode, HeapObjectRef, InternalizedStringRef, JSTypedArrayRef, MapRef, NameRef, ObjectRef, OptionalMapRef,
    SharedFunctionInfoRef, WeakHomomorphicFixedArrayRef,
};
#[cfg(feature = "v8")]
use crate::src::compiler::js_operator::{CallFrequency, ForInMode};
#[cfg(feature = "v8")]
use crate::src::compiler::linkage::CallDescriptor;
#[cfg(feature = "v8")]
use crate::src::compiler::machine_operator::{LoadTransformation, StoreRepresentation};
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::opcodes::IrOpcodeValue;
#[cfg(feature = "v8")]
use crate::src::compiler::operator::Operator;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::{
    BigIntOperationHint, CheckFloat64HoleMode, CheckTaggedInputMode, ConstFieldInfo, GrowFastElementsMode,
    NumberOperationHint,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turbofan_types::Type;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{
    FastApiCallParameters, LoadOp, Operation, Simd128ReplaceLaneOp, TSCallDescriptor,
};
#[cfg(feature = "v8")]
use crate::src::compiler::use_info::{IdentifyZeros, Truncation, TruncationKind, TypeCheckKind};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, SubtypeCheckExactness};
#[cfg(feature = "v8")]
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
#[cfg(feature = "v8")]
use crate::src::copies::base::hashing;
#[cfg(feature = "v8")]
use crate::src::copies::base::hashing::{
    hash_value_i32_i32, hash_value_i32_i8, hash_value_value_abort_reason, hash_value_value_access_mode,
    hash_value_value_assert_condition, hash_value_value_branch_hint, hash_value_value_branch_semantics,
    hash_value_value_builtin_string_prototype_char_code_or_code_point_at_mode, hash_value_value_canonical_group,
    hash_value_value_canonical_singleton_group, hash_value_value_canonical_type_index,
    hash_value_value_canonical_value_type, hash_value_value_check_for_null, hash_value_value_check_type,
    hash_value_value_compilation_dependency_kind, hash_value_value_context_cell_state,
    hash_value_value_deoptimize_reason, hash_value_value_elements_kind, hash_value_value_float64,
    hash_value_value_float64_round_kind, hash_value_value_function_id, hash_value_value_identify_zeros,
    hash_value_value_ieee754_function, hash_value_value_ieee754_function_2, hash_value_value_ir_opcode_value,
    hash_value_value_is_array_length, hash_value_value_literal_flag, hash_value_value_load_type,
    hash_value_value_maybe_assigned_flag, hash_value_value_module_type_index, hash_value_value_node,
    hash_value_value_number_conversion_mode, hash_value_value_object_conversion, hash_value_value_operation,
    hash_value_value_optional_map_ref, hash_value_value_property_constness,
    hash_value_value_relocatable_ptr_constant_info_type, hash_value_value_representation_kind,
    hash_value_value_silence_nan_mode, hash_value_value_string_equal_input_mode,
    hash_value_value_subtype_check_exactness, hash_value_value_truncation_kind, hash_value_value_type_check_kind,
    hash_value_value_typed_array_access_mode, hash_value_value_value_type,
};
#[cfg(feature = "v8")]
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckType, Float64Ieee754BinaryIeee754Function,
    Float64Ieee754UnaryIeee754Function, Float64RoundKind, InlinedAllocation, IsArrayLength, LoadType, NodeBase,
    NumberConversionMode, StringEqualInputMode, ValueNode,
};
#[cfg(feature = "v8")]
use crate::src::objects::contexts::ContextCellState;
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::objects::ObjectConversion;
#[cfg(feature = "v8")]
use crate::src::objects::property_details::{PropertyConstness, RepresentationKind};
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfoFlags;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime::FunctionId;
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::Float64;
#[cfg(feature = "v8")]
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{CanonicalGroup, CanonicalSingletonGroup};
#[cfg(feature = "v8")]
use crate::src::wasm::struct_types::{ArrayType, StructType};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::WasmGlobal;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn add_hash(&self, other_hash: usize) -> Ptr<Self> {
        self.m().hash = hash_combine_usize_2(self.hash, other_hash);
        self.p()
    }

    /// Hash a value {t} and combine its hash into this hasher's hash.
    #[inline]
    pub unsafe fn add<T: Copy>(&self, t: T) -> Ptr<Self>
    where
        T: HashValueWithId,
    {
        self.add_hash(hash::<T> { _empty: 0, _of: PhantomData }.call(t))
    }

    #[inline]
    pub unsafe fn add_2<T_2: Copy, T: Copy, U: Copy>(&self, t: T) -> Ptr<Self>
    where
        T: HashValue<U>,
    {
        self.add_hash(hash::<T_2> { _empty: 0, _of: PhantomData }.call_2::<_, U>(t))
    }

    #[inline]
    pub unsafe fn add_span<T: Copy, U: Copy, const N: usize>(&self, t: T) -> Ptr<Self>
    where
        T: HashValueF64<U, N>,
    {
        self.add_hash(hash::<T> { _empty: 0, _of: PhantomData }.call_span::<U, N>(t))
    }

    #[inline]
    pub unsafe fn add_3<T: Copy>(&self, t: Ptr<T>) -> Ptr<Self>
    where
        Ptr<T>: HashValueWithValue,
    {
        self.add_hash(hash::<T> { _empty: 0, _of: PhantomData }.call_3(t))
    }

    #[inline]
    pub unsafe fn add_flags<T: Copy>(&self, t: Flags<T, u8, u8>) -> Ptr<Self> {
        self.add_hash(hash::<Flags<T, u8, u8>> { _empty: 0, _of: PhantomData }.call_5(t))
    }

    /// Hash a range of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range_with_last<T: Copy>(&self, mut first: Ptr<T>, last: Ptr<T>) -> Ptr<Self>
    where
        Self: Add<T, T>,
    {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            <Self as Add<T, T>>::add(self, *first);
            first = first.add(1);
        }
        self.p()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn add_range_with_last_2(&self, mut first: Ptr<u8>, last: Ptr<u8>) -> Ptr<Self> {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            self.add_u8(*first);
            first = first.add(1);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn add_range_with_last_wrap_iter<T: Copy>(
        &self,
        first: __wrap_iter<Ptr<T>>,
        last: __wrap_iter<Ptr<T>>,
    ) -> Ptr<Self>
    where
        T: HashValueWithId,
    {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter(first, last) {
            self.add(*first.deref());
            first.inc();
        }
        self.p()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_range_with_last_i32_wrap_iter(
        &self,
        first: __wrap_iter<Ptr<i32>>,
        last: __wrap_iter<Ptr<i32>>,
    ) -> Ptr<Self> {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter(first, last) {
            self.add_i32(*first.deref());
            first.inc();
        }
        self.p()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn add_range_with_last_wrap_iter_2(
        &self,
        first: __wrap_iter<Ptr<u8>>,
        last: __wrap_iter<Ptr<u8>>,
    ) -> Ptr<Self> {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter(first, last) {
            self.add_u8(*first.deref());
            first.inc();
        }
        self.p()
    }

    /// Hash a collection of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range<C: Copy, T: Copy>(&self, collection: C) -> Ptr<Self>
    where
        Self: AddRange<T>,
        C: Begin<T> + End<T>,
    {
        <Self as AddRange<T>>::add_range(self, <C as Begin<T>>::begin(collection), <C as End<T>>::end(collection))
    }

    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn combine_usize<T0: Copy, T1: Copy, T: Copy>(ts: T0, ts_2: Ptr<T>, ts_3: Ptr<usize>) -> usize
    where
        T0: HashValueWithId,
        Self: Add<Ptr<T>, T1>,
    {
        let hasher = Self::new();
        hasher.add(ts);
        <Self as Add<Ptr<T>, T1>>::add(&hasher, ts_2);
        hasher.add::<usize>(*ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_2_args_2<T0: Copy, T1: Copy, T: Copy, U: Copy>(ts: T, ts_2: U) -> usize
    where
        Self: Add<T, T0> + Add<U, T1>,
    {
        let hasher = Self::new();
        <Self as Add<T, T0>>::add(&hasher, ts);
        <Self as Add<U, T1>>::add(&hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_2_args<T0: Copy, T1: Copy, T: Copy>(ts: T, ts_2: Ptr<T1>) -> usize
    where
        Self: Add<T, T0> + Add<T1, T1>,
    {
        let hasher = Self::new();
        <Self as Add<T, T0>>::add(&hasher, ts);
        <Self as Add<T1, T1>>::add(&hasher, *ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32<T1: Copy>(ts: i32, ts_2: Ptr<T1>) -> usize
    where
        Self: Add<T1, T1>,
    {
        let hasher = Self::new();
        hasher.add_i32(ts);
        <Self as Add<T1, T1>>::add(&hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_3_args<T0: Copy, T1: Copy, T2: Copy>(ts: T0, ts_2: Ptr<T1>, ts_3: Ptr<T2>) -> usize
    where
        Self: Add<T0, T0> + Add<T1, T1> + Add<T2, T2>,
    {
        let hasher = Self::new();
        <Self as Add<T0, T0>>::add(&hasher, ts);
        <Self as Add<T1, T1>>::add(&hasher, *ts_2);
        <Self as Add<T2, T2>>::add(&hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_arg<T0: Copy, T: Copy>(ts: T) -> usize
    where
        Self: Add<T, T0>,
    {
        let hasher = Self::new();
        <Self as Add<T, T0>>::add(&hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine<T0: Copy>(ts: T0, ts_2: Ptr<i32>) -> usize
    where
        Self: Add<T0, T0>,
    {
        let hasher = Self::new();
        <Self as Add<T0, T0>>::add(&hasher, ts);
        hasher.add_i32(*ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_i32<T0: Copy>(ts: T0, ts_2: Ptr<i32>, ts_3: Ptr<i32>) -> usize
    where
        Self: Add<T0, T0>,
    {
        let hasher = Self::new();
        <Self as Add<T0, T0>>::add(&hasher, ts);
        hasher.add_i32(*ts_2);
        hasher.add_i32(*ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_ptr<T: Copy>(ts: usize, ts_2: Ptr<Ptr<T>>) -> usize
    where
        Ptr<T>: HashValue<T>,
    {
        let hasher: Self = Self::new();
        hasher.add(ts);
        hasher.add_2::<Ptr<T>, _, T>(*ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_2<T0: Copy, T2: Copy>(ts: T0, ts_2: Ptr<i32>, ts_3: Ptr<T2>) -> usize
    where
        T0: HashValueWithId,
        Self: Add<T2, T2>,
    {
        let hasher = Self::new();
        hasher.add(ts);
        hasher.add_i32(*ts_2);
        <Self as Add<T2, T2>>::add(&hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_usize_2<T1: Copy, T2: Copy>(
        ts: usize,
        ts_2: Ptr<T1>,
        ts_3: Ptr<T2>,
        ts_4: Ptr<usize>,
    ) -> usize
    where
        T1: HashValueWithId,
        Self: Add<T2, T2>,
    {
        let hasher = Self::new();
        hasher.add::<usize>(ts);
        hasher.add(*ts_2);
        <Self as Add<T2, T2>>::add(&hasher, *ts_3);
        hasher.add::<usize>(*ts_4);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_2<T0: Copy, T1: Copy, T2: Copy>(ts: T0, ts_2: Ptr<T1>, ts_3: Ptr<T2>, ts_4: Ptr<i32>) -> usize
    where
        Self: Add<T0, T0> + Add<T2, T2>,
        T1: HashValueWithId,
    {
        let hasher = Self::new();
        <Self as Add<T0, T0>>::add(&hasher, ts);
        hasher.add(*ts_2);
        <Self as Add<T2, T2>>::add(&hasher, *ts_3);
        hasher.add_i32(*ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_with_3_args_2<T0: Copy, T1: Copy, T2: Copy>(ts: T0, ts_2: T1, ts_3: T2) -> usize
    where
        Self: Add<T0, T0> + Add<T1, T1> + Add<T2, T2>,
    {
        let hasher = Self::new();
        <Self as Add<T0, T0>>::add(&hasher, ts);
        <Self as Add<T1, T1>>::add(&hasher, ts_2);
        <Self as Add<T2, T2>>::add(&hasher, ts_3);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_3<T0: Copy>(ts: T0, ts_2: i32) -> usize
    where
        T0: HashValueWithId,
    {
        let hasher = Self::new();
        hasher.add(ts);
        hasher.add_i32(ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_memory_access_kind<T1: Copy>(ts: MemoryAccessKind, ts_2: Ptr<T1>, ts_3: Ptr<u8>) -> usize
    where
        T1: HashValueWithId,
    {
        let hasher = Self::new();
        hasher.add::<MemoryAccessKind>(ts);
        hasher.add(*ts_2);
        hasher.add_u8(*ts_3);
        hasher.hash()
    }
}

rt::forward!(Hasher as Add<bool, bool>: add(&self, t: bool) -> Ptr<Hasher> = Self::add::<bool>);
rt::forward!(Hasher as Add<f64, f64>: add(&self, t: f64) -> Ptr<Hasher> = Self::add::<f64>);
#[cfg(feature = "unittests")]
rt::forward!(Hasher as Add<f32, f32>: add(&self, t: f32) -> Ptr<Hasher> = Self::add::<f32>);
#[cfg(feature = "unittests")]
rt::forward!(Hasher as Add<i64, i64>: add(&self, t: i64) -> Ptr<Hasher> = Self::add::<i64>);
rt::forward!(Hasher as Add<isize, isize>: add(&self, t: isize) -> Ptr<Hasher> = Self::add::<isize>);
#[cfg(feature = "unittests")]
rt::forward!(Hasher as Add<i16, i16>: add(&self, t: i16) -> Ptr<Hasher> = Self::add::<i16>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<i8, i8>: add(&self, t: i8) -> Ptr<Hasher> = Self::add::<i8>);
rt::forward!(Hasher as Add<u32, u32>: add(&self, t: u32) -> Ptr<Hasher> = Self::add::<u32>);
rt::forward!(Hasher as Add<u64, u64>: add(&self, t: u64) -> Ptr<Hasher> = Self::add::<u64>);
rt::forward!(Hasher as Add<usize, usize>: add(&self, t: usize) -> Ptr<Hasher> = Self::add::<usize>);
rt::forward!(Hasher as Add<u16, u16>: add(&self, t: u16) -> Ptr<Hasher> = Self::add::<u16>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<AtomicMemoryOrder, AtomicMemoryOrder>: add(&self, t: AtomicMemoryOrder) -> Ptr<Hasher> = Self::add::<AtomicMemoryOrder>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<BytecodeOffset, BytecodeOffset>: add(&self, t: BytecodeOffset) -> Ptr<Hasher> = Self::add::<BytecodeOffset>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CreateArgumentsType, CreateArgumentsType>: add(&self, t: CreateArgumentsType) -> Ptr<Hasher> = Self::add::<CreateArgumentsType>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<DeoptimizeReason, DeoptimizeReason>: add(&self, t: DeoptimizeReason) -> Ptr<Hasher> = Self::add::<DeoptimizeReason>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<FeedbackSlot, FeedbackSlot>: add(&self, t: FeedbackSlot) -> Ptr<Hasher> = Self::add::<FeedbackSlot>);
rt::forward!(Hasher as Add<LanguageMode, LanguageMode>: add(&self, t: LanguageMode) -> Ptr<Hasher> = Self::add::<LanguageMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<MachineRepresentation, MachineRepresentation>: add(&self, t: MachineRepresentation) -> Ptr<Hasher> = Self::add::<MachineRepresentation>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<MachineType, MachineType>: add(&self, t: MachineType) -> Ptr<Hasher> = Self::add::<MachineType>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<BaseTaggedness, BaseTaggedness>: add(&self, t: BaseTaggedness) -> Ptr<Hasher> = Self::add::<BaseTaggedness>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<BigIntOperationHint, BigIntOperationHint>: add(&self, t: BigIntOperationHint) -> Ptr<Hasher> = Self::add::<BigIntOperationHint>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CheckFloat64HoleMode, CheckFloat64HoleMode>: add(&self, t: CheckFloat64HoleMode) -> Ptr<Hasher> = Self::add::<CheckFloat64HoleMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CheckForMinusZeroMode, CheckForMinusZeroMode>: add(&self, t: CheckForMinusZeroMode) -> Ptr<Hasher> = Self::add::<CheckForMinusZeroMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CheckTaggedInputMode, CheckTaggedInputMode>: add(&self, t: CheckTaggedInputMode) -> Ptr<Hasher> = Self::add::<CheckTaggedInputMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<GrowFastElementsMode, GrowFastElementsMode>: add(&self, t: GrowFastElementsMode) -> Ptr<Hasher> = Self::add::<GrowFastElementsMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<LoadTransformation, LoadTransformation>: add(&self, t: LoadTransformation) -> Ptr<Hasher> = Self::add::<LoadTransformation>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<MemoryAccessKind, MemoryAccessKind>: add(&self, t: MemoryAccessKind) -> Ptr<Hasher> = Self::add::<MemoryAccessKind>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<NumberOperationHint, NumberOperationHint>: add(&self, t: NumberOperationHint) -> Ptr<Hasher> = Self::add::<NumberOperationHint>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<StoreRepresentation, StoreRepresentation>: add(&self, t: StoreRepresentation) -> Ptr<Hasher> = Self::add::<StoreRepresentation>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<TrapId, TrapId>: add(&self, t: TrapId) -> Ptr<Hasher> = Self::add::<TrapId>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<Truncation, Truncation>: add(&self, t: Truncation) -> Ptr<Hasher> = Self::add::<Truncation>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<Type, Type>: add(&self, t: Type) -> Ptr<Hasher> = Self::add::<Type>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<WriteBarrierKind, WriteBarrierKind>: add(&self, t: WriteBarrierKind) -> Ptr<Hasher> = Self::add::<WriteBarrierKind>);

impl<T: Copy> Add<Ptr<T>, Ptr<T>> for Hasher
where
    Ptr<T>: HashValue<T>,
{
    #[inline(always)]
    unsafe fn add(&self, t: Ptr<T>) -> Ptr<Hasher> { Hasher::add_2::<Ptr<T>, Ptr<T>, T>(self, t) }
}

#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<BranchHint, BranchHint>: add(&self, t: BranchHint) -> Ptr<Hasher> = Self::add_2::<BranchHint, BranchHint, BranchHint>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<ContextCellState, ContextCellState>: add(&self, t: ContextCellState) -> Ptr<Hasher> = Self::add_2::<ContextCellState, ContextCellState, ContextCellState>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<RepresentationKind, RepresentationKind>: add(&self, t: RepresentationKind) -> Ptr<Hasher> = Self::add_2::<RepresentationKind, RepresentationKind, RepresentationKind>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<FunctionId, FunctionId>: add(&self, t: FunctionId) -> Ptr<Hasher> = Self::add_2::<FunctionId, FunctionId, FunctionId>);
rt::forward!(Hasher as Add<CppHeapPointerTagRange, CppHeapPointerTagRange>: add(&self, t: CppHeapPointerTagRange) -> Ptr<Hasher> = Self::add_2::<CppHeapPointerTagRange, CppHeapPointerTagRange, CppHeapPointerTagRange>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<ZoneCompactSet<MapRef>, ZoneCompactSet<MapRef>>: add(&self, t: ZoneCompactSet<MapRef>) -> Ptr<Hasher> = Self::add_2::<ZoneCompactSet<MapRef>, ZoneCompactSet<MapRef>, MapRef>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CompilationDependencyKind, CompilationDependencyKind>: add(&self, t: CompilationDependencyKind) -> Ptr<Hasher> = Self::add_2::<CompilationDependencyKind, CompilationDependencyKind, CompilationDependencyKind>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<AccessMode, AccessMode>: add(&self, t: AccessMode) -> Ptr<Hasher> = Self::add_2::<AccessMode, AccessMode, AccessMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<BranchSemantics, BranchSemantics>: add(&self, t: BranchSemantics) -> Ptr<Hasher> = Self::add_2::<BranchSemantics, BranchSemantics, BranchSemantics>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CheckForNull, CheckForNull>: add(&self, t: CheckForNull) -> Ptr<Hasher> = Self::add_2::<CheckForNull, CheckForNull, CheckForNull>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<IdentifyZeros, IdentifyZeros>: add(&self, t: IdentifyZeros) -> Ptr<Hasher> = Self::add_2::<IdentifyZeros, IdentifyZeros, IdentifyZeros>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<IrOpcodeValue, IrOpcodeValue>: add(&self, t: IrOpcodeValue) -> Ptr<Hasher> = Self::add_2::<IrOpcodeValue, IrOpcodeValue, IrOpcodeValue>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<Ptr<MapRef>, MapRef>: add(&self, t: Ptr<MapRef>) -> Ptr<Hasher> = Self::add_2::<MapRef, Ptr<MapRef>, MapRef>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<Ptr<NameRef>, NameRef>: add(&self, t: Ptr<NameRef>) -> Ptr<Hasher> = Self::add_2::<NameRef, Ptr<NameRef>, NameRef>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<RelocatablePtrConstantInfoType, RelocatablePtrConstantInfoType>: add(&self, t: RelocatablePtrConstantInfoType) -> Ptr<Hasher> = Self::add_2::<RelocatablePtrConstantInfoType, RelocatablePtrConstantInfoType, RelocatablePtrConstantInfoType>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<SubtypeCheckExactness, SubtypeCheckExactness>: add(&self, t: SubtypeCheckExactness) -> Ptr<Hasher> = Self::add_2::<SubtypeCheckExactness, SubtypeCheckExactness, SubtypeCheckExactness>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<TruncationKind, TruncationKind>: add(&self, t: TruncationKind) -> Ptr<Hasher> = Self::add_2::<TruncationKind, TruncationKind, TruncationKind>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<TypeCheckKind, TypeCheckKind>: add(&self, t: TypeCheckKind) -> Ptr<Hasher> = Self::add_2::<TypeCheckKind, TypeCheckKind, TypeCheckKind>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<Ptr<WeakHomomorphicFixedArrayRef>, WeakHomomorphicFixedArrayRef>: add(&self, t: Ptr<WeakHomomorphicFixedArrayRef>) -> Ptr<Hasher> = Self::add_2::<WeakHomomorphicFixedArrayRef, Ptr<WeakHomomorphicFixedArrayRef>, WeakHomomorphicFixedArrayRef>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CanonicalTypeIndex, CanonicalTypeIndex>: add(&self, t: CanonicalTypeIndex) -> Ptr<Hasher> = Self::add_2::<CanonicalTypeIndex, CanonicalTypeIndex, CanonicalTypeIndex>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CanonicalValueType, CanonicalValueType>: add(&self, t: CanonicalValueType) -> Ptr<Hasher> = Self::add_2::<CanonicalValueType, CanonicalValueType, CanonicalValueType>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<ValueType, ValueType>: add(&self, t: ValueType) -> Ptr<Hasher> = Self::add_2::<ValueType, ValueType, ValueType>);

impl<T: Copy, const N: usize> Add<span_2<T, N>, span_2<T, N>> for Hasher
where
    Self: AddRange<__wrap_iter<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn add(&self, t: span_2<T, N>) -> Ptr<Hasher> { Hasher::add_span::<span_2<T, N>, T, N>(self, t) }
}

impl<T: Copy> Add<span<T>, span<T>> for Hasher
where
    Self: AddRange<__wrap_iter<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn add(&self, t: span<T>) -> Ptr<Hasher> { Hasher::add_span::<span<T>, T, { usize::MAX }>(self, t) }
}

#[cfg(feature = "unittests")]
rt::forward!(Hasher as Add<Ptr<Foo>, Foo>: add(&self, t: Ptr<Foo>) -> Ptr<Hasher> = Self::add_3::<Foo>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<Ptr<CallFrequency>, CallFrequency>: add(&self, t: Ptr<CallFrequency>) -> Ptr<Hasher> = Self::add_3::<CallFrequency>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<Ptr<ConstFieldInfo>, ConstFieldInfo>: add(&self, t: Ptr<ConstFieldInfo>) -> Ptr<Hasher> = Self::add_3::<ConstFieldInfo>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<Ptr<FeedbackSource>, FeedbackSource>: add(&self, t: Ptr<FeedbackSource>) -> Ptr<Hasher> = Self::add_3::<FeedbackSource>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<Ptr<ForInMode>, ForInMode>: add(&self, t: Ptr<ForInMode>) -> Ptr<Hasher> = Self::add_3::<ForInMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<Ptr<OutputFrameStateCombine>, OutputFrameStateCombine>: add(&self, t: Ptr<OutputFrameStateCombine>) -> Ptr<Hasher> = Self::add_3::<OutputFrameStateCombine>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<Ptr<SparseInputMask>, SparseInputMask>: add(&self, t: Ptr<SparseInputMask>) -> Ptr<Hasher> = Self::add_3::<SparseInputMask>);

impl<T: Copy> Add<Flags<T, u8, u8>, Flags<T, u8, u8>> for Hasher {
    #[inline(always)]
    unsafe fn add(&self, t: Flags<T, u8, u8>) -> Ptr<Hasher> { Hasher::add_flags::<T>(self, t) }
}

#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<ScopeInfoFlags, ScopeInfoFlags>: add(&self, t: ScopeInfoFlags) -> Ptr<Hasher> = Self::add_scope_info_flags);

pub trait Add<T, T_2>: Sized {
    unsafe fn add(&self, t: T) -> Ptr<Hasher>;
}

rt::forward!(Hasher as AddRange<Ptr<bool>>: add_range(&self, first: Ptr<bool>, last: Ptr<bool>) -> Ptr<Hasher> = Self::add_range_with_last::<bool>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as AddRange<Ptr<ValueType>>: add_range(&self, first: Ptr<ValueType>, last: Ptr<ValueType>) -> Ptr<Hasher> = Self::add_range_with_last::<ValueType>);
rt::forward!(Hasher as AddRange<Ptr<f64>>: add_range(&self, first: Ptr<f64>, last: Ptr<f64>) -> Ptr<Hasher> = Self::add_range_with_last::<f64>);
#[cfg(feature = "unittests")]
rt::forward!(Hasher as AddRange<Ptr<f32>>: add_range(&self, first: Ptr<f32>, last: Ptr<f32>) -> Ptr<Hasher> = Self::add_range_with_last::<f32>);
rt::forward!(Hasher as AddRange<Ptr<isize>>: add_range(&self, first: Ptr<isize>, last: Ptr<isize>) -> Ptr<Hasher> = Self::add_range_with_last::<isize>);
#[cfg(feature = "unittests")]
rt::forward!(Hasher as AddRange<Ptr<i64>>: add_range(&self, first: Ptr<i64>, last: Ptr<i64>) -> Ptr<Hasher> = Self::add_range_with_last::<i64>);
#[cfg(feature = "unittests")]
rt::forward!(Hasher as AddRange<Ptr<i16>>: add_range(&self, first: Ptr<i16>, last: Ptr<i16>) -> Ptr<Hasher> = Self::add_range_with_last::<i16>);
#[cfg(feature = "unittests")]
rt::forward!(Hasher as AddRange<Ptr<i8>>: add_range(&self, first: Ptr<i8>, last: Ptr<i8>) -> Ptr<Hasher> = Self::add_range_with_last::<i8>);
rt::forward!(Hasher as AddRange<Ptr<u32>>: add_range(&self, first: Ptr<u32>, last: Ptr<u32>) -> Ptr<Hasher> = Self::add_range_with_last::<u32>);
rt::forward!(Hasher as AddRange<Ptr<usize>>: add_range(&self, first: Ptr<usize>, last: Ptr<usize>) -> Ptr<Hasher> = Self::add_range_with_last::<usize>);
rt::forward!(Hasher as AddRange<Ptr<u64>>: add_range(&self, first: Ptr<u64>, last: Ptr<u64>) -> Ptr<Hasher> = Self::add_range_with_last::<u64>);
rt::forward!(Hasher as AddRange<Ptr<u16>>: add_range(&self, first: Ptr<u16>, last: Ptr<u16>) -> Ptr<Hasher> = Self::add_range_with_last::<u16>);

#[cfg(feature = "v8")]
impl AddRange<Ptr<u8>> for Hasher {
    #[inline(always)]
    unsafe fn add_range(&self, first: Ptr<u8>, last: Ptr<u8>) -> Ptr<Hasher> {
        Hasher::add_range_with_last_2(self, first, last)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Hasher as AddRange<Ptr<i32>>: add_range(&self, first: Ptr<i32>, last: Ptr<i32>) -> Ptr<Hasher> = Self::add_range_with_last_i32);

impl AddRange<__wrap_iter<Ptr<f64>>> for Hasher {
    #[inline(always)]
    unsafe fn add_range(&self, first: __wrap_iter<Ptr<f64>>, last: __wrap_iter<Ptr<f64>>) -> Ptr<Hasher> {
        Hasher::add_range_with_last_wrap_iter::<f64>(self, first, last)
    }
}

#[cfg(feature = "unittests")]
impl AddRange<__wrap_iter<Ptr<f32>>> for Hasher {
    #[inline(always)]
    unsafe fn add_range(&self, first: __wrap_iter<Ptr<f32>>, last: __wrap_iter<Ptr<f32>>) -> Ptr<Hasher> {
        Hasher::add_range_with_last_wrap_iter::<f32>(self, first, last)
    }
}

impl AddRange<__wrap_iter<Ptr<isize>>> for Hasher {
    #[inline(always)]
    unsafe fn add_range(&self, first: __wrap_iter<Ptr<isize>>, last: __wrap_iter<Ptr<isize>>) -> Ptr<Hasher> {
        Hasher::add_range_with_last_wrap_iter::<isize>(self, first, last)
    }
}

#[cfg(feature = "unittests")]
impl AddRange<__wrap_iter<Ptr<i64>>> for Hasher {
    #[inline(always)]
    unsafe fn add_range(&self, first: __wrap_iter<Ptr<i64>>, last: __wrap_iter<Ptr<i64>>) -> Ptr<Hasher> {
        Hasher::add_range_with_last_wrap_iter::<i64>(self, first, last)
    }
}

#[cfg(feature = "unittests")]
impl AddRange<__wrap_iter<Ptr<i16>>> for Hasher {
    #[inline(always)]
    unsafe fn add_range(&self, first: __wrap_iter<Ptr<i16>>, last: __wrap_iter<Ptr<i16>>) -> Ptr<Hasher> {
        Hasher::add_range_with_last_wrap_iter::<i16>(self, first, last)
    }
}

#[cfg(feature = "unittests")]
impl AddRange<__wrap_iter<Ptr<i8>>> for Hasher {
    #[inline(always)]
    unsafe fn add_range(&self, first: __wrap_iter<Ptr<i8>>, last: __wrap_iter<Ptr<i8>>) -> Ptr<Hasher> {
        Hasher::add_range_with_last_wrap_iter::<i8>(self, first, last)
    }
}

impl AddRange<__wrap_iter<Ptr<u32>>> for Hasher {
    #[inline(always)]
    unsafe fn add_range(&self, first: __wrap_iter<Ptr<u32>>, last: __wrap_iter<Ptr<u32>>) -> Ptr<Hasher> {
        Hasher::add_range_with_last_wrap_iter::<u32>(self, first, last)
    }
}

impl AddRange<__wrap_iter<Ptr<usize>>> for Hasher {
    #[inline(always)]
    unsafe fn add_range(&self, first: __wrap_iter<Ptr<usize>>, last: __wrap_iter<Ptr<usize>>) -> Ptr<Hasher> {
        Hasher::add_range_with_last_wrap_iter::<usize>(self, first, last)
    }
}

impl AddRange<__wrap_iter<Ptr<u64>>> for Hasher {
    #[inline(always)]
    unsafe fn add_range(&self, first: __wrap_iter<Ptr<u64>>, last: __wrap_iter<Ptr<u64>>) -> Ptr<Hasher> {
        Hasher::add_range_with_last_wrap_iter::<u64>(self, first, last)
    }
}

impl AddRange<__wrap_iter<Ptr<u16>>> for Hasher {
    #[inline(always)]
    unsafe fn add_range(&self, first: __wrap_iter<Ptr<u16>>, last: __wrap_iter<Ptr<u16>>) -> Ptr<Hasher> {
        Hasher::add_range_with_last_wrap_iter::<u16>(self, first, last)
    }
}

#[cfg(feature = "unittests")]
impl AddRange<__wrap_iter<Ptr<i32>>> for Hasher {
    #[inline(always)]
    unsafe fn add_range(&self, first: __wrap_iter<Ptr<i32>>, last: __wrap_iter<Ptr<i32>>) -> Ptr<Hasher> {
        Hasher::add_range_with_last_i32_wrap_iter(self, first, last)
    }
}

#[cfg(feature = "v8")]
impl AddRange<__wrap_iter<Ptr<u8>>> for Hasher {
    #[inline(always)]
    unsafe fn add_range(&self, first: __wrap_iter<Ptr<u8>>, last: __wrap_iter<Ptr<u8>>) -> Ptr<Hasher> {
        Hasher::add_range_with_last_wrap_iter_2(self, first, last)
    }
}

pub trait AddRange<Iterator_>: Sized {
    unsafe fn add_range(&self, first: Iterator_, last: Iterator_) -> Ptr<Hasher>;
}

pub trait Begin<T>: Sized {
    unsafe fn begin(__c: Self) -> T;
}

pub trait End<T>: Sized {
    unsafe fn end(__c: Self) -> T;
}

#[cfg(feature = "v8")]
rt::forward!(Hasher as Combine<i32, Ptr<Ptr<StructType>>, Ptr<bool>, CheckForNull, Ptr<StructType>, bool>: combine(ts: i32, ts_2: Ptr<Ptr<StructType>>, ts_3: Ptr<bool>, ts_4: Ptr<CheckForNull>) -> usize = Self::combine_struct_type);
#[cfg(feature = "v8")]
rt::forward!(Hasher as CombineI32<usize, u32, i32, i32>: combine(ts: usize, ts_2: Ptr<u32>, ts_3: Ptr<i32>, ts_4: Ptr<i32>, ts_5: Ptr<i32>) -> usize = Self::combine_u32);

impl<T1: Copy, T2: Copy> Combine<usize, Ptr<T1>, Ptr<T2>, usize, T1, T2> for Hasher
where
    T1: HashValueWithId,
    Self: Add<T2, T2>,
{
    #[inline(always)]
    unsafe fn combine(ts: usize, ts_2: Ptr<T1>, ts_3: Ptr<T2>, ts_4: Ptr<usize>) -> usize {
        Hasher::combine_usize_2::<T1, T2>(ts, ts_2, ts_3, ts_4)
    }
}

#[cfg(feature = "v8")]
impl<T0: Copy, T1: Copy, T2: Copy> Combine<T0, Ptr<T1>, Ptr<T2>, i32, T1, T2> for Hasher
where
    Self: Add<T0, T0> + Add<T2, T2>,
    T1: HashValueWithId,
{
    #[inline(always)]
    unsafe fn combine(ts: T0, ts_2: Ptr<T1>, ts_3: Ptr<T2>, ts_4: Ptr<i32>) -> usize {
        Hasher::combine_2::<T0, T1, T2>(ts, ts_2, ts_3, ts_4)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Hasher as Combine<MachineRepresentation, Truncation, TypeCheckKind, FeedbackSource, Truncation, TypeCheckKind>: combine(ts: MachineRepresentation, ts_2: Truncation, ts_3: TypeCheckKind, ts_4: Ptr<FeedbackSource>) -> usize = Self::combine_truncation);
#[cfg(feature = "v8")]
rt::forward!(Hasher as CombineI32<Ptr<NativeModule>, i32, Ptr<usize>, usize>: combine(ts: Ptr<NativeModule>, ts_2: Ptr<i32>, ts_3: Ptr<Ptr<usize>>, ts_4: Ptr<usize>, ts_5: Ptr<Ptr<usize>>) -> usize = Self::combine_i32_usize);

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
pub unsafe fn hash_value_i8(v: i8) -> usize { hash_value_u8(bit_cast::<u8, _>(v.p())) }

#[cfg(feature = "v8")]
rt::forward!(i8 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_i8);

/// NOLINT(runtime/int)
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_i16(v: i16) -> usize {
    // NOLINT(runtime/int)
    hash_value_u16(bit_cast::<u16, _>(v.p()))
}

#[cfg(feature = "unittests")]
rt::forward!(i16 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_i16);

/// NOLINT(runtime/int)
#[inline(always)]
pub unsafe fn hash_value_i32(v: i32) -> usize {
    // NOLINT(runtime/int)
    hash_value_u32(bit_cast::<u32, _>(v.p()))
}

/// NOLINT(runtime/int)
#[inline(always)]
pub unsafe fn hash_value_isize(v: isize) -> usize {
    // NOLINT(runtime/int)
    hash_value_usize(bit_cast::<usize, _>(v.p()))
}

rt::forward!(isize as HashValueWithId: hash_value(v: Self) -> usize = hash_value_isize);

/// NOLINT(runtime/int)
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_i64(v: i64) -> usize {
    // NOLINT(runtime/int)
    hash_value_u64(bit_cast::<u64, _>(v.p()))
}

#[cfg(feature = "unittests")]
rt::forward!(i64 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_i64);

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_f32(v: f32) -> usize {
    // 0 and -0 both hash to zero.
    if v != 0.0 { hash_value_u32(bit_cast::<u32, _>(v.p())) } else { 0 }
}

#[cfg(feature = "unittests")]
rt::forward!(f32 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_f32);

#[inline(always)]
pub unsafe fn hash_value_f64(v: f64) -> usize {
    // 0 and -0 both hash to zero.
    if v != 0.0 { hash_value_usize(bit_cast::<usize, _>(v.p())) } else { 0 }
}

rt::forward!(f64 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_f64);

#[inline(always)]
pub unsafe fn hash_value_array<T: Copy>(v: Ptr<[T; 128]>) -> usize
where
    Hasher: AddRange<Ptr<T>>,
{
    <Hasher as AddRange<Ptr<T>>>::add_range(&Ptr::to(&mut Hasher::new()), v.cast(), v.cast::<T>().add(128)).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span<T: Copy, const N: usize>(v: span_2<T, N>) -> usize
where
    Hasher: AddRange<__wrap_iter<Ptr<T>>>,
{
    <Hasher as AddRange<__wrap_iter<Ptr<T>>>>::add_range(&Ptr::to(&mut Hasher::new()), v.begin(), v.end()).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span_18446744073709551615<T: Copy>(v: span<T>) -> usize
where
    Hasher: AddRange<__wrap_iter<Ptr<T>>>,
{
    <Hasher as AddRange<__wrap_iter<Ptr<T>>>>::add_range(&Ptr::to(&mut Hasher::new()), v.begin(), v.end()).hash()
}

impl<T: Copy, const N: usize> HashValueF64<T, N> for span_2<T, N>
where
    Hasher: AddRange<__wrap_iter<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<T, N>(v) }
}

impl<T: Copy> HashValueF64<T, { usize::MAX }> for span<T>
where
    Hasher: AddRange<__wrap_iter<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span_18446744073709551615::<T>(v) }
}

#[inline(always)]
pub unsafe fn hash_value_value<T: Copy>(v: Ptr<T>) -> usize { hash_value_usize(v.raw() as usize) }

rt::forward!(Ptr<i8> as HashValue<i8>: hash_value(v: Self) -> usize = hash_value_value::<i8>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CFunctionInfo> as HashValue<CFunctionInfo>: hash_value(v: Self) -> usize = hash_value_value::<CFunctionInfo>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Scope> as HashValue<Scope>: hash_value(v: Self) -> usize = hash_value_value::<Scope>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ZoneVector<MachineType>> as HashValue<ZoneVector<MachineType>>: hash_value(v: Self) -> usize = hash_value_value::<ZoneVector<MachineType>>);

#[cfg(feature = "v8")]
impl HashValue<CallDescriptor> for Ptr<CallDescriptor> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_value::<CallDescriptor>(v) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<DeoptimizeParameters> as HashValue<DeoptimizeParameters>: hash_value(v: Self) -> usize = hash_value_value::<DeoptimizeParameters>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Operator> as HashValue<Operator>: hash_value(v: Self) -> usize = hash_value_value::<Operator>);

#[cfg(feature = "v8")]
impl HashValue<Block> for Ptr<Block> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_value::<Block>(v) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<FastApiCallParameters> as HashValue<FastApiCallParameters>: hash_value(v: Self) -> usize = hash_value_value::<FastApiCallParameters>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LoadOp> as HashValue<LoadOp>: hash_value(v: Self) -> usize = hash_value_value::<LoadOp>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Operation> as HashValue<Operation>: hash_value(v: Self) -> usize = hash_value_value::<Operation>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Simd128ReplaceLaneOp> as HashValue<Simd128ReplaceLaneOp>: hash_value(v: Self) -> usize = hash_value_value::<Simd128ReplaceLaneOp>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<TSCallDescriptor> as HashValue<TSCallDescriptor>: hash_value(v: Self) -> usize = hash_value_value::<TSCallDescriptor>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BasicBlock> as HashValue<BasicBlock>: hash_value(v: Self) -> usize = hash_value_value::<BasicBlock>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NodeBase> as HashValue<NodeBase>: hash_value(v: Self) -> usize = hash_value_value::<NodeBase>);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<Rule> as HashValue<Rule>: hash_value(v: Self) -> usize = hash_value_value::<Rule>);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<types::Type> as HashValue<types::Type>: hash_value(v: Self) -> usize = hash_value_value::<types::Type>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ArrayType> as HashValue<ArrayType>: hash_value(v: Self) -> usize = hash_value_value::<ArrayType>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<StructType> as HashValue<StructType>: hash_value(v: Self) -> usize = hash_value_value::<StructType>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<WasmGlobal> as HashValue<WasmGlobal>: hash_value(v: Self) -> usize = hash_value_value::<WasmGlobal>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BasePage> as HashValue<BasePage>: hash_value(v: Self) -> usize = hash_value_value::<BasePage>);
rt::forward!(Ptr<usize> as HashValue<usize>: hash_value(v: Self) -> usize = hash_value_value::<usize>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Node> as HashValue<Node>: hash_value(v: Self) -> usize = hash_value_value::<Node>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<InlinedAllocation> as HashValue<InlinedAllocation>: hash_value(v: Self) -> usize = hash_value_value::<InlinedAllocation>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ValueNode> as HashValue<ValueNode>: hash_value(v: Self) -> usize = hash_value_value::<ValueNode>);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<Symbol> as HashValue<Symbol>: hash_value(v: Self) -> usize = hash_value_value::<Symbol>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NativeModule> as HashValue<NativeModule>: hash_value(v: Self) -> usize = hash_value_value::<NativeModule>);

#[inline(always)]
pub unsafe fn hash_value_pair<T1: Copy, T2: Copy>(v: Ptr<pair<T1, T2>>) -> usize
where
    Hasher: Add<T1, T1> + Add<T2, T2>,
{
    Hasher::combine_with_2_args::<T1, T2, T1>(v.first, v.second.p())
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<i32, i8>> as HashValueNode<i32, i8>: hash_value(v: Self) -> usize = hash_value_i32_i8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<i32, i32>> as HashValueNode<i32, i32>: hash_value(v: Self) -> usize = hash_value_i32_i32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<isize, i8>> as HashValueNode<isize, i8>: hash_value(v: Self) -> usize = hashing::hash_value_isize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<Ptr<Node>, usize>> as HashValueNode<Ptr<Node>, usize>: hash_value(v: Self) -> usize = hash_value_pair::<Ptr<Node>, usize>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<StoreRepresentation, StoreRepresentation>> as HashValueNode<StoreRepresentation, StoreRepresentation>: hash_value(v: Self) -> usize = hash_value_pair::<StoreRepresentation, StoreRepresentation>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<tuple_3<Ptr<ValueNode>>> as HashValueNode<Ptr<ValueNode>, i32>: hash_value(v: Self) -> usize = hash_value_value_node);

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
rt::forward!(operation::Operation as HashValue<operation::Operation>: hash_value(v: Self) -> usize = hash_value_value_operation);
#[cfg(feature = "v8")]
rt::forward!(AbortReason as HashValue<AbortReason>: hash_value(v: Self) -> usize = hash_value_value_abort_reason);
#[cfg(feature = "v8")]
rt::forward!(BranchHint as HashValue<BranchHint>: hash_value(v: Self) -> usize = hash_value_value_branch_hint);
#[cfg(feature = "v8")]
rt::forward!(ContextCellState as HashValue<ContextCellState>: hash_value(v: Self) -> usize = hash_value_value_context_cell_state);
#[cfg(feature = "v8")]
rt::forward!(DeoptimizeReason as HashValue<DeoptimizeReason>: hash_value(v: Self) -> usize = hash_value_value_deoptimize_reason);
#[cfg(feature = "v8")]
rt::forward!(ElementsKind as HashValue<ElementsKind>: hash_value(v: Self) -> usize = hash_value_value_elements_kind);

impl HashValue<u32> for u32 {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_value_2::<u32>(v) }
}

#[cfg(feature = "v8")]
rt::forward!(InstanceType as HashValue<InstanceType>: hash_value(v: Self) -> usize = hash_value_value_2::<InstanceType>);
#[cfg(feature = "v8")]
rt::forward!(MaybeAssignedFlag as HashValue<MaybeAssignedFlag>: hash_value(v: Self) -> usize = hash_value_value_maybe_assigned_flag);
#[cfg(feature = "v8")]
rt::forward!(ObjectConversion as HashValue<ObjectConversion>: hash_value(v: Self) -> usize = hash_value_value_object_conversion);
#[cfg(feature = "v8")]
rt::forward!(PropertyConstness as HashValue<PropertyConstness>: hash_value(v: Self) -> usize = hash_value_value_property_constness);
#[cfg(feature = "v8")]
rt::forward!(RepresentationKind as HashValue<RepresentationKind>: hash_value(v: Self) -> usize = hash_value_value_representation_kind);
#[cfg(feature = "v8")]
rt::forward!(FunctionId as HashValue<FunctionId>: hash_value(v: Self) -> usize = hash_value_value_function_id);
#[cfg(feature = "v8")]
rt::forward!(SilenceNanMode as HashValue<SilenceNanMode>: hash_value(v: Self) -> usize = hash_value_value_silence_nan_mode);
#[cfg(feature = "v8")]
rt::forward!(TypedArrayAccessMode as HashValue<TypedArrayAccessMode>: hash_value(v: Self) -> usize = hash_value_value_typed_array_access_mode);
#[cfg(feature = "v8")]
rt::forward!(CompilationDependencyKind as HashValue<CompilationDependencyKind>: hash_value(v: Self) -> usize = hash_value_value_compilation_dependency_kind);
#[cfg(feature = "v8")]
rt::forward!(AccessMode as HashValue<AccessMode>: hash_value(v: Self) -> usize = hash_value_value_access_mode);
#[cfg(feature = "v8")]
rt::forward!(BranchSemantics as HashValue<BranchSemantics>: hash_value(v: Self) -> usize = hash_value_value_branch_semantics);
#[cfg(feature = "v8")]
rt::forward!(CheckForNull as HashValue<CheckForNull>: hash_value(v: Self) -> usize = hash_value_value_check_for_null);
#[cfg(feature = "v8")]
rt::forward!(IdentifyZeros as HashValue<IdentifyZeros>: hash_value(v: Self) -> usize = hash_value_value_identify_zeros);
#[cfg(feature = "v8")]
rt::forward!(IrOpcodeValue as HashValue<IrOpcodeValue>: hash_value(v: Self) -> usize = hash_value_value_ir_opcode_value);
#[cfg(feature = "v8")]
rt::forward!(RelocatablePtrConstantInfoType as HashValue<RelocatablePtrConstantInfoType>: hash_value(v: Self) -> usize = hash_value_value_relocatable_ptr_constant_info_type);
#[cfg(feature = "v8")]
rt::forward!(SubtypeCheckExactness as HashValue<SubtypeCheckExactness>: hash_value(v: Self) -> usize = hash_value_value_subtype_check_exactness);
#[cfg(feature = "v8")]
rt::forward!(TruncationKind as HashValue<TruncationKind>: hash_value(v: Self) -> usize = hash_value_value_truncation_kind);
#[cfg(feature = "v8")]
rt::forward!(TypeCheckKind as HashValue<TypeCheckKind>: hash_value(v: Self) -> usize = hash_value_value_type_check_kind);
#[cfg(feature = "v8")]
rt::forward!(LiteralFlag as HashValue<LiteralFlag>: hash_value(v: Self) -> usize = hash_value_value_literal_flag);
#[cfg(feature = "v8")]
rt::forward!(AssertCondition as HashValue<AssertCondition>: hash_value(v: Self) -> usize = hash_value_value_assert_condition);
#[cfg(feature = "v8")]
rt::forward!(BuiltinStringPrototypeCharCodeOrCodePointAtMode as HashValue<BuiltinStringPrototypeCharCodeOrCodePointAtMode>: hash_value(v: Self) -> usize = hash_value_value_builtin_string_prototype_char_code_or_code_point_at_mode);
#[cfg(feature = "v8")]
rt::forward!(CheckType as HashValue<CheckType>: hash_value(v: Self) -> usize = hash_value_value_check_type);
#[cfg(feature = "v8")]
rt::forward!(Float64Ieee754BinaryIeee754Function as HashValue<Float64Ieee754BinaryIeee754Function>: hash_value(v: Self) -> usize = hash_value_value_ieee754_function);
#[cfg(feature = "v8")]
rt::forward!(Float64Ieee754UnaryIeee754Function as HashValue<Float64Ieee754UnaryIeee754Function>: hash_value(v: Self) -> usize = hash_value_value_ieee754_function_2);
#[cfg(feature = "v8")]
rt::forward!(Float64RoundKind as HashValue<Float64RoundKind>: hash_value(v: Self) -> usize = hash_value_value_float64_round_kind);
#[cfg(feature = "v8")]
rt::forward!(IsArrayLength as HashValue<IsArrayLength>: hash_value(v: Self) -> usize = hash_value_value_is_array_length);
#[cfg(feature = "v8")]
rt::forward!(LoadType as HashValue<LoadType>: hash_value(v: Self) -> usize = hash_value_value_load_type);
#[cfg(feature = "v8")]
rt::forward!(NumberConversionMode as HashValue<NumberConversionMode>: hash_value(v: Self) -> usize = hash_value_value_number_conversion_mode);
#[cfg(feature = "v8")]
rt::forward!(StringEqualInputMode as HashValue<StringEqualInputMode>: hash_value(v: Self) -> usize = hash_value_value_string_equal_input_mode);

/// Provide a hash_value function for each T with a hash_value member function.
#[inline(always)]
pub unsafe fn hash_value_value_tag_range(v: CppHeapPointerTagRange) -> usize { v.hash_value() }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_value_value_3<T: Copy>(v: Ptr<T>) -> usize { v.cast::<ObjectRef>().hash_value() }

#[cfg(feature = "v8")]
rt::forward!(Float64 as HashValue<Float64>: hash_value(v: Self) -> usize = hash_value_value_float64);

impl HashValue<CppHeapPointerTagRange> for CppHeapPointerTagRange {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_value_tag_range(v) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<HeapObjectRef> as HashValue<HeapObjectRef>: hash_value(v: Self) -> usize = hash_value_value_3::<HeapObjectRef>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<InternalizedStringRef> as HashValue<InternalizedStringRef>: hash_value(v: Self) -> usize = hash_value_value_3::<InternalizedStringRef>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<JSTypedArrayRef> as HashValue<JSTypedArrayRef>: hash_value(v: Self) -> usize = hash_value_value_3::<JSTypedArrayRef>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MapRef> as HashValue<MapRef>: hash_value(v: Self) -> usize = hash_value_value_3::<MapRef>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NameRef> as HashValue<NameRef>: hash_value(v: Self) -> usize = hash_value_value_3::<NameRef>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SharedFunctionInfoRef> as HashValue<SharedFunctionInfoRef>: hash_value(v: Self) -> usize = hash_value_value_3::<SharedFunctionInfoRef>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<WeakHomomorphicFixedArrayRef> as HashValue<WeakHomomorphicFixedArrayRef>: hash_value(v: Self) -> usize = hash_value_value_3::<WeakHomomorphicFixedArrayRef>);
#[cfg(feature = "v8")]
rt::forward!(OptionalMapRef as HashValue<OptionalMapRef>: hash_value(v: Self) -> usize = hash_value_value_optional_map_ref);
#[cfg(feature = "v8")]
rt::forward!(CanonicalTypeIndex as HashValue<CanonicalTypeIndex>: hash_value(v: Self) -> usize = hash_value_value_canonical_type_index);
#[cfg(feature = "v8")]
rt::forward!(CanonicalValueType as HashValue<CanonicalValueType>: hash_value(v: Self) -> usize = hash_value_value_canonical_value_type);
#[cfg(feature = "v8")]
rt::forward!(ModuleTypeIndex as HashValue<ModuleTypeIndex>: hash_value(v: Self) -> usize = hash_value_value_module_type_index);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CanonicalGroup> as HashValue<CanonicalGroup>: hash_value(v: Self) -> usize = hash_value_value_canonical_group);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CanonicalSingletonGroup> as HashValue<CanonicalSingletonGroup>: hash_value(v: Self) -> usize = hash_value_value_canonical_singleton_group);
#[cfg(feature = "v8")]
rt::forward!(ValueType as HashValue<ValueType>: hash_value(v: Self) -> usize = hash_value_value_value_type);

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
    pub unsafe fn call_2<T: Copy, U: Copy>(self, v: T) -> usize
    where
        T: HashValue<U>,
    {
        <T as HashValue<U>>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_4<T: Copy, U: Copy>(self, v: Ptr<A0>) -> usize
    where
        Ptr<A0>: HashValueNode<T, U>,
    {
        <Ptr<A0> as HashValueNode<T, U>>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_span<T: Copy, const N: usize>(self, v: A0) -> usize
    where
        A0: HashValueF64<T, N>,
    {
        <A0 as HashValueF64<T, N>>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_3(self, v: Ptr<A0>) -> usize
    where
        Ptr<A0>: HashValueWithValue,
    {
        <Ptr<A0> as HashValueWithValue>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_6(self, v: Ptr<A0>) -> usize
    where
        A0: HashValueWithTransition,
    {
        <A0 as HashValueWithTransition>::hash_value(*v)
    }
}

impl<T: Copy, U: Copy> hash<Flags<T, U, U>> {
    #[inline(always)]
    pub unsafe fn call_5(self, v: Flags<T, U, U>) -> usize
    where
        Flags<T, U, U>: HashValueWithFlags,
    {
        <Flags<T, U, U> as HashValueWithFlags>::hash_value(v)
    }
}

pub trait HashValueWithFlags: Sized {
    unsafe fn hash_value(flags: Self) -> usize;
}

pub trait HashValueF64<T, const N: usize>: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

pub trait HashValue<T>: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

pub trait HashValueNode<T1, T2>: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

pub trait HashValueWithValue: Sized {
    unsafe fn hash_value(p: Self) -> usize;
}

pub trait HashValueWithTransition: Sized {
    unsafe fn hash_value(transition: Self) -> usize;
}

pub trait Combine<T0, T, U, T3, T1, T2>: Sized {
    unsafe fn combine(ts: T0, ts_2: T, ts_3: U, ts_4: Ptr<T3>) -> usize;
}

pub trait CombineI32<T0, T1, T2, T3>: Sized {
    unsafe fn combine(ts: T0, ts_2: Ptr<T1>, ts_3: Ptr<T2>, ts_4: Ptr<T3>, ts_5: Ptr<T2>) -> usize;
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine_usize<Ts0: Copy, Ts1: Copy, T: Copy>(vs: Ts0, vs_2: Ptr<T>, vs_3: Ptr<usize>) -> usize
where
    Ts0: HashValueWithId,
    Hasher: Add<Ptr<T>, Ts1>,
{
    Hasher::combine_usize::<Ts0, Ts1, T>(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_with_2_args_2<Ts0: Copy, Ts1: Copy, T: Copy, U: Copy>(vs: T, vs_2: U) -> usize
where
    Hasher: Add<T, Ts0> + Add<U, Ts1>,
{
    Hasher::combine_with_2_args_2::<Ts0, Ts1, T, U>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_with_2_args<Ts0: Copy, Ts1: Copy, T: Copy>(vs: T, vs_2: Ptr<Ts1>) -> usize
where
    Hasher: Add<T, Ts0> + Add<Ts1, Ts1>,
{
    Hasher::combine_with_2_args::<Ts0, Ts1, T>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_with_4_args<Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy, T: Copy, U: Copy>(
    vs: Ts0,
    vs_2: T,
    vs_3: U,
    vs_4: Ptr<Ts3>,
) -> usize
where
    Hasher: Combine<Ts0, T, U, Ts3, Ts1, Ts2>,
{
    <Hasher as Combine<Ts0, T, U, Ts3, Ts1, Ts2>>::combine(vs, vs_2, vs_3, vs_4)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_i32_i32<Ts1: Copy>(vs: i32, vs_2: Ptr<Ts1>) -> usize
where
    Hasher: Add<Ts1, Ts1>,
{
    Hasher::combine_i32::<Ts1>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_with_3_args<Ts0: Copy, Ts1: Copy, Ts2: Copy>(
    vs: Ts0,
    vs_2: Ptr<Ts1>,
    vs_3: Ptr<Ts2>,
) -> usize
where
    Hasher: Add<Ts0, Ts0> + Add<Ts1, Ts1> + Add<Ts2, Ts2>,
{
    Hasher::combine_with_3_args::<Ts0, Ts1, Ts2>(vs, vs_2, vs_3)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine<Ts0: Copy>(vs: Ts0, vs_2: Ptr<i32>) -> usize
where
    Hasher: Add<Ts0, Ts0>,
{
    Hasher::combine::<Ts0>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_with_arg<Ts0: Copy, T: Copy>(vs: T) -> usize
where
    Hasher: Add<T, Ts0>,
{
    Hasher::combine_with_arg::<Ts0, T>(vs)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_i32<Ts0: Copy>(vs: Ts0, vs_2: Ptr<i32>, vs_3: Ptr<i32>) -> usize
where
    Hasher: Add<Ts0, Ts0>,
{
    Hasher::combine_i32_i32::<Ts0>(vs, vs_2, vs_3)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_2<Ts0: Copy, Ts2: Copy>(vs: Ts0, vs_2: Ptr<i32>, vs_3: Ptr<Ts2>) -> usize
where
    Ts0: HashValueWithId,
    Hasher: Add<Ts2, Ts2>,
{
    Hasher::combine_i32_2::<Ts0, Ts2>(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_with_5_args<Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy>(
    vs: Ts0,
    vs_2: Ptr<Ts1>,
    vs_3: Ptr<Ts2>,
    vs_4: Ptr<Ts3>,
    vs_5: Ptr<Ts2>,
) -> usize
where
    Hasher: CombineI32<Ts0, Ts1, Ts2, Ts3>,
{
    <Hasher as CombineI32<Ts0, Ts1, Ts2, Ts3>>::combine(vs, vs_2, vs_3, vs_4, vs_5)
}

#[inline(always)]
pub unsafe fn hash_combine_with_3_args_2<Ts0: Copy, Ts1: Copy, Ts2: Copy>(vs: Ts0, vs_2: Ts1, vs_3: Ts2) -> usize
where
    Hasher: Add<Ts0, Ts0> + Add<Ts1, Ts1> + Add<Ts2, Ts2>,
{
    Hasher::combine_with_3_args_2::<Ts0, Ts1, Ts2>(vs, vs_2, vs_3)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_3<Ts0: Copy>(vs: Ts0, vs_2: i32) -> usize
where
    Ts0: HashValueWithId,
{
    Hasher::combine_i32_3(vs, vs_2)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_u8<Ts1: Copy>(vs: MemoryAccessKind, vs_2: Ptr<Ts1>, vs_3: Ptr<u8>) -> usize
where
    Ts1: HashValueWithId,
{
    Hasher::combine_memory_access_kind(vs, vs_2, vs_3)
}

/// TODO(clemensb): Switch users to {Hasher{}.AddRange(first, last).hash()}.
#[inline(always)]
pub unsafe fn hash_range<Iterator_: Copy>(first: Iterator_, last: Iterator_) -> usize
where
    Hasher: AddRange<Iterator_>,
{
    <Hasher as AddRange<Iterator_>>::add_range(&Ptr::to(&mut Hasher::new()), first, last).hash()
}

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

impl BitEqualToF32 {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call(self, lhs: f32, rhs: f32) -> bool { bit_cast::<u32, _>(lhs.p()) == bit_cast::<u32, _>(rhs.p()) }
}

impl BitHashF32 {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call(self, v: f32) -> usize {
        let h = rt::room!(hash<u32>);
        h.call(bit_cast::<u32, _>(v.p()))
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

impl BitEqualToF64 {
    #[inline(always)]
    pub unsafe fn call(self, lhs: f64, rhs: f64) -> bool {
        bit_cast::<usize, _>(lhs.p()) == bit_cast::<usize, _>(rhs.p())
    }
}

impl BitHashF64 {
    #[inline(always)]
    pub unsafe fn call(self, v: f64) -> usize {
        let h = rt::room!(hash<usize>);
        h.call(bit_cast::<usize, _>(v.p()))
    }
}
