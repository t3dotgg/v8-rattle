// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/representations.cc, src/compiler/turboshaft/representations.h

use std::marker::PhantomData;
use crate::include::v8_fast_api_calls::{CTypeInfo, Int64Representation, c_type_info_type};
use crate::include::v8_maybe::New;
use crate::lib::compare::strong_ordering;
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::hashing::HashValueWithId;
use crate::src::base::logging::unreachable;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::{SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2, TAGGED_SIZE_LOG2};
use crate::src::compiler::operator::OpShl;
use crate::src::compiler::turboshaft::operations::EqWithLhs;
use crate::src::compiler::turboshaft::utils::Encode;
use rt::{Place as _, Ptr, Text as _};

/// Optional register representation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeRegisterRepresentation {
    pub value: MaybeRegisterRepresentationEnum,
}

pub type MaybeRegisterRepresentationEnum = u8;
pub mod maybe_register_representation_enum {
    pub const WORD32: u8 = 0;
    pub const WORD64: u8 = 1;
    pub const FLOAT32: u8 = 2;
    pub const FLOAT64: u8 = 3;
    pub const TAGGED: u8 = 4;
    pub const COMPRESSED: u8 = 5;
    pub const SIMD128: u8 = 6;
    pub const SIMD256: u8 = 7;
    /// No register representation.
    pub const NONE: u8 = 8;
}

