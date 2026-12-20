// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/machine-type.cc, src/codegen/machine-type.h

use crate::include::v8_fast_api_calls::{CTypeInfo, c_type_info_type};
use crate::include::v8_maybe::New;
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::flags::Eq;
use crate::src::base::hashing::HashValueWithId;
use crate::src::base::logging::unreachable;
use crate::src::common::globals::{
    BITS_PER_BYTE, INT_SIZE, SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2, TAGGED_SIZE_LOG2,
};
use crate::src::compiler::operator::OpShl;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MachineRepresentation {
    None,
    Bit,
    /// Integral representations must be consecutive, in order of increasing order.
    Word8,
    Word16,
    Word32,
    Word64,
    /// (uncompressed) MapWord
    /// MapWord is the representation of a map word, i.e. a map in the header
    /// of a HeapObject.
    /// If V8_MAP_PACKING is disabled, a map word is just the map itself. Hence
    ///     MapWord is equivalent to kTaggedPointer -- in fact it will be
    ///     translated to kTaggedPointer during memory lowering.
    /// If V8_MAP_PACKING is enabled, a map word is a Smi-like encoding of a map
    ///     and some meta data. Memory lowering of MapWord loads/stores
    ///     produces low-level kTagged loads/stores plus the necessary
    ///     decode/encode operations.
    /// In either case, the MapWord representation is not used after memory
    /// lowering.
    MapWord,
    /// (uncompressed) Smi
    TaggedSigned,
    /// (uncompressed) HeapObject
    TaggedPointer,
    /// (uncompressed) Object (Smi or HeapObject)
    Tagged,
    /// (compressed) HeapObject
    CompressedPointer,
    /// (compressed) Object (Smi or HeapObject)
    Compressed,
    /// (uncompressed) TrustedObject
    ProtectedPointer,
    /// (indirect) HeapObject
    TrustedPointer,
    /// A 64-bit pointer encoded in a way (e.g. as offset) that guarantees it will
    /// point into the sandbox.
    SandboxedPointer,
    /// Float16RawBits is not a real FP representation! It's representation of a
    /// float16 bitcast to a word16, and is used for conversions to and from
    /// Float16Array elements. It is not used after machine lowering.
    Float16RawBits,
    /// FP and SIMD representations must be last, and in order of increasing size.
    Float16,
    Float32,
    Float64,
    Simd128,
    Simd256,
}

impl MachineRepresentation {
    pub const FIRST_FP_REPRESENTATION: Self = Self::Float16;

    pub const LAST_REPRESENTATION: Self = Self::Simd256;
}

