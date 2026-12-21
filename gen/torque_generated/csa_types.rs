// From gen/torque-generated/csa-types.h

use crate::src::codegen::tnode::{Float64T, Int32T, IntPtrT, RawPtrT, TNode, Uint64T, UintPtrT};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::ordered_hash_table::OrderedHashSet;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::{JSAny, Number, Union};
use rt::{Place as _, Ptr, Text as _};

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
pub struct TorqueStructUnsafe0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTypedArrayElementsInfo {
    pub size_log2: TNode<UintPtrT>,
    pub kind: TNode<Int32T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructPositionInfo0 {
    pub start: TNode<Smi>,
    pub end: TNode<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTestStructA0 {
    pub indexes: TNode<FixedArray>,
    pub i: TNode<Smi>,
    pub k: TNode<Number>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTestStructC0 {
    pub x: TorqueStructTestStructA0,
    pub y: TorqueStructTestStructA0,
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
    pub pop_count: TNode<IntPtrT>,
    pub result0: TNode<IntPtrT>,
    pub result1: TNode<IntPtrT>,
    pub result2: TNode<Float64T>,
    pub result3: TNode<Float64T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceChar8ConstReferenceChar8_0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceChar16ConstReferenceChar16_0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTestTupleIntptrSmi0 {
    pub fst: TNode<IntPtrT>,
    pub snd: TNode<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTestTupleSmiIntptr0 {
    pub fst: TNode<Smi>,
    pub snd: TNode<IntPtrT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructTestTupleTestTupleIntptrSmiTestTupleSmiIntptr0 {
    pub fst: TorqueStructTestTupleIntptrSmi0,
    pub snd: TorqueStructTestTupleSmiIntptr0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceObjectMutableReferenceObject0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceMaybeObjectMutableReferenceMaybeObject0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceSmiORTheHoleMutableReferenceSmiORTheHole0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceUint8MutableReferenceUint8_0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceContextMutableReferenceContext0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceFloat64OrUndefinedOrHoleMutableReferenceFloat64OrUndefinedOrHole0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceSmiMutableReferenceSmi0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceCoverageInfoSlotMutableReferenceCoverageInfoSlot0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceDescriptorEntryMutableReferenceDescriptorEntry0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceFeedbackCellMutableReferenceFeedbackCell0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceProtectedPointerSmiORTrustedObjectMutableReferenceProtectedPointerSmiORTrustedObject0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceProtectedPointerSmiORTrustedObjectORWeakTrustedObjectMutableReferenceProtectedPointerSmiORTrustedObjectORWeakTrustedObject0
{
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceUint32MutableReferenceUint32_0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceZeroORLoadHandlerMutableReferenceZeroORLoadHandler0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructSliceFloat64MutableReferenceFloat64_0 {
    pub object: TNode<Union<HeapObject, TaggedIndex>>,
    pub offset: TNode<IntPtrT>,
    pub length: TNode<IntPtrT>,
    pub unsafe_marker: TorqueStructUnsafe0,
}
