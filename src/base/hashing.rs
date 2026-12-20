// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::span::{span, span_2};
use crate::lib::utility::pair;
use crate::src::base::flags::Flags;
use crate::src::base::macros::bit_cast;
use crate::src::common::globals::{
    BranchHint, CreateArgumentsType, LanguageMode, MaybeAssignedFlag, SilenceNanMode, TypedArrayAccessMode,
};
use crate::third_party::rapidhash_v8::rapidhash::rapid_mix;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::hashing_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::hashing_unittest::{Foo, HashRange};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::hashing;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::hashing::{
    hash_range_i32, hash_range_u8, hash_value_span_i32_const_128, hash_value_span_i32_const_18446744073709551615,
    hash_value_span_u8_const_128, hash_value_span_u8_const_18446744073709551615,
};
#[cfg(feature = "v8")]
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
#[cfg(feature = "v8")]
use crate::src::codegen::bailout_reason::AbortReason;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(feature = "v8")]
use crate::src::common::operation::Operation;
#[cfg(feature = "v8")]
use crate::src::compiler::common_operator::{BranchSemantics, RelocatablePtrConstantInfoType, SparseInputMask, TrapId};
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
    AccessMode, MapRef, NameRef, ObjectRef, OptionalMapRef, WeakHomomorphicFixedArrayRef,
};
#[cfg(feature = "v8")]
use crate::src::compiler::js_operator::{CallFrequency, ForInMode};
#[cfg(feature = "v8")]
use crate::src::compiler::machine_operator::{LoadTransformation, StoreRepresentation};
#[cfg(feature = "v8")]
use crate::src::compiler::opcodes::IrOpcodeValue;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::{
    BigIntOperationHint, CheckFloat64HoleMode, CheckTaggedInputMode, ConstFieldInfo, GrowFastElementsMode,
    NumberOperationHint,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turbofan_types::Type;
#[cfg(feature = "v8")]
use crate::src::compiler::use_info::{IdentifyZeros, Truncation, TruncationKind, TypeCheckKind};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, SubtypeCheckExactness};
#[cfg(feature = "v8")]
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
#[cfg(feature = "v8")]
use crate::src::copies::base::hashing::{
    hash_value_v_abort_reason, hash_value_v_access_mode, hash_value_v_assert_condition, hash_value_v_branch_hint,
    hash_value_v_branch_semantics, hash_value_v_builtin_string_prototype_char_code_or_code_point_at_mode,
    hash_value_v_canonical_type_index, hash_value_v_canonical_value_type, hash_value_v_check_for_null,
    hash_value_v_check_type, hash_value_v_compilation_dependency_kind, hash_value_v_context_cell_state,
    hash_value_v_deoptimize_reason, hash_value_v_elements_kind, hash_value_v_float64, hash_value_v_float64_round_kind,
    hash_value_v_function_id, hash_value_v_identify_zeros, hash_value_v_ieee754_function,
    hash_value_v_ieee754_function_2, hash_value_v_ir_opcode_value, hash_value_v_is_array_length,
    hash_value_v_literal_flag, hash_value_v_load_type, hash_value_v_maybe_assigned_flag,
    hash_value_v_module_type_index, hash_value_v_number_conversion_mode, hash_value_v_object_conversion,
    hash_value_v_operation, hash_value_v_optional_map_ref, hash_value_v_property_constness,
    hash_value_v_relocatable_ptr_constant_info_type, hash_value_v_representation_kind, hash_value_v_silence_nan_mode,
    hash_value_v_string_equal_input_mode, hash_value_v_subtype_check_exactness, hash_value_v_truncation_kind,
    hash_value_v_type_check_kind, hash_value_v_typed_array_access_mode, hash_value_v_value_type, hash_value_value_node,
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
use crate::src::utils::boxed_float::Float64;
#[cfg(feature = "v8")]
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
#[cfg(feature = "v8")]
use crate::src::wasm::struct_types::StructType;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;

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
    pub unsafe fn add<T: Copy>(this: *mut Self, t: T) -> *mut Self
    where
        T: HashValueWithId,
    {
        Self::add_hash(this, hash::<T> { _empty: 0, _of: std::marker::PhantomData }.call(t))
    }

    #[inline]
    pub unsafe fn add_2<T: Copy, U: Copy>(this: *mut Self, t: T) -> *mut Self
    where
        T: HashValueWithV<U>,
    {
        Self::add_hash(this, hash::<T> { _empty: 0, _of: std::marker::PhantomData }.call_3::<U>(t))
    }

    #[inline]
    pub unsafe fn add_span<T: Copy, U: Copy, const N: usize>(this: *mut Self, t: T) -> *mut Self
    where
        T: HashValueWithVF64<U, N>,
    {
        Self::add_hash(this, hash::<T> { _empty: 0, _of: std::marker::PhantomData }.call_span::<U, N>(t))
    }

    #[inline]
    pub unsafe fn add_3<T: Copy>(this: *mut Self, t: *const T) -> *mut Self
    where
        *const T: HashValueWithP,
    {
        Self::add_hash(this, hash::<T> { _empty: 0, _of: std::marker::PhantomData }.call_2(t))
    }

    #[inline]
    pub unsafe fn add_flags<T: Copy>(this: *mut Self, t: Flags<T, u8, u8>) -> *mut Self {
        Self::add_hash(this, hash::<Flags<T, u8, u8>> { _empty: 0, _of: std::marker::PhantomData }.call_8(t))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn add_4<T: Copy>(this: *mut Self, t: *const T) -> *mut Self {
        Self::add_hash(this, hash::<T> { _empty: 0, _of: std::marker::PhantomData }.call_7(t))
    }

    /// Hash a range of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range_with_last_ptr<T: Copy>(this: *mut Self, mut first: *const T, last: *const T) -> *mut Self
    where
        Self: Add<T, T>,
    {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            <Self as Add<T, T>>::add(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn add_range_with_last<T: Copy>(this: *mut Self, mut first: *mut T, last: *mut T) -> *mut Self
    where
        T: HashValueWithId,
    {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::add::<T>(this, *first);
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
        T: HashValueWithId,
    {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter_wrap_iter::<T>(first, last) {
            Self::add::<T>(this, *first.deref());
            __wrap_iter::<*const T>::inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn add_range_with_last_ptr_wrap_iter<T: Copy>(
        this: *mut Self,
        mut first: __wrap_iter<*mut T>,
        last: __wrap_iter<*mut T>,
    ) -> *mut Self
    where
        T: HashValueWithId,
    {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter::<T>(first, last) {
            Self::add::<T>(this, *first.deref());
            __wrap_iter::<*mut T>::inc(&raw mut first);
        }
        this
    }

    /// Hash a collection of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range<C: Copy, T: Copy>(this: *mut Self, collection: C) -> *mut Self
    where
        Self: Add<T, T>,
        C: Begin<T> + End<T>,
    {
        Self::add_range_with_last_ptr::<T>(this, <C as Begin<T>>::begin(collection), <C as End<T>>::end(collection))
    }

    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn combine_usize_2<T0: Copy, T: Copy, T1: Copy>(ts: T0, ts_2: T, ts_3: *const usize) -> usize
    where
        T0: HashValueWithId,
        Self: Add<T, T1>,
    {
        let mut hasher = Self::new();
        Self::add::<T0>(&raw mut hasher, ts);
        <Self as Add<T, T1>>::add(&raw mut hasher, ts_2);
        Self::add::<usize>(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_5<T: Copy, U: Copy, T0: Copy, T1: Copy>(ts: T, ts_2: U) -> usize
    where
        Self: Add<T, T0> + Add<U, T1>,
    {
        let mut hasher = Self::new();
        <Self as Add<T, T0>>::add(&raw mut hasher, ts);
        <Self as Add<U, T1>>::add(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_4<T: Copy, T1: Copy, T0: Copy>(ts: T, ts_2: *const T1) -> usize
    where
        Self: Add<T, T0> + Add<T1, T1>,
    {
        let mut hasher = Self::new();
        <Self as Add<T, T0>>::add(&raw mut hasher, ts);
        <Self as Add<T1, T1>>::add(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_2<T1: Copy>(ts: i32, ts_2: *const T1) -> usize
    where
        Self: Add<T1, T1>,
    {
        let mut hasher = Self::new();
        Self::add_i32(&raw mut hasher, ts);
        <Self as Add<T1, T1>>::add(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_2<T0: Copy, T1: Copy, T2: Copy>(ts: T0, ts_2: *const T1, ts_3: *const T2) -> usize
    where
        Self: Add<T0, T0> + Add<T1, T1> + Add<T2, T2>,
    {
        let mut hasher = Self::new();
        <Self as Add<T0, T0>>::add(&raw mut hasher, ts);
        <Self as Add<T1, T1>>::add(&raw mut hasher, *ts_2);
        <Self as Add<T2, T2>>::add(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine<T: Copy, T0: Copy>(ts: T) -> usize
    where
        Self: Add<T, T0>,
    {
        let mut hasher = Self::new();
        <Self as Add<T, T0>>::add(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_4<T0: Copy>(ts: T0, ts_2: *const i32) -> usize
    where
        Self: Add<T0, T0>,
    {
        let mut hasher = Self::new();
        <Self as Add<T0, T0>>::add(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_i32<T0: Copy>(ts: T0, ts_2: *const i32, ts_3: *const i32) -> usize
    where
        Self: Add<T0, T0>,
    {
        let mut hasher = Self::new();
        <Self as Add<T0, T0>>::add(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        Self::add_i32(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_ptr<T1: Copy, T: Copy>(ts: usize, ts_2: *const T1) -> usize
    where
        T1: HashValueWithV<T>,
    {
        let mut hasher: Self = Self::new();
        Self::add::<usize>(&raw mut hasher, ts);
        Self::add_2::<T1, T>(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_3<T0: Copy, T2: Copy>(ts: T0, ts_2: *const i32, ts_3: *const T2) -> usize
    where
        T0: HashValueWithId,
        Self: Add<T2, T2>,
    {
        let mut hasher = Self::new();
        Self::add::<T0>(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        <Self as Add<T2, T2>>::add(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_usize<T1: Copy, T2: Copy>(
        ts: usize,
        ts_2: *const T1,
        ts_3: *const T2,
        ts_4: *const usize,
    ) -> usize
    where
        T1: HashValueWithId,
        Self: Add<T2, T2>,
    {
        let mut hasher = Self::new();
        Self::add::<usize>(&raw mut hasher, ts);
        Self::add::<T1>(&raw mut hasher, *ts_2);
        <Self as Add<T2, T2>>::add(&raw mut hasher, *ts_3);
        Self::add::<usize>(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32<T0: Copy, T1: Copy, T2: Copy>(
        ts: T0,
        ts_2: *const T1,
        ts_3: *const T2,
        ts_4: *const i32,
    ) -> usize
    where
        Self: Add<T0, T0> + Add<T2, T2>,
        T1: HashValueWithId,
    {
        let mut hasher = Self::new();
        <Self as Add<T0, T0>>::add(&raw mut hasher, ts);
        Self::add::<T1>(&raw mut hasher, *ts_2);
        <Self as Add<T2, T2>>::add(&raw mut hasher, *ts_3);
        Self::add_i32(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_3<T0: Copy, T1: Copy, T2: Copy>(ts: T0, ts_2: T1, ts_3: T2) -> usize
    where
        Self: Add<T0, T0> + Add<T1, T1> + Add<T2, T2>,
    {
        let mut hasher = Self::new();
        <Self as Add<T0, T0>>::add(&raw mut hasher, ts);
        <Self as Add<T1, T1>>::add(&raw mut hasher, ts_2);
        <Self as Add<T2, T2>>::add(&raw mut hasher, ts_3);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_5<T0: Copy>(ts: T0, ts_2: i32) -> usize
    where
        T0: HashValueWithId,
    {
        let mut hasher = Self::new();
        Self::add::<T0>(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_u8<T1: Copy>(ts: MemoryAccessKind, ts_2: *const T1, ts_3: *const u8) -> usize
    where
        T1: HashValueWithId,
    {
        let mut hasher = Self::new();
        Self::add::<MemoryAccessKind>(&raw mut hasher, ts);
        Self::add::<T1>(&raw mut hasher, *ts_2);
        Self::add_u8(&raw mut hasher, *ts_3);
        hasher.hash()
    }
}

rt::forward!(Hasher as Add<bool, bool>: add(this: *mut Self, t: bool) -> *mut Self = Self::add::<bool>);
rt::forward!(Hasher as Add<f64, f64>: add(this: *mut Self, t: f64) -> *mut Self = Self::add::<f64>);
#[cfg(feature = "unittests")]
rt::forward!(Hasher as Add<f32, f32>: add(this: *mut Self, t: f32) -> *mut Self = Self::add::<f32>);
#[cfg(feature = "unittests")]
rt::forward!(Hasher as Add<i64, i64>: add(this: *mut Self, t: i64) -> *mut Self = Self::add::<i64>);
rt::forward!(Hasher as Add<isize, isize>: add(this: *mut Self, t: isize) -> *mut Self = Self::add::<isize>);
#[cfg(feature = "unittests")]
rt::forward!(Hasher as Add<i16, i16>: add(this: *mut Self, t: i16) -> *mut Self = Self::add::<i16>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<i8, i8>: add(this: *mut Self, t: i8) -> *mut Self = Self::add::<i8>);
rt::forward!(Hasher as Add<u32, u32>: add(this: *mut Self, t: u32) -> *mut Self = Self::add::<u32>);
rt::forward!(Hasher as Add<u64, u64>: add(this: *mut Self, t: u64) -> *mut Self = Self::add::<u64>);
rt::forward!(Hasher as Add<usize, usize>: add(this: *mut Self, t: usize) -> *mut Self = Self::add::<usize>);
rt::forward!(Hasher as Add<u16, u16>: add(this: *mut Self, t: u16) -> *mut Self = Self::add::<u16>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<AtomicMemoryOrder, AtomicMemoryOrder>: add(this: *mut Self, t: AtomicMemoryOrder) -> *mut Self = Self::add::<AtomicMemoryOrder>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<BytecodeOffset, BytecodeOffset>: add(this: *mut Self, t: BytecodeOffset) -> *mut Self = Self::add::<BytecodeOffset>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CreateArgumentsType, CreateArgumentsType>: add(this: *mut Self, t: CreateArgumentsType) -> *mut Self = Self::add::<CreateArgumentsType>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<DeoptimizeReason, DeoptimizeReason>: add(this: *mut Self, t: DeoptimizeReason) -> *mut Self = Self::add::<DeoptimizeReason>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<FeedbackSlot, FeedbackSlot>: add(this: *mut Self, t: FeedbackSlot) -> *mut Self = Self::add::<FeedbackSlot>);
rt::forward!(Hasher as Add<LanguageMode, LanguageMode>: add(this: *mut Self, t: LanguageMode) -> *mut Self = Self::add::<LanguageMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<MachineRepresentation, MachineRepresentation>: add(this: *mut Self, t: MachineRepresentation) -> *mut Self = Self::add::<MachineRepresentation>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<MachineType, MachineType>: add(this: *mut Self, t: MachineType) -> *mut Self = Self::add::<MachineType>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<BaseTaggedness, BaseTaggedness>: add(this: *mut Self, t: BaseTaggedness) -> *mut Self = Self::add::<BaseTaggedness>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<BigIntOperationHint, BigIntOperationHint>: add(this: *mut Self, t: BigIntOperationHint) -> *mut Self = Self::add::<BigIntOperationHint>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CheckFloat64HoleMode, CheckFloat64HoleMode>: add(this: *mut Self, t: CheckFloat64HoleMode) -> *mut Self = Self::add::<CheckFloat64HoleMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CheckForMinusZeroMode, CheckForMinusZeroMode>: add(this: *mut Self, t: CheckForMinusZeroMode) -> *mut Self = Self::add::<CheckForMinusZeroMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CheckTaggedInputMode, CheckTaggedInputMode>: add(this: *mut Self, t: CheckTaggedInputMode) -> *mut Self = Self::add::<CheckTaggedInputMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<GrowFastElementsMode, GrowFastElementsMode>: add(this: *mut Self, t: GrowFastElementsMode) -> *mut Self = Self::add::<GrowFastElementsMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<LoadTransformation, LoadTransformation>: add(this: *mut Self, t: LoadTransformation) -> *mut Self = Self::add::<LoadTransformation>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<MemoryAccessKind, MemoryAccessKind>: add(this: *mut Self, t: MemoryAccessKind) -> *mut Self = Self::add::<MemoryAccessKind>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<NumberOperationHint, NumberOperationHint>: add(this: *mut Self, t: NumberOperationHint) -> *mut Self = Self::add::<NumberOperationHint>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<StoreRepresentation, StoreRepresentation>: add(this: *mut Self, t: StoreRepresentation) -> *mut Self = Self::add::<StoreRepresentation>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<TrapId, TrapId>: add(this: *mut Self, t: TrapId) -> *mut Self = Self::add::<TrapId>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<Truncation, Truncation>: add(this: *mut Self, t: Truncation) -> *mut Self = Self::add::<Truncation>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<Type, Type>: add(this: *mut Self, t: Type) -> *mut Self = Self::add::<Type>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<WriteBarrierKind, WriteBarrierKind>: add(this: *mut Self, t: WriteBarrierKind) -> *mut Self = Self::add::<WriteBarrierKind>);

impl<T: Copy> Add<*const T, *const T> for Hasher {
    #[inline(always)]
    unsafe fn add(this: *mut Self, t: *const T) -> *mut Self { Hasher::add_2::<*const T, T>(this, t) }
}

impl<T: Copy> Add<*mut T, *mut T> for Hasher {
    #[inline(always)]
    unsafe fn add(this: *mut Self, t: *mut T) -> *mut Self { Hasher::add_2::<*mut T, T>(this, t) }
}

#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<BranchHint, BranchHint>: add(this: *mut Self, t: BranchHint) -> *mut Self = Self::add_2::<BranchHint, BranchHint>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<ContextCellState, ContextCellState>: add(this: *mut Self, t: ContextCellState) -> *mut Self = Self::add_2::<ContextCellState, ContextCellState>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<RepresentationKind, RepresentationKind>: add(this: *mut Self, t: RepresentationKind) -> *mut Self = Self::add_2::<RepresentationKind, RepresentationKind>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<FunctionId, FunctionId>: add(this: *mut Self, t: FunctionId) -> *mut Self = Self::add_2::<FunctionId, FunctionId>);
rt::forward!(Hasher as Add<CppHeapPointerTagRange, CppHeapPointerTagRange>: add(this: *mut Self, t: CppHeapPointerTagRange) -> *mut Self = Self::add_2::<CppHeapPointerTagRange, CppHeapPointerTagRange>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<ZoneCompactSet<MapRef>, ZoneCompactSet<MapRef>>: add(this: *mut Self, t: ZoneCompactSet<MapRef>) -> *mut Self = Self::add_2::<ZoneCompactSet<MapRef>, MapRef>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CompilationDependencyKind, CompilationDependencyKind>: add(this: *mut Self, t: CompilationDependencyKind) -> *mut Self = Self::add_2::<CompilationDependencyKind, CompilationDependencyKind>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<AccessMode, AccessMode>: add(this: *mut Self, t: AccessMode) -> *mut Self = Self::add_2::<AccessMode, AccessMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<BranchSemantics, BranchSemantics>: add(this: *mut Self, t: BranchSemantics) -> *mut Self = Self::add_2::<BranchSemantics, BranchSemantics>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CheckForNull, CheckForNull>: add(this: *mut Self, t: CheckForNull) -> *mut Self = Self::add_2::<CheckForNull, CheckForNull>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<IdentifyZeros, IdentifyZeros>: add(this: *mut Self, t: IdentifyZeros) -> *mut Self = Self::add_2::<IdentifyZeros, IdentifyZeros>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<IrOpcodeValue, IrOpcodeValue>: add(this: *mut Self, t: IrOpcodeValue) -> *mut Self = Self::add_2::<IrOpcodeValue, IrOpcodeValue>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<RelocatablePtrConstantInfoType, RelocatablePtrConstantInfoType>: add(this: *mut Self, t: RelocatablePtrConstantInfoType) -> *mut Self = Self::add_2::<RelocatablePtrConstantInfoType, RelocatablePtrConstantInfoType>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<SubtypeCheckExactness, SubtypeCheckExactness>: add(this: *mut Self, t: SubtypeCheckExactness) -> *mut Self = Self::add_2::<SubtypeCheckExactness, SubtypeCheckExactness>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<TruncationKind, TruncationKind>: add(this: *mut Self, t: TruncationKind) -> *mut Self = Self::add_2::<TruncationKind, TruncationKind>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<TypeCheckKind, TypeCheckKind>: add(this: *mut Self, t: TypeCheckKind) -> *mut Self = Self::add_2::<TypeCheckKind, TypeCheckKind>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CanonicalTypeIndex, CanonicalTypeIndex>: add(this: *mut Self, t: CanonicalTypeIndex) -> *mut Self = Self::add_2::<CanonicalTypeIndex, CanonicalTypeIndex>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<CanonicalValueType, CanonicalValueType>: add(this: *mut Self, t: CanonicalValueType) -> *mut Self = Self::add_2::<CanonicalValueType, CanonicalValueType>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<ValueType, ValueType>: add(this: *mut Self, t: ValueType) -> *mut Self = Self::add_2::<ValueType, ValueType>);

impl<T: Copy, const N: usize, U: Copy> Add<span_2<T, N, U>, span_2<T, N, U>> for Hasher
where
    span_2<T, N, U>: HashValueWithVF64<T, N>,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, t: span_2<T, N, U>) -> *mut Self {
        Hasher::add_span::<span_2<T, N, U>, T, N>(this, t)
    }
}

impl<T: Copy, U: Copy> Add<span<T, U>, span<T, U>> for Hasher
where
    span<T, U>: HashValueWithVF64<T, { usize::MAX }>,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, t: span<T, U>) -> *mut Self {
        Hasher::add_span::<span<T, U>, T, { usize::MAX }>(this, t)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Hasher as Add<*const Foo, Foo>: add(this: *mut Self, t: *const Foo) -> *mut Self = Self::add_3::<Foo>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<*const CallFrequency, CallFrequency>: add(this: *mut Self, t: *const CallFrequency) -> *mut Self = Self::add_3::<CallFrequency>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<*const ConstFieldInfo, ConstFieldInfo>: add(this: *mut Self, t: *const ConstFieldInfo) -> *mut Self = Self::add_3::<ConstFieldInfo>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<*const FeedbackSource, FeedbackSource>: add(this: *mut Self, t: *const FeedbackSource) -> *mut Self = Self::add_3::<FeedbackSource>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<*const ForInMode, ForInMode>: add(this: *mut Self, t: *const ForInMode) -> *mut Self = Self::add_3::<ForInMode>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<*const OutputFrameStateCombine, OutputFrameStateCombine>: add(this: *mut Self, t: *const OutputFrameStateCombine) -> *mut Self = Self::add_3::<OutputFrameStateCombine>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<*const SparseInputMask, SparseInputMask>: add(this: *mut Self, t: *const SparseInputMask) -> *mut Self = Self::add_3::<SparseInputMask>);

impl<T: Copy> Add<Flags<T, u8, u8>, Flags<T, u8, u8>> for Hasher {
    #[inline(always)]
    unsafe fn add(this: *mut Self, t: Flags<T, u8, u8>) -> *mut Self { Hasher::add_flags::<T>(this, t) }
}

#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<ScopeInfoFlags, ScopeInfoFlags>: add(this: *mut Self, t: ScopeInfoFlags) -> *mut Self = Self::add_scope_info_flags);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<*const MapRef, MapRef>: add(this: *mut Self, t: *const MapRef) -> *mut Self = Self::add_4::<MapRef>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<*const NameRef, NameRef>: add(this: *mut Self, t: *const NameRef) -> *mut Self = Self::add_4::<NameRef>);
#[cfg(feature = "v8")]
rt::forward!(Hasher as Add<*const WeakHomomorphicFixedArrayRef, WeakHomomorphicFixedArrayRef>: add(this: *mut Self, t: *const WeakHomomorphicFixedArrayRef) -> *mut Self = Self::add_4::<WeakHomomorphicFixedArrayRef>);

pub trait Add<T, T_2>: Sized {
    unsafe fn add(this: *mut Hasher, t: T) -> *mut Hasher;
}

pub trait Begin<T>: Sized {
    unsafe fn begin(__c: Self) -> *const T;
}

pub trait End<T>: Sized {
    unsafe fn end(__c: Self) -> *const T;
}

#[cfg(feature = "v8")]
rt::forward!(Hasher as Combine<i32, *const *const StructType, *const bool, CheckForNull, *const StructType, bool>: combine(ts: i32, ts_2: *const *const StructType, ts_3: *const bool, ts_4: *const CheckForNull) -> usize = Self::combine_struct_type);
#[cfg(feature = "v8")]
rt::forward!(Hasher as CombineI32<usize, u32, i32, i32>: combine(ts: usize, ts_2: *const u32, ts_3: *const i32, ts_4: *const i32, ts_5: *const i32) -> usize = Self::combine_u32);

impl<T1: Copy, T2: Copy> Combine<usize, *const T1, *const T2, usize, T1, T2> for Hasher
where
    T1: HashValueWithId,
    Self: Add<T2, T2>,
{
    #[inline(always)]
    unsafe fn combine(ts: usize, ts_2: *const T1, ts_3: *const T2, ts_4: *const usize) -> usize {
        Hasher::combine_usize::<T1, T2>(ts, ts_2, ts_3, ts_4)
    }
}

#[cfg(feature = "v8")]
impl<T0: Copy, T1: Copy, T2: Copy> Combine<T0, *const T1, *const T2, i32, T1, T2> for Hasher
where
    Self: Add<T0, T0> + Add<T2, T2>,
    T1: HashValueWithId,
{
    #[inline(always)]
    unsafe fn combine(ts: T0, ts_2: *const T1, ts_3: *const T2, ts_4: *const i32) -> usize {
        Hasher::combine_i32::<T0, T1, T2>(ts, ts_2, ts_3, ts_4)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Hasher as Combine<MachineRepresentation, Truncation, TypeCheckKind, FeedbackSource, Truncation, TypeCheckKind>: combine(ts: MachineRepresentation, ts_2: Truncation, ts_3: TypeCheckKind, ts_4: *const FeedbackSource) -> usize = Self::combine_truncation);
#[cfg(feature = "v8")]
rt::forward!(Hasher as CombineI32<*mut NativeModule, i32, *mut usize, usize>: combine(ts: *mut NativeModule, ts_2: *const i32, ts_3: *const *mut usize, ts_4: *const usize, ts_5: *const *mut usize) -> usize = Self::combine_i32_usize);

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
pub unsafe fn hash_value_i8(v: i8) -> usize { hash_value_u8(bit_cast::<i8, u8>(&raw const v)) }

#[cfg(feature = "v8")]
rt::forward!(i8 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_i8);

/// NOLINT(runtime/int)
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_i16(v: i16) -> usize {
    // NOLINT(runtime/int)
    hash_value_u16(bit_cast::<i16, u16>(&raw const v))
}

#[cfg(feature = "unittests")]
rt::forward!(i16 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_i16);

/// NOLINT(runtime/int)
#[inline(always)]
pub unsafe fn hash_value_i32(v: i32) -> usize {
    // NOLINT(runtime/int)
    hash_value_u32(bit_cast::<i32, u32>(&raw const v))
}

/// NOLINT(runtime/int)
#[inline(always)]
pub unsafe fn hash_value_isize(v: isize) -> usize {
    // NOLINT(runtime/int)
    hash_value_usize(bit_cast::<isize, usize>(&raw const v))
}

rt::forward!(isize as HashValueWithId: hash_value(v: Self) -> usize = hash_value_isize);

/// NOLINT(runtime/int)
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_i64(v: i64) -> usize {
    // NOLINT(runtime/int)
    hash_value_u64(bit_cast::<i64, u64>(&raw const v))
}

#[cfg(feature = "unittests")]
rt::forward!(i64 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_i64);

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_f32(v: f32) -> usize {
    // 0 and -0 both hash to zero.
    if v != 0.0 { hash_value_u32(bit_cast::<f32, u32>(&raw const v)) } else { 0 }
}

#[cfg(feature = "unittests")]
rt::forward!(f32 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_f32);

#[inline(always)]
pub unsafe fn hash_value_f64(v: f64) -> usize {
    // 0 and -0 both hash to zero.
    if v != 0.0 { hash_value_usize(bit_cast::<f64, usize>(&raw const v)) } else { 0 }
}

rt::forward!(f64 as HashValueWithId: hash_value(v: Self) -> usize = hash_value_f64);

#[inline(always)]
pub unsafe fn hash_value_array<T: Copy>(v: *mut [T; 128]) -> usize
where
    T: HashValueWithId,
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

#[inline(always)]
pub unsafe fn hash_value_span_const_128<T: Copy>(v: span_2<T, 128, *const T>) -> usize
where
    T: HashValueWithId,
{
    (*Hasher::add_range_with_last_wrap_iter::<T>(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span_const_18446744073709551615<T: Copy>(v: span<T, *const T>) -> usize
where
    T: HashValueWithId,
{
    (*Hasher::add_range_with_last_wrap_iter::<T>(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span<T: Copy, const N: usize>(v: span_2<T, N>) -> usize
where
    T: HashValueWithId,
{
    (*Hasher::add_range_with_last_ptr_wrap_iter::<T>(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span_18446744073709551615<T: Copy>(v: span<T>) -> usize
where
    T: HashValueWithId,
{
    (*Hasher::add_range_with_last_ptr_wrap_iter::<T>(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_span_i32<const N: usize>(v: span_2<i32, N>) -> usize {
    (*Hasher::add_range_with_last_i32_wrap_iter_2(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_span_u8<const N: usize>(v: span_2<u8, N>) -> usize {
    (*Hasher::add_range_with_last_u8_wrap_iter(&mut Hasher::new(), v.begin(), v.end())).hash()
}

rt::forward!(span_2<f64, 128, *const f64> as HashValueWithVF64<f64, 128>: hash_value(v: Self) -> usize = hash_value_span_const_128::<f64>);
#[cfg(feature = "unittests")]
rt::forward!(span_2<f32, 128, *const f32> as HashValueWithVF64<f32, 128>: hash_value(v: Self) -> usize = hash_value_span_const_128::<f32>);
#[cfg(feature = "unittests")]
rt::forward!(span_2<i64, 128, *const i64> as HashValueWithVF64<i64, 128>: hash_value(v: Self) -> usize = hash_value_span_const_128::<i64>);
rt::forward!(span_2<isize, 128, *const isize> as HashValueWithVF64<isize, 128>: hash_value(v: Self) -> usize = hash_value_span_const_128::<isize>);
#[cfg(feature = "unittests")]
rt::forward!(span_2<i16, 128, *const i16> as HashValueWithVF64<i16, 128>: hash_value(v: Self) -> usize = hash_value_span_const_128::<i16>);
#[cfg(feature = "unittests")]
rt::forward!(span_2<i8, 128, *const i8> as HashValueWithVF64<i8, 128>: hash_value(v: Self) -> usize = hash_value_span_const_128::<i8>);
rt::forward!(span_2<u32, 128, *const u32> as HashValueWithVF64<u32, 128>: hash_value(v: Self) -> usize = hash_value_span_const_128::<u32>);
rt::forward!(span_2<u64, 128, *const u64> as HashValueWithVF64<u64, 128>: hash_value(v: Self) -> usize = hash_value_span_const_128::<u64>);
rt::forward!(span_2<usize, 128, *const usize> as HashValueWithVF64<usize, 128>: hash_value(v: Self) -> usize = hash_value_span_const_128::<usize>);
rt::forward!(span_2<u16, 128, *const u16> as HashValueWithVF64<u16, 128>: hash_value(v: Self) -> usize = hash_value_span_const_128::<u16>);
rt::forward!(span<f64, *const f64> as HashValueWithVF64<f64, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_const_18446744073709551615::<f64>);
#[cfg(feature = "unittests")]
rt::forward!(span<f32, *const f32> as HashValueWithVF64<f32, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_const_18446744073709551615::<f32>);
#[cfg(feature = "unittests")]
rt::forward!(span<i64, *const i64> as HashValueWithVF64<i64, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_const_18446744073709551615::<i64>);
rt::forward!(span<isize, *const isize> as HashValueWithVF64<isize, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_const_18446744073709551615::<isize>);
#[cfg(feature = "unittests")]
rt::forward!(span<i16, *const i16> as HashValueWithVF64<i16, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_const_18446744073709551615::<i16>);
#[cfg(feature = "unittests")]
rt::forward!(span<i8, *const i8> as HashValueWithVF64<i8, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_const_18446744073709551615::<i8>);
rt::forward!(span<u32, *const u32> as HashValueWithVF64<u32, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_const_18446744073709551615::<u32>);
rt::forward!(span<u64, *const u64> as HashValueWithVF64<u64, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_const_18446744073709551615::<u64>);
rt::forward!(span<usize, *const usize> as HashValueWithVF64<usize, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_const_18446744073709551615::<usize>);
rt::forward!(span<u16, *const u16> as HashValueWithVF64<u16, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_const_18446744073709551615::<u16>);
#[cfg(feature = "unittests")]
rt::forward!(span_2<i32, 128, *const i32> as HashValueWithVF64<i32, 128>: hash_value(v: Self) -> usize = hash_value_span_i32_const_128);
#[cfg(feature = "unittests")]
rt::forward!(span<i32, *const i32> as HashValueWithVF64<i32, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_i32_const_18446744073709551615);
#[cfg(feature = "unittests")]
rt::forward!(span_2<u8, 128, *const u8> as HashValueWithVF64<u8, 128>: hash_value(v: Self) -> usize = hash_value_span_u8_const_128);
#[cfg(feature = "unittests")]
rt::forward!(span<u8, *const u8> as HashValueWithVF64<u8, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_u8_const_18446744073709551615);

impl<const N: usize> HashValueWithVF64<f64, N> for span_2<f64, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<f64, N>(v) }
}

#[cfg(feature = "unittests")]
impl<const N: usize> HashValueWithVF64<f32, N> for span_2<f32, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<f32, N>(v) }
}

#[cfg(feature = "unittests")]
impl<const N: usize> HashValueWithVF64<i64, N> for span_2<i64, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<i64, N>(v) }
}

impl<const N: usize> HashValueWithVF64<isize, N> for span_2<isize, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<isize, N>(v) }
}

#[cfg(feature = "unittests")]
impl<const N: usize> HashValueWithVF64<i16, N> for span_2<i16, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<i16, N>(v) }
}

#[cfg(feature = "unittests")]
impl<const N: usize> HashValueWithVF64<i8, N> for span_2<i8, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<i8, N>(v) }
}

impl<const N: usize> HashValueWithVF64<u32, N> for span_2<u32, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<u32, N>(v) }
}

impl<const N: usize> HashValueWithVF64<u64, N> for span_2<u64, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<u64, N>(v) }
}

impl<const N: usize> HashValueWithVF64<usize, N> for span_2<usize, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<usize, N>(v) }
}

impl<const N: usize> HashValueWithVF64<u16, N> for span_2<u16, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<u16, N>(v) }
}

rt::forward!(span<f64> as HashValueWithVF64<f64, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_18446744073709551615::<f64>);
#[cfg(feature = "unittests")]
rt::forward!(span<f32> as HashValueWithVF64<f32, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_18446744073709551615::<f32>);
#[cfg(feature = "unittests")]
rt::forward!(span<i64> as HashValueWithVF64<i64, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_18446744073709551615::<i64>);
rt::forward!(span<isize> as HashValueWithVF64<isize, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_18446744073709551615::<isize>);
#[cfg(feature = "unittests")]
rt::forward!(span<i16> as HashValueWithVF64<i16, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_18446744073709551615::<i16>);
#[cfg(feature = "unittests")]
rt::forward!(span<i8> as HashValueWithVF64<i8, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_18446744073709551615::<i8>);
rt::forward!(span<u32> as HashValueWithVF64<u32, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_18446744073709551615::<u32>);
rt::forward!(span<u64> as HashValueWithVF64<u64, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_18446744073709551615::<u64>);
rt::forward!(span<usize> as HashValueWithVF64<usize, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_18446744073709551615::<usize>);
rt::forward!(span<u16> as HashValueWithVF64<u16, { usize::MAX }>: hash_value(v: Self) -> usize = hash_value_span_18446744073709551615::<u16>);

#[cfg(feature = "unittests")]
impl<const N: usize> HashValueWithVF64<i32, N> for span_2<i32, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span_i32::<N>(v) }
}

#[cfg(feature = "unittests")]
rt::forward!(span<i32> as HashValueWithVF64<i32, { usize::MAX }>: hash_value(v: Self) -> usize = hashing::hash_value_span_i32);

#[cfg(feature = "unittests")]
impl<const N: usize> HashValueWithVF64<u8, N> for span_2<u8, N> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span_u8::<N>(v) }
}

#[cfg(feature = "unittests")]
rt::forward!(span<u8> as HashValueWithVF64<u8, { usize::MAX }>: hash_value(v: Self) -> usize = hashing::hash_value_span_u8);

#[inline(always)]
pub unsafe fn hash_value_v_const<T: Copy>(v: *const T) -> usize { hash_value_usize(v as usize) }

#[inline(always)]
pub unsafe fn hash_value_v<T: Copy>(v: *mut T) -> usize { hash_value_usize(v as usize) }

impl<T: Copy> HashValueWithV<T> for *const T {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_const::<T>(v) }
}

impl<T: Copy> HashValueWithV<T> for *mut T {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v::<T>(v) }
}

#[inline(always)]
pub unsafe fn hash_value_pair<T1: Copy, T2: Copy>(v: *const pair<T1, T2>) -> usize
where
    Hasher: Add<T1, T1> + Add<T2, T2>,
{
    Hasher::combine_4::<T1, T2, T1>((*v).first, &raw const (*v).second)
}

impl<T1: Copy, T2: Copy> HashValueWithVNode<T1, T2> for *const pair<T1, T2>
where
    Hasher: Add<T1, T1> + Add<T2, T2>,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_pair::<T1, T2>(v) }
}

#[cfg(feature = "v8")]
rt::forward!(*const TupleValueNode as HashValueWithVNode<*mut ValueNode, i32>: hash_value(v: Self) -> usize = hash_value_value_node);

pub trait HashValueWithId: Sized {
    unsafe fn hash_value(id: Self) -> usize;
}

#[inline(always)]
pub unsafe fn hash_value_v_2<T: Copy>(v: T) -> usize
where
    T: HashValueWithId,
{
    <T as HashValueWithId>::hash_value(v)
}

#[cfg(feature = "v8")]
rt::forward!(Operation as HashValueWithV<Operation>: hash_value(v: Self) -> usize = hash_value_v_operation);
#[cfg(feature = "v8")]
rt::forward!(AbortReason as HashValueWithV<AbortReason>: hash_value(v: Self) -> usize = hash_value_v_abort_reason);
#[cfg(feature = "v8")]
rt::forward!(BranchHint as HashValueWithV<BranchHint>: hash_value(v: Self) -> usize = hash_value_v_branch_hint);
#[cfg(feature = "v8")]
rt::forward!(ContextCellState as HashValueWithV<ContextCellState>: hash_value(v: Self) -> usize = hash_value_v_context_cell_state);
#[cfg(feature = "v8")]
rt::forward!(DeoptimizeReason as HashValueWithV<DeoptimizeReason>: hash_value(v: Self) -> usize = hash_value_v_deoptimize_reason);
#[cfg(feature = "v8")]
rt::forward!(ElementsKind as HashValueWithV<ElementsKind>: hash_value(v: Self) -> usize = hash_value_v_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(MaybeAssignedFlag as HashValueWithV<MaybeAssignedFlag>: hash_value(v: Self) -> usize = hash_value_v_maybe_assigned_flag);
#[cfg(feature = "v8")]
rt::forward!(ObjectConversion as HashValueWithV<ObjectConversion>: hash_value(v: Self) -> usize = hash_value_v_object_conversion);
#[cfg(feature = "v8")]
rt::forward!(PropertyConstness as HashValueWithV<PropertyConstness>: hash_value(v: Self) -> usize = hash_value_v_property_constness);
#[cfg(feature = "v8")]
rt::forward!(RepresentationKind as HashValueWithV<RepresentationKind>: hash_value(v: Self) -> usize = hash_value_v_representation_kind);
#[cfg(feature = "v8")]
rt::forward!(FunctionId as HashValueWithV<FunctionId>: hash_value(v: Self) -> usize = hash_value_v_function_id);
#[cfg(feature = "v8")]
rt::forward!(SilenceNanMode as HashValueWithV<SilenceNanMode>: hash_value(v: Self) -> usize = hash_value_v_silence_nan_mode);
#[cfg(feature = "v8")]
rt::forward!(TypedArrayAccessMode as HashValueWithV<TypedArrayAccessMode>: hash_value(v: Self) -> usize = hash_value_v_typed_array_access_mode);
#[cfg(feature = "v8")]
rt::forward!(CompilationDependencyKind as HashValueWithV<CompilationDependencyKind>: hash_value(v: Self) -> usize = hash_value_v_compilation_dependency_kind);
#[cfg(feature = "v8")]
rt::forward!(AccessMode as HashValueWithV<AccessMode>: hash_value(v: Self) -> usize = hash_value_v_access_mode);
#[cfg(feature = "v8")]
rt::forward!(BranchSemantics as HashValueWithV<BranchSemantics>: hash_value(v: Self) -> usize = hash_value_v_branch_semantics);
#[cfg(feature = "v8")]
rt::forward!(CheckForNull as HashValueWithV<CheckForNull>: hash_value(v: Self) -> usize = hash_value_v_check_for_null);
#[cfg(feature = "v8")]
rt::forward!(IdentifyZeros as HashValueWithV<IdentifyZeros>: hash_value(v: Self) -> usize = hash_value_v_identify_zeros);
#[cfg(feature = "v8")]
rt::forward!(IrOpcodeValue as HashValueWithV<IrOpcodeValue>: hash_value(v: Self) -> usize = hash_value_v_ir_opcode_value);
#[cfg(feature = "v8")]
rt::forward!(RelocatablePtrConstantInfoType as HashValueWithV<RelocatablePtrConstantInfoType>: hash_value(v: Self) -> usize = hash_value_v_relocatable_ptr_constant_info_type);
#[cfg(feature = "v8")]
rt::forward!(SubtypeCheckExactness as HashValueWithV<SubtypeCheckExactness>: hash_value(v: Self) -> usize = hash_value_v_subtype_check_exactness);
#[cfg(feature = "v8")]
rt::forward!(TruncationKind as HashValueWithV<TruncationKind>: hash_value(v: Self) -> usize = hash_value_v_truncation_kind);
#[cfg(feature = "v8")]
rt::forward!(TypeCheckKind as HashValueWithV<TypeCheckKind>: hash_value(v: Self) -> usize = hash_value_v_type_check_kind);
#[cfg(feature = "v8")]
rt::forward!(LiteralFlag as HashValueWithV<LiteralFlag>: hash_value(v: Self) -> usize = hash_value_v_literal_flag);
#[cfg(feature = "v8")]
rt::forward!(AssertCondition as HashValueWithV<AssertCondition>: hash_value(v: Self) -> usize = hash_value_v_assert_condition);
#[cfg(feature = "v8")]
rt::forward!(BuiltinStringPrototypeCharCodeOrCodePointAtMode as HashValueWithV<BuiltinStringPrototypeCharCodeOrCodePointAtMode>: hash_value(v: Self) -> usize = hash_value_v_builtin_string_prototype_char_code_or_code_point_at_mode);
#[cfg(feature = "v8")]
rt::forward!(CheckType as HashValueWithV<CheckType>: hash_value(v: Self) -> usize = hash_value_v_check_type);
#[cfg(feature = "v8")]
rt::forward!(Float64Ieee754BinaryIeee754Function as HashValueWithV<Float64Ieee754BinaryIeee754Function>: hash_value(v: Self) -> usize = hash_value_v_ieee754_function);
#[cfg(feature = "v8")]
rt::forward!(Float64Ieee754UnaryIeee754Function as HashValueWithV<Float64Ieee754UnaryIeee754Function>: hash_value(v: Self) -> usize = hash_value_v_ieee754_function_2);
#[cfg(feature = "v8")]
rt::forward!(Float64RoundKind as HashValueWithV<Float64RoundKind>: hash_value(v: Self) -> usize = hash_value_v_float64_round_kind);
#[cfg(feature = "v8")]
rt::forward!(IsArrayLength as HashValueWithV<IsArrayLength>: hash_value(v: Self) -> usize = hash_value_v_is_array_length);
#[cfg(feature = "v8")]
rt::forward!(LoadType as HashValueWithV<LoadType>: hash_value(v: Self) -> usize = hash_value_v_load_type);
#[cfg(feature = "v8")]
rt::forward!(NumberConversionMode as HashValueWithV<NumberConversionMode>: hash_value(v: Self) -> usize = hash_value_v_number_conversion_mode);
#[cfg(feature = "v8")]
rt::forward!(StringEqualInputMode as HashValueWithV<StringEqualInputMode>: hash_value(v: Self) -> usize = hash_value_v_string_equal_input_mode);

/// Provide a hash_value function for each T with a hash_value member function.
#[inline(always)]
pub unsafe fn hash_value_v_tag_range(v: CppHeapPointerTagRange) -> usize { v.hash_value() }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_value_v_3<T: Copy>(v: *const T) -> usize { ObjectRef::hash_value(v as *const ObjectRef) }

#[inline(always)]
pub unsafe fn hash_value_v_4<T: Copy>(v: *const T) -> usize
where
    T: HashValue,
{
    <T as HashValue>::hash_value(v)
}

pub trait HashValue: Sized {
    unsafe fn hash_value(this: *const Self) -> usize;
}

#[cfg(feature = "v8")]
rt::forward!(Float64 as HashValueWithV<Float64>: hash_value(v: Self) -> usize = hash_value_v_float64);

impl HashValueWithV<CppHeapPointerTagRange> for CppHeapPointerTagRange {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_tag_range(v) }
}

#[cfg(feature = "v8")]
rt::forward!(OptionalMapRef as HashValueWithV<OptionalMapRef>: hash_value(v: Self) -> usize = hash_value_v_optional_map_ref);
#[cfg(feature = "v8")]
rt::forward!(CanonicalTypeIndex as HashValueWithV<CanonicalTypeIndex>: hash_value(v: Self) -> usize = hash_value_v_canonical_type_index);
#[cfg(feature = "v8")]
rt::forward!(CanonicalValueType as HashValueWithV<CanonicalValueType>: hash_value(v: Self) -> usize = hash_value_v_canonical_value_type);
#[cfg(feature = "v8")]
rt::forward!(ModuleTypeIndex as HashValueWithV<ModuleTypeIndex>: hash_value(v: Self) -> usize = hash_value_v_module_type_index);
#[cfg(feature = "v8")]
rt::forward!(ValueType as HashValueWithV<ValueType>: hash_value(v: Self) -> usize = hash_value_v_value_type);

/// Define base::hash to call the hash_value function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash<A0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<A0>,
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
        A0: HashValueWithV<T>,
    {
        <A0 as HashValueWithV<T>>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_4<T: Copy, U: Copy>(self, v: *const A0) -> usize
    where
        *const A0: HashValueWithVNode<T, U>,
    {
        <*const A0 as HashValueWithVNode<T, U>>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_span<T: Copy, const N: usize>(self, v: A0) -> usize
    where
        A0: HashValueWithVF64<T, N>,
    {
        <A0 as HashValueWithVF64<T, N>>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_2(self, v: *const A0) -> usize
    where
        *const A0: HashValueWithP,
    {
        <*const A0 as HashValueWithP>::hash_value(v)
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
    pub unsafe fn call_7(self, v: *const A0) -> usize { hash_value_v_3::<A0>(v) }

    #[inline(always)]
    pub unsafe fn call_6(self, v: *const A0) -> usize
    where
        A0: HashValue,
    {
        hash_value_v_4::<A0>(v)
    }
}

impl<T: Copy, U: Copy> hash<Flags<T, U, U>> {
    #[inline(always)]
    pub unsafe fn call_8(self, v: Flags<T, U, U>) -> usize
    where
        Flags<T, U, U>: HashValueWithFlags,
    {
        <Flags<T, U, U> as HashValueWithFlags>::hash_value(v)
    }
}

pub trait HashValueWithFlags: Sized {
    unsafe fn hash_value(flags: Self) -> usize;
}

pub trait HashValueWithVF64<T, const N: usize>: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

pub trait HashValueWithV<T>: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

pub trait HashValueWithVNode<T1, T2>: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

pub trait HashValueWithP: Sized {
    unsafe fn hash_value(p: Self) -> usize;
}

pub trait HashValueWithTransition: Sized {
    unsafe fn hash_value(transition: Self) -> usize;
}

pub trait Combine<T0, T, U, T3, T1, T2>: Sized {
    unsafe fn combine(ts: T0, ts_2: T, ts_3: U, ts_4: *const T3) -> usize;
}

pub trait CombineI32<T0, T1, T2, T3>: Sized {
    unsafe fn combine(ts: T0, ts_2: *const T1, ts_3: *const T2, ts_4: *const T3, ts_5: *const T2) -> usize;
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine_usize<Ts0: Copy, T: Copy, Ts1: Copy>(vs: Ts0, vs_2: T, vs_3: *const usize) -> usize
where
    Ts0: HashValueWithId,
    Hasher: Add<T, Ts1>,
{
    Hasher::combine_usize_2::<Ts0, T, Ts1>(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine<T: Copy, U: Copy, Ts0: Copy, Ts1: Copy>(vs: T, vs_2: U) -> usize
where
    Hasher: Add<T, Ts0> + Add<U, Ts1>,
{
    Hasher::combine_5::<T, U, Ts0, Ts1>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_7<T: Copy, Ts1: Copy, Ts0: Copy>(vs: T, vs_2: *const Ts1) -> usize
where
    Hasher: Add<T, Ts0> + Add<Ts1, Ts1>,
{
    Hasher::combine_4::<T, Ts1, Ts0>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_4<Ts0: Copy, T: Copy, U: Copy, Ts3: Copy, Ts1: Copy, Ts2: Copy>(
    vs: Ts0,
    vs_2: T,
    vs_3: U,
    vs_4: *const Ts3,
) -> usize
where
    Hasher: Combine<Ts0, T, U, Ts3, Ts1, Ts2>,
{
    <Hasher as Combine<Ts0, T, U, Ts3, Ts1, Ts2>>::combine(vs, vs_2, vs_3, vs_4)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_i32_i32<Ts1: Copy>(vs: i32, vs_2: *const Ts1) -> usize
where
    Hasher: Add<Ts1, Ts1>,
{
    Hasher::combine_i32_2::<Ts1>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_5<Ts0: Copy, Ts1: Copy, Ts2: Copy>(vs: Ts0, vs_2: *const Ts1, vs_3: *const Ts2) -> usize
where
    Hasher: Add<Ts0, Ts0> + Add<Ts1, Ts1> + Add<Ts2, Ts2>,
{
    Hasher::combine_2::<Ts0, Ts1, Ts2>(vs, vs_2, vs_3)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_i32_2<Ts0: Copy>(vs: Ts0, vs_2: *const i32) -> usize
where
    Hasher: Add<Ts0, Ts0>,
{
    Hasher::combine_i32_4::<Ts0>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_2<T: Copy, Ts0: Copy>(vs: T) -> usize
where
    Hasher: Add<T, Ts0>,
{
    Hasher::combine::<T, Ts0>(vs)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_i32_4<Ts0: Copy>(vs: Ts0, vs_2: *const i32, vs_3: *const i32) -> usize
where
    Hasher: Add<Ts0, Ts0>,
{
    Hasher::combine_i32_i32::<Ts0>(vs, vs_2, vs_3)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_i32<Ts0: Copy, Ts2: Copy>(vs: Ts0, vs_2: *const i32, vs_3: *const Ts2) -> usize
where
    Ts0: HashValueWithId,
    Hasher: Add<Ts2, Ts2>,
{
    Hasher::combine_i32_3::<Ts0, Ts2>(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_3<Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy>(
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
pub unsafe fn hash_combine_6<Ts0: Copy, Ts1: Copy, Ts2: Copy>(vs: Ts0, vs_2: Ts1, vs_3: Ts2) -> usize
where
    Hasher: Add<Ts0, Ts0> + Add<Ts1, Ts1> + Add<Ts2, Ts2>,
{
    Hasher::combine_3::<Ts0, Ts1, Ts2>(vs, vs_2, vs_3)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_i32_3<Ts0: Copy>(vs: Ts0, vs_2: i32) -> usize
where
    Ts0: HashValueWithId,
{
    Hasher::combine_i32_5::<Ts0>(vs, vs_2)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_u8<Ts1: Copy>(vs: MemoryAccessKind, vs_2: *const Ts1, vs_3: *const u8) -> usize
where
    Ts1: HashValueWithId,
{
    Hasher::combine_u8::<Ts1>(vs, vs_2, vs_3)
}

/// TODO(clemensb): Switch users to {Hasher{}.add_range(first, last).hash()}.
#[inline(always)]
pub unsafe fn hash_range<T: Copy>(first: *mut T, last: *mut T) -> usize
where
    T: HashValueWithId,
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

impl BitEqualToF32 {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call(self, lhs: f32, rhs: f32) -> bool {
        bit_cast::<f32, u32>(&raw const lhs) == bit_cast::<f32, u32>(&raw const rhs)
    }
}

impl BitHashF32 {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call(self, v: f32) -> usize {
        let h = rt::room!(hash<u32>);
        h.call(bit_cast::<f32, u32>(&raw const v))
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
        bit_cast::<f64, usize>(&raw const lhs) == bit_cast::<f64, usize>(&raw const rhs)
    }
}

impl BitHashF64 {
    #[inline(always)]
    pub unsafe fn call(self, v: f64) -> usize {
        let h = rt::room!(hash<usize>);
        h.call(bit_cast::<f64, usize>(&raw const v))
    }
}
