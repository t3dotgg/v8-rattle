// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/index.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::src::base::hashing::hash_value_u32;
use crate::src::base::vector::{Vector_OpIndex, Vector_const_OpIndex, Vector_const_V_Any};
use crate::src::compiler::turboshaft::operations::op_shl_OpIndex;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MaybeRegisterRepresentation, RegisterRepresentation, WordRepresentation,
    maybe_register_representation_enum,
};
use crate::src::copies::lib::__optional::optional::{optional_Tagged_Smi, optional_f32, optional_f64, optional_u32};
use crate::src::objects::tagged::Tagged_Smi;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase_MixingHashState, MixingHashState};

// Operations occupy at least 2 slots, therefore we assign one id per two slots.
pub const kSlotsPerId: usize = 2;

// `OpIndex` is an offset from the beginning of the operations buffer.
// Compared to `Operation*`, it is more memory efficient (32bit) and stable when
// the operations buffer is re-allocated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpIndex {
    // In DEBUG builds, the offset's second lowest bit contains the graph
    // generation % 2, so one should keep this in mind when looking at the value
    // of the offset.
    pub offset_: u32,
}

impl OpIndex {
    // We make this constructor protected so that integers are not easily
    // convertible to OpIndex. FromOffset should be used instead to create an
    // OpIndex from an offset.
    #[inline]
    pub unsafe fn new_u32(offset: u32) -> Self { Self { offset_: offset } }

    #[inline]
    pub unsafe fn FromOffset(offset: u32, generation_bit: u32) -> Self { Self::new_u32(offset) }

    #[inline]
    pub unsafe fn new() -> Self { Self { offset_: u32::MAX } }

    #[inline]
    pub unsafe fn id(self) -> u32 { (self.offset_ as usize / size_of::<usize>() / kSlotsPerId) as u32 }

    #[inline]
    pub unsafe fn hash(self) -> u32 { (self.offset_ as usize / size_of::<usize>() / kSlotsPerId) as u32 }

    #[inline]
    pub unsafe fn offset(self) -> u32 { self.offset_ }

    #[inline]
    pub unsafe fn valid(self) -> bool { self.op_ne(Self::Invalid()) }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new() }

    // Encode an external node id (e.g. Turbofan or Maglev) in the `OpIndex` type.
    // Only used for node origins that point to nodes in a different graph.
    #[inline]
    pub unsafe fn EncodeExternalId(id: u32) -> Self {
        let mut result = Self::new_u32(id.wrapping_mul(size_of::<usize>() as u32));
        result.offset_ = result.offset_.wrapping_add(Self::kExternalIdFlag);
        result
    }

    #[inline]
    pub unsafe fn DecodeExternalId(self) -> u32 { (self.offset_ as usize / size_of::<usize>()) as u32 }

    #[inline]
    pub unsafe fn IsExternalId(self) -> bool {
        self.offset_ as usize % size_of::<usize>() == Self::kExternalIdFlag as usize
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.offset_ == other.offset_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.offset_ != other.offset_ }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.offset_ < other.offset_ }

    #[inline]
    pub unsafe fn op_gt(self, other: Self) -> bool { self.offset_ > other.offset_ }

    #[inline]
    pub unsafe fn op_le(self, other: Self) -> bool { self.offset_ <= other.offset_ }

    pub const kExternalIdFlag: u32 = 1;
}

#[inline]
pub unsafe fn AbslHashValue_MixingHashState(h: MixingHashState, idx: *const OpIndex) -> MixingHashState {
    HashStateBase_MixingHashState::combine_u32(h, &raw const (*idx).offset_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalOpIndex {
    pub base: OpIndex,
}

impl OptionalOpIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }

    #[inline]
    pub unsafe fn new_OpIndex(other: OpIndex) -> Self { Self { base: other } }

    #[inline]
    pub unsafe fn Nullopt() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.valid() }

    #[inline]
    pub unsafe fn value(self) -> OpIndex { self.base }

    #[inline]
    pub unsafe fn value_or_invalid(self) -> OpIndex { self.base }
}

#[inline]
pub unsafe fn AbslHashValue_MixingHashState_OptionalOpIndex_ref(
    h: MixingHashState,
    idx: *const OptionalOpIndex,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_u32(h, &raw const (*idx).base.offset_)
}

#[inline(always)]
pub unsafe fn op_shl(os: *mut ostream, idx: OptionalOpIndex) -> *mut ostream {
    op_shl_OpIndex(os, idx.value_or_invalid())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Word32 {
    pub _empty: u8,
}

impl v_traits_Word32 {
    pub const rep: WordRepresentation = WordRepresentation {
        base: RegisterRepresentation {
            base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kWord32 },
        },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Word64 {
    pub _empty: u8,
}

impl v_traits_Word64 {
    pub const rep: WordRepresentation = WordRepresentation {
        base: RegisterRepresentation {
            base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kWord64 },
        },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Float32 {
    pub _empty: u8,
}

impl v_traits_Float32 {
    pub const rep: FloatRepresentation = FloatRepresentation {
        base: RegisterRepresentation {
            base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kFloat32 },
        },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Float64 {
    pub _empty: u8,
}

impl v_traits_Float64 {
    pub const rep: FloatRepresentation = FloatRepresentation {
        base: RegisterRepresentation {
            base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kFloat64 },
        },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Smi {
    pub _empty: u8,
}

impl v_traits_Smi {
    pub const rep: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_BigInt {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Boolean {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_HeapNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_HeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_InternalizedString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Map {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_WasmFuncRef {
    pub _empty: u8,
}

impl v_traits_BigInt {
    pub const rep: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
    };
}

impl v_traits_Boolean {
    pub const rep: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
    };
}

impl v_traits_FixedArray {
    pub const rep: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
    };
}

impl v_traits_HeapNumber {
    pub const rep: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
    };
}

impl v_traits_HeapObject {
    pub const rep: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
    };
}

impl v_traits_InternalizedString {
    pub const rep: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
    };
}

impl v_traits_Map {
    pub const rep: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
    };
}

impl v_traits_Object {
    pub const rep: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
    };
}

impl v_traits_String_ {
    pub const rep: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
    };
}

