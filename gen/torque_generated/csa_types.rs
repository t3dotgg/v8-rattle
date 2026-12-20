// From gen/torque-generated/csa-types.h

use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_JSReceiver, TNode_OrderedHashSet, TNode_Union_HeapObject_TaggedIndex,
};
use crate::src::codegen::tnode::{
    TNode_Context, TNode_FixedArray, TNode_Float64T, TNode_Int32T, TNode_IntPtrT, TNode_JSAny, TNode_JSFunction,
    TNode_Number, TNode_RawPtrT, TNode_Smi, TNode_Uint64T, TNode_UintPtrT,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructKeyValuePair {
    pub key: TNode_JSAny,
    pub value: TNode_JSAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructKeyIndexPair {
    pub key: TNode_JSAny,
    pub index: TNode_IntPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructOrderedHashSetIndexPair {
    pub table: TNode_OrderedHashSet,
    pub index: TNode_IntPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructKeyValueIndexTuple {
    pub key: TNode_JSAny,
    pub value: TNode_JSAny,
    pub index: TNode_IntPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructArguments {
    pub frame: TNode_RawPtrT,
    pub base: TNode_RawPtrT,
    pub length: TNode_IntPtrT,
    pub actual_count: TNode_IntPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructIteratorRecord {
    pub object: TNode_JSReceiver,
    pub next: TNode_JSAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructXorShift128State {
    pub s0: TNode_Uint64T,
    pub s1: TNode_Uint64T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructPromiseResolvingFunctions {
    pub resolve: TNode_JSFunction,
    pub reject: TNode_JSFunction,
    pub context: TNode_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructUnsafe_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTypedArrayElementsInfo {
    pub sizeLog2: TNode_UintPtrT,
    pub kind: TNode_Int32T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructPositionInfo_0 {
    pub start: TNode_Smi,
    pub end: TNode_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTestStructA_0 {
    pub indexes: TNode_FixedArray,
    pub i: TNode_Smi,
    pub k: TNode_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTestStructC_0 {
    pub x: TorqueStructTestStructA_0,
    pub y: TorqueStructTestStructA_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructInt64AsInt32Pair {
    pub low: TNode_UintPtrT,
    pub high: TNode_UintPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructWasmToJSResult {
    pub popCount: TNode_IntPtrT,
    pub result0: TNode_IntPtrT,
    pub result1: TNode_IntPtrT,
    pub result2: TNode_Float64T,
    pub result3: TNode_Float64T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_char8_ConstReference_char8_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_char16_ConstReference_char16_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTestTuple_intptr_Smi_0 {
    pub fst: TNode_IntPtrT,
    pub snd: TNode_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTestTuple_Smi_intptr_0 {
    pub fst: TNode_Smi,
    pub snd: TNode_IntPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTestTuple_TestTuple_intptr_Smi_TestTuple_Smi_intptr_0 {
    pub fst: TorqueStructTestTuple_intptr_Smi_0,
    pub snd: TorqueStructTestTuple_Smi_intptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_Object_MutableReference_Object_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_MaybeObject_MutableReference_MaybeObject_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_Smi_OR_TheHole_MutableReference_Smi_OR_TheHole_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_uint8_MutableReference_uint8_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_Context_MutableReference_Context_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_float64_or_undefined_or_hole_MutableReference_float64_or_undefined_or_hole_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_Smi_MutableReference_Smi_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_CoverageInfoSlot_MutableReference_CoverageInfoSlot_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_DescriptorEntry_MutableReference_DescriptorEntry_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_FeedbackCell_MutableReference_FeedbackCell_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_ProtectedPointer_Smi_OR_TrustedObject_MutableReference_ProtectedPointer_Smi_OR_TrustedObject_0
{
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_ProtectedPointer_Smi_OR_TrustedObject_OR_Weak_TrustedObject_MutableReference_ProtectedPointer_Smi_OR_TrustedObject_OR_Weak_TrustedObject_0
{
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_uint32_MutableReference_uint32_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_Zero_OR_LoadHandler_MutableReference_Zero_OR_LoadHandler_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_float64_MutableReference_float64_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode_IntPtrT,
    pub length: TNode_IntPtrT,
    pub unsafeMarker: TorqueStructUnsafe_0,
}