impl MachineRepresentation {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::LAST_REPRESENTATION as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

const _: () = assert!(
    MachineRepresentation::Word8 as i32 + 1 == MachineRepresentation::Word16 as i32,
    "Word8 and Word16 must be consecutive."
);

const _: () = assert!(
    MachineRepresentation::Word16 as i32 + 1 == MachineRepresentation::Word32 as i32,
    "Word16 and Word32 must be consecutive."
);

const _: () = assert!(
    MachineRepresentation::Word32 as i32 + 1 == MachineRepresentation::Word64 as i32,
    "Word32 and Word64 must be consecutive."
);

const _: () = assert!(
    MachineRepresentation::Float16 as i32 + 1 == MachineRepresentation::Float32 as i32,
    "Float16 and Float32 must be consecutive."
);

const _: () = assert!(
    MachineRepresentation::Float32 as i32 + 1 == MachineRepresentation::Float64 as i32,
    "Float32 and Float64 must be consecutive."
);

const _: () = assert!(
    MachineRepresentation::Float64 as i32 + 1 == MachineRepresentation::Simd128 as i32,
    "Float64 and Simd128 must be consecutive."
);

const _: () = assert!(
    MachineRepresentation::Simd128 as i32 + 1 == MachineRepresentation::Simd256 as i32,
    "Simd128 and Simd256 must be consecutive."
);

const _: () = assert!(
    MachineRepresentation::LAST_REPRESENTATION as u8 == MachineRepresentation::Simd256 as u8,
    "FP and SIMD representations must be last."
);

const _: () = assert!(
    (MachineRepresentation::LAST_REPRESENTATION as i32) < INT_SIZE * BITS_PER_BYTE,
    "Bit masks of MachineRepresentation should fit in an int"
);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MachineSemantic {
    None,
    Bool,
    Int32,
    Uint32,
    Int64,
    Uint64,
    SignedBigInt64,
    UnsignedBigInt64,
    Number,
    HoleyFloat64,
    Any,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineType {
    pub representation: MachineRepresentation,
    pub semantic: MachineSemantic,
}

impl MachineType {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { representation: MachineRepresentation::None, semantic: MachineSemantic::None }
    }

    #[inline]
    pub unsafe fn with_representation(representation: MachineRepresentation, semantic: MachineSemantic) -> Self {
        Self { representation, semantic }
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.representation() == other.representation() && self.semantic() == other.semantic()
    }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn representation(self) -> MachineRepresentation { self.representation }

    #[inline]
    pub unsafe fn semantic(self) -> MachineSemantic { self.semantic }

    #[inline]
    pub unsafe fn IsNone(self) -> bool { matches!(self.representation(), MachineRepresentation::None) }

    #[inline]
    pub unsafe fn IsMapWord(self) -> bool { matches!(self.representation(), MachineRepresentation::MapWord) }

    #[inline]
    pub unsafe fn IsSigned(self) -> bool {
        matches!(self.semantic(), MachineSemantic::Int32) || matches!(self.semantic(), MachineSemantic::Int64)
    }

    #[inline]
    pub unsafe fn IsUnsigned(self) -> bool {
        matches!(self.semantic(), MachineSemantic::Uint32) || matches!(self.semantic(), MachineSemantic::Uint64)
    }

    #[inline]
    pub unsafe fn IsTagged(self) -> bool {
        matches!(self.representation(), MachineRepresentation::TaggedPointer)
            || matches!(self.representation(), MachineRepresentation::TaggedSigned)
            || matches!(self.representation(), MachineRepresentation::Tagged)
    }

    #[inline]
    pub unsafe fn IsTaggedSigned(self) -> bool { matches!(self.representation(), MachineRepresentation::TaggedSigned) }

    #[inline]
    pub unsafe fn IsTaggedPointer(self) -> bool {
        matches!(self.representation(), MachineRepresentation::TaggedPointer)
    }

    #[inline]
    pub unsafe fn IsCompressed(self) -> bool {
        matches!(self.representation(), MachineRepresentation::CompressedPointer)
            || matches!(self.representation(), MachineRepresentation::Compressed)
    }

    #[inline]
    pub unsafe fn PointerRepresentation() -> MachineRepresentation {
        if SYSTEM_POINTER_SIZE == 4 { MachineRepresentation::Word32 } else { MachineRepresentation::Word64 }
    }

    #[inline]
    pub unsafe fn UintPtr() -> Self { if SYSTEM_POINTER_SIZE == 4 { Self::Uint32() } else { Self::Uint64() } }

    #[inline]
    pub unsafe fn IntPtr() -> Self { if SYSTEM_POINTER_SIZE == 4 { Self::Int32() } else { Self::Int64() } }

    #[inline]
    pub unsafe fn Int8() -> Self { Self::with_representation(MachineRepresentation::Word8, MachineSemantic::Int32) }

    #[inline]
    pub unsafe fn Uint8() -> Self { Self::with_representation(MachineRepresentation::Word8, MachineSemantic::Uint32) }

    #[inline]
    pub unsafe fn Int16() -> Self { Self::with_representation(MachineRepresentation::Word16, MachineSemantic::Int32) }

    #[inline]
    pub unsafe fn Uint16() -> Self { Self::with_representation(MachineRepresentation::Word16, MachineSemantic::Uint32) }

    #[inline]
    pub unsafe fn Int32() -> Self { Self::with_representation(MachineRepresentation::Word32, MachineSemantic::Int32) }

    #[inline]
    pub unsafe fn Uint32() -> Self { Self::with_representation(MachineRepresentation::Word32, MachineSemantic::Uint32) }

    #[inline]
    pub unsafe fn Int64() -> Self { Self::with_representation(MachineRepresentation::Word64, MachineSemantic::Int64) }

    #[inline]
    pub unsafe fn Uint64() -> Self { Self::with_representation(MachineRepresentation::Word64, MachineSemantic::Uint64) }

    #[inline]
    pub unsafe fn SignedBigInt64() -> Self {
        Self::with_representation(MachineRepresentation::Word64, MachineSemantic::SignedBigInt64)
    }

    #[inline]
    pub unsafe fn UnsignedBigInt64() -> Self {
        Self::with_representation(MachineRepresentation::Word64, MachineSemantic::UnsignedBigInt64)
    }

    #[inline]
    pub unsafe fn Float16() -> Self {
        Self::with_representation(MachineRepresentation::Float16, MachineSemantic::Number)
    }

    #[inline]
    pub unsafe fn Float32() -> Self {
        Self::with_representation(MachineRepresentation::Float32, MachineSemantic::Number)
    }

    #[inline]
    pub unsafe fn Float64() -> Self {
        Self::with_representation(MachineRepresentation::Float64, MachineSemantic::Number)
    }

    #[inline]
    pub unsafe fn HoleyFloat64() -> Self {
        Self::with_representation(MachineRepresentation::Float64, MachineSemantic::HoleyFloat64)
    }

    #[inline]
    pub unsafe fn Simd128() -> Self { Self::with_representation(MachineRepresentation::Simd128, MachineSemantic::None) }

    #[inline]
    pub unsafe fn Simd256() -> Self { Self::with_representation(MachineRepresentation::Simd256, MachineSemantic::None) }

    #[inline]
    pub unsafe fn Pointer() -> Self { Self::with_representation(Self::PointerRepresentation(), MachineSemantic::None) }

    #[inline]
    pub unsafe fn TaggedPointer() -> Self {
        Self::with_representation(MachineRepresentation::TaggedPointer, MachineSemantic::Any)
    }

    #[inline]
    pub unsafe fn MapInHeader() -> Self {
        Self::with_representation(MachineRepresentation::MapWord, MachineSemantic::Any)
    }

    #[inline]
    pub unsafe fn TaggedSigned() -> Self {
        Self::with_representation(MachineRepresentation::TaggedSigned, MachineSemantic::Int32)
    }

    #[inline]
    pub unsafe fn AnyTagged() -> Self { Self::with_representation(MachineRepresentation::Tagged, MachineSemantic::Any) }

    #[inline]
    pub unsafe fn CompressedPointer() -> Self {
        Self::with_representation(MachineRepresentation::CompressedPointer, MachineSemantic::Any)
    }

    #[inline]
    pub unsafe fn AnyCompressed() -> Self {
        Self::with_representation(MachineRepresentation::Compressed, MachineSemantic::Any)
    }

    #[inline]
    pub unsafe fn SandboxedPointer() -> Self {
        Self::with_representation(MachineRepresentation::SandboxedPointer, MachineSemantic::Int64)
    }

    #[inline]
    pub unsafe fn ProtectedPointer() -> Self {
        Self::with_representation(MachineRepresentation::ProtectedPointer, MachineSemantic::Any)
    }

    #[inline]
    pub unsafe fn TrustedPointer() -> Self {
        Self::with_representation(MachineRepresentation::TrustedPointer, MachineSemantic::Int32)
    }

    #[inline]
    pub unsafe fn Bool() -> Self { Self::with_representation(MachineRepresentation::Bit, MachineSemantic::Bool) }

    #[inline]
    pub unsafe fn None_() -> Self { Self::with_representation(MachineRepresentation::None, MachineSemantic::None) }

    #[inline]
    pub unsafe fn TypeForRepresentation(rep: MachineRepresentation, is_signed: bool) -> Self {
        match rep {
            MachineRepresentation::None => Self::None_(),
            MachineRepresentation::Bit => Self::Bool(),
            MachineRepresentation::Word8 => {
                if is_signed {
                    Self::Int8()
                } else {
                    Self::Uint8()
                }
            }
            MachineRepresentation::Word16 => {
                if is_signed {
                    Self::Int16()
                } else {
                    Self::Uint16()
                }
            }
            MachineRepresentation::Word32 => {
                if is_signed {
                    Self::Int32()
                } else {
                    Self::Uint32()
                }
            }
            MachineRepresentation::Word64 => {
                if is_signed {
                    Self::Int64()
                } else {
                    Self::Uint64()
                }
            }
            MachineRepresentation::Float16 => Self::Float16(),
            MachineRepresentation::Float32 => Self::Float32(),
            MachineRepresentation::Float64 => Self::Float64(),
            MachineRepresentation::Simd128 => Self::Simd128(),
            MachineRepresentation::Simd256 => Self::Simd256(),
            MachineRepresentation::Tagged => Self::AnyTagged(),
            MachineRepresentation::TaggedSigned => Self::TaggedSigned(),
            MachineRepresentation::TaggedPointer => Self::TaggedPointer(),
            MachineRepresentation::Compressed => Self::AnyCompressed(),
            MachineRepresentation::TrustedPointer => Self::TrustedPointer(),
            MachineRepresentation::CompressedPointer => Self::CompressedPointer(),
            MachineRepresentation::SandboxedPointer => Self::SandboxedPointer(),
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn TypeForCType(type_: CTypeInfo) -> Self {
        match type_.get_type() {
            c_type_info_type::VOID => return Self::AnyTagged(),
            c_type_info_type::BOOL => return Self::Bool(),
            c_type_info_type::UINT8 => return Self::Uint8(),
            c_type_info_type::INT32 => return Self::Int32(),
            c_type_info_type::UINT32 => return Self::Uint32(),
            c_type_info_type::INT64 => return Self::Int64(),
            c_type_info_type::ANY => {
                return Self::Int64();
            }
            c_type_info_type::UINT64 => return Self::Uint64(),
            c_type_info_type::FLOAT32 => return Self::Float32(),
            c_type_info_type::FLOAT64 => return Self::Float64(),
            c_type_info_type::POINTER => return Self::Pointer(),
            c_type_info_type::V8_VALUE | c_type_info_type::SEQ_ONE_BYTE_STRING | c_type_info_type::API_OBJECT => {
                return Self::AnyTagged();
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn MemSize(self) -> u8 { 1i32.wrapping_shl(element_size_log2_of(self.representation()) as u32) as u8 }
}

rt::forward!(MachineType as New: new() -> Self = Self::new);
rt::forward!(MachineType as Eq<MachineType>: eq(this: Self, other: Self) -> bool = Self::eq);

#[inline(always)]
pub unsafe fn hash_value(rep: MachineRepresentation) -> usize { rep as usize }

rt::forward!(MachineRepresentation as HashValueWithId: hash_value(rep: Self) -> usize = hash_value);

#[inline(always)]
pub unsafe fn hash_value_machine_type(type_: MachineType) -> usize {
    type_.representation() as usize + type_.semantic() as usize * 16
}

rt::forward!(MachineType as HashValueWithId: hash_value(type_: Self) -> usize = hash_value_machine_type);

#[inline]
pub unsafe fn is_integral(rep: MachineRepresentation) -> bool {
    rep as u8 >= MachineRepresentation::Word8 as u8 && rep as u8 <= MachineRepresentation::Word64 as u8
}

#[inline]
pub unsafe fn is_floating_point(rep: MachineRepresentation) -> bool {
    rep as u8 >= MachineRepresentation::FIRST_FP_REPRESENTATION as u8
}

#[inline]
pub unsafe fn is_simd128(rep: MachineRepresentation) -> bool { matches!(rep, MachineRepresentation::Simd128) }

#[inline]
pub unsafe fn is_simd256(rep: MachineRepresentation) -> bool { matches!(rep, MachineRepresentation::Simd256) }

#[inline]
pub unsafe fn can_be_tagged_pointer(rep: MachineRepresentation) -> bool {
    matches!(rep, MachineRepresentation::Tagged | MachineRepresentation::TaggedPointer | MachineRepresentation::MapWord)
}

#[inline]
pub unsafe fn is_any_tagged(rep: MachineRepresentation) -> bool {
    can_be_tagged_pointer(rep) || matches!(rep, MachineRepresentation::TaggedSigned)
}

#[inline]
pub unsafe fn can_be_compressed_pointer(rep: MachineRepresentation) -> bool {
    matches!(rep, MachineRepresentation::Compressed | MachineRepresentation::CompressedPointer)
}

#[inline]
pub unsafe fn can_be_trusted_pointer(rep: MachineRepresentation) -> bool {
    matches!(rep, MachineRepresentation::TrustedPointer)
}

/// Note: this is used in particular to decide which spill slots need
/// to be visited by the GC.
#[inline]
pub unsafe fn can_be_tagged_or_compressed_pointer(rep: MachineRepresentation) -> bool {
    can_be_tagged_pointer(rep)
        || can_be_compressed_pointer(rep)
        || matches!(rep, MachineRepresentation::ProtectedPointer)
}

#[inline]
pub unsafe fn is_any_compressed(rep: MachineRepresentation) -> bool { can_be_compressed_pointer(rep) }

#[inline]
pub unsafe fn element_size_log2_of(rep: MachineRepresentation) -> i32 {
    match rep {
        MachineRepresentation::Bit | MachineRepresentation::Word8 => 0,
        MachineRepresentation::Word16 | MachineRepresentation::Float16 => 1,
        MachineRepresentation::Word32 | MachineRepresentation::Float32 | MachineRepresentation::TrustedPointer => 2,
        MachineRepresentation::Word64 | MachineRepresentation::Float64 => 3,
        MachineRepresentation::Simd128 => 4,
        MachineRepresentation::Simd256 => 5,
        MachineRepresentation::TaggedSigned
        | MachineRepresentation::TaggedPointer
        | MachineRepresentation::Tagged
        | MachineRepresentation::MapWord
        | MachineRepresentation::CompressedPointer
        | MachineRepresentation::Compressed
        | MachineRepresentation::ProtectedPointer => TAGGED_SIZE_LOG2,
        MachineRepresentation::SandboxedPointer => SYSTEM_POINTER_SIZE_LOG2,
        _ => unreachable!(),
    }
}

pub const MAXIMUM_REPR_SIZE_LOG2: i32 = 4;

pub const MAXIMUM_REPR_SIZE_IN_BYTES: i32 = 1 << MAXIMUM_REPR_SIZE_LOG2;

#[inline]
pub unsafe fn element_size_in_bytes(rep: MachineRepresentation) -> i32 {
    1i32.wrapping_shl(element_size_log2_of(rep) as u32)
}

#[inline]
pub unsafe fn element_size_in_pointers(rep: MachineRepresentation) -> i32 {
    element_size_in_bytes(rep).wrapping_add(SYSTEM_POINTER_SIZE).wrapping_sub(1) / SYSTEM_POINTER_SIZE
}

#[inline]
pub unsafe fn representation_bit(rep: MachineRepresentation) -> i32 { 1i32.wrapping_shl(rep as u32) }

pub unsafe fn is_subtype(rep1: MachineRepresentation, rep2: MachineRepresentation) -> bool {
    if rep1 == rep2 {
        return true;
    }
    match rep1 {
        // Fall through.
        MachineRepresentation::TaggedSigned | MachineRepresentation::TaggedPointer => {
            matches!(rep2, MachineRepresentation::Tagged)
        }
        MachineRepresentation::CompressedPointer => matches!(rep2, MachineRepresentation::Compressed),
        _ => false,
    }
}

pub unsafe fn print_machine_representation(os: *mut ostream, rep: MachineRepresentation) -> *mut ostream {
    print_str(os, machine_repr_to_string(rep))
}

rt::forward!(*mut ostream as OpShl<MachineRepresentation>: op_shl(os: Self, rep: MachineRepresentation) -> Self = print_machine_representation);

pub unsafe fn machine_repr_to_string(rep: MachineRepresentation) -> *const i8 {
    match rep {
        MachineRepresentation::None => c"kMachNone".as_ptr(),
        MachineRepresentation::Bit => c"kRepBit".as_ptr(),
        MachineRepresentation::Word8 => c"kRepWord8".as_ptr(),
        MachineRepresentation::Word16 => c"kRepWord16".as_ptr(),
        MachineRepresentation::Word32 => c"kRepWord32".as_ptr(),
        MachineRepresentation::Word64 => c"kRepWord64".as_ptr(),
        MachineRepresentation::Float16 => c"kRepFloat16".as_ptr(),
        MachineRepresentation::Float16RawBits => c"kRepFloat16RawBits".as_ptr(),
        MachineRepresentation::Float32 => c"kRepFloat32".as_ptr(),
        MachineRepresentation::Float64 => c"kRepFloat64".as_ptr(),
        MachineRepresentation::Simd128 => c"kRepSimd128".as_ptr(),
        MachineRepresentation::Simd256 => c"kRepSimd256".as_ptr(),
        MachineRepresentation::TaggedSigned => c"kRepTaggedSigned".as_ptr(),
        MachineRepresentation::TaggedPointer => c"kRepTaggedPointer".as_ptr(),
        MachineRepresentation::Tagged => c"kRepTagged".as_ptr(),
        MachineRepresentation::CompressedPointer => c"kRepCompressedPointer".as_ptr(),
        MachineRepresentation::Compressed => c"kRepCompressed".as_ptr(),
        MachineRepresentation::ProtectedPointer => c"kRepProtectedPointer".as_ptr(),
        MachineRepresentation::TrustedPointer => c"kRepTrustedPointer".as_ptr(),
        MachineRepresentation::MapWord => c"kRepMapWord".as_ptr(),
        MachineRepresentation::SandboxedPointer => c"kRepSandboxedPointer".as_ptr(),
    }
}

pub unsafe fn print_machine_semantic(os: *mut ostream, type_: MachineSemantic) -> *mut ostream {
    match type_ {
        MachineSemantic::None => print_str(os, c"kMachNone".as_ptr()),
        MachineSemantic::Bool => print_str(os, c"kTypeBool".as_ptr()),
        MachineSemantic::Int32 => print_str(os, c"kTypeInt32".as_ptr()),
        MachineSemantic::Uint32 => print_str(os, c"kTypeUint32".as_ptr()),
        MachineSemantic::Int64 => print_str(os, c"kTypeInt64".as_ptr()),
        MachineSemantic::Uint64 => print_str(os, c"kTypeUint64".as_ptr()),
        MachineSemantic::SignedBigInt64 => print_str(os, c"kTypeSignedBigInt64".as_ptr()),
        MachineSemantic::UnsignedBigInt64 => print_str(os, c"kTypeUnsignedBigInt64".as_ptr()),
        MachineSemantic::Number => print_str(os, c"kTypeNumber".as_ptr()),
        MachineSemantic::HoleyFloat64 => print_str(os, c"kTypeHoleyFloat64".as_ptr()),
        MachineSemantic::Any => print_str(os, c"kTypeAny".as_ptr()),
    }
}

pub unsafe fn print_machine_type(os: *mut ostream, type_: MachineType) -> *mut ostream {
    if type_.eq(MachineType::None_()) {
        os
    } else if matches!(type_.representation(), MachineRepresentation::None) {
        print_machine_semantic(os, type_.semantic())
    } else if matches!(type_.semantic(), MachineSemantic::None) {
        print_machine_representation(os, type_.representation())
    } else {
        print_machine_semantic(
            print_str(print_machine_representation(os, type_.representation()), c"|".as_ptr()),
            type_.semantic(),
        )
    }
}

rt::forward!(*mut ostream as OpShl<MachineType>: op_shl(os: Self, type_: MachineType) -> Self = print_machine_type);