impl v_traits_WasmFuncRef {
    pub const rep: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_bc63 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Union_HeapNumber_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Union_Smi_HeapNumber_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Number {
    pub _empty: u8,
}

impl v_traits_bc63 {
    pub const rep: RegisterRepresentation = v_traits_FixedArray::rep;
}

impl v_traits_Union_HeapNumber_Undefined {
    pub const rep: RegisterRepresentation = v_traits_HeapNumber::rep;
}

impl v_traits_Union_Smi_HeapNumber_Undefined {
    pub const rep: RegisterRepresentation = v_traits_Smi::rep;
}

impl v_traits_Number {
    pub const rep: RegisterRepresentation = v_traits_Smi::rep;
}

// V<> represents an SSA-value that is parameterized with the type of the value.
// Types from the `Object` hierarchy can be provided as well as the abstract
// representation classes (`Word32`, ...) defined above.
// Prefer using V<> instead of a plain OpIndex where possible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_BigInt {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Boolean {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_ByteArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Code {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_ConsString {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Context {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_ContextCell {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_DescriptorArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_EphemeronHashTable {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_ExposedTrustedObject {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_False {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_FeedbackCell {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_FeedbackVector {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_FixedArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_FixedDoubleArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_FreshlyAllocatedBigInt {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_FunctionTemplateInfo {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_HashTableHole {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_HeapNumber {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_HeapObject {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_InternalizedString {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSArrayBufferView {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSDataView {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSFunction {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSGeneratorObject {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSGlobalProxy {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSObject {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSPrimitiveWrapper {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSReceiver {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSTypedArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSWeakCollection {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Map {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Name {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_NativeContext {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Null {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Object {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_ObjectBoilerplateDescription {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_PropertyArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_ProtectedFixedArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_ScopeInfo {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_SeqOneByteString {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_SeqTwoByteString {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_SharedFunctionInfo {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Smi {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_String_ {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Symbol {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_TheHole {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_True {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_TrustedFixedAddressArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_TrustedFixedArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_TurbofanType {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_TurboshaftType {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Undefined {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Union_ByteArray_FixedArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_4d42 {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Union_HeapNumber_Undefined {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSAny {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSPrimitive {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Numeric {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_91dc {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Union_Smi_HeapNumber_Undefined {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Number {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_MaybeObject {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Union_String__Undefined {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Union_String__WasmNull_Null {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Union_String__WasmNull {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Union_WasmArray_WasmNull {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_bf85 {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Union_WasmStruct_WasmCustomMap {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_ae62 {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmContinuationObject {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmCustomMap {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmDispatchTable {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmDispatchTableForImports {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmExceptionTag {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmFuncRef {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmFunctionData {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmImportData {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmInternalFunction {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmNull {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmStackObject {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmStringViewIter {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmStruct {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmTableObject {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmTrustedInstanceData {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WasmTypeInfo {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_WeakFixedArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Any {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_EagerFrameState {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Float32 {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Float64 {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_LazyFrameState {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_None_ {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Tuple_Object_Word64_Word32 {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Tuple_Any_Any {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Tuple_Word_Word32 {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Tuple_Word32_Any {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Word32Pair {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Tuple_Word64_Word32 {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Word64Pair {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_AnyOrNone {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_AnyFrameState {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Float {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Untagged {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Word {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_CallTarget {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Simd128 {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Simd256 {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Word32 {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Word64 {
    pub base: OpIndex,
}

impl V_BigInt {
    pub const rep: RegisterRepresentation = v_traits_BigInt::rep;
}

impl V_Boolean {
    pub const rep: RegisterRepresentation = v_traits_Boolean::rep;
}

impl V_HeapObject {
    pub const rep: RegisterRepresentation = v_traits_HeapObject::rep;
}

pub static V_HeapObject_rep_: rt::Const<RegisterRepresentation> = rt::Const::new(V_HeapObject::rep);

impl V_InternalizedString {
    pub const rep: RegisterRepresentation = v_traits_InternalizedString::rep;
}

impl V_Map {
    pub const rep: RegisterRepresentation = v_traits_Map::rep;
}

pub static V_Map_rep_: rt::Const<RegisterRepresentation> = rt::Const::new(V_Map::rep);

impl V_Object {
    pub const rep: RegisterRepresentation = v_traits_Object::rep;
}

pub static V_Object_rep_: rt::Const<RegisterRepresentation> = rt::Const::new(V_Object::rep);

impl V_Smi {
    pub const rep: RegisterRepresentation = v_traits_Smi::rep;
}

impl V_String_ {
    pub const rep: RegisterRepresentation = v_traits_String_::rep;
}

pub static V_String__rep_: rt::Const<RegisterRepresentation> = rt::Const::new(V_String_::rep);

impl V_4d42 {
    pub const rep: RegisterRepresentation = v_traits_bc63::rep;
}

impl V_Union_HeapNumber_Undefined {
    pub const rep: RegisterRepresentation = v_traits_Union_HeapNumber_Undefined::rep;
}

impl V_Union_Smi_HeapNumber_Undefined {
    pub const rep: RegisterRepresentation = v_traits_Union_Smi_HeapNumber_Undefined::rep;
}

impl V_Number {
    pub const rep: RegisterRepresentation = v_traits_Number::rep;
}

pub static V_Number_rep_: rt::Const<RegisterRepresentation> = rt::Const::new(V_Number::rep);

impl V_WasmFuncRef {
    pub const rep: RegisterRepresentation = v_traits_WasmFuncRef::rep;
}

impl V_Float32 {
    pub const rep: FloatRepresentation = v_traits_Float32::rep;
}

pub static V_Float32_rep_: rt::Const<FloatRepresentation> = rt::Const::new(V_Float32::rep);

impl V_Float64 {
    pub const rep: FloatRepresentation = v_traits_Float64::rep;
}

pub static V_Float64_rep_: rt::Const<FloatRepresentation> = rt::Const::new(V_Float64::rep);

impl V_Word32 {
    pub const rep: WordRepresentation = v_traits_Word32::rep;
}

pub static V_Word32_rep_: rt::Const<WordRepresentation> = rt::Const::new(V_Word32::rep);

impl V_Word64 {
    pub const rep: WordRepresentation = v_traits_Word64::rep;
}

pub static V_Word64_rep_: rt::Const<WordRepresentation> = rt::Const::new(V_Word64::rep);

impl V_BigInt {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Boolean {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_FixedArray {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_HeapObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_InternalizedString {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_JSFunction {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_JSObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Map {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_NativeContext {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Object {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Smi {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_String_ {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_TurbofanType {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_4d42 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_JSAny {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Union_Smi_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Number {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Union_String__WasmNull_Null {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Union_WasmStruct_WasmCustomMap {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_WasmDispatchTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_WasmFuncRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_WasmTrustedInstanceData {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Any {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_EagerFrameState {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Float32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Float64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_None_ {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Word64Pair {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Float {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Word {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_CallTarget {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Simd128 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Simd256 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Word32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Word64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Boolean {
    // V<T> is implicitly constructible from V<U> iff
    // `v_traits<T>::implicitly_constructible_from<U>::value`. This is typically
    // the case if T == U or T is a subclass of U. Different types may specify
    // different conversion rules in the corresponding `v_traits` when necessary.
    #[inline]
    pub unsafe fn new_False(index: V_False) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_True(index: V_True) -> Self { Self { base: index.base } }
}

impl V_Context {
    #[inline]
    pub unsafe fn new_NativeContext(index: V_NativeContext) -> Self { Self { base: index.base } }
}

impl V_FixedArray {
    #[inline]
    pub unsafe fn new_EphemeronHashTable(index: V_EphemeronHashTable) -> Self { Self { base: index.base } }
}

impl V_HeapObject {
    #[inline]
    pub unsafe fn new_Context(index: V_Context) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_ExposedTrustedObject(index: V_ExposedTrustedObject) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_FeedbackVector(index: V_FeedbackVector) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_HeapNumber(index: V_HeapNumber) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSArray(index: V_JSArray) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Map(index: V_Map) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_NativeContext(index: V_NativeContext) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Null(index: V_Null) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_SharedFunctionInfo(index: V_SharedFunctionInfo) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_String_(index: V_String_) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Undefined(index: V_Undefined) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Union_String__WasmNull_Null(index: V_Union_String__WasmNull_Null) -> Self {
        Self { base: index.base }
    }

