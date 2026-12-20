// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/tnode.h

use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation, machine_semantic};
use crate::src::compiler::node::Node;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordT {
    pub _empty: u8,
}

impl WordT {
    pub const kMachineRepresentation: MachineRepresentation = machine_representation::kWord64;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawPtrT {
    pub _empty: u8,
}

impl RawPtrT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kNone };
}

// A RawPtrT that is guaranteed to point into the sandbox.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxedPtrT {
    pub _empty: u8,
}

impl SandboxedPtrT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kSandboxedPointer, semantic_: machine_semantic::kInt64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Word32T {
    pub _empty: u8,
}

impl Word32T {
    pub const kMachineRepresentation: MachineRepresentation = machine_representation::kWord32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32T {
    pub _empty: u8,
}

impl Int32T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32T {
    pub _empty: u8,
}

impl Uint32T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int16T {
    pub _empty: u8,
}

impl Int16T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kInt32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint16T {
    pub _empty: [u8; 2],
}

impl Uint16T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int8T {
    pub _empty: u8,
}

impl Int8T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kInt32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint8T {
    pub _empty: [u8; 3],
}

impl Uint8T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int64T {
    pub _empty: u8,
}

impl Int64T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint64T {
    pub _empty: u8,
}

impl Uint64T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kUint64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntPtrT {
    pub _empty: u8,
}

impl IntPtrT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UintPtrT {
    pub _empty: u8,
}

impl UintPtrT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kUint64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerHandleT {
    pub _empty: u8,
}

impl ExternalPointerHandleT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerHandleT {
    pub _empty: u8,
}

impl CppHeapPointerHandleT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerHandleT {
    pub _empty: u8,
}

impl TrustedPointerHandleT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchHandleT {
    pub _empty: u8,
}

impl JSDispatchHandleT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerT {
    pub _empty: u8,
}

impl ExternalPointerT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerT {
    pub _empty: u8,
}

impl CppHeapPointerT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float16RawBitsT {
    pub _empty: u8,
}

impl Float16RawBitsT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32T {
    pub _empty: u8,
}

impl Float32T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64T {
    pub _empty: u8,
}

impl Float64T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber };
}

// Result of a comparison operation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoolT {
    pub _empty: u8,
}

impl BoolT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Simd128T {
    pub _empty: u8,
}

impl Simd128T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kSimd128, semantic_: machine_semantic::kNone };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Float32T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Float64T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_RawPtrT {
    pub _empty: u8,
}

impl MachineTypeOf_Float32T {
    pub const value: MachineType = Float32T::kMachineType;
}

impl MachineTypeOf_Float64T {
    pub const value: MachineType = Float64T::kMachineType;
}

