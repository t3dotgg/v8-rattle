// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::include::v8_internal::TagRange;
use crate::lib::iterator::{Begin_2, End_2, __wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::span::{span, span_2};
use crate::lib::tuple::tuple_2;
use crate::lib::utility::pair;
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags;
use crate::src::base::flags::Flags;
use crate::src::base::macros::bit_cast;
use crate::src::common::globals::{BranchHint, LanguageMode, MaybeAssignedFlag, SilenceNanMode, TypedArrayAccessMode};
use crate::src::compiler::common_operator;
use crate::src::compiler::common_operator::BranchSemantics;
use crate::third_party::rapidhash_v8::rapidhash::rapid_mix;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Symbol;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::hashing_unittest::Foo;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::codegen::bailout_reason::AbortReason;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
use crate::src::common::operation::Operation;
#[cfg(feature = "v8")]
use crate::src::compiler::common_operator::RelocatablePtrConstantInfoType;
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::CompilationDependencyKind;
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::globals::MemoryAccessKind;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{AccessMode, MapRef, ObjectRef, OptionalRef};
#[cfg(feature = "v8")]
use crate::src::compiler::linkage::CallDescriptorFlag;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::opcodes::IrOpcodeValue;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::CheckMapsFlag;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::use_info::{IdentifyZeros, Truncation, TruncationKind, TypeCheckKind};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, SubtypeCheckExactness};
#[cfg(feature = "v8")]
use crate::src::copies::base::hashing::{
    hash_value_node, hash_value_v_abort_reason, hash_value_v_access_mode, hash_value_v_assert_condition,
    hash_value_v_branch_hint, hash_value_v_branch_semantics,
    hash_value_v_builtin_string_prototype_char_code_or_code_point_at_mode, hash_value_v_canonical_type_index,
    hash_value_v_canonical_value_type, hash_value_v_check_for_null, hash_value_v_check_type,
    hash_value_v_compilation_dependency_kind, hash_value_v_context_cell_state, hash_value_v_deoptimize_reason,
    hash_value_v_elements_kind, hash_value_v_float64, hash_value_v_float64_round_kind, hash_value_v_function_id,
    hash_value_v_identify_zeros, hash_value_v_ieee754_function, hash_value_v_ieee754_function_2,
    hash_value_v_ir_opcode_value, hash_value_v_is_array_length, hash_value_v_literal_flag, hash_value_v_load_type,
    hash_value_v_maybe_assigned_flag, hash_value_v_module_type_index, hash_value_v_number_conversion_mode,
    hash_value_v_object_conversion, hash_value_v_operation, hash_value_v_optional_map_ref,
    hash_value_v_property_constness, hash_value_v_relocatable_ptr_constant_info_type, hash_value_v_representation_kind,
    hash_value_v_silence_nan_mode, hash_value_v_string_equal_input_mode, hash_value_v_subtype_check_exactness,
    hash_value_v_truncation_kind, hash_value_v_type_check_kind, hash_value_v_typed_array_access_mode,
    hash_value_v_value_type, hash_value_value_node,
};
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
use crate::src::runtime::runtime::FunctionId;
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::Float64;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types;
#[cfg(feature = "v8")]
use crate::src::wasm::struct_types::StructType;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;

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
        T: HashValue,
    {
        Self::add_hash(this, hash::<T> { _empty: 0, _of: std::marker::PhantomData }.call(t))
    }

    #[inline]
    pub unsafe fn add_2<T: Copy, U: Copy>(this: *mut Self, t: T) -> *mut Self
    where
        T: HashValue_2<U>,
    {
        Self::add_hash(this, hash::<T> { _empty: 0, _of: std::marker::PhantomData }.call_2::<U>(t))
    }

    #[inline]
    pub unsafe fn add_span<T: Copy, U: Copy, const N: usize>(this: *mut Self, t: T) -> *mut Self
    where
        T: HashValue_3<U, N>,
    {
        Self::add_hash(this, hash::<T> { _empty: 0, _of: std::marker::PhantomData }.call_span::<U, N>(t))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_i32_span_3<const N: usize>(this: *mut Self, t: span_2<i32, N>) -> *mut Self {
        Self::add_hash(this, hash::<span_2<i32, N>> { _empty: 0, _of: std::marker::PhantomData }.call_i32_span(t))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_u8_span_3<const N: usize>(this: *mut Self, t: span_2<u8, N>) -> *mut Self {
        Self::add_hash(this, hash::<span_2<u8, N>> { _empty: 0, _of: std::marker::PhantomData }.call_u8_span(t))
    }

    #[inline]
    pub unsafe fn add_3<T: Copy>(this: *mut Self, t: *const T) -> *mut Self
    where
        *const T: common_operator::HashValue,
    {
        Self::add_hash(this, hash::<T> { _empty: 0, _of: std::marker::PhantomData }.call_4(t))
    }

    #[inline]
    pub unsafe fn add_flags<T: Copy>(this: *mut Self, t: Flags<T, u8, u8>) -> *mut Self {
        Self::add_hash(this, hash::<Flags<T, u8, u8>> { _empty: 0, _of: std::marker::PhantomData }.call_5(t))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn add_4<T: Copy>(this: *mut Self, t: *const T) -> *mut Self {
        Self::add_hash(this, hash::<T> { _empty: 0, _of: std::marker::PhantomData }.call_7(t))
    }

    /// Hash a range of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range_with_last<T: Copy>(this: *mut Self, mut first: *mut T, last: *mut T) -> *mut Self
    where
        T: HashValue,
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
        T: HashValue,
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
    pub unsafe fn add_range_with_last_ptr___wrap_iter<T: Copy>(
        this: *mut Self,
        mut first: __wrap_iter<*mut T>,
        last: __wrap_iter<*mut T>,
    ) -> *mut Self
    where
        T: HashValue,
    {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter::<T>(first, last) {
            Self::add::<T>(this, *first.deref());
            __wrap_iter::<*mut T>::inc_2(&raw mut first);
        }
        this
    }

    /// Hash a collection of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range<C: Copy, T: Copy>(this: *mut Self, collection: C) -> *mut Self
    where
        Self: AddRange<T, *const T>,
        C: Begin_2<T> + End_2<T>,
    {
        <Self as AddRange<T, *const T>>::add_range(
            this,
            <C as Begin_2<T>>::begin(collection),
            <C as End_2<T>>::end(collection),
        )
    }

    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn combine_usize_ptr_2<T0: Copy>(ts: T0, ts_2: *mut usize, ts_3: *const usize) -> usize
    where
        T0: HashValue,
    {
        let mut hasher = Self::new();
        Self::add::<T0>(&raw mut hasher, ts);
        Self::add_2::<*mut usize, usize>(&raw mut hasher, ts_2);
        Self::add::<usize>(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_ptr<T0: Copy, T1: Copy, T: Copy>(ts: T0, ts_2: *const T1) -> usize
    where
        T0: HashValue_2<T>,
        *const T1: common_operator::HashValue,
    {
        let mut hasher = Self::new();
        Self::add_2::<T0, T>(&raw mut hasher, ts);
        Self::add_3::<T1>(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_3<T0: Copy, T1: Copy, T: Copy>(ts: T0, ts_2: *const T1) -> usize
    where
        T0: HashValue_2<T>,
        T1: HashValue,
    {
        let mut hasher = Self::new();
        Self::add_2::<T0, T>(&raw mut hasher, ts);
        Self::add::<T1>(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32<T1: Copy>(ts: i32, ts_2: *const T1) -> usize
    where
        T1: HashValue,
    {
        let mut hasher = Self::new();
        Self::add_i32(&raw mut hasher, ts);
        Self::add::<T1>(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_2<T0: Copy, T1: Copy, T2: Copy, T: Copy>(ts: T0, ts_2: *const T1, ts_3: *const T2) -> usize
    where
        T0: HashValue,
        T1: HashValue,
        T2: HashValue_2<T>,
    {
        let mut hasher = Self::new();
        Self::add::<T0>(&raw mut hasher, ts);
        Self::add::<T1>(&raw mut hasher, *ts_2);
        Self::add_2::<T2, T>(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine<T0: Copy, T: Copy, const N: usize>(ts: T0) -> usize
    where
        T0: HashValue_3<T, N>,
    {
        let mut hasher = Self::new();
        Self::add_span::<T0, T, N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn combine_i32_span_3<const N: usize>(ts: span_2<i32, N>) -> usize {
        let mut hasher = Self::new();
        Self::add_i32_span_3::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn combine_u8_4<const N: usize>(ts: span_2<u8, N>) -> usize {
        let mut hasher = Self::new();
        Self::add_u8_span_3::<N>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_4<T0: Copy, T1: Copy, T: Copy>(ts: T0, ts_2: *const T1) -> usize
    where
        T0: HashValue,
        T1: HashValue_2<T>,
    {
        let mut hasher = Self::new();
        Self::add::<T0>(&raw mut hasher, ts);
        Self::add_2::<T1, T>(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_3<T0: Copy>(ts: T0, ts_2: *const i32) -> usize
    where
        T0: HashValue,
    {
        let mut hasher = Self::new();
        Self::add::<T0>(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_5<T0: Copy, T1: Copy>(ts: T0, ts_2: *const T1) -> usize
    where
        T0: HashValue,
        T1: HashValue,
    {
        let mut hasher = Self::new();
        Self::add::<T0>(&raw mut hasher, ts);
        Self::add::<T1>(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_7<T0: Copy>(ts: T0) -> usize
    where
        T0: HashValue,
    {
        let mut hasher = Self::new();
        Self::add::<T0>(&raw mut hasher, ts);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_ptr<T: Copy>(ts: *mut T, ts_2: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::add_2::<*mut T, T>(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_ptr_2<T1: Copy, T: Copy>(ts: usize, ts_2: *const T1) -> usize
    where
        T1: HashValue_2<T>,
    {
        let mut hasher: Self = Self::new();
        Self::add::<usize>(&raw mut hasher, ts);
        Self::add_2::<T1, T>(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_2<T0: Copy, T2: Copy>(ts: T0, ts_2: *const i32, ts_3: *const T2) -> usize
    where
        T0: HashValue,
        T2: HashValue,
    {
        let mut hasher = Self::new();
        Self::add::<T0>(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        Self::add::<T2>(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_usize<T1: Copy, T2: Copy>(ts: usize, ts_2: *const T1, ts_3: *const T2) -> usize
    where
        T1: HashValue,
        T2: HashValue,
    {
        let mut hasher = Self::new();
        Self::add::<usize>(&raw mut hasher, ts);
        Self::add::<T1>(&raw mut hasher, *ts_2);
        Self::add::<T2>(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_usize_2<T1: Copy>(ts: usize, ts_2: *const T1, ts_3: *const usize, ts_4: *const usize) -> usize
    where
        T1: HashValue,
    {
        let mut hasher = Self::new();
        Self::add::<usize>(&raw mut hasher, ts);
        Self::add::<T1>(&raw mut hasher, *ts_2);
        Self::add::<usize>(&raw mut hasher, *ts_3);
        Self::add::<usize>(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn combine_6<T0: Copy, T1: Copy>(ts: T0, ts_2: T1) -> usize
    where
        T0: HashValue,
        T1: HashValue,
    {
        let mut hasher = Self::new();
        Self::add::<T0>(&raw mut hasher, ts);
        Self::add::<T1>(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn combine_i32_4<T0: Copy>(ts: T0, ts_2: i32) -> usize
    where
        T0: HashValue,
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
        T1: HashValue,
    {
        let mut hasher = Self::new();
        Self::add::<MemoryAccessKind>(&raw mut hasher, ts);
        Self::add::<T1>(&raw mut hasher, *ts_2);
        Self::add_u8(&raw mut hasher, *ts_3);
        hasher.hash()
    }
}

pub trait AddRange<T, Iterator_>: Sized {
    unsafe fn add_range(this: *mut Hasher, first: Iterator_, last: Iterator_) -> *mut Hasher;
}

#[cfg(feature = "v8")]
impl AddRange<bool, *const bool> for Hasher {
    #[inline(always)]
    unsafe fn add_range(this: *mut Self, first: *const bool, last: *const bool) -> *mut Self {
        Hasher::add_range_with_last_bool(this, first, last)
    }
}

#[cfg(feature = "v8")]
impl AddRange<ValueType, *const ValueType> for Hasher {
    #[inline(always)]
    unsafe fn add_range(this: *mut Self, first: *const ValueType, last: *const ValueType) -> *mut Self {
        Hasher::add_range_with_last_value_type(this, first, last)
    }
}

pub trait Combine<T0, T, U, T3, T1, T2>: Sized {
    unsafe fn combine(ts: T0, ts_2: T, ts_3: U, ts_4: *const T3) -> usize;
}

pub trait Combine_2<T0, T1, T2>: Sized {
    unsafe fn combine(ts: T0, ts_2: *const T1, ts_3: *const T2) -> usize;
}

pub trait Combine_3<T0, T1, T2, T3>: Sized {
    unsafe fn combine(ts: T0, ts_2: *const T1, ts_3: *const T2, ts_4: *const T3, ts_5: *const T2) -> usize;
}

#[cfg(feature = "v8")]
impl Combine<i32, *const *const StructType, *const bool, CheckForNull, *const StructType, bool> for Hasher {
    #[inline(always)]
    unsafe fn combine(ts: i32, ts_2: *const *const StructType, ts_3: *const bool, ts_4: *const CheckForNull) -> usize {
        Hasher::combine_struct_type(ts, ts_2, ts_3, ts_4)
    }
}

#[cfg(feature = "v8")]
impl Combine_2<*mut usize, *mut usize, usize> for Hasher {
    #[inline(always)]
    unsafe fn combine(ts: *mut usize, ts_2: *const *mut usize, ts_3: *const usize) -> usize {
        Hasher::combine_usize_ptr_usize(ts, ts_2, ts_3)
    }
}

#[cfg(feature = "v8")]
impl Combine_2<*mut usize, LanguageMode, usize> for Hasher {
    #[inline(always)]
    unsafe fn combine(ts: *mut usize, ts_2: *const LanguageMode, ts_3: *const usize) -> usize {
        Hasher::combine_language_mode(ts, ts_2, ts_3)
    }
}

#[cfg(feature = "v8")]
impl Combine_3<usize, u32, i32, i32> for Hasher {
    #[inline(always)]
    unsafe fn combine(ts: usize, ts_2: *const u32, ts_3: *const i32, ts_4: *const i32, ts_5: *const i32) -> usize {
        Hasher::combine_u32_i32(ts, ts_2, ts_3, ts_4, ts_5)
    }
}

impl<T1: Copy, T2: Copy> Combine_2<usize, T1, T2> for Hasher
where
    T1: HashValue,
    T2: HashValue,
{
    #[inline(always)]
    unsafe fn combine(ts: usize, ts_2: *const T1, ts_3: *const T2) -> usize {
        Hasher::combine_usize::<T1, T2>(ts, ts_2, ts_3)
    }
}

impl<T1: Copy> Combine<usize, *const T1, *const usize, usize, T1, usize> for Hasher
where
    T1: HashValue,
{
    #[inline(always)]
    unsafe fn combine(ts: usize, ts_2: *const T1, ts_3: *const usize, ts_4: *const usize) -> usize {
        Hasher::combine_usize_2::<T1>(ts, ts_2, ts_3, ts_4)
    }
}

#[cfg(feature = "v8")]
impl Combine<usize, *const u32, *const IrOpcodeValue, i32, u32, IrOpcodeValue> for Hasher {
    #[inline(always)]
    unsafe fn combine(ts: usize, ts_2: *const u32, ts_3: *const IrOpcodeValue, ts_4: *const i32) -> usize {
        Hasher::combine_u32_ir_opcode_value(ts, ts_2, ts_3, ts_4)
    }
}

#[cfg(feature = "v8")]
impl Combine<usize, *const usize, *const usize, i32, usize, usize> for Hasher {
    #[inline(always)]
    unsafe fn combine(ts: usize, ts_2: *const usize, ts_3: *const usize, ts_4: *const i32) -> usize {
        Hasher::combine_usize_usize_usize(ts, ts_2, ts_3, ts_4)
    }
}

#[cfg(feature = "v8")]
impl Combine<MachineRepresentation, Truncation, TypeCheckKind, FeedbackSource, Truncation, TypeCheckKind> for Hasher {
    #[inline(always)]
    unsafe fn combine(
        ts: MachineRepresentation,
        ts_2: Truncation,
        ts_3: TypeCheckKind,
        ts_4: *const FeedbackSource,
    ) -> usize {
        Hasher::combine_truncation(ts, ts_2, ts_3, ts_4)
    }
}

#[cfg(feature = "v8")]
impl Combine<BranchSemantics, *const usize, *const usize, i32, usize, usize> for Hasher {
    #[inline(always)]
    unsafe fn combine(ts: BranchSemantics, ts_2: *const usize, ts_3: *const usize, ts_4: *const i32) -> usize {
        Hasher::combine_usize_branch_semantics(ts, ts_2, ts_3, ts_4)
    }
}

#[cfg(feature = "v8")]
impl Combine_3<*mut NativeModule, i32, *mut usize, usize> for Hasher {
    #[inline(always)]
    unsafe fn combine(
        ts: *mut NativeModule,
        ts_2: *const i32,
        ts_3: *const *mut usize,
        ts_4: *const usize,
        ts_5: *const *mut usize,
    ) -> usize {
        Hasher::combine_i32_usize(ts, ts_2, ts_3, ts_4, ts_5)
    }
}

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

pub trait HashValue: Sized {
    unsafe fn hash_value(id: Self) -> usize;
}

#[inline(always)]
pub unsafe fn hash_value(v: bool) -> usize { v as usize }

impl HashValue for bool {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value(v) }
}

#[inline(always)]
pub unsafe fn hash_value_u8(v: u8) -> usize { v as usize }

/// NOLINT(runtime/int)
#[inline(always)]
pub unsafe fn hash_value_u16(v: u16) -> usize {
    // NOLINT(runtime/int)
    v as usize
}

impl HashValue for u16 {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_u16(v) }
}

#[inline(always)]
pub unsafe fn hash_value_u32(v: u32) -> usize { hash32(v) as usize }

impl HashValue for u32 {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_u32(v) }
}

#[inline(always)]
pub unsafe fn hash_value_usize(v: usize) -> usize {
    // NOLINT(runtime/int)
    hash64(v)
}

impl HashValue for usize {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> Self { hash_value_usize(v) }
}

#[inline(always)]
pub unsafe fn hash_value_u64(v: u64) -> usize {
    // NOLINT(runtime/int)
    hash64(v as usize)
}

impl HashValue for u64 {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_u64(v) }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_value_i8(v: i8) -> usize { hash_value_u8(bit_cast::<i8, u8>(&raw const v)) }

#[cfg(feature = "v8")]
impl HashValue for i8 {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_i8(v) }
}

/// NOLINT(runtime/int)
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_i16(v: i16) -> usize {
    // NOLINT(runtime/int)
    hash_value_u16(bit_cast::<i16, u16>(&raw const v))
}

#[cfg(feature = "unittests")]
impl HashValue for i16 {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_i16(v) }
}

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

impl HashValue for isize {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_isize(v) }
}

/// NOLINT(runtime/int)
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_i64(v: i64) -> usize {
    // NOLINT(runtime/int)
    hash_value_u64(bit_cast::<i64, u64>(&raw const v))
}

#[cfg(feature = "unittests")]
impl HashValue for i64 {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_i64(v) }
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_f32(v: f32) -> usize {
    // 0 and -0 both hash to zero.
    if v != 0.0 { hash_value_u32(bit_cast::<f32, u32>(&raw const v)) } else { 0 }
}

#[cfg(feature = "unittests")]
impl HashValue for f32 {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_f32(v) }
}

#[inline(always)]
pub unsafe fn hash_value_f64(v: f64) -> usize {
    // 0 and -0 both hash to zero.
    if v != 0.0 { hash_value_usize(bit_cast::<f64, usize>(&raw const v)) } else { 0 }
}

impl HashValue for f64 {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_f64(v) }
}

#[inline(always)]
pub unsafe fn hash_value_array<T: Copy>(v: *mut [T; 128]) -> usize
where
    T: HashValue,
{
    (*Hasher::add_range_with_last::<T>(&mut Hasher::new(), v as *mut T, (v as *mut T).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span_const_128<T: Copy>(v: span_2<T, 128, *const T>) -> usize
where
    T: HashValue,
{
    (*Hasher::add_range_with_last_wrap_iter::<T>(&mut Hasher::new(), v.begin(), v.end_2())).hash()
}

pub trait HashValue_3<T, const N: usize>: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

#[inline(always)]
pub unsafe fn hash_value_span_const_18446744073709551615<T: Copy>(v: span<T, *const T>) -> usize
where
    T: HashValue,
{
    (*Hasher::add_range_with_last_wrap_iter::<T>(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span<T: Copy, const N: usize>(v: span_2<T, N>) -> usize
where
    T: HashValue,
{
    (*Hasher::add_range_with_last_ptr___wrap_iter::<T>(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span_18446744073709551615<T: Copy>(v: span<T>) -> usize
where
    T: HashValue,
{
    (*Hasher::add_range_with_last_ptr___wrap_iter::<T>(&mut Hasher::new(), v.begin(), v.end_2())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_span_i32<const N: usize>(v: span_2<i32, N>) -> usize {
    (*Hasher::add_range_with_last_i32_ptr___wrap_iter_2(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn hash_value_span_u8<const N: usize>(v: span_2<u8, N>) -> usize {
    (*Hasher::add_range_with_last_u8_ptr___wrap_iter(&mut Hasher::new(), v.begin(), v.end())).hash()
}

impl<T: Copy> HashValue_3<T, 128> for span_2<T, 128, *const T>
where
    T: HashValue,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span_const_128::<T>(v) }
}

impl<T: Copy> HashValue_3<T, { usize::MAX }> for span<T, *const T>
where
    T: HashValue,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span_const_18446744073709551615::<T>(v) }
}

impl<T: Copy, const N: usize> HashValue_3<T, N> for span_2<T, N>
where
    T: HashValue,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span::<T, N>(v) }
}

impl<T: Copy> HashValue_3<T, { usize::MAX }> for span<T>
where
    T: HashValue,
{
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_span_18446744073709551615::<T>(v) }
}

#[inline(always)]
pub unsafe fn hash_value_v_const<T: Copy>(v: *const T) -> usize { hash_value_usize(v as usize) }

pub trait HashValue_2<T>: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

#[inline(always)]
pub unsafe fn hash_value_v<T: Copy>(v: *mut T) -> usize { hash_value_usize(v as usize) }

impl<T: Copy> HashValue_2<T> for *const T {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_const::<T>(v) }
}

impl<T: Copy> HashValue_2<T> for *mut T {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v::<T>(v) }
}

pub trait HashValue_4<TagType, UnderlyingType>: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

#[cfg(feature = "v8")]
impl HashValue_4<*mut Node, usize> for *const pair<*mut Node, usize> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_node(v) }
}

#[cfg(feature = "v8")]
impl HashValue_4<*mut ValueNode, i32> for *const tuple_2<*mut ValueNode, i32> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_value_node(v) }
}

#[inline(always)]
pub unsafe fn hash_value_v_2<T: Copy>(v: T) -> usize
where
    T: HashValue,
{
    <T as HashValue>::hash_value(v)
}

#[cfg(feature = "v8")]
impl HashValue_2<Operation> for Operation {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_operation(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<AbortReason> for AbortReason {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_abort_reason(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<BranchHint> for BranchHint {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_branch_hint(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<ContextCellState> for ContextCellState {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_context_cell_state(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<DeoptimizeReason> for DeoptimizeReason {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_deoptimize_reason(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<ElementsKind> for ElementsKind {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_elements_kind(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<MaybeAssignedFlag> for MaybeAssignedFlag {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_maybe_assigned_flag(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<ObjectConversion> for ObjectConversion {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_object_conversion(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<PropertyConstness> for PropertyConstness {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_property_constness(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<RepresentationKind> for RepresentationKind {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_representation_kind(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<FunctionId> for FunctionId {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_function_id(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<SilenceNanMode> for SilenceNanMode {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_silence_nan_mode(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<TypedArrayAccessMode> for TypedArrayAccessMode {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_typed_array_access_mode(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<CompilationDependencyKind> for CompilationDependencyKind {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_compilation_dependency_kind(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<AccessMode> for AccessMode {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_access_mode(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<BranchSemantics> for BranchSemantics {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_branch_semantics(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<CheckForNull> for CheckForNull {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_check_for_null(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<IdentifyZeros> for IdentifyZeros {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_identify_zeros(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<IrOpcodeValue> for IrOpcodeValue {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_ir_opcode_value(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<RelocatablePtrConstantInfoType> for RelocatablePtrConstantInfoType {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_relocatable_ptr_constant_info_type(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<SubtypeCheckExactness> for SubtypeCheckExactness {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_subtype_check_exactness(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<TruncationKind> for TruncationKind {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_truncation_kind(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<TypeCheckKind> for TypeCheckKind {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_type_check_kind(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<LiteralFlag> for LiteralFlag {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_literal_flag(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<AssertCondition> for AssertCondition {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_assert_condition(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<BuiltinStringPrototypeCharCodeOrCodePointAtMode> for BuiltinStringPrototypeCharCodeOrCodePointAtMode {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_builtin_string_prototype_char_code_or_code_point_at_mode(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<CheckType> for CheckType {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_check_type(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<Float64Ieee754BinaryIeee754Function> for Float64Ieee754BinaryIeee754Function {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_ieee754_function(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<Float64Ieee754UnaryIeee754Function> for Float64Ieee754UnaryIeee754Function {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_ieee754_function_2(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<Float64RoundKind> for Float64RoundKind {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_float64_round_kind(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<IsArrayLength> for IsArrayLength {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_is_array_length(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<LoadType> for LoadType {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_load_type(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<NumberConversionMode> for NumberConversionMode {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_number_conversion_mode(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<StringEqualInputMode> for StringEqualInputMode {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_string_equal_input_mode(v) }
}

/// Provide a hash_value function for each T with a hash_value member function.
#[inline(always)]
pub unsafe fn hash_value_v_tag_range(v: TagRange) -> usize { v.hash_value() }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_value_v_3<T: Copy>(v: *const T) -> usize { ObjectRef::hash_value(v as *const ObjectRef) }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_value_v_4<T: Copy>(v: *const T) -> usize
where
    T: canonical_types::HashValue,
{
    <T as canonical_types::HashValue>::hash_value(v)
}

#[cfg(feature = "v8")]
impl HashValue_2<Float64> for Float64 {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_float64(v) }
}

impl HashValue_2<TagRange> for TagRange {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_tag_range(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<OptionalRef<MapRef>> for OptionalRef<MapRef> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_optional_map_ref(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<CanonicalTypeIndex> for CanonicalTypeIndex {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_canonical_type_index(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<CanonicalValueType> for CanonicalValueType {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_canonical_value_type(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<ModuleTypeIndex> for ModuleTypeIndex {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_module_type_index(v) }
}

#[cfg(feature = "v8")]
impl HashValue_2<ValueType> for ValueType {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value_v_value_type(v) }
}

/// Define base::hash to call the hash_value function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash<A0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<A0>,
}

pub type HashI32I8 = hash<pair<i32, i8>>;

pub type HashI32I32 = hash<pair<i32, i32>>;

pub type HashIsizeI8 = hash<pair<isize, i8>>;

#[cfg(feature = "torque_base")]
pub type HashUsizeSymbol = hash<pair<usize, *mut Symbol>>;

#[cfg(feature = "v8")]
pub type HashNode = hash<pair<*mut Node, usize>>;

pub type HashF64Const = hash<span<f64, *const f64>>;

pub type HashF32Const = hash<span<f32, *const f32>>;

pub type HashI32Const = hash<span<i32, *const i32>>;

pub type HashI64Const = hash<span<i64, *const i64>>;

pub type HashIsizeConst = hash<span<isize, *const isize>>;

pub type HashI16Const = hash<span<i16, *const i16>>;

pub type HashI8Const = hash<span<i8, *const i8>>;

pub type HashU8Const = hash<span<u8, *const u8>>;

pub type HashU32Const = hash<span<u32, *const u32>>;

pub type HashU64Const = hash<span<u64, *const u64>>;

pub type HashUsizeConst = hash<span<usize, *const usize>>;

pub type HashU16Const = hash<span<u16, *const u16>>;

#[cfg(feature = "unittests")]
pub type HashFoo = hash<span<Foo, *const Foo>>;

pub type HashF64_0 = hash<span_2<f64, 0>>;

pub type HashF64_128 = hash<span_2<f64, 128>>;

pub type HashF32_0 = hash<span_2<f32, 0>>;

pub type HashF32_128 = hash<span_2<f32, 128>>;

pub type HashI32_0 = hash<span_2<i32, 0>>;

pub type HashI32_128 = hash<span_2<i32, 128>>;

pub type HashI64_0 = hash<span_2<i64, 0>>;

pub type HashI64_128 = hash<span_2<i64, 128>>;

pub type HashIsize0 = hash<span_2<isize, 0>>;

pub type HashIsize128 = hash<span_2<isize, 128>>;

pub type HashI16_0 = hash<span_2<i16, 0>>;

pub type HashI16_128 = hash<span_2<i16, 128>>;

pub type HashI8_0 = hash<span_2<i8, 0>>;

pub type HashI8_128 = hash<span_2<i8, 128>>;

pub type HashU8_0 = hash<span_2<u8, 0>>;

pub type HashU8_128 = hash<span_2<u8, 128>>;

pub type HashU32_0 = hash<span_2<u32, 0>>;

pub type HashU32_128 = hash<span_2<u32, 128>>;

pub type HashU64_0 = hash<span_2<u64, 0>>;

pub type HashU64_128 = hash<span_2<u64, 128>>;

pub type HashUsize0 = hash<span_2<usize, 0>>;

pub type HashUsize128 = hash<span_2<usize, 128>>;

pub type HashU16_0 = hash<span_2<u16, 0>>;

pub type HashU16_128 = hash<span_2<u16, 128>>;

#[cfg(feature = "v8")]
pub type HashValueNode = hash<tuple_2<*mut ValueNode, i32>>;

#[cfg(feature = "v8")]
pub type HashCallDescriptorFlag = hash<Flags<CallDescriptorFlag, u32>>;

#[cfg(feature = "v8")]
pub type HashCheckMapsFlag = hash<Flags<CheckMapsFlag, u8>>;

#[cfg(feature = "v8")]
pub type HashSharedFlagTag = hash<StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type HashLazyDeoptOnThrowTag = hash<StrongAlias<LazyDeoptOnThrowTag, bool>>;

#[cfg(feature = "v8")]
pub type HashWord32 = hash<V<WordWithBits<32>>>;

impl<A0: Copy> hash<A0> {
    #[inline(always)]
    pub unsafe fn call(self, v: A0) -> usize
    where
        A0: HashValue,
    {
        <A0 as HashValue>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_2<T: Copy>(self, v: A0) -> usize
    where
        A0: HashValue_2<T>,
    {
        <A0 as HashValue_2<T>>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_3<T: Copy, U: Copy>(self, v: *const A0) -> usize
    where
        *const A0: HashValue_4<T, U>,
    {
        <*const A0 as HashValue_4<T, U>>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_span<T: Copy, const N: usize>(self, v: A0) -> usize
    where
        A0: HashValue_3<T, N>,
    {
        <A0 as HashValue_3<T, N>>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_4(self, v: *const A0) -> usize
    where
        *const A0: common_operator::HashValue,
    {
        <*const A0 as common_operator::HashValue>::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_6(self, v: *const A0) -> usize
    where
        A0: common_operator::HashValue_2,
    {
        <A0 as common_operator::HashValue_2>::hash_value(*v)
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call_7(self, v: *const A0) -> usize { hash_value_v_3::<A0>(v) }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call_8(self, v: *const A0) -> usize
    where
        A0: canonical_types::HashValue,
    {
        hash_value_v_4::<A0>(v)
    }
}

impl<const N: usize> hash<span_2<i32, N>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn call_i32_span(self, v: span_2<i32, N>) -> usize { hash_value_span_i32::<N>(v) }
}

impl<const N: usize> hash<span_2<u8, N>> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn call_u8_span(self, v: span_2<u8, N>) -> usize { hash_value_span_u8::<N>(v) }
}

impl<T: Copy, U: Copy> hash<Flags<T, U, U>> {
    #[inline(always)]
    pub unsafe fn call_5(self, v: Flags<T, U, U>) -> usize
    where
        Flags<T, U, U>: flags::HashValue,
    {
        <Flags<T, U, U> as flags::HashValue>::hash_value(v)
    }
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine_usize<Ts0: Copy>(vs: Ts0, vs_2: *mut usize, vs_3: *const usize) -> usize
where
    Ts0: HashValue,
{
    Hasher::combine_usize_ptr_2::<Ts0>(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_ptr<Ts0: Copy, Ts1: Copy, T: Copy>(vs: Ts0, vs_2: *const Ts1) -> usize
where
    Ts0: HashValue_2<T>,
    *const Ts1: common_operator::HashValue,
{
    Hasher::combine_ptr::<Ts0, Ts1, T>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_7<Ts0: Copy, Ts1: Copy, T: Copy>(vs: Ts0, vs_2: *const Ts1) -> usize
where
    Ts0: HashValue_2<T>,
    Ts1: HashValue,
{
    Hasher::combine_3::<Ts0, Ts1, T>(vs, vs_2)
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
pub unsafe fn hash_combine_i32_4<Ts1: Copy>(vs: i32, vs_2: *const Ts1) -> usize
where
    Ts1: HashValue,
{
    Hasher::combine_i32::<Ts1>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_5<Ts0: Copy, Ts1: Copy, Ts2: Copy, T: Copy>(
    vs: Ts0,
    vs_2: *const Ts1,
    vs_3: *const Ts2,
) -> usize
where
    Ts0: HashValue,
    Ts1: HashValue,
    Ts2: HashValue_2<T>,
{
    Hasher::combine_2::<Ts0, Ts1, Ts2, T>(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_8<Ts0: Copy, Ts1: Copy, T: Copy>(vs: Ts0, vs_2: *const Ts1) -> usize
where
    Ts0: HashValue,
    Ts1: HashValue_2<T>,
{
    Hasher::combine_4::<Ts0, Ts1, T>(vs, vs_2)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_i32_2<Ts0: Copy>(vs: Ts0, vs_2: *const i32) -> usize
where
    Ts0: HashValue,
{
    Hasher::combine_i32_3::<Ts0>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_9<Ts0: Copy, Ts1: Copy>(vs: Ts0, vs_2: *const Ts1) -> usize
where
    Ts0: HashValue,
    Ts1: HashValue,
{
    Hasher::combine_5::<Ts0, Ts1>(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_2<Ts0: Copy>(vs: Ts0) -> usize
where
    Ts0: HashValue,
{
    Hasher::combine_7::<Ts0>(vs)
}

#[inline(always)]
pub unsafe fn hash_combine_6<Ts0: Copy, Ts1: Copy, Ts2: Copy>(vs: Ts0, vs_2: *const Ts1, vs_3: *const Ts2) -> usize
where
    Hasher: Combine_2<Ts0, Ts1, Ts2>,
{
    <Hasher as Combine_2<Ts0, Ts1, Ts2>>::combine(vs, vs_2, vs_3)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_i32<Ts0: Copy, Ts2: Copy>(vs: Ts0, vs_2: *const i32, vs_3: *const Ts2) -> usize
where
    Ts0: HashValue,
    Ts2: HashValue,
{
    Hasher::combine_i32_2::<Ts0, Ts2>(vs, vs_2, vs_3)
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
    Hasher: Combine_3<Ts0, Ts1, Ts2, Ts3>,
{
    <Hasher as Combine_3<Ts0, Ts1, Ts2, Ts3>>::combine(vs, vs_2, vs_3, vs_4, vs_5)
}

#[inline(always)]
pub unsafe fn hash_combine<Ts0: Copy, Ts1: Copy>(vs: Ts0, vs_2: Ts1) -> usize
where
    Ts0: HashValue,
    Ts1: HashValue,
{
    Hasher::combine_6::<Ts0, Ts1>(vs, vs_2)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_i32_3<Ts0: Copy>(vs: Ts0, vs_2: i32) -> usize
where
    Ts0: HashValue,
{
    Hasher::combine_i32_4::<Ts0>(vs, vs_2)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn hash_combine_u8<Ts1: Copy>(vs: MemoryAccessKind, vs_2: *const Ts1, vs_3: *const u8) -> usize
where
    Ts1: HashValue,
{
    Hasher::combine_u8::<Ts1>(vs, vs_2, vs_3)
}

/// TODO(clemensb): Switch users to {Hasher{}.AddRange(first, last).hash()}.
#[inline(always)]
pub unsafe fn hash_range<T: Copy>(first: *mut T, last: *mut T) -> usize
where
    T: HashValue,
{
    (*Hasher::add_range_with_last::<T>(&mut Hasher::new(), first, last)).hash()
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