    #[inline]
    pub unsafe fn new_WasmArray(index: V_WasmArray) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmCustomMap(index: V_WasmCustomMap) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmFuncRef(index: V_WasmFuncRef) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmTrustedInstanceData(index: V_WasmTrustedInstanceData) -> Self { Self { base: index.base } }
}

impl V_Map {
    #[inline]
    pub unsafe fn new_WasmCustomMap(index: V_WasmCustomMap) -> Self { Self { base: index.base } }
}

impl V_Object {
    #[inline]
    pub unsafe fn new_BigInt(index: V_BigInt) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Boolean(index: V_Boolean) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Context(index: V_Context) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_ContextCell(index: V_ContextCell) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_DescriptorArray(index: V_DescriptorArray) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_False(index: V_False) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_FixedArray(index: V_FixedArray) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_FunctionTemplateInfo(index: V_FunctionTemplateInfo) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_HeapNumber(index: V_HeapNumber) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_HeapObject(index: V_HeapObject) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSArray(index: V_JSArray) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSArrayBufferView(index: V_JSArrayBufferView) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSDataView(index: V_JSDataView) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSFunction(index: V_JSFunction) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSGeneratorObject(index: V_JSGeneratorObject) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSGlobalProxy(index: V_JSGlobalProxy) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSObject(index: V_JSObject) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSPrimitiveWrapper(index: V_JSPrimitiveWrapper) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSReceiver(index: V_JSReceiver) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSTypedArray(index: V_JSTypedArray) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSWeakCollection(index: V_JSWeakCollection) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Map(index: V_Map) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Name(index: V_Name) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_NativeContext(index: V_NativeContext) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Null(index: V_Null) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_PropertyArray(index: V_PropertyArray) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_ProtectedFixedArray(index: V_ProtectedFixedArray) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_SharedFunctionInfo(index: V_SharedFunctionInfo) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Smi(index: V_Smi) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_String_(index: V_String_) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_True(index: V_True) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Undefined(index: V_Undefined) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSAny(index: V_JSAny) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSPrimitive(index: V_JSPrimitive) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Numeric(index: V_Numeric) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_4947(index: V_91dc) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Number(index: V_Number) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Union_String__WasmNull(index: V_Union_String__WasmNull) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Union_WasmArray_WasmNull(index: V_Union_WasmArray_WasmNull) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_3e32(index: V_bf85) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmCustomMap(index: V_WasmCustomMap) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmDispatchTable(index: V_WasmDispatchTable) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmDispatchTableForImports(index: V_WasmDispatchTableForImports) -> Self {
        Self { base: index.base }
    }

    #[inline]
    pub unsafe fn new_WasmExceptionTag(index: V_WasmExceptionTag) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmFuncRef(index: V_WasmFuncRef) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmFunctionData(index: V_WasmFunctionData) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmImportData(index: V_WasmImportData) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmInternalFunction(index: V_WasmInternalFunction) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmNull(index: V_WasmNull) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmStackObject(index: V_WasmStackObject) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmTrustedInstanceData(index: V_WasmTrustedInstanceData) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WeakFixedArray(index: V_WeakFixedArray) -> Self { Self { base: index.base } }
}

impl V_String_ {
    #[inline]
    pub unsafe fn new_InternalizedString(index: V_InternalizedString) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_SeqOneByteString(index: V_SeqOneByteString) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_SeqTwoByteString(index: V_SeqTwoByteString) -> Self { Self { base: index.base } }
}

impl V_4d42 {
    #[inline]
    pub unsafe fn new_FixedArray(index: V_FixedArray) -> Self { Self { base: index.base } }
}

impl V_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn new_HeapNumber(index: V_HeapNumber) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Undefined(index: V_Undefined) -> Self { Self { base: index.base } }
}

impl V_JSPrimitive {
    #[inline]
    pub unsafe fn new_BigInt(index: V_BigInt) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Boolean(index: V_Boolean) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_HeapNumber(index: V_HeapNumber) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Smi(index: V_Smi) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_String_(index: V_String_) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Union_HeapNumber_Undefined(index: V_Union_HeapNumber_Undefined) -> Self {
        Self { base: index.base }
    }

    #[inline]
    pub unsafe fn new_Number(index: V_Number) -> Self { Self { base: index.base } }
}

impl V_Union_Smi_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn new_Smi(index: V_Smi) -> Self { Self { base: index.base } }
}

impl V_Number {
    #[inline]
    pub unsafe fn new_HeapNumber(index: V_HeapNumber) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Smi(index: V_Smi) -> Self { Self { base: index.base } }
}

impl V_MaybeObject {
    #[inline]
    pub unsafe fn new_ExposedTrustedObject(index: V_ExposedTrustedObject) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_False(index: V_False) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_FeedbackCell(index: V_FeedbackCell) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_HashTableHole(index: V_HashTableHole) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_HeapObject(index: V_HeapObject) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_InternalizedString(index: V_InternalizedString) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Map(index: V_Map) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Name(index: V_Name) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Null(index: V_Null) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Object(index: V_Object) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Smi(index: V_Smi) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_String_(index: V_String_) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_TheHole(index: V_TheHole) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_True(index: V_True) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Undefined(index: V_Undefined) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSPrimitive(index: V_JSPrimitive) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Numeric(index: V_Numeric) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmContinuationObject(index: V_WasmContinuationObject) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmExceptionTag(index: V_WasmExceptionTag) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmNull(index: V_WasmNull) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmTrustedInstanceData(index: V_WasmTrustedInstanceData) -> Self { Self { base: index.base } }
}

impl V_Union_String__WasmNull_Null {
    #[inline]
    pub unsafe fn new_Union_String__WasmNull(index: V_Union_String__WasmNull) -> Self { Self { base: index.base } }
}

impl V_Union_WasmArray_WasmNull {
    #[inline]
    pub unsafe fn new_WasmArray(index: V_WasmArray) -> Self { Self { base: index.base } }
}

impl V_bf85 {
    #[inline]
    pub unsafe fn new_Union_WasmStruct_WasmCustomMap(index: V_Union_WasmStruct_WasmCustomMap) -> Self {
        Self { base: index.base }
    }
}

impl V_Union_WasmStruct_WasmCustomMap {
    #[inline]
    pub unsafe fn new_WasmStruct(index: V_WasmStruct) -> Self { Self { base: index.base } }
}

impl V_Any {
    #[inline]
    pub unsafe fn new_BigInt(index: V_BigInt) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Boolean(index: V_Boolean) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_ByteArray(index: V_ByteArray) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_ConsString(index: V_ConsString) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Context(index: V_Context) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_False(index: V_False) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_FixedArray(index: V_FixedArray) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_HeapNumber(index: V_HeapNumber) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_HeapObject(index: V_HeapObject) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_InternalizedString(index: V_InternalizedString) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSFunction(index: V_JSFunction) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Map(index: V_Map) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Object(index: V_Object) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_PropertyArray(index: V_PropertyArray) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Smi(index: V_Smi) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_String_(index: V_String_) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_TheHole(index: V_TheHole) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_True(index: V_True) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Undefined(index: V_Undefined) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_f6f9(index: V_4d42) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSPrimitive(index: V_JSPrimitive) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Union_Smi_HeapNumber_Undefined(index: V_Union_Smi_HeapNumber_Undefined) -> Self {
        Self { base: index.base }
    }