impl MachineTypeOf_RawPtrT {
    pub const value: MachineType = RawPtrT::kMachineType;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Object {
    pub _empty: u8,
}

impl MachineTypeOf_Object {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_HeapObject {
    pub _empty: u8,
}

impl MachineTypeOf_HeapObject {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Smi {
    pub _empty: u8,
}

impl MachineTypeOf_Smi {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedSigned, semantic_: machine_semantic::kInt32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_ExternalReference {
    pub _empty: u8,
}

impl MachineTypeOf_ExternalReference {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kNone };
}

// If T defines kMachineType, then we take the machine representation from
// there.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_RawPtrT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_UintPtrT {
    pub _empty: u8,
}

impl MachineRepresentationOf_RawPtrT {
    pub const value: MachineRepresentation = machine_representation::kWord64;
}

impl MachineRepresentationOf_UintPtrT {
    pub const value: MachineRepresentation = machine_representation::kWord64;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Boolean {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Number {
    pub _empty: u8,
}

impl MachineRepresentationOf_Boolean {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Object {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_String_ {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSAny {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Number {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_ExternalReference {
    pub _empty: u8,
}

impl MachineRepresentationOf_ExternalReference {
    pub const value: MachineRepresentation = WordT::kMachineRepresentation;
}

pub const PhiMachineRepresentationOf_Boolean: MachineRepresentation = MachineRepresentationOf_Boolean::value;

pub const PhiMachineRepresentationOf_Object: MachineRepresentation = MachineRepresentationOf_Object::value;

pub const PhiMachineRepresentationOf_RawPtrT: MachineRepresentation = MachineRepresentationOf_RawPtrT::value;

pub const PhiMachineRepresentationOf_String_: MachineRepresentation = MachineRepresentationOf_String_::value;

pub const PhiMachineRepresentationOf_UintPtrT: MachineRepresentation = MachineRepresentationOf_UintPtrT::value;

pub const PhiMachineRepresentationOf_JSAny: MachineRepresentation = MachineRepresentationOf_JSAny::value;

pub const PhiMachineRepresentationOf_Number: MachineRepresentation = MachineRepresentationOf_Number::value;

pub const PhiMachineRepresentationOf_Word32T: MachineRepresentation = machine_representation::kWord32;

// TNode<T> is an SSA value with the static type tag T, which is one of the
// following:
//   - MaybeObject> represents the type of all tagged values, including weak
//     pointers.
//   - a subclass of internal::Object represents a non-weak tagged type.
//   - a subclass of internal::UntaggedT represents an untagged type
//   - ExternalReference
//   - PairT<T1, T2> for an operation returning two values, with types T1
//     and T2
//   - UnionOf<T1, T2, ...> represents a value of one of types T1, T2, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_BoolT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Boolean {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_BytecodeArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Code {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Context {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ExternalReference {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_False {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_FeedbackCell {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_FixedArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_FixedArrayBase {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Float16RawBitsT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Float32T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Float64T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_HeapNumber {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_HeapObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Hole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_I8x16T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_InstructionStream {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Int32T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Int64T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_IntPtrT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_IntegralT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSArrayBufferView {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSDispatchHandleT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSFunction {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSPromise {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSTypedArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Map {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Null {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Object {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Oddball {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PairT_Int32T_BoolT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PairT_Int64T_BoolT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PairT_IntPtrT_BoolT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PairT_Word32T_Word32T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_RawPtrT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ScopeInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Smi {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_String_ {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TaggedIndex {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_True {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Uint16T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Uint32T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Uint64T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Uint8T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_UintPtrT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSAny {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Number {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_MaybeObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_0ae0 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_UntaggedT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Word32T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Word64T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WordT {
    pub node_: *mut Node,
}

impl TNode_Boolean {
    #[inline]
    pub unsafe fn new_False(other: TNode_False) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_True(other: TNode_True) -> Self { Self { node_: other.node_ } }
}

impl TNode_HeapObject {
    #[inline]
    pub unsafe fn new_Context(other: TNode_Context) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FixedArray(other: TNode_FixedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FixedArrayBase(other: TNode_FixedArrayBase) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSArray(other: TNode_JSArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSArrayBufferView(other: TNode_JSArrayBufferView) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSObject(other: TNode_JSObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Map(other: TNode_Map) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ScopeInfo(other: TNode_ScopeInfo) -> Self { Self { node_: other.node_ } }
}

impl TNode_IntegralT {
    #[inline]
    pub unsafe fn new_BoolT(other: TNode_BoolT) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_IntPtrT(other: TNode_IntPtrT) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Uint8T(other: TNode_Uint8T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Word32T(other: TNode_Word32T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Word64T(other: TNode_Word64T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_WordT(other: TNode_WordT) -> Self { Self { node_: other.node_ } }
}

impl TNode_JSArrayBufferView {
    #[inline]
    pub unsafe fn new_JSTypedArray(other: TNode_JSTypedArray) -> Self { Self { node_: other.node_ } }
}

impl TNode_JSObject {
    #[inline]
    pub unsafe fn new_JSArray(other: TNode_JSArray) -> Self { Self { node_: other.node_ } }
}

impl TNode_Object {
    #[inline]
    pub unsafe fn new_Boolean(other: TNode_Boolean) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_BytecodeArray(other: TNode_BytecodeArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Context(other: TNode_Context) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_False(other: TNode_False) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FixedArray(other: TNode_FixedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FixedArrayBase(other: TNode_FixedArrayBase) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_HeapObject(other: TNode_HeapObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Hole(other: TNode_Hole) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_InstructionStream(other: TNode_InstructionStream) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSArray(other: TNode_JSArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSPromise(other: TNode_JSPromise) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Map(other: TNode_Map) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Null(other: TNode_Null) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Oddball(other: TNode_Oddball) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Smi(other: TNode_Smi) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_String_(other: TNode_String_) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Undefined(other: TNode_Undefined) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSAny(other: TNode_JSAny) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Number(other: TNode_Number) -> Self { Self { node_: other.node_ } }
}

impl TNode_RawPtrT {
    #[inline]
    pub unsafe fn new_ExternalReference(other: TNode_ExternalReference) -> Self { Self { node_: other.node_ } }
}

impl TNode_Uint32T {
    #[inline]
    pub unsafe fn new_Uint8T(other: TNode_Uint8T) -> Self { Self { node_: other.node_ } }
}

impl TNode_Number {
    #[inline]
    pub unsafe fn new_Smi(other: TNode_Smi) -> Self { Self { node_: other.node_ } }
}

impl TNode_0ae0 {
    #[inline]
    pub unsafe fn new_Object(other: TNode_Object) -> Self { Self { node_: other.node_ } }
}

impl TNode_Word32T {
    #[inline]
    pub unsafe fn new_BoolT(other: TNode_BoolT) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Int32T(other: TNode_Int32T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Uint32T(other: TNode_Uint32T) -> Self { Self { node_: other.node_ } }
}

impl TNode_WordT {
    #[inline]
    pub unsafe fn new_IntPtrT(other: TNode_IntPtrT) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_RawPtrT(other: TNode_RawPtrT) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_UintPtrT(other: TNode_UintPtrT) -> Self { Self { node_: other.node_ } }
}

impl TNode_BoolT {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_Object {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_Uint32T {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_JSAny {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_Number {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_BoolT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Boolean {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_BytecodeArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Code {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Context {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ExternalReference {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_False {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_FeedbackCell {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_FixedArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_FixedArrayBase {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Float16RawBitsT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Float32T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Float64T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_HeapNumber {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_HeapObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Hole {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_I8x16T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_InstructionStream {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Int32T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Int64T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_IntPtrT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_IntegralT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSArrayBufferView {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSDispatchHandleT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSFunction {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSPromise {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Map {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Null {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Object {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_RawPtrT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Smi {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_String_ {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_True {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Uint16T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Uint32T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Uint64T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Uint8T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_UintPtrT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSAny {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Number {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_MaybeObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_0ae0 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_UntaggedT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Word32T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Word64T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WordT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_BoolT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Boolean {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Code {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Context {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_ExternalReference {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_False {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_FeedbackCell {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_FixedArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_FixedArrayBase {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Float16RawBitsT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Float32T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Float64T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_HeapNumber {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_HeapObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Hole {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_I8x16T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_InstructionStream {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Int32T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Int64T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_IntPtrT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_JSArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_JSArrayBufferView {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSDispatchHandleT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_JSFunction {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSPromise {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSTypedArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Map {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Null {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Object {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Oddball {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_PairT_Int32T_BoolT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_PairT_Int64T_BoolT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_PairT_IntPtrT_BoolT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_PairT_Word32T_Word32T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_RawPtrT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_ScopeInfo {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Smi {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_String_ {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_TaggedIndex {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_True {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Uint16T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Uint32T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Uint64T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Uint8T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_UintPtrT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSAny {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Number {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_UntaggedT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Word32T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Word64T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_WordT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_BoolT {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Boolean {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Code {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Context {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ExternalReference {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_False {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_FeedbackCell {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_FixedArray {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_FixedArrayBase {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Float16RawBitsT {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Float32T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Float64T {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_HeapNumber {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_HeapObject {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Hole {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_I8x16T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_InstructionStream {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Int32T {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Int64T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_IntPtrT {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSArray {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSArrayBufferView {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSDispatchHandleT {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSFunction {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSPromise {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSTypedArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Map {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Null {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Object {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Oddball {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_PairT_Int32T_BoolT {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_PairT_Int64T_BoolT {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_PairT_IntPtrT_BoolT {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_PairT_Word32T_Word32T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_RawPtrT {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ScopeInfo {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Smi {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_String_ {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_TaggedIndex {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_True {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Uint16T {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Uint32T {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Uint64T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Uint8T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_UintPtrT {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSAny {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Number {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_UntaggedT {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Word32T {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Word64T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_WordT {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

// SloppyTNode<T> is a variant of TNode<T> and allows implicit casts from
// Node*. It is intended for function arguments as long as some call sites
// still use untyped Node* arguments.
// TODO(turbofan): Delete this class once transition is finished.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyTNode_Int32T {
    pub base: TNode_Int32T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyTNode_Uint32T {
    pub base: TNode_Uint32T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyTNode_Uint64T {
    pub base: TNode_Uint64T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyTNode_Word32T {
    pub base: TNode_Word32T,
}

impl SloppyTNode_Int32T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: TNode_Int32T::new_Node_ptr(node) } }
}

impl SloppyTNode_Uint32T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: TNode_Uint32T::new_Node_ptr(node) } }
}

impl SloppyTNode_Word32T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: TNode_Word32T::new_Node_ptr(node) } }
}

impl SloppyTNode_Int32T {
    #[inline]
    pub unsafe fn new_Int32T(other: TNode_Int32T) -> Self { Self { base: other } }
}

impl SloppyTNode_Uint32T {
    #[inline]
    pub unsafe fn new_Uint32T(other: TNode_Uint32T) -> Self { Self { base: other } }
}

impl SloppyTNode_Uint64T {
    #[inline]
    pub unsafe fn new_Uint64T(other: TNode_Uint64T) -> Self { Self { base: other } }
}

impl SloppyTNode_Word32T {
    #[inline]
    pub unsafe fn new_BoolT(other: TNode_BoolT) -> Self { Self { base: TNode_Word32T::new_BoolT(other) } }

    #[inline]
    pub unsafe fn new_Int32T(other: TNode_Int32T) -> Self { Self { base: TNode_Word32T::new_Int32T(other) } }

    #[inline]
    pub unsafe fn new_Uint32T(other: TNode_Uint32T) -> Self { Self { base: TNode_Word32T::new_Uint32T(other) } }

    #[inline]
    pub unsafe fn new_Word32T(other: TNode_Word32T) -> Self { Self { base: other } }
}
