// From gen/torque-generated/csa-types.h

use crate::src::codegen::tnode::{
    Float64T, Int32T, IntPtrT, RawPtrT, TNode, TNode_Number, TNode_Union_HeapObject_TaggedIndex, Uint64T, UintPtrT,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::ordered_hash_table::OrderedHashSet;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::JSAny;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructKeyValuePair {
    pub key: TNode<JSAny>,
    pub value: TNode<JSAny>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructKeyIndexPair {
    pub key: TNode<JSAny>,
    pub index: TNode<IntPtrT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructOrderedHashSetIndexPair {
    pub table: TNode<OrderedHashSet>,
    pub index: TNode<IntPtrT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructKeyValueIndexTuple {
    pub key: TNode<JSAny>,
    pub value: TNode<JSAny>,
    pub index: TNode<IntPtrT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructArguments {
    pub frame: TNode<RawPtrT>,
    pub base: TNode<RawPtrT>,
    pub length: TNode<IntPtrT>,
    pub actual_count: TNode<IntPtrT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructIteratorRecord {
    pub object: TNode<JSReceiver>,
    pub next: TNode<JSAny>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructXorShift128State {
    pub s0: TNode<Uint64T>,
    pub s1: TNode<Uint64T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructPromiseResolvingFunctions {
    pub resolve: TNode<JSFunction>,
    pub reject: TNode<JSFunction>,
    pub context: TNode<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructUnsafe_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTypedArrayElementsInfo {
    pub sizeLog2: TNode<UintPtrT>,
    pub kind: TNode<Int32T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructPositionInfo_0 {
    pub start: TNode<Smi>,
    pub end: TNode<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTestStructA_0 {
    pub indexes: TNode<FixedArray>,
    pub i: TNode<Smi>,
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
    pub low: TNode<UintPtrT>,
    pub high: TNode<UintPtrT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructWasmToJSResult {
    pub popCount: TNode<IntPtrT>,
    pub result0: TNode<IntPtrT>,
    pub result1: TNode<IntPtrT>,
    pub result2: TNode<Float64T>,
    pub result3: TNode<Float64T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_char8_ConstReference_char8_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_char16_ConstReference_char16_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTestTuple_intptr_Smi_0 {
    pub fst: TNode<IntPtrT>,
    pub snd: TNode<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTestTuple_Smi_intptr_0 {
    pub fst: TNode<Smi>,
    pub snd: TNode<IntPtrT>,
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
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_MaybeObject_MutableReference_MaybeObject_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_Smi_OR_TheHole_MutableReference_Smi_OR_TheHole_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_uint8_MutableReference_uint8_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_Context_MutableReference_Context_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_float64_or_undefined_or_hole_MutableReference_float64_or_undefined_or_hole_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_Smi_MutableReference_Smi_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_CoverageInfoSlot_MutableReference_CoverageInfoSlot_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_DescriptorEntry_MutableReference_DescriptorEntry_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_FeedbackCell_MutableReference_FeedbackCell_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_ProtectedPointer_Smi_OR_TrustedObject_MutableReference_ProtectedPointer_Smi_OR_TrustedObject_0
{
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_ProtectedPointer_Smi_OR_TrustedObject_OR_Weak_TrustedObject_MutableReference_ProtectedPointer_Smi_OR_TrustedObject_OR_Weak_TrustedObject_0
{
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_uint32_MutableReference_uint32_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_Zero_OR_LoadHandler_MutableReference_Zero_OR_LoadHandler_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSlice_float64_MutableReference_float64_0 {
    pub object: TNode_Union_HeapObject_TaggedIndex,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafeMarker: TorqueStructUnsafe_0,
}