impl MaybeRegisterRepresentation {
    #[inline]
    pub unsafe fn with_value(value: MaybeRegisterRepresentationEnum) -> Self { Self { value } }

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::INVALID } }

    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn value(self) -> MaybeRegisterRepresentationEnum { self.value }

    #[inline]
    pub unsafe fn to_maybe_register_representation_enum(self) -> MaybeRegisterRepresentationEnum { self.value() }

    #[inline]
    pub unsafe fn word32() -> Self { Self::with_value(maybe_register_representation_enum::WORD32) }

    #[inline]
    pub unsafe fn word64() -> Self { Self::with_value(maybe_register_representation_enum::WORD64) }

    #[inline]
    // DCHECK_EQ(SYSTEM_POINTER_SIZE, 8);
    pub unsafe fn word_ptr() -> Self { Self::word64() }

    #[inline]
    pub unsafe fn float64() -> Self { Self::with_value(maybe_register_representation_enum::FLOAT64) }

    #[inline]
    pub unsafe fn tagged() -> Self { Self::with_value(maybe_register_representation_enum::TAGGED) }

    #[inline]
    pub unsafe fn simd128() -> Self { Self::with_value(maybe_register_representation_enum::SIMD128) }

    #[inline]
    pub unsafe fn none() -> Self { Self::with_value(maybe_register_representation_enum::NONE) }

    #[inline]
    pub unsafe fn is_word(self) -> bool {
        match self.to_maybe_register_representation_enum() {
            maybe_register_representation_enum::WORD32 | maybe_register_representation_enum::WORD64 => return true,
            maybe_register_representation_enum::FLOAT32
            | maybe_register_representation_enum::FLOAT64
            | maybe_register_representation_enum::TAGGED
            | maybe_register_representation_enum::COMPRESSED
            | maybe_register_representation_enum::SIMD128
            | maybe_register_representation_enum::SIMD256
            | maybe_register_representation_enum::NONE => return false,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn is_float(self) -> bool {
        match self.to_maybe_register_representation_enum() {
            maybe_register_representation_enum::FLOAT32 | maybe_register_representation_enum::FLOAT64 => return true,
            maybe_register_representation_enum::WORD32
            | maybe_register_representation_enum::WORD64
            | maybe_register_representation_enum::TAGGED
            | maybe_register_representation_enum::COMPRESSED
            | maybe_register_representation_enum::SIMD128
            | maybe_register_representation_enum::SIMD256
            | maybe_register_representation_enum::NONE => return false,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn max_unsigned_value(self) -> usize {
        match self.value() {
            0 => return u32::MAX as usize,
            1 => return usize::MAX,
            maybe_register_representation_enum::FLOAT32
            | maybe_register_representation_enum::FLOAT64
            | maybe_register_representation_enum::TAGGED
            | maybe_register_representation_enum::COMPRESSED
            | maybe_register_representation_enum::SIMD128
            | maybe_register_representation_enum::SIMD256
            | maybe_register_representation_enum::NONE => {
                unreachable!();
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn machine_representation(self) -> MachineRepresentation {
        match self.value() {
            0 => return MachineRepresentation::Word32,
            1 => return MachineRepresentation::Word64,
            2 => return MachineRepresentation::Float32,
            3 => return MachineRepresentation::Float64,
            4 => return MachineRepresentation::Tagged,
            5 => return MachineRepresentation::Compressed,
            6 => return MachineRepresentation::Simd128,
            7 => return MachineRepresentation::Simd256,
            8 => {
                unreachable!();
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn bit_width(self) -> u16 {
        match self.value() {
            0 => return 32,
            1 => return 64,
            2 => return 32,
            3 => return 64,
            4 => return SYSTEM_POINTER_SIZE as u16,
            5 => return SYSTEM_POINTER_SIZE as u16,
            6 => return 128,
            7 => return 256,
            8 => {
                unreachable!();
            }
            _ => {}
        }
        unreachable!()
    }

    pub const INVALID: MaybeRegisterRepresentationEnum = 255;
}

rt::forward!(MaybeRegisterRepresentation as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterRepresentation {
    pub base: MaybeRegisterRepresentation,
}

rt::derives!(RegisterRepresentation, base: MaybeRegisterRepresentation);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegisterRepresentationEnum {
    Word32,
    Word64,
    Float32,
    Float64,
    Tagged,
    Compressed,
    Simd128,
    Simd256,
}

impl RegisterRepresentationEnum {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Simd256 as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl RegisterRepresentation {
    #[inline]
    pub unsafe fn with_value(value: RegisterRepresentationEnum) -> Self {
        Self { base: MaybeRegisterRepresentation::with_value(value as MaybeRegisterRepresentationEnum) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: MaybeRegisterRepresentation::new() } }

    #[inline]
    pub unsafe fn with_rep(rep: MaybeRegisterRepresentation) -> Self {
        Self::with_value(RegisterRepresentationEnum::from_raw(rep.value()))
    }

    #[inline]
    pub unsafe fn to_register_representation_enum(self) -> RegisterRepresentationEnum { self.value() }

    #[inline]
    pub unsafe fn value(self) -> RegisterRepresentationEnum { RegisterRepresentationEnum::from_raw(self.base.value()) }

    #[inline]
    pub unsafe fn word32() -> Self { Self::with_value(RegisterRepresentationEnum::Word32) }

    #[inline]
    pub unsafe fn word64() -> Self { Self::with_value(RegisterRepresentationEnum::Word64) }

    /// The equivalent of intptr_t/uintptr_t: An integral type with the same size
    /// as machine pointers.
    #[inline]
    pub unsafe fn word_ptr() -> Self { Self::with_rep(MaybeRegisterRepresentation::word_ptr()) }

    #[inline]
    pub unsafe fn float32() -> Self { Self::with_value(RegisterRepresentationEnum::Float32) }

    #[inline]
    pub unsafe fn float64() -> Self { Self::with_value(RegisterRepresentationEnum::Float64) }

    /// A tagged pointer stored in a register, in the case of pointer compression
    /// it is an uncompressed pointer or a Smi.
    #[inline]
    pub unsafe fn tagged() -> Self { Self::with_value(RegisterRepresentationEnum::Tagged) }

    /// A compressed tagged pointer stored in a register, the upper 32bit are
    /// unspecified.
    #[inline]
    pub unsafe fn compressed() -> Self { Self::with_value(RegisterRepresentationEnum::Compressed) }

    #[inline]
    pub unsafe fn simd128() -> Self { Self::with_value(RegisterRepresentationEnum::Simd128) }

    #[inline]
    pub unsafe fn simd256() -> Self { Self::with_value(RegisterRepresentationEnum::Simd256) }

    #[inline]
    pub unsafe fn from_machine_representation(rep: MachineRepresentation) -> Self {
        match rep {
            MachineRepresentation::Bit
            | MachineRepresentation::Word8
            | MachineRepresentation::Word16
            | MachineRepresentation::Word32 => Self::word32(),
            MachineRepresentation::Word64 => Self::word64(),
            MachineRepresentation::TaggedSigned
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::Tagged
            | MachineRepresentation::ProtectedPointer => Self::tagged(),
            MachineRepresentation::CompressedPointer | MachineRepresentation::Compressed => Self::compressed(),
            MachineRepresentation::Float16 | MachineRepresentation::Float32 => Self::float32(),
            MachineRepresentation::Float64 => Self::float64(),
            MachineRepresentation::Simd128 => Self::simd128(),
            MachineRepresentation::Simd256 => Self::simd256(),
            MachineRepresentation::MapWord => {
                // Turboshaft does not support map packing.
                rt::dcheck!(!false);
                Self::tagged()
            }
            MachineRepresentation::TrustedPointer | MachineRepresentation::SandboxedPointer => {
                // TODO(saelo/jkummerow): This is suspicious: after resolving the
                // indirection, we have a Tagged pointer.
                Self::word_ptr()
            }
            MachineRepresentation::None | MachineRepresentation::Float16RawBits => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn from_machine_type(type_: MachineType) -> Self {
        Self::from_machine_representation(type_.representation())
    }

    #[inline]
    pub unsafe fn from_c_type_info(t: CTypeInfo, int64_repr: Int64Representation) -> Self {
        if t.get_type() == c_type_info_type::VOID || t.get_type() == c_type_info_type::POINTER {
            Self::tagged()
        } else if t.get_type() == c_type_info_type::INT64 || t.get_type() == c_type_info_type::UINT64 {
            if matches!(int64_repr, Int64Representation::BigInt) { Self::word64() } else { Self::float64() }
        } else {
            Self::from_machine_type(MachineType::TypeForCType(t))
        }
    }

    #[inline]
    pub unsafe fn map_tagged_to_word(self) -> Self {
        if self.value() == Self::tagged().to_register_representation_enum() {
            return Self::word32();
        }
        self
    }
}

#[inline(always)]
pub unsafe fn eq(a: MaybeRegisterRepresentation, b: MaybeRegisterRepresentation) -> bool { a.value() == b.value() }

#[inline(always)]
pub unsafe fn ne(a: MaybeRegisterRepresentation, b: MaybeRegisterRepresentation) -> bool { a.value() != b.value() }

#[inline(always)]
pub unsafe fn cmp(a: MaybeRegisterRepresentation, b: MaybeRegisterRepresentation) -> strong_ordering {
    let l = a.value() as i32;
    let r = b.value() as i32;
    if l < r {
        strong_ordering::LESS
    } else if l > r {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}

#[inline(always)]
pub unsafe fn hash_value(rep: MaybeRegisterRepresentation) -> usize { rep.value() as usize }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiSwitch<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

pub const MAX_VALUE: usize = 8;

impl MultiSwitch<FloatRepresentation> {
    #[inline]
    pub unsafe fn encode(rep: FloatRepresentation) -> usize {
        let value = rep.value() as usize;
        // DCHECK_LT(value, max_value);
        value
    }
}

impl MultiSwitch<RegisterRepresentation> {
    #[inline]
    pub unsafe fn encode(rep: RegisterRepresentation) -> usize {
        let value = rep.value() as usize;
        // DCHECK_LT(value, max_value);
        value
    }
}

impl MultiSwitch<WordRepresentation> {
    #[inline]
    pub unsafe fn encode(rep: WordRepresentation) -> usize {
        let value = rep.value() as usize;
        // DCHECK_LT(value, max_value);
        value
    }
}

rt::forward!(MultiSwitch<FloatRepresentation> as Encode<FloatRepresentation>: encode(rep: FloatRepresentation) -> usize = Self::encode);
rt::forward!(MultiSwitch<RegisterRepresentation> as Encode<RegisterRepresentation>: encode(rep: RegisterRepresentation) -> usize = Self::encode);
rt::forward!(MultiSwitch<WordRepresentation> as Encode<WordRepresentation>: encode(rep: WordRepresentation) -> usize = Self::encode);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordRepresentation {
    pub base: RegisterRepresentation,
}

rt::derives!(WordRepresentation, base: RegisterRepresentation);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WordRepresentationEnum {
    Word32,
    Word64,
}

impl WordRepresentationEnum {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Word64 as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl WordRepresentation {
    #[inline]
    pub unsafe fn with_value(value: WordRepresentationEnum) -> Self {
        Self { base: RegisterRepresentation::with_value(RegisterRepresentationEnum::from_raw(value as u8)) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: RegisterRepresentation::new() } }

    #[inline]
    // DCHECK(rep.is_word());
    pub unsafe fn with_rep(rep: RegisterRepresentation) -> Self {
        Self::with_value(WordRepresentationEnum::from_raw(rep.value() as u8))
    }

    #[inline]
    pub unsafe fn word32() -> Self { Self::with_value(WordRepresentationEnum::Word32) }

    #[inline]
    pub unsafe fn word64() -> Self { Self::with_value(WordRepresentationEnum::Word64) }

    #[inline]
    pub unsafe fn word_ptr() -> Self { Self::with_rep(RegisterRepresentation::word_ptr()) }

    #[inline]
    pub unsafe fn value(self) -> WordRepresentationEnum { WordRepresentationEnum::from_raw(self.base.value() as u8) }

    #[inline]
    pub unsafe fn to_word_representation_enum(self) -> WordRepresentationEnum { self.value() }

    #[inline]
    pub unsafe fn max_unsigned_value(self) -> usize {
        match self.value() {
            WordRepresentationEnum::Word32 => u32::MAX as usize,
            WordRepresentationEnum::Word64 => usize::MAX,
        }
    }

    #[inline]
    pub unsafe fn min_signed_value(self) -> isize {
        match self.value() {
            WordRepresentationEnum::Word32 => i32::MIN as isize,
            WordRepresentationEnum::Word64 => isize::MIN,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatRepresentation {
    pub base: RegisterRepresentation,
}

rt::derives!(FloatRepresentation, base: RegisterRepresentation);

pub type FloatRepresentationEnum = u8;
pub mod float_representation_enum {
    pub const FLOAT32: u8 = super::RegisterRepresentationEnum::Float32 as u8;
    pub const FLOAT64: u8 = super::RegisterRepresentationEnum::Float64 as u8;
}

impl FloatRepresentation {
    #[inline]
    pub unsafe fn float32() -> Self { Self::new(float_representation_enum::FLOAT32) }

    #[inline]
    pub unsafe fn float64() -> Self { Self::new(float_representation_enum::FLOAT64) }

    #[inline]
    pub unsafe fn new(value: FloatRepresentationEnum) -> Self {
        Self { base: RegisterRepresentation::with_value(RegisterRepresentationEnum::from_raw(value)) }
    }

    #[inline]
    pub unsafe fn value(self) -> FloatRepresentationEnum { self.base.value() as FloatRepresentationEnum }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRepresentation {
    pub value: MemoryRepresentationEnum,
}

pub type MemoryRepresentationEnum = u8;
pub mod memory_representation_enum {
    pub const INT8: u8 = 0;
    pub const UINT8: u8 = 1;
    pub const INT16: u8 = 2;
    pub const UINT16: u8 = 3;
    pub const INT32: u8 = 4;
    pub const UINT32: u8 = 5;
    pub const INT64: u8 = 6;
    pub const UINT64: u8 = 7;
    pub const FLOAT16: u8 = 8;
    pub const FLOAT32: u8 = 9;
    pub const FLOAT64: u8 = 10;
    pub const ANY_TAGGED: u8 = 11;
    pub const TAGGED_POINTER: u8 = 12;
    pub const TAGGED_SIGNED: u8 = 13;
    pub const ANY_UNCOMPRESSED_TAGGED: u8 = 14;
    pub const UNCOMPRESSED_TAGGED_POINTER: u8 = 15;
    pub const UNCOMPRESSED_TAGGED_SIGNED: u8 = 16;
    pub const PROTECTED_POINTER: u8 = 17;
    pub const TRUSTED_POINTER: u8 = 18;
    pub const SANDBOXED_POINTER: u8 = 19;
    pub const SIMD128: u8 = 20;
    pub const SIMD256: u8 = 21;
}

impl MemoryRepresentation {
    #[inline]
    pub unsafe fn new(value: MemoryRepresentationEnum) -> Self { Self { value } }

    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn value(self) -> MemoryRepresentationEnum { self.value }

    #[inline]
    pub unsafe fn to_memory_representation_enum(self) -> MemoryRepresentationEnum { self.value() }

    #[inline]
    pub unsafe fn int8() -> Self { Self::new(memory_representation_enum::INT8) }

    #[inline]
    pub unsafe fn uint8() -> Self { Self::new(memory_representation_enum::UINT8) }

    #[inline]
    pub unsafe fn int16() -> Self { Self::new(memory_representation_enum::INT16) }

    #[inline]
    pub unsafe fn uint16() -> Self { Self::new(memory_representation_enum::UINT16) }

    #[inline]
    pub unsafe fn int32() -> Self { Self::new(memory_representation_enum::INT32) }

    #[inline]
    pub unsafe fn uint32() -> Self { Self::new(memory_representation_enum::UINT32) }

    #[inline]
    pub unsafe fn int64() -> Self { Self::new(memory_representation_enum::INT64) }

    #[inline]
    pub unsafe fn uint64() -> Self { Self::new(memory_representation_enum::UINT64) }

    #[inline]
    pub unsafe fn uint_ptr() -> Self { Self::uint64() }

    #[inline]
    pub unsafe fn float16() -> Self { Self::new(memory_representation_enum::FLOAT16) }

    #[inline]
    pub unsafe fn float32() -> Self { Self::new(memory_representation_enum::FLOAT32) }

    #[inline]
    pub unsafe fn float64() -> Self { Self::new(memory_representation_enum::FLOAT64) }

    #[inline]
    pub unsafe fn any_tagged() -> Self { Self::new(memory_representation_enum::ANY_TAGGED) }

    #[inline]
    pub unsafe fn tagged_pointer() -> Self { Self::new(memory_representation_enum::TAGGED_POINTER) }

    #[inline]
    pub unsafe fn tagged_signed() -> Self { Self::new(memory_representation_enum::TAGGED_SIGNED) }

    #[inline]
    pub unsafe fn any_uncompressed_tagged() -> Self { Self::new(memory_representation_enum::ANY_UNCOMPRESSED_TAGGED) }

    #[inline]
    pub unsafe fn uncompressed_tagged_pointer() -> Self {
        Self::new(memory_representation_enum::UNCOMPRESSED_TAGGED_POINTER)
    }

    #[inline]
    pub unsafe fn protected_pointer() -> Self { Self::new(memory_representation_enum::PROTECTED_POINTER) }

    #[inline]
    pub unsafe fn trusted_pointer() -> Self { Self::new(memory_representation_enum::TRUSTED_POINTER) }

    #[inline]
    pub unsafe fn sandboxed_pointer() -> Self { Self::new(memory_representation_enum::SANDBOXED_POINTER) }

    #[inline]
    pub unsafe fn simd128() -> Self { Self::new(memory_representation_enum::SIMD128) }

    #[inline]
    pub unsafe fn simd256() -> Self { Self::new(memory_representation_enum::SIMD256) }

    #[inline]
    pub unsafe fn is_signed(self) -> bool {
        match self.to_memory_representation_enum() {
            0 | 2 | 4 | 6 => return true,
            1 | 3 | 5 | 7 => return false,
            8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 => {
                unreachable!();
            }
            _ => {}
        }
        unreachable!()
    }

    /// This predicate is used in particular to decide which load/store ops
    /// have to deal with pointer compression. Sandbox/trusted pointers,
    /// while they resolve to tagged pointers, return {false} because they
    /// use incompatible compression schemes.
    #[inline]
    pub unsafe fn is_compressible_tagged(self) -> bool {
        match self.to_memory_representation_enum() {
            11 | 12 | 13 => return true,
            0 | 2 | 4 | 6 | 1 | 3 | 5 | 7 | 8 | 9 | 10 | 14 | 15 | 16 | 18 | 17 | 19 | 20 | 21 => return false,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn to_register_representation(self) -> RegisterRepresentation {
        match self.to_memory_representation_enum() {
            0 | 1 | 2 | 3 | 4 | 5 => return RegisterRepresentation::word32(),
            6 | 7 => return RegisterRepresentation::word64(),
            8 | 9 => return RegisterRepresentation::float32(),
            10 => return RegisterRepresentation::float64(),
            11 | 12 | 13 | 14 | 15 | 16 | 18 | 17 => return RegisterRepresentation::tagged(),
            19 => return RegisterRepresentation::word64(),
            20 => return RegisterRepresentation::simd128(),
            21 => return RegisterRepresentation::simd256(),
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn from_register_representation(repr: RegisterRepresentation, is_signed: bool) -> Self {
        match repr.value() {
            RegisterRepresentationEnum::Word32 => {
                if is_signed {
                    Self::int32()
                } else {
                    Self::uint32()
                }
            }
            RegisterRepresentationEnum::Word64 => {
                if is_signed {
                    Self::int64()
                } else {
                    Self::uint64()
                }
            }
            RegisterRepresentationEnum::Float32 => Self::float32(),
            RegisterRepresentationEnum::Float64 => Self::float64(),
            RegisterRepresentationEnum::Tagged => Self::any_tagged(),
            RegisterRepresentationEnum::Simd128 => Self::simd128(),
            RegisterRepresentationEnum::Simd256 => Self::simd256(),
            RegisterRepresentationEnum::Compressed => unreachable!(),
        }
    }

    /// The required register representation for storing a value. When pointer
    /// compression is enabled, we only store the lower 32bit of a tagged value,
    /// which we indicate as `RegisterRepresentation::compressed()` here.
    #[inline]
    pub unsafe fn to_register_representation_for_store(self) -> RegisterRepresentation {
        let mut result = self.to_register_representation();
        if eq(result.base, RegisterRepresentation::tagged().base) {
            result = RegisterRepresentation::compressed();
        }
        result
    }

    #[inline]
    pub unsafe fn to_machine_type(self) -> MachineType {
        match self.to_memory_representation_enum() {
            0 => return MachineType::Int8(),
            1 => return MachineType::Uint8(),
            2 => return MachineType::Int16(),
            3 => return MachineType::Uint16(),
            4 => return MachineType::Int32(),
            5 => return MachineType::Uint32(),
            6 => return MachineType::Int64(),
            7 => return MachineType::Uint64(),
            8 => return MachineType::Float16(),
            9 => return MachineType::Float32(),
            10 => return MachineType::Float64(),
            11 => return MachineType::AnyTagged(),
            12 => return MachineType::TaggedPointer(),
            13 => return MachineType::TaggedSigned(),
            14 => return MachineType::AnyTagged(),
            15 => return MachineType::TaggedPointer(),
            16 => return MachineType::TaggedSigned(),
            17 => return MachineType::ProtectedPointer(),
            18 => return MachineType::TrustedPointer(),
            19 => return MachineType::SandboxedPointer(),
            20 => return MachineType::Simd128(),
            21 => return MachineType::Simd256(),
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn from_machine_type(type_: MachineType) -> Self {
        match type_.representation() {
            MachineRepresentation::Word8 => {
                if type_.IsSigned() {
                    Self::int8()
                } else {
                    Self::uint8()
                }
            }
            MachineRepresentation::Word16 => {
                if type_.IsSigned() {
                    Self::int16()
                } else {
                    Self::uint16()
                }
            }
            MachineRepresentation::Word32 => {
                if type_.IsSigned() {
                    Self::int32()
                } else {
                    Self::uint32()
                }
            }
            MachineRepresentation::Word64 => {
                if type_.IsSigned() {
                    Self::int64()
                } else {
                    Self::uint64()
                }
            }
            MachineRepresentation::TaggedSigned => Self::tagged_signed(),
            MachineRepresentation::TaggedPointer => Self::tagged_pointer(),
            MachineRepresentation::MapWord => {
                // Turboshaft does not support map packing.
                rt::dcheck!(!false);
                Self::tagged_pointer()
            }
            MachineRepresentation::ProtectedPointer => Self::protected_pointer(),
            MachineRepresentation::TrustedPointer => Self::trusted_pointer(),
            MachineRepresentation::Tagged => Self::any_tagged(),
            MachineRepresentation::Float16 => Self::float16(),
            MachineRepresentation::Float32 => Self::float32(),
            MachineRepresentation::Float64 => Self::float64(),
            MachineRepresentation::SandboxedPointer => Self::sandboxed_pointer(),
            MachineRepresentation::Simd128 => Self::simd128(),
            MachineRepresentation::Simd256 => Self::simd256(),
            MachineRepresentation::None
            | MachineRepresentation::Bit
            | MachineRepresentation::CompressedPointer
            | MachineRepresentation::Compressed
            | MachineRepresentation::Float16RawBits => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn from_machine_representation(rep: MachineRepresentation) -> Self {
        match rep {
            MachineRepresentation::Word8 => Self::uint8(),
            MachineRepresentation::Word16 => Self::uint16(),
            MachineRepresentation::Word32 => Self::uint32(),
            MachineRepresentation::Word64 => Self::uint64(),
            MachineRepresentation::TaggedSigned => Self::tagged_signed(),
            MachineRepresentation::TaggedPointer => Self::tagged_pointer(),
            MachineRepresentation::Tagged => Self::any_tagged(),
            MachineRepresentation::Float16 => Self::float16(),
            MachineRepresentation::Float32 => Self::float32(),
            MachineRepresentation::Float64 => Self::float64(),
            MachineRepresentation::SandboxedPointer => Self::sandboxed_pointer(),
            MachineRepresentation::Simd128 => Self::simd128(),
            MachineRepresentation::Simd256 => Self::simd256(),
            MachineRepresentation::None
            | MachineRepresentation::MapWord
            | MachineRepresentation::Bit
            | MachineRepresentation::CompressedPointer
            | MachineRepresentation::Compressed
            | MachineRepresentation::ProtectedPointer
            | MachineRepresentation::TrustedPointer
            | MachineRepresentation::Float16RawBits => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn size_in_bytes(self) -> u8 { 1i32.wrapping_shl(self.size_in_bytes_log2() as u32) as u8 }

    #[inline]
    pub unsafe fn size_in_bytes_log2(self) -> u8 {
        match self.to_memory_representation_enum() {
            0 | 1 => return 0,
            2 | 3 | 8 => return 1,
            4 | 5 | 9 | 18 => return 2,
            6 | 7 | 10 | 19 => return 3,
            11 | 12 | 13 | 17 => return TAGGED_SIZE_LOG2 as u8,
            14 | 15 | 16 => return SYSTEM_POINTER_SIZE_LOG2 as u8,
            20 => return 4,
            21 => return 5,
            _ => {}
        }
        unreachable!()
    }
}

#[inline(always)]
pub unsafe fn eq_memory_representation(a: MemoryRepresentation, b: MemoryRepresentation) -> bool {
    a.value() == b.value()
}

rt::forward!(MemoryRepresentation as EqWithLhs: eq(a: Self, b: Self) -> bool = eq_memory_representation);

#[inline(always)]
pub unsafe fn ne_memory_representation(a: MemoryRepresentation, b: MemoryRepresentation) -> bool {
    a.value() != b.value()
}

#[inline(always)]
pub unsafe fn cmp_memory_representation(a: MemoryRepresentation, b: MemoryRepresentation) -> strong_ordering {
    let l = a.value() as i32;
    let r = b.value() as i32;
    if l < r {
        strong_ordering::LESS
    } else if l > r {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}

#[inline(always)]
pub unsafe fn hash_value_memory_representation(rep: MemoryRepresentation) -> usize { rep.value() as usize }

rt::forward!(MemoryRepresentation as HashValueWithId: hash_value(rep: Self) -> usize = hash_value_memory_representation);

pub unsafe fn print_maybe_register_representation(os: Ptr<ostream>, rep: MaybeRegisterRepresentation) -> Ptr<ostream> {
    match rep.to_maybe_register_representation_enum() {
        0 => return print_str(os, c"Word32".p()),
        1 => return print_str(os, c"Word64".p()),
        2 => return print_str(os, c"Float32".p()),
        3 => return print_str(os, c"Float64".p()),
        4 => return print_str(os, c"Tagged".p()),
        5 => return print_str(os, c"Compressed".p()),
        6 => return print_str(os, c"Simd128".p()),
        7 => return print_str(os, c"Simd256".p()),
        8 => return print_str(os, c"None".p()),
        _ => {}
    }
    unreachable!()
}

pub unsafe fn print_memory_representation(os: Ptr<ostream>, rep: MemoryRepresentation) -> Ptr<ostream> {
    match rep.to_memory_representation_enum() {
        0 => return print_str(os, c"Int8".p()),
        1 => return print_str(os, c"Uint8".p()),
        2 => return print_str(os, c"Int16".p()),
        3 => return print_str(os, c"Uint16".p()),
        4 => return print_str(os, c"Int32".p()),
        5 => return print_str(os, c"Uint32".p()),
        6 => return print_str(os, c"Int64".p()),
        7 => return print_str(os, c"Uint64".p()),
        8 => return print_str(os, c"Float16".p()),
        9 => return print_str(os, c"Float32".p()),
        10 => return print_str(os, c"Float64".p()),
        11 => return print_str(os, c"AnyTagged".p()),
        12 => return print_str(os, c"TaggedPointer".p()),
        13 => return print_str(os, c"TaggedSigned".p()),
        14 => return print_str(os, c"AnyUncompressedTagged".p()),
        15 => return print_str(os, c"UncompressedTaggedPointer".p()),
        16 => return print_str(os, c"UncompressedTaggedSigned".p()),
        17 => return print_str(os, c"ProtectedPointer".p()),
        19 => return print_str(os, c"SandboxedPointer".p()),
        18 => return print_str(os, c"TrustedPointer".p()),
        20 => return print_str(os, c"Simd128".p()),
        21 => return print_str(os, c"Simd256".p()),
        _ => {}
    }
    unreachable!()
}

rt::forward!(Ptr<ostream> as OpShl<MemoryRepresentation>: op_shl(os: Self, rep: MemoryRepresentation) -> Self = print_memory_representation);
