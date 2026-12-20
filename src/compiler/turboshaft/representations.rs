// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/representations.cc, src/compiler/turboshaft/representations.h

use crate::include::v8_fast_api_calls::{
    CFunctionInfo_Int64Representation, CTypeInfo, c_function_info_int64_representation, c_type_info_type,
};
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation};
use crate::src::common::globals::{kSystemPointerSize, kSystemPointerSizeLog2, kTaggedSizeLog2};

pub unsafe fn op_shl_MaybeRegisterRepresentation(os: *mut ostream, rep: MaybeRegisterRepresentation) -> *mut ostream {
    match rep.to_Enum() {
        0 => return op_shl_char_traits_i8_i8_ptr(os, c"Word32".as_ptr()),
        1 => return op_shl_char_traits_i8_i8_ptr(os, c"Word64".as_ptr()),
        2 => return op_shl_char_traits_i8_i8_ptr(os, c"Float32".as_ptr()),
        3 => return op_shl_char_traits_i8_i8_ptr(os, c"Float64".as_ptr()),
        4 => return op_shl_char_traits_i8_i8_ptr(os, c"Tagged".as_ptr()),
        5 => return op_shl_char_traits_i8_i8_ptr(os, c"Compressed".as_ptr()),
        6 => return op_shl_char_traits_i8_i8_ptr(os, c"Simd128".as_ptr()),
        7 => return op_shl_char_traits_i8_i8_ptr(os, c"Simd256".as_ptr()),
        8 => return op_shl_char_traits_i8_i8_ptr(os, c"None".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl(os: *mut ostream, rep: MemoryRepresentation) -> *mut ostream {
    match rep.to_Enum() {
        0 => return op_shl_char_traits_i8_i8_ptr(os, c"Int8".as_ptr()),
        1 => return op_shl_char_traits_i8_i8_ptr(os, c"Uint8".as_ptr()),
        2 => return op_shl_char_traits_i8_i8_ptr(os, c"Int16".as_ptr()),
        3 => return op_shl_char_traits_i8_i8_ptr(os, c"Uint16".as_ptr()),
        4 => return op_shl_char_traits_i8_i8_ptr(os, c"Int32".as_ptr()),
        5 => return op_shl_char_traits_i8_i8_ptr(os, c"Uint32".as_ptr()),
        6 => return op_shl_char_traits_i8_i8_ptr(os, c"Int64".as_ptr()),
        7 => return op_shl_char_traits_i8_i8_ptr(os, c"Uint64".as_ptr()),
        8 => return op_shl_char_traits_i8_i8_ptr(os, c"Float16".as_ptr()),
        9 => return op_shl_char_traits_i8_i8_ptr(os, c"Float32".as_ptr()),
        10 => return op_shl_char_traits_i8_i8_ptr(os, c"Float64".as_ptr()),
        11 => return op_shl_char_traits_i8_i8_ptr(os, c"AnyTagged".as_ptr()),
        12 => return op_shl_char_traits_i8_i8_ptr(os, c"TaggedPointer".as_ptr()),
        13 => return op_shl_char_traits_i8_i8_ptr(os, c"TaggedSigned".as_ptr()),
        14 => return op_shl_char_traits_i8_i8_ptr(os, c"AnyUncompressedTagged".as_ptr()),
        15 => return op_shl_char_traits_i8_i8_ptr(os, c"UncompressedTaggedPointer".as_ptr()),
        16 => return op_shl_char_traits_i8_i8_ptr(os, c"UncompressedTaggedSigned".as_ptr()),
        17 => return op_shl_char_traits_i8_i8_ptr(os, c"ProtectedPointer".as_ptr()),
        19 => return op_shl_char_traits_i8_i8_ptr(os, c"SandboxedPointer".as_ptr()),
        18 => return op_shl_char_traits_i8_i8_ptr(os, c"TrustedPointer".as_ptr()),
        20 => return op_shl_char_traits_i8_i8_ptr(os, c"Simd128".as_ptr()),
        21 => return op_shl_char_traits_i8_i8_ptr(os, c"Simd256".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

// Optional register representation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeRegisterRepresentation {
    pub value_: MaybeRegisterRepresentation_Enum,
}

pub type MaybeRegisterRepresentation_Enum = u8;
pub mod maybe_register_representation_enum {
    pub const kWord32: u8 = 0;
    pub const kWord64: u8 = 1;
    pub const kFloat32: u8 = 2;
    pub const kFloat64: u8 = 3;
    pub const kTagged: u8 = 4;
    pub const kCompressed: u8 = 5;
    pub const kSimd128: u8 = 6;
    pub const kSimd256: u8 = 7;
    pub const kNone: u8 = 8;
}

impl MaybeRegisterRepresentation {
    #[inline]
    pub unsafe fn new_Enum(value: MaybeRegisterRepresentation_Enum) -> Self { Self { value_: value } }

    #[inline]
    pub unsafe fn new() -> Self { Self { value_: Self::kInvalid } }

    #[inline]
    pub unsafe fn value(self) -> MaybeRegisterRepresentation_Enum { self.value_ }

    #[inline]
    pub unsafe fn to_Enum(self) -> MaybeRegisterRepresentation_Enum { self.value() }

    #[inline]
    pub unsafe fn Word32() -> Self { Self::new_Enum(maybe_register_representation_enum::kWord32) }

    #[inline]
    pub unsafe fn Word64() -> Self { Self::new_Enum(maybe_register_representation_enum::kWord64) }

    #[inline]
    pub unsafe fn WordPtr() -> Self { Self::Word64() }

    #[inline]
    pub unsafe fn Float64() -> Self { Self::new_Enum(maybe_register_representation_enum::kFloat64) }

    #[inline]
    pub unsafe fn Tagged() -> Self { Self::new_Enum(maybe_register_representation_enum::kTagged) }

    #[inline]
    pub unsafe fn Simd128() -> Self { Self::new_Enum(maybe_register_representation_enum::kSimd128) }

    #[inline]
    pub unsafe fn None_() -> Self { Self::new_Enum(maybe_register_representation_enum::kNone) }

    #[inline]
    pub unsafe fn IsWord(self) -> bool {
        match self.to_Enum() {
            maybe_register_representation_enum::kWord32 | maybe_register_representation_enum::kWord64 => return true,
            maybe_register_representation_enum::kFloat32
            | maybe_register_representation_enum::kFloat64
            | maybe_register_representation_enum::kTagged
            | maybe_register_representation_enum::kCompressed
            | maybe_register_representation_enum::kSimd128
            | maybe_register_representation_enum::kSimd256
            | maybe_register_representation_enum::kNone => return false,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn IsFloat(self) -> bool {
        match self.to_Enum() {
            maybe_register_representation_enum::kFloat32 | maybe_register_representation_enum::kFloat64 => return true,
            maybe_register_representation_enum::kWord32
            | maybe_register_representation_enum::kWord64
            | maybe_register_representation_enum::kTagged
            | maybe_register_representation_enum::kCompressed
            | maybe_register_representation_enum::kSimd128
            | maybe_register_representation_enum::kSimd256
            | maybe_register_representation_enum::kNone => return false,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn MaxUnsignedValue(self) -> usize {
        match self.value() {
            0 => return u32::MAX as usize,
            1 => return usize::MAX,
            maybe_register_representation_enum::kFloat32
            | maybe_register_representation_enum::kFloat64
            | maybe_register_representation_enum::kTagged
            | maybe_register_representation_enum::kCompressed
            | maybe_register_representation_enum::kSimd128
            | maybe_register_representation_enum::kSimd256
            | maybe_register_representation_enum::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn machine_representation(self) -> MachineRepresentation {
        match self.value() {
            0 => return machine_representation::kWord32,
            1 => return machine_representation::kWord64,
            2 => return machine_representation::kFloat32,
            3 => return machine_representation::kFloat64,
            4 => return machine_representation::kTagged,
            5 => return machine_representation::kCompressed,
            6 => return machine_representation::kSimd128,
            7 => return machine_representation::kSimd256,
            8 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn bit_width(self) -> u16 {
        match self.value() {
            0 => return 32,
            1 => return 64,
            2 => return 32,
            3 => return 64,
            4 => return kSystemPointerSize as u16,
            5 => return kSystemPointerSize as u16,
            6 => return 128,
            7 => return 256,
            8 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub const kInvalid: MaybeRegisterRepresentation_Enum = 255;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterRepresentation {
    pub base: MaybeRegisterRepresentation,
}

pub type RegisterRepresentation_Enum = u8;
pub mod register_representation_enum {
    pub const kWord32: u8 = 0;
    pub const kWord64: u8 = 1;
    pub const kFloat32: u8 = 2;
    pub const kFloat64: u8 = 3;
    pub const kTagged: u8 = 4;
    pub const kCompressed: u8 = 5;
    pub const kSimd128: u8 = 6;
    pub const kSimd256: u8 = 7;
}

impl RegisterRepresentation {
    #[inline]
    pub unsafe fn new_Enum(value: RegisterRepresentation_Enum) -> Self {
        Self { base: MaybeRegisterRepresentation::new_Enum(value) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: MaybeRegisterRepresentation::new() } }

    #[inline]
    pub unsafe fn new_MaybeRegisterRepresentation(rep: MaybeRegisterRepresentation) -> Self {
        Self::new_Enum(rep.value())
    }

    #[inline]
    pub unsafe fn to_Enum(self) -> RegisterRepresentation_Enum { self.value() }

    #[inline]
    pub unsafe fn value(self) -> RegisterRepresentation_Enum { self.base.value() }

    #[inline]
    pub unsafe fn Word32() -> Self { Self::new_Enum(register_representation_enum::kWord32) }

    #[inline]
    pub unsafe fn Word64() -> Self { Self::new_Enum(register_representation_enum::kWord64) }

    // The equivalent of intptr_t/uintptr_t: An integral type with the same size
    // as machine pointers.
    #[inline]
    pub unsafe fn WordPtr() -> Self { Self::new_MaybeRegisterRepresentation(MaybeRegisterRepresentation::WordPtr()) }

    #[inline]
    pub unsafe fn Float32() -> Self { Self::new_Enum(register_representation_enum::kFloat32) }

    #[inline]
    pub unsafe fn Float64() -> Self { Self::new_Enum(register_representation_enum::kFloat64) }

    // A tagged pointer stored in a register, in the case of pointer compression
    // it is an uncompressed pointer or a Smi.
    #[inline]
    pub unsafe fn Tagged() -> Self { Self::new_Enum(register_representation_enum::kTagged) }

    // A compressed tagged pointer stored in a register, the upper 32bit are
    // unspecified.
    #[inline]
    pub unsafe fn Compressed() -> Self { Self::new_Enum(register_representation_enum::kCompressed) }

    #[inline]
    pub unsafe fn Simd128() -> Self { Self::new_Enum(register_representation_enum::kSimd128) }

    #[inline]
    pub unsafe fn Simd256() -> Self { Self::new_Enum(register_representation_enum::kSimd256) }

    #[inline]
    pub unsafe fn FromMachineRepresentation(rep: MachineRepresentation) -> Self {
        match rep {
            machine_representation::kBit
            | machine_representation::kWord8
            | machine_representation::kWord16
            | machine_representation::kWord32 => return Self::Word32(),
            machine_representation::kWord64 => return Self::Word64(),
            machine_representation::kTaggedSigned
            | machine_representation::kTaggedPointer
            | machine_representation::kTagged
            | machine_representation::kProtectedPointer => return Self::Tagged(),
            machine_representation::kCompressedPointer | machine_representation::kCompressed => {
                return Self::Compressed();
            }
            machine_representation::kFloat16 | machine_representation::kFloat32 => return Self::Float32(),
            machine_representation::kFloat64 => return Self::Float64(),
            machine_representation::kSimd128 => return Self::Simd128(),
            machine_representation::kSimd256 => return Self::Simd256(),
            machine_representation::kMapWord => return Self::Tagged(),
            machine_representation::kTrustedPointer | machine_representation::kSandboxedPointer => {
                // TODO(saelo/jkummerow): This is suspicious: after resolving the
                // indirection, we have a Tagged pointer.
                return Self::WordPtr();
            }
            machine_representation::kNone | machine_representation::kFloat16RawBits => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn FromMachineType(type_: MachineType) -> Self {
        Self::FromMachineRepresentation(type_.representation())
    }

    #[inline]
    pub unsafe fn FromCTypeInfo(t: CTypeInfo, int64_repr: CFunctionInfo_Int64Representation) -> Self {
        if t.GetType() == c_type_info_type::kVoid || t.GetType() == c_type_info_type::kPointer {
            Self::Tagged()
        } else if t.GetType() == c_type_info_type::kInt64 || t.GetType() == c_type_info_type::kUint64 {
            if int64_repr == c_function_info_int64_representation::kBigInt { Self::Word64() } else { Self::Float64() }
        } else {
            Self::FromMachineType(MachineType::TypeForCType(t))
        }
    }

    #[inline]
    pub unsafe fn MapTaggedToWord(self) -> Self {
        if self.value() == Self::Tagged().to_Enum() {
            return Self::Word32();
        }
        self
    }
}

#[inline(always)]
pub unsafe fn op_eq_MaybeRegisterRepresentation(
    a: MaybeRegisterRepresentation,
    b: MaybeRegisterRepresentation,
) -> bool {
    a.value() == b.value()
}

#[inline(always)]
pub unsafe fn op_ne_MaybeRegisterRepresentation(
    a: MaybeRegisterRepresentation,
    b: MaybeRegisterRepresentation,
) -> bool {
    a.value() != b.value()
}

#[inline(always)]
pub unsafe fn op_cmp_MaybeRegisterRepresentation(
    a: MaybeRegisterRepresentation,
    b: MaybeRegisterRepresentation,
) -> strong_ordering {
    let l_1 = a.value() as i32;
    let r_2 = b.value() as i32;
    if l_1 < r_2 {
        strong_ordering::less
    } else if l_1 > r_2 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline(always)]
pub unsafe fn hash_value_MaybeRegisterRepresentation(rep: MaybeRegisterRepresentation) -> usize { rep.value() as usize }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiSwitch_FloatRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiSwitch_RegisterRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiSwitch_WordRepresentation {
    pub _empty: u8,
}

impl MultiSwitch_FloatRepresentation {
    pub const max_value: usize = 8;
}

impl MultiSwitch_RegisterRepresentation {
    pub const max_value: usize = 8;
}

impl MultiSwitch_WordRepresentation {
    pub const max_value: usize = 8;
}

impl MultiSwitch_FloatRepresentation {
    #[inline]
    pub unsafe fn encode(rep: FloatRepresentation) -> usize {
        let value = rep.value() as usize;
        value
    }
}

impl MultiSwitch_RegisterRepresentation {
    #[inline]
    pub unsafe fn encode(rep: RegisterRepresentation) -> usize {
        let value = rep.value() as usize;
        value
    }
}

impl MultiSwitch_WordRepresentation {
    #[inline]
    pub unsafe fn encode(rep: WordRepresentation) -> usize {
        let value = rep.value() as usize;
        value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordRepresentation {
    pub base: RegisterRepresentation,
}

pub type WordRepresentation_Enum = u8;
pub mod word_representation_enum {
    pub const kWord32: u8 = 0;
    pub const kWord64: u8 = 1;
}

impl WordRepresentation {
    #[inline]
    pub unsafe fn new_Enum(value: WordRepresentation_Enum) -> Self {
        Self { base: RegisterRepresentation::new_Enum(value) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: RegisterRepresentation::new() } }

    #[inline]
    pub unsafe fn new_RegisterRepresentation(rep: RegisterRepresentation) -> Self { Self::new_Enum(rep.value()) }

    #[inline]
    pub unsafe fn Word32() -> Self { Self::new_Enum(word_representation_enum::kWord32) }

    #[inline]
    pub unsafe fn Word64() -> Self { Self::new_Enum(word_representation_enum::kWord64) }

    #[inline]
    pub unsafe fn WordPtr() -> Self { Self::new_RegisterRepresentation(RegisterRepresentation::WordPtr()) }

    #[inline]
    pub unsafe fn value(self) -> WordRepresentation_Enum { self.base.value() }

    #[inline]
    pub unsafe fn to_Enum(self) -> WordRepresentation_Enum { self.value() }

    #[inline]
    pub unsafe fn MaxUnsignedValue(self) -> usize {
        match self.value() {
            0 => return u32::MAX as usize,
            1 => return usize::MAX,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn MinSignedValue(self) -> isize {
        match self.value() {
            0 => return i32::MIN as isize,
            1 => return isize::MIN,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatRepresentation {
    pub base: RegisterRepresentation,
}

pub type FloatRepresentation_Enum = u8;
pub mod float_representation_enum {
    pub const kFloat32: u8 = 2;
    pub const kFloat64: u8 = 3;
}

impl FloatRepresentation {
    #[inline]
    pub unsafe fn Float32() -> Self { Self::new(float_representation_enum::kFloat32) }

    #[inline]
    pub unsafe fn Float64() -> Self { Self::new(float_representation_enum::kFloat64) }

    #[inline]
    pub unsafe fn new(value: FloatRepresentation_Enum) -> Self {
        Self { base: RegisterRepresentation::new_Enum(value) }
    }

    #[inline]
    pub unsafe fn value(self) -> FloatRepresentation_Enum { self.base.value() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRepresentation {
    pub value_: MemoryRepresentation_Enum,
}

pub type MemoryRepresentation_Enum = u8;
pub mod memory_representation_enum {
    pub const kInt8: u8 = 0;
    pub const kUint8: u8 = 1;
    pub const kInt16: u8 = 2;
    pub const kUint16: u8 = 3;
    pub const kInt32: u8 = 4;
    pub const kUint32: u8 = 5;
    pub const kInt64: u8 = 6;
    pub const kUint64: u8 = 7;
    pub const kFloat16: u8 = 8;
    pub const kFloat32: u8 = 9;
    pub const kFloat64: u8 = 10;
    pub const kAnyTagged: u8 = 11;
    pub const kTaggedPointer: u8 = 12;
    pub const kTaggedSigned: u8 = 13;
    pub const kAnyUncompressedTagged: u8 = 14;
    pub const kUncompressedTaggedPointer: u8 = 15;
    pub const kUncompressedTaggedSigned: u8 = 16;
    pub const kProtectedPointer: u8 = 17;
    pub const kTrustedPointer: u8 = 18;
    pub const kSandboxedPointer: u8 = 19;
    pub const kSimd128: u8 = 20;
    pub const kSimd256: u8 = 21;
}

impl MemoryRepresentation {
    #[inline]
    pub unsafe fn new_Enum(value: MemoryRepresentation_Enum) -> Self { Self { value_: value } }

    #[inline]
    pub unsafe fn new() -> Self { Self { value_: Self::kInvalid } }

    #[inline]
    pub unsafe fn value(self) -> MemoryRepresentation_Enum { self.value_ }

    #[inline]
    pub unsafe fn to_Enum(self) -> MemoryRepresentation_Enum { self.value() }

    #[inline]
    pub unsafe fn Int8() -> Self { Self::new_Enum(memory_representation_enum::kInt8) }

    #[inline]
    pub unsafe fn Uint8() -> Self { Self::new_Enum(memory_representation_enum::kUint8) }

    #[inline]
    pub unsafe fn Int16() -> Self { Self::new_Enum(memory_representation_enum::kInt16) }

    #[inline]
    pub unsafe fn Uint16() -> Self { Self::new_Enum(memory_representation_enum::kUint16) }

    #[inline]
    pub unsafe fn Int32() -> Self { Self::new_Enum(memory_representation_enum::kInt32) }

    #[inline]
    pub unsafe fn Uint32() -> Self { Self::new_Enum(memory_representation_enum::kUint32) }

    #[inline]
    pub unsafe fn Int64() -> Self { Self::new_Enum(memory_representation_enum::kInt64) }

    #[inline]
    pub unsafe fn Uint64() -> Self { Self::new_Enum(memory_representation_enum::kUint64) }

    #[inline]
    pub unsafe fn UintPtr() -> Self { Self::Uint64() }

    #[inline]
    pub unsafe fn Float16() -> Self { Self::new_Enum(memory_representation_enum::kFloat16) }

    #[inline]
    pub unsafe fn Float32() -> Self { Self::new_Enum(memory_representation_enum::kFloat32) }

    #[inline]
    pub unsafe fn Float64() -> Self { Self::new_Enum(memory_representation_enum::kFloat64) }

    #[inline]
    pub unsafe fn AnyTagged() -> Self { Self::new_Enum(memory_representation_enum::kAnyTagged) }

    #[inline]
    pub unsafe fn TaggedPointer() -> Self { Self::new_Enum(memory_representation_enum::kTaggedPointer) }

    #[inline]
    pub unsafe fn TaggedSigned() -> Self { Self::new_Enum(memory_representation_enum::kTaggedSigned) }

    #[inline]
    pub unsafe fn AnyUncompressedTagged() -> Self { Self::new_Enum(memory_representation_enum::kAnyUncompressedTagged) }

    #[inline]
    pub unsafe fn UncompressedTaggedPointer() -> Self {
        Self::new_Enum(memory_representation_enum::kUncompressedTaggedPointer)
    }

    #[inline]
    pub unsafe fn ProtectedPointer() -> Self { Self::new_Enum(memory_representation_enum::kProtectedPointer) }

    #[inline]
    pub unsafe fn TrustedPointer() -> Self { Self::new_Enum(memory_representation_enum::kTrustedPointer) }

    #[inline]
    pub unsafe fn SandboxedPointer() -> Self { Self::new_Enum(memory_representation_enum::kSandboxedPointer) }

    #[inline]
    pub unsafe fn Simd128() -> Self { Self::new_Enum(memory_representation_enum::kSimd128) }

    #[inline]
    pub unsafe fn Simd256() -> Self { Self::new_Enum(memory_representation_enum::kSimd256) }

    #[inline]
    pub unsafe fn IsSigned(self) -> bool {
        match self.to_Enum() {
            0 | 2 | 4 | 6 => return true,
            1 | 3 | 5 | 7 => return false,
            8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // This predicate is used in particular to decide which load/store ops
    // have to deal with pointer compression. Sandbox/trusted pointers,
    // while they resolve to tagged pointers, return {false} because they
    // use incompatible compression schemes.
    #[inline]
    pub unsafe fn IsCompressibleTagged(self) -> bool {
        match self.to_Enum() {
            11 | 12 | 13 => return true,
            0 | 2 | 4 | 6 | 1 | 3 | 5 | 7 | 8 | 9 | 10 | 14 | 15 | 16 | 18 | 17 | 19 | 20 | 21 => return false,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn ToRegisterRepresentation(self) -> RegisterRepresentation {
        match self.to_Enum() {
            0 | 1 | 2 | 3 | 4 | 5 => return RegisterRepresentation::Word32(),
            6 | 7 => return RegisterRepresentation::Word64(),
            8 | 9 => return RegisterRepresentation::Float32(),
            10 => return RegisterRepresentation::Float64(),
            11 | 12 | 13 | 14 | 15 | 16 | 18 | 17 => return RegisterRepresentation::Tagged(),
            19 => return RegisterRepresentation::Word64(),
            20 => return RegisterRepresentation::Simd128(),
            21 => return RegisterRepresentation::Simd256(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn FromRegisterRepresentation(repr: RegisterRepresentation, is_signed: bool) -> Self {
        match repr.value() {
            0 => return if is_signed { Self::Int32() } else { Self::Uint32() },
            1 => return if is_signed { Self::Int64() } else { Self::Uint64() },
            2 => return Self::Float32(),
            3 => return Self::Float64(),
            4 => return Self::AnyTagged(),
            6 => return Self::Simd128(),
            7 => return Self::Simd256(),
            5 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // The required register representation for storing a value. When pointer
    // compression is enabled, we only store the lower 32bit of a tagged value,
    // which we indicate as `RegisterRepresentation::Compressed()` here.
    #[inline]
    pub unsafe fn ToRegisterRepresentationForStore(self) -> RegisterRepresentation {
        let mut result: RegisterRepresentation = self.ToRegisterRepresentation();
        if op_eq_MaybeRegisterRepresentation(result.base, RegisterRepresentation::Tagged().base) {
            result = RegisterRepresentation::Compressed();
        }
        result
    }

    #[inline]
    pub unsafe fn ToMachineType(self) -> MachineType {
        match self.to_Enum() {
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
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn FromMachineType(type_: MachineType) -> Self {
        match type_.representation() {
            machine_representation::kWord8 => return if type_.IsSigned() { Self::Int8() } else { Self::Uint8() },
            machine_representation::kWord16 => return if type_.IsSigned() { Self::Int16() } else { Self::Uint16() },
            machine_representation::kWord32 => return if type_.IsSigned() { Self::Int32() } else { Self::Uint32() },
            machine_representation::kWord64 => return if type_.IsSigned() { Self::Int64() } else { Self::Uint64() },
            machine_representation::kTaggedSigned => return Self::TaggedSigned(),
            machine_representation::kTaggedPointer => return Self::TaggedPointer(),
            machine_representation::kMapWord => return Self::TaggedPointer(),
            machine_representation::kProtectedPointer => return Self::ProtectedPointer(),
            machine_representation::kTrustedPointer => return Self::TrustedPointer(),
            machine_representation::kTagged => return Self::AnyTagged(),
            machine_representation::kFloat16 => return Self::Float16(),
            machine_representation::kFloat32 => return Self::Float32(),
            machine_representation::kFloat64 => return Self::Float64(),
            machine_representation::kSandboxedPointer => return Self::SandboxedPointer(),
            machine_representation::kSimd128 => return Self::Simd128(),
            machine_representation::kSimd256 => return Self::Simd256(),
            machine_representation::kNone
            | machine_representation::kBit
            | machine_representation::kCompressedPointer
            | machine_representation::kCompressed
            | machine_representation::kFloat16RawBits => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn FromMachineRepresentation(rep: MachineRepresentation) -> Self {
        match rep {
            machine_representation::kWord8 => return Self::Uint8(),
            machine_representation::kWord16 => return Self::Uint16(),
            machine_representation::kWord32 => return Self::Uint32(),
            machine_representation::kWord64 => return Self::Uint64(),
            machine_representation::kTaggedSigned => return Self::TaggedSigned(),
            machine_representation::kTaggedPointer => return Self::TaggedPointer(),
            machine_representation::kTagged => return Self::AnyTagged(),
            machine_representation::kFloat16 => return Self::Float16(),
            machine_representation::kFloat32 => return Self::Float32(),
            machine_representation::kFloat64 => return Self::Float64(),
            machine_representation::kSandboxedPointer => return Self::SandboxedPointer(),
            machine_representation::kSimd128 => return Self::Simd128(),
            machine_representation::kSimd256 => return Self::Simd256(),
            machine_representation::kNone
            | machine_representation::kMapWord
            | machine_representation::kBit
            | machine_representation::kCompressedPointer
            | machine_representation::kCompressed
            | machine_representation::kProtectedPointer
            | machine_representation::kTrustedPointer
            | machine_representation::kFloat16RawBits => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn SizeInBytes(self) -> u8 { 1i32.wrapping_shl(self.SizeInBytesLog2() as u32) as u8 }

    #[inline]
    pub unsafe fn SizeInBytesLog2(self) -> u8 {
        match self.to_Enum() {
            0 | 1 => return 0,
            2 | 3 | 8 => return 1,
            4 | 5 | 9 | 18 => return 2,
            6 | 7 | 10 | 19 => return 3,
            11 | 12 | 13 | 17 => return kTaggedSizeLog2 as u8,
            14 | 15 | 16 => return kSystemPointerSizeLog2 as u8,
            20 => return 4,
            21 => return 5,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub const kInvalid: MemoryRepresentation_Enum = 255;
}

#[inline(always)]
pub unsafe fn op_eq(a: MemoryRepresentation, b: MemoryRepresentation) -> bool { a.value() == b.value() }

#[inline(always)]
pub unsafe fn op_ne(a: MemoryRepresentation, b: MemoryRepresentation) -> bool { a.value() != b.value() }

#[inline(always)]
pub unsafe fn op_cmp(a: MemoryRepresentation, b: MemoryRepresentation) -> strong_ordering {
    let l_1 = a.value() as i32;
    let r_2 = b.value() as i32;
    if l_1 < r_2 {
        strong_ordering::less
    } else if l_1 > r_2 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline(always)]
pub unsafe fn hash_value(rep: MemoryRepresentation) -> usize { rep.value() as usize }
