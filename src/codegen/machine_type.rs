// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/machine-type.cc, src/codegen/machine-type.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_fast_api_calls::{CTypeInfo, c_type_info_type};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{kBitsPerByte, kIntSize, kSystemPointerSize, kSystemPointerSizeLog2, kTaggedSizeLog2};

pub unsafe fn IsSubtype(rep1: MachineRepresentation, rep2: MachineRepresentation) -> bool {
    if rep1 == rep2 {
        return true;
    }
    match rep1 {
        // Fall through.
        machine_representation::kTaggedSigned | machine_representation::kTaggedPointer => {
            rep2 == machine_representation::kTagged
        }
        machine_representation::kCompressedPointer => rep2 == machine_representation::kCompressed,
        _ => false,
    }
}

pub unsafe fn op_shl_MachineRepresentation(os: *mut ostream, rep: MachineRepresentation) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, MachineReprToString(rep))
}

pub unsafe fn MachineReprToString(rep: MachineRepresentation) -> *const i8 {
    match rep {
        machine_representation::kNone => return c"kMachNone".as_ptr(),
        machine_representation::kBit => return c"kRepBit".as_ptr(),
        machine_representation::kWord8 => return c"kRepWord8".as_ptr(),
        machine_representation::kWord16 => return c"kRepWord16".as_ptr(),
        machine_representation::kWord32 => return c"kRepWord32".as_ptr(),
        machine_representation::kWord64 => return c"kRepWord64".as_ptr(),
        machine_representation::kFloat16 => return c"kRepFloat16".as_ptr(),
        machine_representation::kFloat16RawBits => return c"kRepFloat16RawBits".as_ptr(),
        machine_representation::kFloat32 => return c"kRepFloat32".as_ptr(),
        machine_representation::kFloat64 => return c"kRepFloat64".as_ptr(),
        machine_representation::kSimd128 => return c"kRepSimd128".as_ptr(),
        machine_representation::kSimd256 => return c"kRepSimd256".as_ptr(),
        machine_representation::kTaggedSigned => return c"kRepTaggedSigned".as_ptr(),
        machine_representation::kTaggedPointer => return c"kRepTaggedPointer".as_ptr(),
        machine_representation::kTagged => return c"kRepTagged".as_ptr(),
        machine_representation::kCompressedPointer => return c"kRepCompressedPointer".as_ptr(),
        machine_representation::kCompressed => return c"kRepCompressed".as_ptr(),
        machine_representation::kProtectedPointer => return c"kRepProtectedPointer".as_ptr(),
        machine_representation::kTrustedPointer => return c"kRepTrustedPointer".as_ptr(),
        machine_representation::kMapWord => return c"kRepMapWord".as_ptr(),
        machine_representation::kSandboxedPointer => return c"kRepSandboxedPointer".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl_MachineSemantic(os: *mut ostream, type_: MachineSemantic) -> *mut ostream {
    match type_ {
        machine_semantic::kNone => return op_shl_char_traits_i8_i8_ptr(os, c"kMachNone".as_ptr()),
        machine_semantic::kBool => return op_shl_char_traits_i8_i8_ptr(os, c"kTypeBool".as_ptr()),
        machine_semantic::kInt32 => return op_shl_char_traits_i8_i8_ptr(os, c"kTypeInt32".as_ptr()),
        machine_semantic::kUint32 => return op_shl_char_traits_i8_i8_ptr(os, c"kTypeUint32".as_ptr()),
        machine_semantic::kInt64 => return op_shl_char_traits_i8_i8_ptr(os, c"kTypeInt64".as_ptr()),
        machine_semantic::kUint64 => return op_shl_char_traits_i8_i8_ptr(os, c"kTypeUint64".as_ptr()),
        machine_semantic::kSignedBigInt64 => return op_shl_char_traits_i8_i8_ptr(os, c"kTypeSignedBigInt64".as_ptr()),
        machine_semantic::kUnsignedBigInt64 => {
            return op_shl_char_traits_i8_i8_ptr(os, c"kTypeUnsignedBigInt64".as_ptr());
        }
        machine_semantic::kNumber => return op_shl_char_traits_i8_i8_ptr(os, c"kTypeNumber".as_ptr()),
        machine_semantic::kHoleyFloat64 => return op_shl_char_traits_i8_i8_ptr(os, c"kTypeHoleyFloat64".as_ptr()),
        machine_semantic::kAny => return op_shl_char_traits_i8_i8_ptr(os, c"kTypeAny".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl(os: *mut ostream, type_: MachineType) -> *mut ostream {
    if type_.op_eq(MachineType::None_()) {
        os
    } else if type_.representation() == machine_representation::kNone {
        op_shl_MachineSemantic(os, type_.semantic())
    } else if type_.semantic() == machine_semantic::kNone {
        op_shl_MachineRepresentation(os, type_.representation())
    } else {
        op_shl_MachineSemantic(
            op_shl_char_traits_i8_i8_ptr(op_shl_MachineRepresentation(os, type_.representation()), c"|".as_ptr()),
            type_.semantic(),
        )
    }
}

pub type MachineRepresentation = u8;
pub mod machine_representation {
    pub const kNone: u8 = 0;
    pub const kBit: u8 = 1;
    /// Integral representations must be consecutive, in order of increasing order.
    pub const kWord8: u8 = 2;
    pub const kWord16: u8 = 3;
    pub const kWord32: u8 = 4;
    pub const kWord64: u8 = 5;
    /// (uncompressed) MapWord
    /// kMapWord is the representation of a map word, i.e. a map in the header
    /// of a HeapObject.
    /// If V8_MAP_PACKING is disabled, a map word is just the map itself. Hence
    ///     kMapWord is equivalent to kTaggedPointer -- in fact it will be
    ///     translated to kTaggedPointer during memory lowering.
    /// If V8_MAP_PACKING is enabled, a map word is a Smi-like encoding of a map
    ///     and some meta data. Memory lowering of kMapWord loads/stores
    ///     produces low-level kTagged loads/stores plus the necessary
    ///     decode/encode operations.
    /// In either case, the kMapWord representation is not used after memory
    /// lowering.
    pub const kMapWord: u8 = 6;
    /// (uncompressed) Smi
    pub const kTaggedSigned: u8 = 7;
    /// (uncompressed) HeapObject
    pub const kTaggedPointer: u8 = 8;
    /// (uncompressed) Object (Smi or HeapObject)
    pub const kTagged: u8 = 9;
    /// (compressed) HeapObject
    pub const kCompressedPointer: u8 = 10;
    /// (compressed) Object (Smi or HeapObject)
    pub const kCompressed: u8 = 11;
    /// (uncompressed) TrustedObject
    pub const kProtectedPointer: u8 = 12;
    /// (indirect) HeapObject
    pub const kTrustedPointer: u8 = 13;
    /// A 64-bit pointer encoded in a way (e.g. as offset) that guarantees it will
    /// point into the sandbox.
    pub const kSandboxedPointer: u8 = 14;
    /// kFloat16RawBits is not a real FP representation! It's representation of a
    /// float16 bitcast to a word16, and is used for conversions to and from
    /// Float16Array elements. It is not used after machine lowering.
    pub const kFloat16RawBits: u8 = 15;
    /// FP and SIMD representations must be last, and in order of increasing size.
    pub const kFloat16: u8 = 16;
    pub const kFloat32: u8 = 17;
    pub const kFloat64: u8 = 18;
    pub const kSimd128: u8 = 19;
    pub const kSimd256: u8 = 20;
    pub const kFirstFPRepresentation: u8 = kFloat16;
    pub const kLastRepresentation: u8 = kSimd256;
}

const _: () = assert!(
    machine_representation::kWord8 as i32 + 1 == machine_representation::kWord16 as i32,
    "Word8 and Word16 must be consecutive."
);

const _: () = assert!(
    machine_representation::kWord16 as i32 + 1 == machine_representation::kWord32 as i32,
    "Word16 and Word32 must be consecutive."
);

const _: () = assert!(
    machine_representation::kWord32 as i32 + 1 == machine_representation::kWord64 as i32,
    "Word32 and Word64 must be consecutive."
);

const _: () = assert!(
    machine_representation::kFloat16 as i32 + 1 == machine_representation::kFloat32 as i32,
    "Float16 and Float32 must be consecutive."
);

const _: () = assert!(
    machine_representation::kFloat32 as i32 + 1 == machine_representation::kFloat64 as i32,
    "Float32 and Float64 must be consecutive."
);

const _: () = assert!(
    machine_representation::kFloat64 as i32 + 1 == machine_representation::kSimd128 as i32,
    "Float64 and Simd128 must be consecutive."
);

const _: () = assert!(
    machine_representation::kSimd128 as i32 + 1 == machine_representation::kSimd256 as i32,
    "Simd128 and Simd256 must be consecutive."
);

const _: () = assert!(
    machine_representation::kLastRepresentation == machine_representation::kSimd256,
    "FP and SIMD representations must be last."
);

const _: () = assert!(
    (machine_representation::kLastRepresentation as i32) < kIntSize * kBitsPerByte,
    "Bit masks of MachineRepresentation should fit in an int"
);

pub type MachineSemantic = u8;
pub mod machine_semantic {
    pub const kNone: u8 = 0;
    pub const kBool: u8 = 1;
    pub const kInt32: u8 = 2;
    pub const kUint32: u8 = 3;
    pub const kInt64: u8 = 4;
    pub const kUint64: u8 = 5;
    pub const kSignedBigInt64: u8 = 6;
    pub const kUnsignedBigInt64: u8 = 7;
    pub const kNumber: u8 = 8;
    pub const kHoleyFloat64: u8 = 9;
    pub const kAny: u8 = 10;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineType {
    pub representation_: MachineRepresentation,
    pub semantic_: MachineSemantic,
}

impl MachineType {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { representation_: machine_representation::kNone, semantic_: machine_semantic::kNone }
    }

    #[inline]
    pub unsafe fn new_MachineRepresentation(representation: MachineRepresentation, semantic: MachineSemantic) -> Self {
        Self { representation_: representation, semantic_: semantic }
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        self.representation() == other.representation() && self.semantic() == other.semantic()
    }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn representation(self) -> MachineRepresentation { self.representation_ }

    #[inline]
    pub unsafe fn semantic(self) -> MachineSemantic { self.semantic_ }

    #[inline]
    pub unsafe fn IsNone(self) -> bool { self.representation() == machine_representation::kNone }

    #[inline]
    pub unsafe fn IsMapWord(self) -> bool { self.representation() == machine_representation::kMapWord }

    #[inline]
    pub unsafe fn IsSigned(self) -> bool {
        self.semantic() == machine_semantic::kInt32 || self.semantic() == machine_semantic::kInt64
    }

    #[inline]
    pub unsafe fn IsUnsigned(self) -> bool {
        self.semantic() == machine_semantic::kUint32 || self.semantic() == machine_semantic::kUint64
    }

    #[inline]
    pub unsafe fn IsTagged(self) -> bool {
        self.representation() == machine_representation::kTaggedPointer
            || self.representation() == machine_representation::kTaggedSigned
            || self.representation() == machine_representation::kTagged
    }

    #[inline]
    pub unsafe fn IsTaggedSigned(self) -> bool { self.representation() == machine_representation::kTaggedSigned }

    #[inline]
    pub unsafe fn IsTaggedPointer(self) -> bool { self.representation() == machine_representation::kTaggedPointer }

    #[inline]
    pub unsafe fn IsCompressed(self) -> bool {
        self.representation() == machine_representation::kCompressedPointer
            || self.representation() == machine_representation::kCompressed
    }

    #[inline]
    pub unsafe fn PointerRepresentation() -> MachineRepresentation {
        if kSystemPointerSize == 4 { machine_representation::kWord32 } else { machine_representation::kWord64 }
    }

    #[inline]
    pub unsafe fn UintPtr() -> Self { if kSystemPointerSize == 4 { Self::Uint32() } else { Self::Uint64() } }

    #[inline]
    pub unsafe fn IntPtr() -> Self { if kSystemPointerSize == 4 { Self::Int32() } else { Self::Int64() } }

    #[inline]
    pub unsafe fn Int8() -> Self {
        Self::new_MachineRepresentation(machine_representation::kWord8, machine_semantic::kInt32)
    }

    #[inline]
    pub unsafe fn Uint8() -> Self {
        Self::new_MachineRepresentation(machine_representation::kWord8, machine_semantic::kUint32)
    }

    #[inline]
    pub unsafe fn Int16() -> Self {
        Self::new_MachineRepresentation(machine_representation::kWord16, machine_semantic::kInt32)
    }

    #[inline]
    pub unsafe fn Uint16() -> Self {
        Self::new_MachineRepresentation(machine_representation::kWord16, machine_semantic::kUint32)
    }

    #[inline]
    pub unsafe fn Int32() -> Self {
        Self::new_MachineRepresentation(machine_representation::kWord32, machine_semantic::kInt32)
    }

    #[inline]
    pub unsafe fn Uint32() -> Self {
        Self::new_MachineRepresentation(machine_representation::kWord32, machine_semantic::kUint32)
    }

    #[inline]
    pub unsafe fn Int64() -> Self {
        Self::new_MachineRepresentation(machine_representation::kWord64, machine_semantic::kInt64)
    }

    #[inline]
    pub unsafe fn Uint64() -> Self {
        Self::new_MachineRepresentation(machine_representation::kWord64, machine_semantic::kUint64)
    }

    #[inline]
    pub unsafe fn SignedBigInt64() -> Self {
        Self::new_MachineRepresentation(machine_representation::kWord64, machine_semantic::kSignedBigInt64)
    }

    #[inline]
    pub unsafe fn UnsignedBigInt64() -> Self {
        Self::new_MachineRepresentation(machine_representation::kWord64, machine_semantic::kUnsignedBigInt64)
    }

    #[inline]
    pub unsafe fn Float16() -> Self {
        Self::new_MachineRepresentation(machine_representation::kFloat16, machine_semantic::kNumber)
    }

    #[inline]
    pub unsafe fn Float32() -> Self {
        Self::new_MachineRepresentation(machine_representation::kFloat32, machine_semantic::kNumber)
    }

    #[inline]
    pub unsafe fn Float64() -> Self {
        Self::new_MachineRepresentation(machine_representation::kFloat64, machine_semantic::kNumber)
    }

    #[inline]
    pub unsafe fn HoleyFloat64() -> Self {
        Self::new_MachineRepresentation(machine_representation::kFloat64, machine_semantic::kHoleyFloat64)
    }

    #[inline]
    pub unsafe fn Simd128() -> Self {
        Self::new_MachineRepresentation(machine_representation::kSimd128, machine_semantic::kNone)
    }

    #[inline]
    pub unsafe fn Simd256() -> Self {
        Self::new_MachineRepresentation(machine_representation::kSimd256, machine_semantic::kNone)
    }

    #[inline]
    pub unsafe fn Pointer() -> Self {
        Self::new_MachineRepresentation(Self::PointerRepresentation(), machine_semantic::kNone)
    }

    #[inline]
    pub unsafe fn TaggedPointer() -> Self {
        Self::new_MachineRepresentation(machine_representation::kTaggedPointer, machine_semantic::kAny)
    }

    #[inline]
    pub unsafe fn MapInHeader() -> Self {
        Self::new_MachineRepresentation(machine_representation::kMapWord, machine_semantic::kAny)
    }

    #[inline]
    pub unsafe fn TaggedSigned() -> Self {
        Self::new_MachineRepresentation(machine_representation::kTaggedSigned, machine_semantic::kInt32)
    }

    #[inline]
    pub unsafe fn AnyTagged() -> Self {
        Self::new_MachineRepresentation(machine_representation::kTagged, machine_semantic::kAny)
    }

    #[inline]
    pub unsafe fn CompressedPointer() -> Self {
        Self::new_MachineRepresentation(machine_representation::kCompressedPointer, machine_semantic::kAny)
    }

    #[inline]
    pub unsafe fn AnyCompressed() -> Self {
        Self::new_MachineRepresentation(machine_representation::kCompressed, machine_semantic::kAny)
    }

    #[inline]
    pub unsafe fn SandboxedPointer() -> Self {
        Self::new_MachineRepresentation(machine_representation::kSandboxedPointer, machine_semantic::kInt64)
    }

    #[inline]
    pub unsafe fn ProtectedPointer() -> Self {
        Self::new_MachineRepresentation(machine_representation::kProtectedPointer, machine_semantic::kAny)
    }

    #[inline]
    pub unsafe fn TrustedPointer() -> Self {
        Self::new_MachineRepresentation(machine_representation::kTrustedPointer, machine_semantic::kInt32)
    }

    #[inline]
    pub unsafe fn Bool() -> Self {
        Self::new_MachineRepresentation(machine_representation::kBit, machine_semantic::kBool)
    }

    #[inline]
    pub unsafe fn None_() -> Self {
        Self::new_MachineRepresentation(machine_representation::kNone, machine_semantic::kNone)
    }

    #[inline]
    pub unsafe fn TypeForRepresentation(rep: MachineRepresentation, isSigned: bool) -> Self {
        match rep {
            machine_representation::kNone => Self::None_(),
            machine_representation::kBit => Self::Bool(),
            machine_representation::kWord8 => {
                if isSigned {
                    Self::Int8()
                } else {
                    Self::Uint8()
                }
            }
            machine_representation::kWord16 => {
                if isSigned {
                    Self::Int16()
                } else {
                    Self::Uint16()
                }
            }
            machine_representation::kWord32 => {
                if isSigned {
                    Self::Int32()
                } else {
                    Self::Uint32()
                }
            }
            machine_representation::kWord64 => {
                if isSigned {
                    Self::Int64()
                } else {
                    Self::Uint64()
                }
            }
            machine_representation::kFloat16 => Self::Float16(),
            machine_representation::kFloat32 => Self::Float32(),
            machine_representation::kFloat64 => Self::Float64(),
            machine_representation::kSimd128 => Self::Simd128(),
            machine_representation::kSimd256 => Self::Simd256(),
            machine_representation::kTagged => Self::AnyTagged(),
            machine_representation::kTaggedSigned => Self::TaggedSigned(),
            machine_representation::kTaggedPointer => Self::TaggedPointer(),
            machine_representation::kCompressed => Self::AnyCompressed(),
            machine_representation::kTrustedPointer => Self::TrustedPointer(),
            machine_representation::kCompressedPointer => Self::CompressedPointer(),
            machine_representation::kSandboxedPointer => Self::SandboxedPointer(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn TypeForCType(type_: CTypeInfo) -> Self {
        match type_.GetType() {
            c_type_info_type::kVoid => return Self::AnyTagged(),
            c_type_info_type::kBool => return Self::Bool(),
            c_type_info_type::kUint8 => return Self::Uint8(),
            c_type_info_type::kInt32 => return Self::Int32(),
            c_type_info_type::kUint32 => return Self::Uint32(),
            c_type_info_type::kInt64 => return Self::Int64(),
            c_type_info_type::kAny => {
                return Self::Int64();
            }
            c_type_info_type::kUint64 => return Self::Uint64(),
            c_type_info_type::kFloat32 => return Self::Float32(),
            c_type_info_type::kFloat64 => return Self::Float64(),
            c_type_info_type::kPointer => return Self::Pointer(),
            c_type_info_type::kV8Value | c_type_info_type::kSeqOneByteString | c_type_info_type::kApiObject => {
                return Self::AnyTagged();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn MemSize(self) -> u8 { 1i32.wrapping_shl(ElementSizeLog2Of(self.representation()) as u32) as u8 }
}

#[inline(always)]
pub unsafe fn hash_value_MachineRepresentation(rep: MachineRepresentation) -> usize { rep as usize }

#[inline(always)]
pub unsafe fn hash_value(type_: MachineType) -> usize {
    type_.representation() as usize + type_.semantic() as usize * 16
}

#[inline]
pub unsafe fn IsIntegral(rep: MachineRepresentation) -> bool {
    rep >= machine_representation::kWord8 && rep <= machine_representation::kWord64
}

#[inline]
pub unsafe fn IsFloatingPoint(rep: MachineRepresentation) -> bool {
    rep >= machine_representation::kFirstFPRepresentation
}

#[inline]
pub unsafe fn IsSimd128(rep: MachineRepresentation) -> bool { rep == machine_representation::kSimd128 }

#[inline]
pub unsafe fn IsSimd256(rep: MachineRepresentation) -> bool { rep == machine_representation::kSimd256 }

#[inline]
pub unsafe fn CanBeTaggedPointer(rep: MachineRepresentation) -> bool {
    rep == machine_representation::kTagged
        || rep == machine_representation::kTaggedPointer
        || rep == machine_representation::kMapWord
}

#[inline]
pub unsafe fn IsAnyTagged(rep: MachineRepresentation) -> bool {
    CanBeTaggedPointer(rep) || rep == machine_representation::kTaggedSigned
}

#[inline]
pub unsafe fn CanBeCompressedPointer(rep: MachineRepresentation) -> bool {
    rep == machine_representation::kCompressed || rep == machine_representation::kCompressedPointer
}

#[inline]
pub unsafe fn CanBeTrustedPointer(rep: MachineRepresentation) -> bool { rep == machine_representation::kTrustedPointer }

/// Note: this is used in particular to decide which spill slots need
/// to be visited by the GC.
#[inline]
pub unsafe fn CanBeTaggedOrCompressedPointer(rep: MachineRepresentation) -> bool {
    CanBeTaggedPointer(rep) || CanBeCompressedPointer(rep) || rep == machine_representation::kProtectedPointer
}

#[inline]
pub unsafe fn IsAnyCompressed(rep: MachineRepresentation) -> bool { CanBeCompressedPointer(rep) }

#[inline]
pub unsafe fn ElementSizeLog2Of(rep: MachineRepresentation) -> i32 {
    match rep {
        machine_representation::kBit | machine_representation::kWord8 => 0,
        machine_representation::kWord16 | machine_representation::kFloat16 => 1,
        machine_representation::kWord32
        | machine_representation::kFloat32
        | machine_representation::kTrustedPointer => 2,
        machine_representation::kWord64 | machine_representation::kFloat64 => 3,
        machine_representation::kSimd128 => 4,
        machine_representation::kSimd256 => 5,
        machine_representation::kTaggedSigned
        | machine_representation::kTaggedPointer
        | machine_representation::kTagged
        | machine_representation::kMapWord
        | machine_representation::kCompressedPointer
        | machine_representation::kCompressed
        | machine_representation::kProtectedPointer => kTaggedSizeLog2,
        machine_representation::kSandboxedPointer => kSystemPointerSizeLog2,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub const kMaximumReprSizeLog2: i32 = 4;

pub const kMaximumReprSizeInBytes: i32 = 1 << kMaximumReprSizeLog2;

#[inline]
pub unsafe fn ElementSizeInBytes(rep: MachineRepresentation) -> i32 { 1i32.wrapping_shl(ElementSizeLog2Of(rep) as u32) }

#[inline]
pub unsafe fn ElementSizeInPointers(rep: MachineRepresentation) -> i32 {
    ElementSizeInBytes(rep).wrapping_add(kSystemPointerSize).wrapping_sub(1) / kSystemPointerSize
}

#[inline]
pub unsafe fn RepresentationBit(rep: MachineRepresentation) -> i32 { 1i32.wrapping_shl(rep as u32) }
