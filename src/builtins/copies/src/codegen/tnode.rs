// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/tnode.h

use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation, machine_semantic};
use crate::src::codegen::tnode::{
    BoolT, CppHeapPointerHandleT, CppHeapPointerT, ExternalPointerHandleT, ExternalPointerT, Float16RawBitsT, Float32T,
    Float64T, Int16T, Int32T, Int64T, Int8T, IntPtrT, JSDispatchHandleT, MachineRepresentationOf_ExternalReference,
    SandboxedPtrT, Simd128T, TrustedPointerHandleT, Uint16T, Uint32T, Uint64T, Uint8T, UintPtrT, Word32T, WordT,
    internal_MachineRepresentationOf_01265, internal_MachineRepresentationOf_4e7d9,
    internal_MachineRepresentationOf_8e5b1, internal_MachineTypeOf_f5527, internal_value_159b2, internal_value_39b55,
    internal_value_ba666,
};
use crate::src::objects::smi::Smi;

impl internal_MachineTypeOf_f5527<BoolT> {
    pub const internal_value_fe210: MachineType = BoolT::kMachineType;
}

impl internal_MachineTypeOf_f5527<CppHeapPointerHandleT> {
    pub const internal_value_79b75: MachineType = CppHeapPointerHandleT::kMachineType;
}

impl internal_MachineTypeOf_f5527<CppHeapPointerT> {
    pub const internal_value_bb5c5: MachineType = CppHeapPointerT::kMachineType;
}

impl internal_MachineTypeOf_f5527<ExternalPointerHandleT> {
    pub const internal_value_0faef: MachineType = ExternalPointerHandleT::kMachineType;
}

impl internal_MachineTypeOf_f5527<ExternalPointerT> {
    pub const internal_value_57fb7: MachineType = ExternalPointerT::kMachineType;
}

impl internal_MachineTypeOf_f5527<Float16RawBitsT> {
    pub const internal_value_1ed81: MachineType = Float16RawBitsT::kMachineType;
}

impl internal_MachineTypeOf_f5527<Int16T> {
    pub const internal_value_caa5e: MachineType = Int16T::kMachineType;
}

impl internal_MachineTypeOf_f5527<Int32T> {
    pub const internal_value_eaeb3: MachineType = Int32T::kMachineType;
}

impl internal_MachineTypeOf_f5527<Int64T> {
    pub const internal_value_0b4cb: MachineType = Int64T::kMachineType;
}

impl internal_MachineTypeOf_f5527<Int8T> {
    pub const internal_value_9b75a: MachineType = Int8T::kMachineType;
}

impl internal_MachineTypeOf_f5527<IntPtrT> {
    pub const internal_value_35bf8: MachineType = IntPtrT::kMachineType;
}

impl internal_MachineTypeOf_f5527<JSDispatchHandleT> {
    pub const internal_value_37ee8: MachineType = JSDispatchHandleT::kMachineType;
}

impl internal_MachineTypeOf_f5527<SandboxedPtrT> {
    pub const internal_value_78630: MachineType = SandboxedPtrT::kMachineType;
}

impl internal_MachineTypeOf_f5527<Simd128T> {
    pub const internal_value_7164b: MachineType = Simd128T::kMachineType;
}

impl internal_MachineTypeOf_f5527<TrustedPointerHandleT> {
    pub const internal_value_e8f34: MachineType = TrustedPointerHandleT::kMachineType;
}

impl internal_MachineTypeOf_f5527<Uint16T> {
    pub const internal_value_9610e: MachineType = Uint16T::kMachineType;
}

impl internal_MachineTypeOf_f5527<Uint32T> {
    pub const internal_value_c38d9: MachineType = Uint32T::kMachineType;
}

impl internal_MachineTypeOf_f5527<Uint64T> {
    pub const internal_value_e6629: MachineType = Uint64T::kMachineType;
}

impl internal_MachineTypeOf_f5527<Uint8T> {
    pub const internal_value_fa665: MachineType = Uint8T::kMachineType;
}

impl internal_MachineTypeOf_f5527<UintPtrT> {
    pub const internal_value_bae5b: MachineType = UintPtrT::kMachineType;
}

pub const internal_value_378da: MachineType =
    MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };

pub const internal_value_784b7: MachineType =
    MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };

pub const internal_value_3bd4d: MachineType =
    MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };

impl internal_MachineRepresentationOf_4e7d9<Word32T> {
    pub const internal_value_9ee1e: MachineRepresentation = Word32T::kMachineRepresentation;
}

impl internal_MachineRepresentationOf_4e7d9<WordT> {
    pub const internal_value_de82f: MachineRepresentation = WordT::kMachineRepresentation;
}

pub const internal_value_7e54b: MachineRepresentation = machine_representation::kWord32;

impl internal_MachineRepresentationOf_8e5b1<Float32T> {
    pub const internal_value_a1c58: MachineRepresentation = machine_representation::kFloat32;
}

impl internal_MachineRepresentationOf_8e5b1<Float64T> {
    pub const internal_value_1c25c: MachineRepresentation = machine_representation::kFloat64;
}

pub const internal_value_52e20: MachineRepresentation = machine_representation::kWord16;

impl internal_MachineRepresentationOf_8e5b1<SandboxedPtrT> {
    pub const internal_value_95272: MachineRepresentation = machine_representation::kSandboxedPointer;
}

impl internal_MachineRepresentationOf_8e5b1<Uint8T> {
    pub const internal_value_8c109: MachineRepresentation = machine_representation::kWord8;
}

impl internal_MachineRepresentationOf_01265<Smi> {
    pub const value: MachineRepresentation = machine_representation::kTaggedSigned;
}

pub const PhiMachineRepresentationOf_AllocationSite: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_ArrayList: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_BigInt: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_BytecodeArray: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_Code: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_Context: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_DescriptorArray: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_ExternalReference: MachineRepresentation =
    MachineRepresentationOf_ExternalReference::value;

pub const PhiMachineRepresentationOf_FixedArray: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_FixedArrayBase: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_Float32T: MachineRepresentation =
    internal_MachineRepresentationOf_8e5b1::<Float32T>::internal_value_a1c58;

pub const PhiMachineRepresentationOf_Float64T: MachineRepresentation =
    internal_MachineRepresentationOf_8e5b1::<Float64T>::internal_value_1c25c;

pub const PhiMachineRepresentationOf_HeapObject: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_IntPtrT: MachineRepresentation = internal_value_159b2;

pub const PhiMachineRepresentationOf_JSArray: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_JSFunction: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_JSObject: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_JSReceiver: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_JSRegExp: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_Map: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_Name: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_NativeContext: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_OrderedHashMap: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_OrderedHashSet: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_RegExpMatchInfo: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_Smi: MachineRepresentation = internal_MachineRepresentationOf_01265::<Smi>::value;

pub const PhiMachineRepresentationOf_34a7: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_Union_FixedArray_PropertyArray: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_JSAnyNotSmi: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_Union_Null_JSArray: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_ed91: MachineRepresentation = internal_value_ba666;

pub const PhiMachineRepresentationOf_Numeric: MachineRepresentation = internal_value_ba666;

pub const PhiMachineRepresentationOf_MaybeObject: MachineRepresentation = internal_value_ba666;

pub const PhiMachineRepresentationOf_Union_Undefined_JSObject: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_WordT: MachineRepresentation =
    internal_MachineRepresentationOf_4e7d9::<WordT>::internal_value_de82f;