    #[inline]
    pub unsafe fn new_Number(index: V_Number) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_MaybeObject(index: V_MaybeObject) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Union_String__WasmNull(index: V_Union_String__WasmNull) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Union_WasmArray_WasmNull(index: V_Union_WasmArray_WasmNull) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_8e6e(index: V_bf85) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Union_WasmStruct_WasmCustomMap(index: V_Union_WasmStruct_WasmCustomMap) -> Self {
        Self { base: index.base }
    }

    #[inline]
    pub unsafe fn new_WasmArray(index: V_WasmArray) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmContinuationObject(index: V_WasmContinuationObject) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmFuncRef(index: V_WasmFuncRef) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmStackObject(index: V_WasmStackObject) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmStringViewIter(index: V_WasmStringViewIter) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Float32(index: V_Float32) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Float64(index: V_Float64) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Tuple_Object_Word64_Word32(index: V_Tuple_Object_Word64_Word32) -> Self {
        Self { base: index.base }
    }

    #[inline]
    pub unsafe fn new_Tuple_Word_Word32(index: V_Tuple_Word_Word32) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Tuple_Word32_Any(index: V_Tuple_Word32_Any) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word32Pair(index: V_Word32Pair) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Tuple_Word64_Word32(index: V_Tuple_Word64_Word32) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word64Pair(index: V_Word64Pair) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_AnyOrNone(index: V_AnyOrNone) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Float(index: V_Float) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Untagged(index: V_Untagged) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word(index: V_Word) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_CallTarget(index: V_CallTarget) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Simd128(index: V_Simd128) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word32(index: V_Word32) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word64(index: V_Word64) -> Self { Self { base: index.base } }
}

impl V_Tuple_Word_Word32 {
    #[inline]
    pub unsafe fn new_Word32Pair(index: V_Word32Pair) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Tuple_Word64_Word32(index: V_Tuple_Word64_Word32) -> Self { Self { base: index.base } }
}

impl V_AnyOrNone {
    #[inline]
    pub unsafe fn new_String_(index: V_String_) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSPrimitive(index: V_JSPrimitive) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Any(index: V_Any) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Float(index: V_Float) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Untagged(index: V_Untagged) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word(index: V_Word) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Simd128(index: V_Simd128) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word32(index: V_Word32) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word64(index: V_Word64) -> Self { Self { base: index.base } }
}

impl V_AnyFrameState {
    #[inline]
    pub unsafe fn new_EagerFrameState(index: V_EagerFrameState) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_LazyFrameState(index: V_LazyFrameState) -> Self { Self { base: index.base } }
}

impl V_Float {
    #[inline]
    pub unsafe fn new_Float32(index: V_Float32) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Float64(index: V_Float64) -> Self { Self { base: index.base } }
}

impl V_Untagged {
    #[inline]
    pub unsafe fn new_Float32(index: V_Float32) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Float64(index: V_Float64) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Float(index: V_Float) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word(index: V_Word) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word32(index: V_Word32) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word64(index: V_Word64) -> Self { Self { base: index.base } }
}

impl V_Word {
    #[inline]
    pub unsafe fn new_Word32(index: V_Word32) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word64(index: V_Word64) -> Self { Self { base: index.base } }
}

impl V_CallTarget {
    #[inline]
    pub unsafe fn new_Code(index: V_Code) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_JSFunction(index: V_JSFunction) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Smi(index: V_Smi) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word32(index: V_Word32) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Word64(index: V_Word64) -> Self { Self { base: index.base } }
}

impl V_BigInt {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_Boolean {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_Context {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_FixedArray {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_JSFunction {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_JSObject {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_JSReceiver {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_Map {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_NativeContext {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_Object {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_Smi {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_String_ {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_JSAny {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_Numeric {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_Number {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_WasmFuncRef {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_Any {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_EagerFrameState {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_Float32 {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_Float64 {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_LazyFrameState {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_None_ {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_AnyOrNone {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_Word {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_Word32 {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_Word64 {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_BigInt {
    #[inline]
    pub unsafe fn Cast_FreshlyAllocatedBigInt(index: V_FreshlyAllocatedBigInt) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Numeric(index: V_Numeric) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_AnyOrNone(index: V_AnyOrNone) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Boolean {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_ByteArray {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Context {
    #[inline]
    pub unsafe fn Cast_HeapObject(index: V_HeapObject) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Smi(index: V_Smi) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_ContextCell {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_ExposedTrustedObject {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_ed0c(index: V_ae62) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_FixedArray {
    #[inline]
    pub unsafe fn Cast_HeapObject(index: V_HeapObject) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_HeapNumber {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_JSPrimitive(index: V_JSPrimitive) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Number(index: V_Number) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_HeapObject {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_JSPrimitive(index: V_JSPrimitive) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_InternalizedString {
    #[inline]
    pub unsafe fn Cast_HeapObject(index: V_HeapObject) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_JSArrayBufferView {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_JSDataView {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_JSFunction {
    #[inline]
    pub unsafe fn Cast_JSReceiver(index: V_JSReceiver) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_JSPrimitiveWrapper {
    #[inline]
    pub unsafe fn Cast_HeapObject(index: V_HeapObject) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_JSReceiver {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Map {
    #[inline]
    pub unsafe fn Cast_HeapObject(index: V_HeapObject) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Object {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_AnyOrNone(index: V_AnyOrNone) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_ProtectedFixedArray {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Smi {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_JSPrimitive(index: V_JSPrimitive) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Number(index: V_Number) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Word32(index: V_Word32) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_String_ {
    #[inline]
    pub unsafe fn Cast_HeapObject(index: V_HeapObject) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_JSPrimitive(index: V_JSPrimitive) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_AnyOrNone(index: V_AnyOrNone) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Symbol {
    #[inline]
    pub unsafe fn Cast_HeapObject(index: V_HeapObject) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_TrustedFixedAddressArray {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_TrustedFixedArray {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_JSAny {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_JSPrimitive {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_91dc {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_JSPrimitive(index: V_JSPrimitive) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Union_Smi_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn Cast_JSPrimitive(index: V_JSPrimitive) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Number {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_JSPrimitive(index: V_JSPrimitive) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_MaybeObject {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Union_WasmArray_WasmNull {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_bf85 {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_WasmArray {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Union_WasmArray_WasmNull(index: V_Union_WasmArray_WasmNull) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_WasmCustomMap {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_WasmDispatchTable {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_WasmExceptionTag {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_WasmFuncRef {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_WasmFunctionData {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_WasmInternalFunction {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_WasmStringViewIter {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_WasmTableObject {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_WasmTrustedInstanceData {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Float32 {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Float(index: V_Float) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Float64 {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Float(index: V_Float) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Untagged(index: V_Untagged) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Tuple_Any_Any {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Tuple_Word_Word32 {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Word32Pair {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Tuple_Word_Word32(index: V_Tuple_Word_Word32) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Tuple_Word64_Word32 {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Tuple_Word_Word32(index: V_Tuple_Word_Word32) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_AnyFrameState {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Float {
    #[inline]
    pub unsafe fn Cast_Untagged(index: V_Untagged) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Word {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_CallTarget {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Simd128 {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Word32 {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Smi(index: V_Smi) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_AnyOrNone(index: V_AnyOrNone) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Untagged(index: V_Untagged) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Word(index: V_Word) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Word64 {
    #[inline]
    pub unsafe fn Cast_Any(index: V_Any) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Untagged(index: V_Untagged) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast_Word(index: V_Word) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_BigInt {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Context {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_FixedArray {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_HeapNumber {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_HeapObject {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_JSArray {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_JSArrayBufferView {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_JSDataView {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_JSFunction {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_JSGlobalProxy {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_JSPrimitiveWrapper {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_JSReceiver {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_JSTypedArray {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_JSWeakCollection {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Map {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Object {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Smi {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_String_ {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_JSPrimitive {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Union_String__Undefined {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Union_WasmArray_WasmNull {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_bf85 {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_WasmFuncRef {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_WasmInternalFunction {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_WasmTrustedInstanceData {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Any {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_EagerFrameState {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Float32 {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Float64 {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_LazyFrameState {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_AnyFrameState {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Float {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Untagged {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Word {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_CallTarget {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Simd128 {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Simd256 {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Word32 {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Word64 {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Boolean {
    // The difference between Cast and CastIfNeeded is that Cast disallows
    // upcasting to avoid redundant Casts, whereas CastIfNeeded doesn't. In the
    // vast majority of cases, Cast should be preferred. However, in a few cases,
    // typically within templated functions, upcasting can be necessary, in which
    // case CastIfNeeded can be used.
    #[inline]
    pub unsafe fn CastIfNeeded_AnyOrNone(index: V_AnyOrNone) -> Self { Self::new_OpIndex(index.base) }
}

impl V_Context {
    #[inline]
    pub unsafe fn CastIfNeeded_Any(index: V_Any) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_DescriptorArray {
    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_EphemeronHashTable {
    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_HeapObject {
    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_InternalizedString {
    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_JSFunction {
    #[inline]
    pub unsafe fn CastIfNeeded_Any(index: V_Any) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_AnyOrNone(index: V_AnyOrNone) -> Self { Self::new_OpIndex(index.base) }
}

impl V_JSObject {
    #[inline]
    pub unsafe fn CastIfNeeded_AnyOrNone(index: V_AnyOrNone) -> Self { Self::new_OpIndex(index.base) }
}

impl V_Map {
    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_NativeContext {
    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_Object {
    #[inline]
    pub unsafe fn CastIfNeeded_Any(index: V_Any) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_AnyOrNone(index: V_AnyOrNone) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_SharedFunctionInfo {
    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_Smi {
    #[inline]
    pub unsafe fn CastIfNeeded_Any(index: V_Any) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_AnyOrNone(index: V_AnyOrNone) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_String_ {
    #[inline]
    pub unsafe fn CastIfNeeded_Any(index: V_Any) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_AnyOrNone(index: V_AnyOrNone) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_JSAny {
    #[inline]
    pub unsafe fn CastIfNeeded_Any(index: V_Any) -> Self { Self::new_OpIndex(index.base) }
}

impl V_Numeric {
    #[inline]
    pub unsafe fn CastIfNeeded_Any(index: V_Any) -> Self { Self::new_OpIndex(index.base) }
}

impl V_Number {
    #[inline]
    pub unsafe fn CastIfNeeded_Any(index: V_Any) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_AnyOrNone(index: V_AnyOrNone) -> Self { Self::new_OpIndex(index.base) }
}

impl V_Any {
    #[inline]
    pub unsafe fn CastIfNeeded_Any(index: Self) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_AnyOrNone(index: V_AnyOrNone) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word32(index: V_Word32) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_Float64 {
    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_Word {
    #[inline]
    pub unsafe fn CastIfNeeded_Any(index: V_Any) -> Self { Self::new_OpIndex(index.base) }
}

impl V_Word32 {
    #[inline]
    pub unsafe fn CastIfNeeded_Context(index: V_Context) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_DescriptorArray(index: V_DescriptorArray) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_EphemeronHashTable(index: V_EphemeronHashTable) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_HeapObject(index: V_HeapObject) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_InternalizedString(index: V_InternalizedString) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Map(index: V_Map) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_NativeContext(index: V_NativeContext) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Object(index: V_Object) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_SharedFunctionInfo(index: V_SharedFunctionInfo) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Smi(index: V_Smi) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_String_(index: V_String_) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Any(index: V_Any) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Float64(index: V_Float64) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word32(index: Self) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: V_Word64) -> Self { Self::new_OpIndex(index.base) }
}

impl V_Word64 {
    #[inline]
    pub unsafe fn CastIfNeeded_Context(index: V_Context) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_DescriptorArray(index: V_DescriptorArray) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_EphemeronHashTable(index: V_EphemeronHashTable) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_HeapObject(index: V_HeapObject) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_InternalizedString(index: V_InternalizedString) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Map(index: V_Map) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_NativeContext(index: V_NativeContext) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Object(index: V_Object) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_SharedFunctionInfo(index: V_SharedFunctionInfo) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Smi(index: V_Smi) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_String_(index: V_String_) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Any(index: V_Any) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Float64(index: V_Float64) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word(index: V_Word) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word32(index: V_Word32) -> Self { Self::new_OpIndex(index.base) }

    #[inline]
    pub unsafe fn CastIfNeeded_Word64(index: Self) -> Self { Self::new_OpIndex(index.base) }
}

impl V_BigInt {
    // V<T> is implicitly constructible from plain OpIndex.
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Boolean {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_ByteArray {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Code {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_ConsString {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Context {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_ContextCell {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_DescriptorArray {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_EphemeronHashTable {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_ExposedTrustedObject {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_False {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_FeedbackCell {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_FeedbackVector {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_FixedArray {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_FixedDoubleArray {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_FreshlyAllocatedBigInt {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_FunctionTemplateInfo {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_HashTableHole {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_HeapNumber {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_HeapObject {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_InternalizedString {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSArray {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSArrayBufferView {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSDataView {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSFunction {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSGeneratorObject {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSGlobalProxy {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSObject {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSPrimitiveWrapper {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSReceiver {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSTypedArray {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSWeakCollection {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Map {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Name {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_NativeContext {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Null {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Object {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_ObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_PropertyArray {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_ProtectedFixedArray {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_ScopeInfo {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_SeqOneByteString {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_SeqTwoByteString {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_SharedFunctionInfo {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Smi {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_String_ {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Symbol {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_TheHole {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_True {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_TrustedFixedAddressArray {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_TrustedFixedArray {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_TurbofanType {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_TurboshaftType {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Undefined {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Union_ByteArray_FixedArray {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_4d42 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSAny {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSPrimitive {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Numeric {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_91dc {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Union_Smi_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Number {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_MaybeObject {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Union_String__Undefined {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Union_String__WasmNull_Null {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Union_String__WasmNull {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Union_WasmArray_WasmNull {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_bf85 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Union_WasmStruct_WasmCustomMap {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_ae62 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmArray {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmContinuationObject {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmCustomMap {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmDispatchTable {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmExceptionTag {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmFuncRef {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmFunctionData {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmImportData {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmInternalFunction {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmNull {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmStackObject {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmStringViewIter {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmStruct {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmTableObject {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmTrustedInstanceData {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WasmTypeInfo {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_WeakFixedArray {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Any {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_EagerFrameState {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Float32 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Float64 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_LazyFrameState {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_None_ {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Tuple_Object_Word64_Word32 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Tuple_Any_Any {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Tuple_Word_Word32 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Tuple_Word32_Any {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Word32Pair {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Tuple_Word64_Word32 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Word64Pair {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_AnyOrNone {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_AnyFrameState {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Float {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Untagged {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Word {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_CallTarget {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Simd128 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Simd256 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Word32 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Word64 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalV_Map {
    pub base: OptionalOpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalV_String_ {
    pub base: OptionalOpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalV_WasmInternalFunction {
    pub base: OptionalOpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalV_WasmTrustedInstanceData {
    pub base: OptionalOpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalV_Any {
    pub base: OptionalOpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalV_EagerFrameState {
    pub base: OptionalOpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalV_LazyFrameState {
    pub base: OptionalOpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalV_Word32 {
    pub base: OptionalOpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalV_Word64 {
    pub base: OptionalOpIndex,
}

impl OptionalV_Map {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalOpIndex::new() } }
}

impl OptionalV_WasmInternalFunction {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalOpIndex::new() } }
}

impl OptionalV_WasmTrustedInstanceData {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalOpIndex::new() } }
}

impl OptionalV_EagerFrameState {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalOpIndex::new() } }
}

impl OptionalV_LazyFrameState {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalOpIndex::new() } }
}

impl OptionalV_Word32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalOpIndex::new() } }
}

impl OptionalV_Word64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalOpIndex::new() } }
}

impl OptionalV_Map {
    #[inline]
    pub unsafe fn new_Map(index: V_Map) -> Self { Self { base: OptionalOpIndex::new_OpIndex(index.base) } }
}

impl OptionalV_String_ {
    #[inline]
    pub unsafe fn new_String_(index: V_String_) -> Self { Self { base: OptionalOpIndex::new_OpIndex(index.base) } }
}

impl OptionalV_WasmInternalFunction {
    #[inline]
    pub unsafe fn new_WasmInternalFunction(index: V_WasmInternalFunction) -> Self {
        Self { base: OptionalOpIndex::new_OpIndex(index.base) }
    }
}

impl OptionalV_WasmTrustedInstanceData {
    #[inline]
    pub unsafe fn new_WasmTrustedInstanceData(index: V_WasmTrustedInstanceData) -> Self {
        Self { base: OptionalOpIndex::new_OpIndex(index.base) }
    }
}

impl OptionalV_Any {
    #[inline]
    pub unsafe fn new_Any(index: V_Any) -> Self { Self { base: OptionalOpIndex::new_OpIndex(index.base) } }
}

impl OptionalV_EagerFrameState {
    #[inline]
    pub unsafe fn new_EagerFrameState(index: V_EagerFrameState) -> Self {
        Self { base: OptionalOpIndex::new_OpIndex(index.base) }
    }
}

impl OptionalV_LazyFrameState {
    #[inline]
    pub unsafe fn new_LazyFrameState(index: V_LazyFrameState) -> Self {
        Self { base: OptionalOpIndex::new_OpIndex(index.base) }
    }
}

impl OptionalV_Word32 {
    #[inline]
    pub unsafe fn new_Word32(index: V_Word32) -> Self { Self { base: OptionalOpIndex::new_OpIndex(index.base) } }
}

impl OptionalV_Word64 {
    #[inline]
    pub unsafe fn new_Word64(index: V_Word64) -> Self { Self { base: OptionalOpIndex::new_OpIndex(index.base) } }
}

impl OptionalV_Map {
    #[inline]
    pub unsafe fn Nullopt() -> Self { Self::new_OptionalOpIndex(OptionalOpIndex::Nullopt()) }
}

impl OptionalV_String_ {
    #[inline]
    pub unsafe fn Nullopt() -> Self { Self::new_OptionalOpIndex(OptionalOpIndex::Nullopt()) }
}

impl OptionalV_Any {
    #[inline]
    pub unsafe fn Nullopt() -> Self { Self::new_OptionalOpIndex(OptionalOpIndex::Nullopt()) }
}

impl OptionalV_EagerFrameState {
    #[inline]
    pub unsafe fn Nullopt() -> Self { Self::new_OptionalOpIndex(OptionalOpIndex::Nullopt()) }
}

impl OptionalV_LazyFrameState {
    #[inline]
    pub unsafe fn Nullopt() -> Self { Self::new_OptionalOpIndex(OptionalOpIndex::Nullopt()) }
}

impl OptionalV_Map {
    #[inline]
    pub unsafe fn value(self) -> V_Map { V_Map::Cast(self.base.value()) }
}

impl OptionalV_String_ {
    #[inline]
    pub unsafe fn value(self) -> V_String_ { V_String_::Cast(self.base.value()) }
}

impl OptionalV_WasmInternalFunction {
    #[inline]
    pub unsafe fn value(self) -> V_WasmInternalFunction { V_WasmInternalFunction::Cast(self.base.value()) }
}

impl OptionalV_WasmTrustedInstanceData {
    #[inline]
    pub unsafe fn value(self) -> V_WasmTrustedInstanceData { V_WasmTrustedInstanceData::Cast(self.base.value()) }
}

impl OptionalV_Any {
    #[inline]
    pub unsafe fn value(self) -> V_Any { V_Any::Cast(self.base.value()) }
}

impl OptionalV_EagerFrameState {
    #[inline]
    pub unsafe fn value(self) -> V_EagerFrameState { V_EagerFrameState::Cast(self.base.value()) }
}

impl OptionalV_LazyFrameState {
    #[inline]
    pub unsafe fn value(self) -> V_LazyFrameState { V_LazyFrameState::Cast(self.base.value()) }
}

impl OptionalV_Word32 {
    #[inline]
    pub unsafe fn value(self) -> V_Word32 { V_Word32::Cast(self.base.value()) }
}

impl OptionalV_Word64 {
    #[inline]
    pub unsafe fn value(self) -> V_Word64 { V_Word64::Cast(self.base.value()) }
}

impl OptionalV_Map {
    #[inline]
    pub unsafe fn value_or_invalid(self) -> V_Map { V_Map::Cast(self.base.value_or_invalid()) }

    // OptionalV<T> is implicitly constructible from plain OptionalOpIndex.
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: OptionalOpIndex::new_OpIndex(index) } }

    #[inline]
    pub unsafe fn new_OptionalOpIndex(index: OptionalOpIndex) -> Self { Self { base: index } }
}

impl OptionalV_String_ {
    #[inline]
    pub unsafe fn new_OptionalOpIndex(index: OptionalOpIndex) -> Self { Self { base: index } }
}

impl OptionalV_Any {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: OptionalOpIndex::new_OpIndex(index) } }

    #[inline]
    pub unsafe fn new_OptionalOpIndex(index: OptionalOpIndex) -> Self { Self { base: index } }
}

impl OptionalV_EagerFrameState {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: OptionalOpIndex::new_OpIndex(index) } }

    #[inline]
    pub unsafe fn new_OptionalOpIndex(index: OptionalOpIndex) -> Self { Self { base: index } }
}

impl OptionalV_LazyFrameState {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: OptionalOpIndex::new_OpIndex(index) } }

    #[inline]
    pub unsafe fn new_OptionalOpIndex(index: OptionalOpIndex) -> Self { Self { base: index } }
}

impl OptionalV_Word32 {
    #[inline]
    pub unsafe fn new_OptionalOpIndex(index: OptionalOpIndex) -> Self { Self { base: index } }
}

impl OptionalV_Word64 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: OptionalOpIndex::new_OpIndex(index) } }

    #[inline]
    pub unsafe fn new_OptionalOpIndex(index: OptionalOpIndex) -> Self { Self { base: index } }
}

// ConstOrV<> is a generalization of V<> that allows constexpr values
// (constants) to be passed implicitly. This allows reducers to write things
// like
//
// __ Word32Add(value, 1)
//
// instead of having to write
//
// __ Word32Add(value, __ Word32Constant(1))
//
// which makes overall code more compact and easier to read. Functions need to
// call `resolve` on the assembler in order to convert to V<> (which will then
// construct the corresponding ConstantOp if the given ConstOrV<> holds a
// constexpr value).
// NOTICE: `ConstOrV<T>` can only be used if `v_traits<T>` provides a
// `constexpr_type`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstOrV_Smi_Tagged_Smi {
    pub constant_value_: optional_Tagged_Smi,
    pub value_: V_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstOrV_Float32_f32 {
    pub constant_value_: optional_f32,
    pub value_: V_Float32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstOrV_Float64_f64 {
    pub constant_value_: optional_f64,
    pub value_: V_Float64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstOrV_Word32_u32 {
    pub constant_value_: optional_u32,
    pub value_: V_Word32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstOrV_Word64_usize {
    pub constant_value_: optional_usize,
    pub value_: V_Word64,
}

impl ConstOrV_Float32_f32 {
    #[inline]
    pub unsafe fn new(value: f32) -> Self {
        Self { constant_value_: optional_f32::new_f32_ref_0(value), value_: V_Float32::new() }
    }
}

impl ConstOrV_Float64_f64 {
    #[inline]
    pub unsafe fn new(value: f64) -> Self {
        Self { constant_value_: optional_f64::__Cr_new_f64_ref_0_f64_ref_389_b4053(value), value_: V_Float64::new() }
    }
}

impl ConstOrV_Word32_u32 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self {
        Self { constant_value_: optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(value), value_: V_Word32::new() }
    }
}

impl ConstOrV_Word64_usize {
    #[inline]
    pub unsafe fn new(value: usize) -> Self {
        Self {
            constant_value_: optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(value),
            value_: V_Word64::new(),
        }
    }
}

impl ConstOrV_Smi_Tagged_Smi {
    // ConstOrV<T> is implicitly constructible from V<U> iff V<T> is
    // constructible from V<U>.
    #[inline]
    pub unsafe fn new_Smi(index: V_Smi) -> Self {
        Self { constant_value_: optional_Tagged_Smi::new(nullopt), value_: index }
    }
}

impl ConstOrV_Float32_f32 {
    #[inline]
    pub unsafe fn new_Float32(index: V_Float32) -> Self {
        Self { constant_value_: optional_f32::new_nullopt_t(nullopt), value_: index }
    }
}

impl ConstOrV_Float64_f64 {
    #[inline]
    pub unsafe fn new_Float64(index: V_Float64) -> Self {
        Self { constant_value_: optional_f64::new_nullopt_t(nullopt), value_: index }
    }
}

impl ConstOrV_Word32_u32 {
    #[inline]
    pub unsafe fn new_Word32(index: V_Word32) -> Self {
        Self { constant_value_: optional_u32::new_nullopt_t(nullopt), value_: index }
    }
}

impl ConstOrV_Word64_usize {
    #[inline]
    pub unsafe fn new_Word64(index: V_Word64) -> Self {
        Self { constant_value_: optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt), value_: index }
    }
}

impl ConstOrV_Smi_Tagged_Smi {
    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool {
        (*this).constant_value_.base.base.base.base.base.has_value()
    }
}

impl ConstOrV_Float32_f32 {
    #[inline]
    pub unsafe fn is_constant(self) -> bool { self.constant_value_.base.base.base.base.base.has_value() }
}

impl ConstOrV_Float64_f64 {
    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool {
        (*this).constant_value_.base.base.base.base.base.has_value()
    }
}

impl ConstOrV_Word32_u32 {
    #[inline]
    pub unsafe fn is_constant(self) -> bool { self.constant_value_.base.base.base.base.base.has_value() }
}

impl ConstOrV_Word64_usize {
    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool {
        (*this).constant_value_.base.base.base.base.base.__Cr_has_value_const_914d6()
    }
}

impl ConstOrV_Smi_Tagged_Smi {
    #[inline]
    pub unsafe fn constant_value(this: *const Self) -> Tagged_Smi {
        *optional_Tagged_Smi::op_deref(&raw const (*this).constant_value_)
    }
}

impl ConstOrV_Float32_f32 {
    #[inline]
    pub unsafe fn constant_value(this: *const Self) -> f32 {
        *optional_f32::op_deref_const(&raw const (*this).constant_value_)
    }
}

impl ConstOrV_Float64_f64 {
    #[inline]
    pub unsafe fn constant_value(this: *const Self) -> f64 {
        *optional_f64::op_deref_const(&raw const (*this).constant_value_)
    }
}

impl ConstOrV_Word32_u32 {
    #[inline]
    pub unsafe fn constant_value(this: *const Self) -> u32 {
        *optional_u32::op_deref_const(&raw const (*this).constant_value_)
    }
}

impl ConstOrV_Word64_usize {
    #[inline]
    pub unsafe fn constant_value(this: *const Self) -> usize {
        *optional_usize::__Cr_op_deref_const_fee27(&raw const (*this).constant_value_)
    }
}

impl ConstOrV_Smi_Tagged_Smi {
    #[inline]
    pub unsafe fn value(this: *const Self) -> V_Smi { (*this).value_ }
}

impl ConstOrV_Float32_f32 {
    #[inline]
    pub unsafe fn value(self) -> V_Float32 { self.value_ }
}

impl ConstOrV_Float64_f64 {
    #[inline]
    pub unsafe fn value(this: *const Self) -> V_Float64 { (*this).value_ }
}

impl ConstOrV_Word32_u32 {
    #[inline]
    pub unsafe fn value(self) -> V_Word32 { self.value_ }
}

impl ConstOrV_Word64_usize {
    #[inline]
    pub unsafe fn value(this: *const Self) -> V_Word64 { (*this).value_ }
}

impl ConstOrV_Float32_f32 {
    // ConstOrV<T> is implicitly constructible from plain OpIndex.
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self {
        Self { constant_value_: optional_f32::new(), value_: V_Float32::new_OpIndex(index) }
    }
}

impl ConstOrV_Float64_f64 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self {
        Self { constant_value_: optional_f64::new(), value_: V_Float64::new_OpIndex(index) }
    }
}

impl ConstOrV_Word32_u32 {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self {
        Self { constant_value_: optional_u32::new(), value_: V_Word32::new_OpIndex(index) }
    }
}

impl ConstOrV_Word64_usize {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self {
        Self { constant_value_: optional_usize::new(), value_: V_Word64::new_OpIndex(index) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_OpIndex {
    pub _empty: u8,
}

impl fast_hash_OpIndex {
    #[inline(always)]
    pub unsafe fn call(self, op: OpIndex) -> usize { op.hash() as usize }
}

#[inline(always)]
pub unsafe fn hash_value(op: OpIndex) -> usize { hash_value_u32(op.hash()) }

// `ShadowyOpIndex` is a wrapper around `OpIndex` that allows implicit
// conversion to arbitrary `V<>`. This is required for generic code inside the
// `Assembler` and `CopyingPhase`. Once implicit initialization of `V<>` from
// `OpIndex` is disabled,
//
//   OpIndex new_index = ...
//   ReduceWordUnary(new_index, ...)
//
// will no longer compile, because `ReduceWordUnary` expects a `V<Word>` input.
// However,
//
//   OpIndex new_index = ...
//   ReduceWordUnary(ShadowyOpIndex{new_index}, ...)
//
// will still compile. **Do not use ShadowyOpIndex directly** in any operations
// or reducers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowyOpIndex {
    pub base: OpIndex,
}

impl ShadowyOpIndex {
    #[inline]
    pub unsafe fn new(index: OpIndex) -> Self { Self { base: index } }

    #[inline]
    pub unsafe fn to_V_BigInt_BigInt(self) -> V_BigInt { V_BigInt::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_Context_Context(self) -> V_Context { V_Context::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_FixedArray_FixedArray(self) -> V_FixedArray { V_FixedArray::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_HeapObject_HeapObject(self) -> V_HeapObject { V_HeapObject::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_JSArray_JSArray(self) -> V_JSArray { V_JSArray::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_JSFunction_JSFunction(self) -> V_JSFunction { V_JSFunction::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_JSGlobalProxy_JSGlobalProxy(self) -> V_JSGlobalProxy { V_JSGlobalProxy::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_JSReceiver_JSReceiver(self) -> V_JSReceiver { V_JSReceiver::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_JSTypedArray_JSTypedArray(self) -> V_JSTypedArray { V_JSTypedArray::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_JSWeakCollection_JSWeakCollection(self) -> V_JSWeakCollection {
        V_JSWeakCollection::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Map_Map(self) -> V_Map { V_Map::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_Object_Object(self) -> V_Object { V_Object::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_Smi_Smi(self) -> V_Smi { V_Smi::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_String__String_(self) -> V_String_ { V_String_::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_JSPrimitive_JSPrimitive(self) -> V_JSPrimitive { V_JSPrimitive::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_Union_String__Undefined_Union_String__Undefined(self) -> V_Union_String__Undefined {
        V_Union_String__Undefined::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Union_WasmArray_WasmNull_Union_WasmArray_WasmNull(self) -> V_Union_WasmArray_WasmNull {
        V_Union_WasmArray_WasmNull::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_bf85_d0e5(self) -> V_bf85 { V_bf85::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_WasmTrustedInstanceData_WasmTrustedInstanceData(self) -> V_WasmTrustedInstanceData {
        V_WasmTrustedInstanceData::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Any_Any(self) -> V_Any { V_Any::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_EagerFrameState_EagerFrameState(self) -> V_EagerFrameState { V_EagerFrameState::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_Float64_Float64(self) -> V_Float64 { V_Float64::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_LazyFrameState_LazyFrameState(self) -> V_LazyFrameState { V_LazyFrameState::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_Float_Float(self) -> V_Float { V_Float::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_Untagged_Untagged(self) -> V_Untagged { V_Untagged::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_Word_Word(self) -> V_Word { V_Word::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_CallTarget_CallTarget(self) -> V_CallTarget { V_CallTarget::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_Simd128_Simd128(self) -> V_Simd128 { V_Simd128::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_Simd256_Simd256(self) -> V_Simd256 { V_Simd256::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_Word32_Word32(self) -> V_Word32 { V_Word32::Cast(self.base) }

    #[inline]
    pub unsafe fn to_V_Word64_Word64(self) -> V_Word64 { V_Word64::Cast(self.base) }
}

// Similarly to how `ShadowyOpIndex` is a wrapper around `OpIndex` that allows
// arbitrary conversion to `V<>`, `ShadowyOpIndexVectorWrapper` is a wrapper
// around `base::Vector<const OpIndex>` that allows implicit conversion to
// `base::Vector<const V<U>>` for any `U`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowyOpIndexVectorWrapper {
    pub indices_: Vector_const_OpIndex,
}

impl ShadowyOpIndexVectorWrapper {
    #[inline]
    pub unsafe fn new_Any(indices: Vector_const_V_Any) -> Self {
        Self { indices_: Vector_const_OpIndex::new_OpIndex_ptr(indices.data() as *const OpIndex, indices.size()) }
    }

    #[inline]
    pub unsafe fn new_Vector_const_OpIndex(indices: Vector_const_OpIndex) -> Self { Self { indices_: indices } }

    #[inline]
    pub unsafe fn new(indices: Vector_OpIndex) -> Self { Self { indices_: indices.to_Vector_const_OpIndex_OpIndex() } }

    #[inline]
    pub unsafe fn to_Vector_const_OpIndex(self) -> Vector_const_OpIndex { self.indices_ }

    #[inline]
    pub unsafe fn to_Vector_const_V_Any_Any(self) -> Vector_const_V_Any {
        Vector_const_V_Any::new(self.indices_.data() as *const V_Any, self.indices_.size())
    }

    #[inline]
    pub unsafe fn size(self) -> usize { self.indices_.size() }
}

// `BlockIndex` is the index of a bound block.
// A dominating block always has a smaller index.
// It corresponds to the ordering of basic blocks in the operations buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockIndex {
    pub id_: u32,
}

impl BlockIndex {
    #[inline]
    pub unsafe fn new_u32(id: u32) -> Self { Self { id_: id } }

    #[inline]
    pub unsafe fn new() -> Self { Self { id_: u32::MAX } }

    #[inline]
    pub unsafe fn id(self) -> u32 { self.id_ }

    #[inline]
    pub unsafe fn valid(self) -> bool { self.op_ne(Self::Invalid()) }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.id_ == other.id_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.id_ != other.id_ }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.id_ < other.id_ }

    #[inline]
    pub unsafe fn op_gt(self, other: Self) -> bool { self.id_ > other.id_ }

    #[inline]
    pub unsafe fn op_le(self, other: Self) -> bool { self.id_ <= other.id_ }

    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.id_ >= other.id_ }
}

#[inline]
pub unsafe fn AbslHashValue_MixingHashState_BlockIndex_ref(
    h: MixingHashState,
    idx: *const BlockIndex,
) -> MixingHashState {
    HashStateBase_MixingHashState::combine_u32(h, &raw const (*idx).id_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_BlockIndex {
    pub _empty: u8,
}

impl fast_hash_BlockIndex {
    #[inline(always)]
    pub unsafe fn call(self, op: BlockIndex) -> usize { op.id() as usize }
}

#[inline(always)]
pub unsafe fn op_ne(l: OptionalOpIndex, r: OptionalOpIndex) -> bool { l.value_or_invalid().op_ne(r.value_or_invalid()) }

#[inline(always)]
pub unsafe fn op_eq_OptionalOpIndex(l: OptionalOpIndex, r: OptionalOpIndex) -> bool {
    l.value_or_invalid().op_eq(r.value_or_invalid())
}

#[inline(always)]
pub unsafe fn op_eq(l: OptionalOpIndex, r: OpIndex) -> bool { l.value_or_invalid().op_eq(r) }
