// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/gtest-matchers.h

use crate::include::v8_object;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::functional::EqualToVoid;
use crate::lib::map::MapI32UseCounterFeature;
use crate::lib::memory::{
    ConstUniquePtr, UniquePtrBasicBlockPtrZoneVectorMatcherInterfaceConst, UniquePtrContext,
    UniquePtrI32SpanMatcherInterfaceConst, UniquePtrI32VectorMatcherInterfaceConst,
    UniquePtrI32VectorMatcherInterfaceConst_2, UniquePtrIdleTask, UniquePtrInt32T, UniquePtrIntPtrT,
    UniquePtrNodePtrZoneVectorMatcherInterfaceConst, UniquePtrObjectTNodeMatcherInterfaceConst,
    UniquePtrSmiTNodeMatcherInterfaceConst, UniquePtrStringMatcherInterfaceConst, UniquePtrTask,
    UniquePtrU32ArrayMatcherInterfaceConst, UniquePtrUint32T, UniquePtrUintPtrT,
    UniquePtrValueLocalMatcherInterfaceConst, allocator,
};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::lib::tuple::{
    TupleAnythingMatcherCallDescriptor, TupleAnythingMatcherGCConfig, TupleAnythingMatcherIsolatePtrMatcherBasePtr,
    TupleAnythingMatcherIsolatePtrTupleMatcherBasePtr, TupleAnythingMatcherIsolatePtrTupleMatcherBasePtr_2,
    TupleAnythingMatcherNodePtrMatcherBasePtr, TupleAnythingMatcherNodePtrTupleMatcherBasePtr,
    TupleAnythingMatcherObject, TupleAnythingMatcherSourceLocation, TupleAnythingMatcherTask,
    TupleAnythingMatcherTuple, TupleBasicBlockMatcherInterfacePtr, TupleBasicBlockPtrEqMatcherPtr,
    TupleBasicBlockPtrZoneVectorMatcherInterfacePtr, TupleContextTNodeEqMatcherPtr,
    TupleContextTNodeMatcherInterfacePtr, TupleEmbedderStackState, TupleExternalReferenceEqMatcherPtr,
    TupleF32EqMatcherPtr, TupleF32MatcherInterfacePtr, TupleF64EqMatcherPtr, TupleF64EqMatcherPtr_2,
    TupleF64MatcherInterfacePtr, TupleF64MatcherInterfacePtr_2, TupleF64MatcherInterfacePtr_3, TupleF64Task,
    TupleFieldAccess, TupleFn, TupleGCConfig, TupleHeapObjectHandleEqMatcherPtr, TupleHeapObjectTNodeEqMatcherPtr,
    TupleI32EqMatcherPtr, TupleI32EqMatcherPtr_2, TupleI32MatcherInterfacePtr, TupleI32SpanMatcherInterfacePtr,
    TupleI32VectorMatcherInterfacePtr, TupleI32VectorMatcherInterfacePtr_2, TupleI32VectorMatcherInterfacePtr_3,
    TupleI8PtrMatcherInterfacePtr, TupleInt32T, TupleIntPtrTTNodeEqMatcherPtr, TupleIntPtrTTNodeMatcherInterfacePtr,
    TupleIsizeEqMatcherPtr, TupleIsolatePtrEqMatcherPtr, TupleMachineRepresentationEqMatcherPtr,
    TupleMachineTypeEqMatcherPtr, TupleMutrtcvoid, TupleNodeInputs, TupleNodePtrEqMatcherPtr,
    TupleNodePtrEqMatcherPtr_2, TupleNodePtrMatcherInterfacePtr, TupleNodePtrMatcherInterfacePtr_2,
    TupleNodePtrMatcherInterfacePtr_3, TupleNodePtrNodeNode_3, TupleNodePtrNodeU32,
    TupleNodePtrZoneVectorMatcherInterfacePtr, TupleNodeUses, TupleNumberOperationHint, TupleObjectLocal,
    TupleObjectTNodeEqMatcherPtr, TupleObjectTNodeMatcherInterfacePtr, TupleSharedArrayBufferLocal,
    TupleSharedArrayBufferLocalEqMatcherPtr, TupleSmiTNodeMatcherInterfacePtr, TupleStatus, TupleStatus_2,
    TupleStoreRepresentation, TupleStrEqMatcherPtr, TupleStringMatcherInterfacePtr,
    TupleStringUnorderedSetMatcherInterfacePtr, TupleStringVectorMatcherInterfacePtr, TupleTask,
    TupleTryAbortResultEqMatcherPtr, TupleTryAbortResultMatcherInterfacePtr, TupleU16EqMatcherPtr,
    TupleU16VectorMatcherInterfacePtr, TupleU32ArrayMatcherInterfacePtr, TupleU32EqMatcherPtrU32,
    TupleU32EqMatcherPtrU32_2, TupleU32EqMatcherPtrUsize, TupleU8EqMatcherPtr, TupleU8VectorMatcherInterfacePtr,
    TupleUint32TTNodeEqMatcherPtr, TupleUint32TTNodeMatcherInterfacePtr, TupleUintPtrT, TupleUseCounterFeature,
    TupleUsizeBitMaskMatcherInterfacePtr, TupleUsizeEqMatcherPtr, TupleValueLocalMatcherInterfacePtr, TupleWord32T,
    get_move, get_move_1_3, make_tuple, tuple, tuple_2, tuple_5,
};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorI32Allocator, VectorStringAllocator, VectorU16Allocator, VectorWasmType};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, UintPtrT, Word32T};
use crate::src::compiler::common_operator::IfValueParameters;
use crate::src::compiler::js_operator::ContextAccess;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{StackSlotRepresentation, StoreRepresentation};
use crate::src::compiler::node::{Node, NodeInputs, NodeUses};
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess, NumberOperationHint, ObjectAccess};
use crate::src::handles::handles::Handle;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_hash_table_helpers::{BitMask, BitMaskUsize};
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher, FieldMatcher, HasSubstrMatcher, StartsWithMatcher, StrEqualityMatcher,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    universal_print_str, universal_print_u8,
};
use crate::testing::gmock_support::GmockImplVtable;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnyOfMatcherImplI32, AnyOfMatcherImplVtable, AnythingMatcher, ContainsMatcherImplVtable, ElementsAreMatcherImpl,
    ElementsAreMatcherImplBasicBlock, ElementsAreMatcherImplBasicBlockPtrZoneVector, ElementsAreMatcherImplI32,
    ElementsAreMatcherImplNodeInputs, ElementsAreMatcherImplU16, ElementsAreMatcherImplU32Array,
    ElementsAreMatcherImplU32BitMask, ElementsAreMatcherImplU8, FloatingEqMatcherImplVtable, IsNullMatcher,
    MatcherCastImplImplContext, MatcherCastImplImplInt32T, MatcherCastImplImplIntPtrT, MatcherCastImplImplObject,
    MatcherCastImplImplSmi, MatcherCastImplImplStatus, MatcherCastImplImplUint32T, MatcherCastImplImplUintPtrT,
    UnorderedElementsAreMatcherImplVtable,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_more_matchers::IsEmptyMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    ComparisonBase, ComparisonBaseUseCounterFeature, EqMatcher, EqMatcherUseCounterFeature, MATCHER_BASE_STRING_VTABLE,
    MatchResultListener, Matcher, MatcherBase, MatcherBaseBasicBlock, MatcherBaseBuffer, MatcherBaseBufferI32,
    MatcherBaseBufferIsolate, MatcherBaseBufferNode, MatcherBaseBufferTask, MatcherBaseBufferU32,
    MatcherBaseBufferUseCounterFeature, MatcherBaseContext, MatcherBaseEmbedderStackState, MatcherBaseF64,
    MatcherBaseFn, MatcherBaseGCConfig, MatcherBaseI32Span, MatcherBaseI32Span_2, MatcherBaseI32Vector,
    MatcherBaseI32Vector_2, MatcherBaseIdleTask, MatcherBaseInt32T, MatcherBaseIntPtrT, MatcherBaseIsolate,
    MatcherBaseIsolate_2, MatcherBaseNodePtrTuple, MatcherBaseNodePtrTuple_2, MatcherBaseNodePtrZoneVector,
    MatcherBaseObject, MatcherBaseSmi, MatcherBaseString, MatcherBaseTask, MatcherBaseU32Array, MatcherBaseU32BitMask,
    MatcherBaseUint32T, MatcherBaseUintPtrT, MatcherBaseUseCounterFeature, MatcherBaseUsize, MatcherBaseVTable,
    MatcherBaseVTableBasicBlock, MatcherBaseVTableContext, MatcherBaseVTableF64, MatcherBaseVTableGCConfig,
    MatcherBaseVTableI32Span, MatcherBaseVTableI32Span_2, MatcherBaseVTableI32Vector, MatcherBaseVTableI32Vector_2,
    MatcherBaseVTableInt32T, MatcherBaseVTableIntPtrT, MatcherBaseVTableIsolate, MatcherBaseVTableIsolate_2,
    MatcherBaseVTableNodePtrTuple, MatcherBaseVTableNodePtrTuple_2, MatcherBaseVTableNodePtrZoneVector,
    MatcherBaseVTableObject, MatcherBaseVTableSmi, MatcherBaseVTableString, MatcherBaseVTableTask,
    MatcherBaseVTableU32Array, MatcherBaseVTableU32BitMask, MatcherBaseVTableUint32T, MatcherBaseVTableUintPtrT,
    MatcherBaseVTableUseCounterFeature, MatcherBaseVTableUsize, MatcherBaseVTableValue, MatcherBaseValue,
    MatcherBaseValuePolicy, MatcherBaseValuePolicyAnythingMatcherF64, MatcherBaseValuePolicyAnythingMatcherGCConfig,
    MatcherBaseValuePolicyAnythingMatcherIsolate, MatcherBaseValuePolicyAnythingMatcherIsolate_2,
    MatcherBaseValuePolicyAnythingMatcherNode, MatcherBaseValuePolicyAnythingMatcherNode_2,
    MatcherBaseValuePolicyAnythingMatcherObject, MatcherBaseValuePolicyAnythingMatcherTask,
    MatcherBaseValuePolicyAnythingMatcherUsize, MatcherBaseValuePolicyBasicBlockMatcherInterfacePtr,
    MatcherBaseValuePolicyBasicBlockPtrEqMatcher, MatcherBaseValuePolicyBasicBlockPtrZoneVectorMatcherInterfacePtr,
    MatcherBaseValuePolicyContextTNodeEqMatcher, MatcherBaseValuePolicyContextTNodeMatcherInterfacePtr,
    MatcherBaseValuePolicyEmbedderStackState, MatcherBaseValuePolicyExternalReference,
    MatcherBaseValuePolicyF32EqMatcher, MatcherBaseValuePolicyF32MatcherInterfacePtr,
    MatcherBaseValuePolicyF64EqMatcher, MatcherBaseValuePolicyF64EqMatcher_2,
    MatcherBaseValuePolicyF64MatcherInterfacePtr, MatcherBaseValuePolicyF64MatcherInterfacePtr_2,
    MatcherBaseValuePolicyF64MatcherInterfacePtr_3, MatcherBaseValuePolicyFieldAccess, MatcherBaseValuePolicyGCConfig,
    MatcherBaseValuePolicyHeapObjectHandleEqMatcher, MatcherBaseValuePolicyHeapObjectTNodeEqMatcher,
    MatcherBaseValuePolicyI32EqMatcher, MatcherBaseValuePolicyI32EqMatcher_2,
    MatcherBaseValuePolicyI32MatcherInterfacePtr, MatcherBaseValuePolicyI32SpanMatcherInterfacePtr,
    MatcherBaseValuePolicyI32SpanMatcherInterfacePtr_2, MatcherBaseValuePolicyI32VectorMatcherInterfacePtr,
    MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_2, MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_3,
    MatcherBaseValuePolicyI8, MatcherBaseValuePolicyInt32T, MatcherBaseValuePolicyIntPtrTTNodeEqMatcher,
    MatcherBaseValuePolicyIntPtrTTNodeMatcherInterfacePtr, MatcherBaseValuePolicyIsize, MatcherBaseValuePolicyIsolate,
    MatcherBaseValuePolicyMachineRepresentation, MatcherBaseValuePolicyMachineType, MatcherBaseValuePolicyMutrtcvoid,
    MatcherBaseValuePolicyNodeInputs, MatcherBaseValuePolicyNodePtrEqMatcher, MatcherBaseValuePolicyNodePtrEqMatcher_2,
    MatcherBaseValuePolicyNodePtrMatcherInterfacePtr, MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_2,
    MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_3, MatcherBaseValuePolicyNodePtrZoneVectorMatcherInterfacePtr,
    MatcherBaseValuePolicyNodeUses, MatcherBaseValuePolicyNumberOperationHint,
    MatcherBaseValuePolicyObjectTNodeEqMatcher, MatcherBaseValuePolicyObjectTNodeMatcherInterfacePtr,
    MatcherBaseValuePolicySharedArrayBuffer, MatcherBaseValuePolicySmi, MatcherBaseValuePolicyStatus,
    MatcherBaseValuePolicyStatus_2, MatcherBaseValuePolicyStoreRepresentation, MatcherBaseValuePolicyStr,
    MatcherBaseValuePolicyStringMatcherInterfacePtr, MatcherBaseValuePolicyStringUnorderedSetMatcherInterfacePtr,
    MatcherBaseValuePolicyStringVectorMatcherInterfacePtr, MatcherBaseValuePolicyTask,
    MatcherBaseValuePolicyTryAbortResultEqMatcher, MatcherBaseValuePolicyTryAbortResultMatcherInterfacePtr,
    MatcherBaseValuePolicyU16EqMatcher, MatcherBaseValuePolicyU16VectorMatcherInterfacePtr,
    MatcherBaseValuePolicyU32ArrayMatcherInterfacePtr, MatcherBaseValuePolicyU32BitMaskMatcherInterfacePtr,
    MatcherBaseValuePolicyU32EqMatcherU32, MatcherBaseValuePolicyU32EqMatcherU32_2,
    MatcherBaseValuePolicyU32EqMatcherUsize, MatcherBaseValuePolicyU8EqMatcher,
    MatcherBaseValuePolicyU8VectorMatcherInterfacePtr, MatcherBaseValuePolicyUint32TTNodeEqMatcher,
    MatcherBaseValuePolicyUint32TTNodeMatcherInterfacePtr, MatcherBaseValuePolicyUintPtrT,
    MatcherBaseValuePolicyUseCounterFeatureMapMatcherInterfacePtr,
    MatcherBaseValuePolicyUseCounterFeaturePairEqMatcher, MatcherBaseValuePolicyUsizeBitMaskMatcherInterfacePtr,
    MatcherBaseValuePolicyUsizeEqMatcher, MatcherBaseValuePolicyValue, MatcherBaseValuePolicyWord32T,
    MatcherBaseVtableBasicBlock, MatcherBaseVtableContext, MatcherBaseVtableEmbedderStackState, MatcherBaseVtableF64,
    MatcherBaseVtableFn, MatcherBaseVtableGCConfig, MatcherBaseVtableI32Span, MatcherBaseVtableI32Span_2,
    MatcherBaseVtableI32Vector, MatcherBaseVtableI32Vector_2, MatcherBaseVtableIdleTask, MatcherBaseVtableInt32T,
    MatcherBaseVtableIntPtrT, MatcherBaseVtableIsolate, MatcherBaseVtableIsolate_2, MatcherBaseVtableNodePtrTuple,
    MatcherBaseVtableNodePtrTuple_2, MatcherBaseVtableNodePtrZoneVector, MatcherBaseVtableObject, MatcherBaseVtableSmi,
    MatcherBaseVtableTask, MatcherBaseVtableU32Array, MatcherBaseVtableU32BitMask, MatcherBaseVtableUint32T,
    MatcherBaseVtableUintPtrT, MatcherBaseVtableUseCounterFeature, MatcherBaseVtableUsize, MatcherBaseVtableValue,
    MatcherBase_2, MatcherBasicBlock, MatcherContext, MatcherDescriberInterface, MatcherDescriberInterfaceVtable,
    MatcherF64, MatcherFn, MatcherGCConfig, MatcherI32Span, MatcherI32Span_2, MatcherI32Vector, MatcherI32Vector_2,
    MatcherInt32T, MatcherIntPtrT, MatcherInterfaceI32, MatcherInterfaceU32, MatcherInterfaceVtable,
    MatcherInterfaceVtableI32, MatcherInterfaceVtableU32, MatcherInterfaceVtable_2, MatcherIsolate, MatcherIsolate_2,
    MatcherNodePtrTuple, MatcherNodePtrTuple_2, MatcherNodePtrZoneVector, MatcherObject, MatcherSmi, MatcherString,
    MatcherTask, MatcherU32Array, MatcherU32BitMask, MatcherUint32T, MatcherUintPtrT, MatcherUseCounterFeature,
    MatcherUsize, MatcherValue, MatcherVtableBasicBlock, MatcherVtableContext, MatcherVtableF64, MatcherVtableFn,
    MatcherVtableGCConfig, MatcherVtableI32Span, MatcherVtableI32Span_2, MatcherVtableI32Vector,
    MatcherVtableI32Vector_2, MatcherVtableInt32T, MatcherVtableIntPtrT, MatcherVtableIsolate, MatcherVtableIsolate_2,
    MatcherVtableNodePtrTuple, MatcherVtableNodePtrTuple_2, MatcherVtableNodePtrZoneVector, MatcherVtableObject,
    MatcherVtableSmi, MatcherVtableTask, MatcherVtableU32Array, MatcherVtableU32BitMask, MatcherVtableUint32T,
    MatcherVtableUintPtrT, MatcherVtableUseCounterFeature, MatcherVtableUsize, MatcherVtableValue, Matcher_2,
    MatchesRegexMatcher, MonomorphicImplMatchesRegexMatcher, MonomorphicImplStringEndsWithMatcher,
    MonomorphicImplStringHasSubstrMatcher, MonomorphicImplStringStartsWithMatcher, PolymorphicMatcher,
    PolymorphicMatcherMonomorphicImplVtable, PolymorphicMatcherMonomorphicImplVtableMatchesRegexMatcher,
    PolymorphicMatcherMonomorphicImplVtableStringEndsWithMatcher,
    PolymorphicMatcherMonomorphicImplVtableStringHasSubstrMatcher,
    PolymorphicMatcherMonomorphicImplVtableStringStartsWithMatcher, PolymorphicMatcherMonomorphicImplVtable_2,
    SharedPayload, SharedPayloadBase, SharedPayloadBasicBlock, SharedPayloadF32, SharedPayloadF64, SharedPayloadF64_2,
    SharedPayloadGCConfig, SharedPayloadI32MatcherInterfaceUniquePtr, SharedPayloadI32VectorMatcherInterfaceUniquePtr,
    SharedPayloadI8, SharedPayloadNode, SharedPayloadNodeInputs, SharedPayloadNodeUses, SharedPayloadNode_2,
    SharedPayloadStatus, SharedPayloadStatus_2, SharedPayloadStringEqMatcher,
    SharedPayloadStringUnorderedSetMatcherInterfaceUniquePtr, SharedPayloadStringVectorMatcherInterfaceUniquePtr,
    SharedPayloadTask, SharedPayloadTryAbortResult, SharedPayloadU16, SharedPayloadU8, SharedPayloadUseCounterFeature,
    SharedPayloadUsize, contains_regex, eq, eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinter, universal_print_3, universal_print_5, universal_print_6, universal_print_f32,
    universal_print_f64, universal_print_mutrtcvoid,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    RE, gtest_check_, gtest_check__2,
};
use crate::third_party::inspector_protocol::crdtp::status::Status;

impl MatchResultListener {
    /// Streams x to the underlying ostream; does nothing if the ostream
    /// is NULL.
    #[inline]
    pub unsafe fn shl_call_descriptor(this: *mut Self, x: *const *const CallDescriptor) -> *mut Self {
        if !(*this).stream.is_null() {
            basic_ostream::shl_void((*this).stream, *x as *const rt::c_void);
        }
        this
    }

    #[inline]
    pub unsafe fn shl_node(this: *mut Self, x: *const *mut Node) -> *mut Self {
        if !(*this).stream.is_null() {
            basic_ostream::shl_void((*this).stream, *x as *const rt::c_void);
        }
        this
    }
}

impl MatcherInterfaceVtable<*const *mut i8> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_I8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const GCConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_GC_CONFIG_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const f64> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_F64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const f32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_F32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_I32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const MapI32UseCounterFeature> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_USE_COUNTER_FEATURE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceI32 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_I32_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const span<i32>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_I32_SPAN_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const basic_string<i8>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_STRING_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const UniquePtrTask> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const UnorderedSetString> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_STRING_UNORDERED_SET_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const VectorI32Allocator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_I32_VECTOR_3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const VectorStringAllocator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_STRING_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const VectorWasmType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_U8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const VectorU16Allocator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_U16_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const [u32; 4]> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_U32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const Local<Value>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_VALUE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const ConstVector<i32>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_I32_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const Vector<i32>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_I32_VECTOR_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const TNode<Context>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const TNode<Int32T>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_INT32_T_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const TNode<IntPtrT>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_INT_PTR_T_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const TNode<Object>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const TNode<Smi>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_SMI_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const TNode<Uint32T>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_UINT32_T_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const TNode<UintPtrT>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_UINT_PTR_T_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const TryAbortResult> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_TRY_ABORT_RESULT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const ZoneVector<*mut BasicBlock>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_BASIC_BLOCK_PTR_ZONE_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const ZoneVector<*mut Node>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_NODE_PTR_ZONE_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const BasicBlock> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_BASIC_BLOCK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const NodeInputs> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_NODE_INPUTS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const NodeUses> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_NODE_USES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceU32 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_U32_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const BitMaskUsize> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_USIZE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const Status> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_STATUS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<f64> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_F64_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*mut Node> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<*const *mut Node> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_NODE_PTR_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterfaceVtable<Status> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MATCHER_INTERFACE_STATUS_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

/// The implementation of a matcher.
pub static MATCHER_INTERFACE_I8_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const *mut i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const *mut i8> {
            destroy: MatcherInterfaceVtable::<*const *mut i8>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const *mut i8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_GC_CONFIG_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const GCConfig>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const GCConfig> {
            destroy: MatcherInterfaceVtable::<*const GCConfig>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const GCConfig>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_F64_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const f64> {
            destroy: MatcherInterfaceVtable::<*const f64>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_F32_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const f32> {
            destroy: MatcherInterfaceVtable::<*const f32>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const f32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_I32_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const i32> {
            destroy: MatcherInterfaceVtable::<*const i32>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_USE_COUNTER_FEATURE_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable_2<*const MapI32UseCounterFeature>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable_2::<*const MapI32UseCounterFeature> {
        destroy: MatcherInterfaceVtable::<*const MapI32UseCounterFeature>::destroy,
        delete: |p0| unsafe {
            MatcherInterfaceVtable::<*const MapI32UseCounterFeature>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_I32_2_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtableI32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtableI32 {
            destroy: MatcherInterfaceI32::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceI32::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_I32_SPAN_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const span<i32>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const span<i32>> {
            destroy: MatcherInterfaceVtable::<*const span<i32>>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const span<i32>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_STRING_VTABLE: rt::Const<
    (rt::VTable<MatcherInterfaceVtable_2<*const basic_string<i8>>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable_2::<*const basic_string<i8>> {
        destroy: MatcherInterfaceVtable::<*const basic_string<i8>>::destroy,
        delete: |p0| unsafe {
            MatcherInterfaceVtable::<*const basic_string<i8>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_TASK_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const UniquePtrTask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const UniquePtrTask> {
            destroy: MatcherInterfaceVtable::<*const UniquePtrTask>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const UniquePtrTask>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_STRING_UNORDERED_SET_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable_2<*const UnorderedSetString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable_2::<*const UnorderedSetString> {
        destroy: MatcherInterfaceVtable::<*const UnorderedSetString>::destroy,
        delete: |p0| unsafe {
            MatcherInterfaceVtable::<*const UnorderedSetString>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_I32_VECTOR_3_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable_2<*const VectorI32Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable_2::<*const VectorI32Allocator> {
        destroy: MatcherInterfaceVtable::<*const VectorI32Allocator>::destroy,
        delete: |p0| unsafe {
            MatcherInterfaceVtable::<*const VectorI32Allocator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_STRING_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable_2<*const VectorStringAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable_2::<*const VectorStringAllocator> {
        destroy: MatcherInterfaceVtable::<*const VectorStringAllocator>::destroy,
        delete: |p0| unsafe {
            MatcherInterfaceVtable::<*const VectorStringAllocator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_U8_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const VectorWasmType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const VectorWasmType> {
            destroy: MatcherInterfaceVtable::<*const VectorWasmType>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const VectorWasmType>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_U16_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const VectorU16Allocator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const VectorU16Allocator> {
            destroy: MatcherInterfaceVtable::<*const VectorU16Allocator>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const VectorU16Allocator>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_U32_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const [u32; 4]>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const [u32; 4]> {
            destroy: MatcherInterfaceVtable::<*const [u32; 4]>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const [u32; 4]>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_VALUE_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const Local<Value>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const Local<Value>> {
            destroy: MatcherInterfaceVtable::<*const Local<Value>>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const Local<Value>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_I32_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable_2<*const ConstVector<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable_2::<*const ConstVector<i32>> {
        destroy: MatcherInterfaceVtable::<*const ConstVector<i32>>::destroy,
        delete: |p0| unsafe {
            MatcherInterfaceVtable::<*const ConstVector<i32>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_I32_VECTOR_2_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable_2<*const Vector<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable_2::<*const Vector<i32>> {
        destroy: MatcherInterfaceVtable::<*const Vector<i32>>::destroy,
        delete: |p0| unsafe {
            MatcherInterfaceVtable::<*const Vector<i32>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_CONTEXT_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const TNode<Context>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const TNode<Context>> {
            destroy: MatcherInterfaceVtable::<*const TNode<Context>>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const TNode<Context>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_INT32_T_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const TNode<Int32T>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const TNode<Int32T>> {
            destroy: MatcherInterfaceVtable::<*const TNode<Int32T>>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const TNode<Int32T>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_INT_PTR_T_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable_2<*const TNode<IntPtrT>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable_2::<*const TNode<IntPtrT>> {
        destroy: MatcherInterfaceVtable::<*const TNode<IntPtrT>>::destroy,
        delete: |p0| unsafe {
            MatcherInterfaceVtable::<*const TNode<IntPtrT>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_OBJECT_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const TNode<Object>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const TNode<Object>> {
            destroy: MatcherInterfaceVtable::<*const TNode<Object>>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const TNode<Object>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_SMI_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const TNode<Smi>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const TNode<Smi>> {
            destroy: MatcherInterfaceVtable::<*const TNode<Smi>>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const TNode<Smi>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_UINT32_T_VTABLE: rt::Const<
    (rt::VTable<MatcherInterfaceVtable_2<*const TNode<Uint32T>>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable_2::<*const TNode<Uint32T>> {
        destroy: MatcherInterfaceVtable::<*const TNode<Uint32T>>::destroy,
        delete: |p0| unsafe {
            MatcherInterfaceVtable::<*const TNode<Uint32T>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_UINT_PTR_T_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable_2<*const TNode<UintPtrT>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable_2::<*const TNode<UintPtrT>> {
        destroy: MatcherInterfaceVtable::<*const TNode<UintPtrT>>::destroy,
        delete: |p0| unsafe {
            MatcherInterfaceVtable::<*const TNode<UintPtrT>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_TRY_ABORT_RESULT_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable_2<*const TryAbortResult>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable_2::<*const TryAbortResult> {
        destroy: MatcherInterfaceVtable::<*const TryAbortResult>::destroy,
        delete: |p0| unsafe {
            MatcherInterfaceVtable::<*const TryAbortResult>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_BASIC_BLOCK_PTR_ZONE_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable_2<*const ZoneVector<*mut BasicBlock>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable_2::<*const ZoneVector<*mut BasicBlock>> {
        destroy: MatcherInterfaceVtable::<*const ZoneVector<*mut BasicBlock>>::destroy,
        delete: |p0| unsafe {
            MatcherInterfaceVtable::<*const ZoneVector<*mut BasicBlock>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_NODE_PTR_ZONE_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable_2<*const ZoneVector<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable_2::<*const ZoneVector<*mut Node>> {
        destroy: MatcherInterfaceVtable::<*const ZoneVector<*mut Node>>::destroy,
        delete: |p0| unsafe {
            MatcherInterfaceVtable::<*const ZoneVector<*mut Node>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_BASIC_BLOCK_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const BasicBlock>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const BasicBlock> {
            destroy: MatcherInterfaceVtable::<*const BasicBlock>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const BasicBlock>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_NODE_INPUTS_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const NodeInputs>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const NodeInputs> {
            destroy: MatcherInterfaceVtable::<*const NodeInputs>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const NodeInputs>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_NODE_USES_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const NodeUses>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const NodeUses> {
            destroy: MatcherInterfaceVtable::<*const NodeUses>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const NodeUses>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_U32_2_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtableU32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtableU32 {
            destroy: MatcherInterfaceU32::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceU32::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_USIZE_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const BitMaskUsize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const BitMaskUsize> {
            destroy: MatcherInterfaceVtable::<*const BitMaskUsize>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const BitMaskUsize>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_STATUS_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const Status> {
            destroy: MatcherInterfaceVtable::<*const Status>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const Status>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_F64_2_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<f64> {
            destroy: MatcherInterfaceVtable::<f64>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_NODE_PTR_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*mut Node> {
            destroy: MatcherInterfaceVtable::<*mut Node>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*mut Node>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_NODE_PTR_2_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<*const *mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<*const *mut Node> {
            destroy: MatcherInterfaceVtable::<*const *mut Node>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<*const *mut Node>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_STATUS_2_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable_2<Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable_2::<Status> {
            destroy: MatcherInterfaceVtable::<Status>::destroy,
            delete: |p0| unsafe {
                MatcherInterfaceVtable::<Status>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl SharedPayloadStringEqMatcher {
    #[inline]
    pub unsafe fn construct(this: *mut Self, v: *const EqMatcher<basic_string<i8>>) {
        *(this as *mut SharedPayloadBase) = SharedPayloadBase::new();
        EqMatcher::<basic_string<i8>>::construct_copy(&raw mut (*this).value, v);
    }
}

impl SharedPayload<EqMatcher<FieldAccess>> {
    #[inline]
    pub unsafe fn from_field_access(v: *mut EqMatcher<FieldAccess>) -> Self {
        Self { base: SharedPayloadBase::new(), value: *v }
    }

    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadI8 {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadGCConfig {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadF64 {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadF32 {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadI32MatcherInterfaceUniquePtr {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadUseCounterFeature {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<ConstUniquePtr<MatcherInterfaceI32>> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrI32SpanMatcherInterfaceConst> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrStringMatcherInterfaceConst> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadTask {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadStringUnorderedSetMatcherInterfaceUniquePtr {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadI32VectorMatcherInterfaceUniquePtr {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadStringVectorMatcherInterfaceUniquePtr {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadU8 {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadU16 {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrU32ArrayMatcherInterfaceConst> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrValueLocalMatcherInterfaceConst> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrI32VectorMatcherInterfaceConst> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrI32VectorMatcherInterfaceConst_2> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrContext> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrInt32T> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrIntPtrT> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrObjectTNodeMatcherInterfaceConst> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrSmiTNodeMatcherInterfaceConst> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrUint32T> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrUintPtrT> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadTryAbortResult {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrBasicBlockPtrZoneVectorMatcherInterfaceConst> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrNodePtrZoneVectorMatcherInterfaceConst> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadBasicBlock {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadNodeInputs {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadNodeUses {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<ConstUniquePtr<MatcherInterfaceU32>> {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadUsize {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadStatus {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadF64_2 {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadNode {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadNode_2 {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadStatus_2 {
    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl MatcherBaseValuePolicyFieldAccess {
    #[inline]
    pub unsafe fn init_field_access(m: *mut MatcherBase<FieldAccess>, arg: *mut EqMatcher<FieldAccess>) {
        *(*m).buffer.shared() = rt::new_at(
            rt::operator_new(size_of::<SharedPayload<EqMatcher<FieldAccess>>>())
                as *mut SharedPayload<EqMatcher<FieldAccess>>,
            SharedPayload::<EqMatcher<FieldAccess>>::from_field_access(arg),
        ) as *mut SharedPayloadBase;
    }
}

impl MatcherBase<*const *mut i8, *mut i8> {
    /// Describes this matcher to an ostream.
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    /// Describes the negation of this matcher to an ostream.
    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    /// Constructs a matcher from its implementation.
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const *mut i8>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_I8_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const *mut i8, *mut i8>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const *mut i8>);
        Self::init::<*const MatcherInterfaceVtable<*const *mut i8>, MatcherBaseValuePolicyI8>(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_I8_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i8(
        m: *const Self,
        value: *const *mut i8,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyI8::get::<*mut i8>(m);
        PolymorphicMatcherMonomorphicImplVtable::<StrEqualityMatcher, *const *mut i8>::match_and_explain(
            object as *const PolymorphicMatcherMonomorphicImplVtable<StrEqualityMatcher, *const *mut i8>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_i8(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            let object = MatcherBaseValuePolicyI8::get::<*mut i8>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyI8::get::<*mut i8>(m) as *const MatcherDescriberInterface;
            PolymorphicMatcherMonomorphicImplVtable::<StrEqualityMatcher, *const *mut i8>::describe_to(
                object as *const PolymorphicMatcherMonomorphicImplVtable<StrEqualityMatcher, *const *mut i8>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_i8(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const MatcherBase<*const *mut i8, *mut i8>, *const MatcherInterfaceVtable<*const *mut i8>>(
            &mut make_tuple::<
                *const MatcherBase<*const *mut i8, *mut i8>,
                *const MatcherInterfaceVtable<*const *mut i8>,
                TupleI8PtrMatcherInterfacePtr,
                *const MatcherBase<*const *mut i8, *mut i8>,
                *const MatcherInterfaceVtable<*const *mut i8>,
            >(m, MatcherBaseValuePolicyI8::get::<*mut i8>(m)),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const *mut i8, *mut i8> { V_TABLE_I8.p() }
}

impl MatcherBase<*const EmbedderStackState, EmbedderStackState> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const EmbedderStackState, EmbedderStackState>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const EmbedderStackState>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_embedder_stack_state(this: *mut Self, m: *mut EqMatcher<EmbedderStackState>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const EmbedderStackState, EmbedderStackState>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const EmbedderStackState>);
        // NOLINT
        Self::init::<EqMatcher<EmbedderStackState>, MatcherBaseValuePolicyEmbedderStackState>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_embedder_stack_state(
        p0: *const Self,
        p1: *const EmbedderStackState,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<EmbedderStackState, MatcherBaseValuePolicyEmbedderStackState>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_embedder_stack_state(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<EmbedderStackState>::describe_negation_to_ostream(
                MatcherBaseValuePolicyEmbedderStackState::get::<EmbedderStackState>(m)
                    as *const ComparisonBase<EmbedderStackState>,
                os,
            );
        } else {
            ComparisonBase::<EmbedderStackState>::describe_to_ostream(
                MatcherBaseValuePolicyEmbedderStackState::get::<EmbedderStackState>(m)
                    as *const ComparisonBase<EmbedderStackState>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_embedder_stack_state(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<
            *const MatcherBase<*const EmbedderStackState, EmbedderStackState>,
            *const EqMatcher<EmbedderStackState>,
        >(&mut make_tuple::<
            *const MatcherBase<*const EmbedderStackState, EmbedderStackState>,
            *const EqMatcher<EmbedderStackState>,
            TupleEmbedderStackState,
            *const MatcherBase<*const EmbedderStackState, EmbedderStackState>,
            *const EqMatcher<EmbedderStackState>,
        >(m, MatcherBaseValuePolicyEmbedderStackState::get::<EmbedderStackState>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const EmbedderStackState, EmbedderStackState> {
        V_TABLE_EMBEDDER_STACK_STATE.p()
    }
}

impl MatcherBase<*const f64, f64> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const f64, f64>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const f64>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_F64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const f64>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_F64_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const f64, f64>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const f64>);
        Self::init::<*const MatcherInterfaceVtable<*const f64>, MatcherBaseValuePolicyF64MatcherInterfacePtr>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m_f64(this: *mut Self, m: *mut EqMatcher<f64>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_F64_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const f64, f64>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const f64>);
        // NOLINT
        Self::init::<EqMatcher<f64>, MatcherBaseValuePolicyF64EqMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_F64_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_f64(
        p0: *const Self,
        p1: *const f64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<f64, MatcherBaseValuePolicyF64EqMatcher>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_f64(
        m: *const Self,
        value: *const f64,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyF64MatcherInterfacePtr::get::<f64>(m);
        ((**(object as *const *const MatcherInterfaceVtable_2<*const f64>)).match_and_explain)(object, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_f64_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object =
                MatcherBaseValuePolicyF64MatcherInterfacePtr::get::<f64>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object =
                MatcherBaseValuePolicyF64MatcherInterfacePtr::get::<f64>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_to)(object, os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_f64_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<f64>::describe_negation_to_f64(
                MatcherBaseValuePolicyF64EqMatcher::get::<f64>(m) as *const ComparisonBase<f64>,
                os,
            );
        } else {
            ComparisonBase::<f64>::describe_to_f64(
                MatcherBaseValuePolicyF64EqMatcher::get::<f64>(m) as *const ComparisonBase<f64>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_f64_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const MatcherBase<*const f64, f64>, *const MatcherInterfaceVtable<*const f64>>(
            &mut make_tuple::<
                *const MatcherBase<*const f64, f64>,
                *const MatcherInterfaceVtable<*const f64>,
                TupleF64MatcherInterfacePtr,
                *const MatcherBase<*const f64, f64>,
                *const MatcherInterfaceVtable<*const f64>,
            >(m, MatcherBaseValuePolicyF64MatcherInterfacePtr::get::<f64>(m)),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_f64_eq_matcher_value_policy(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const f64, f64>, *const EqMatcher<f64>>(&mut make_tuple::<
            *const MatcherBase<*const f64, f64>,
            *const EqMatcher<f64>,
            TupleF64EqMatcherPtr,
            *const MatcherBase<*const f64, f64>,
            *const EqMatcher<f64>,
        >(
            m,
            MatcherBaseValuePolicyF64EqMatcher::get::<f64>(m),
        )) as *const MatcherDescriberInterface
    }
}

impl MatcherBase<*const i32, i32> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const i32, i32>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const i32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_I32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const i32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_I32_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const i32, i32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const i32>);
        Self::init::<*const MatcherInterfaceVtable<*const i32>, MatcherBaseValuePolicyI32MatcherInterfacePtr>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m_i32(this: *mut Self, m: *mut EqMatcher<i32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_I32_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const i32, i32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const i32>);
        // NOLINT
        Self::init::<EqMatcher<i32>, MatcherBaseValuePolicyI32EqMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_I32_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_I32_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const i32, i32>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_I32_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_i32(
        p0: *const Self,
        p1: *const i32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<i32, MatcherBaseValuePolicyI32EqMatcher>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i32_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const i32,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyI32MatcherInterfacePtr::get::<i32>(m);
        AnyOfMatcherImplI32::match_and_explain(object as *const AnyOfMatcherImplI32, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_i32_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object =
                MatcherBaseValuePolicyI32MatcherInterfacePtr::get::<i32>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object =
                MatcherBaseValuePolicyI32MatcherInterfacePtr::get::<i32>(m) as *const MatcherDescriberInterface;
            AnyOfMatcherImplI32::describe_to(object as *const AnyOfMatcherImplI32, os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_i32_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<i32>::describe_negation_to_ostream_2(
                MatcherBaseValuePolicyI32EqMatcher::get::<i32>(m) as *const ComparisonBase<i32>,
                os,
            );
        } else {
            ComparisonBase::<i32>::describe_to_ostream_2(
                MatcherBaseValuePolicyI32EqMatcher::get::<i32>(m) as *const ComparisonBase<i32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_i32_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const MatcherBase<*const i32, i32>, *const MatcherInterfaceVtable<*const i32>>(
            &mut make_tuple::<
                *const MatcherBase<*const i32, i32>,
                *const MatcherInterfaceVtable<*const i32>,
                TupleI32MatcherInterfacePtr,
                *const MatcherBase<*const i32, i32>,
                *const MatcherInterfaceVtable<*const i32>,
            >(m, MatcherBaseValuePolicyI32MatcherInterfacePtr::get::<i32>(m)),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_i32_eq_matcher_value_policy(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const i32, i32>, *const EqMatcher<i32>>(&mut make_tuple::<
            *const MatcherBase<*const i32, i32>,
            *const EqMatcher<i32>,
            TupleI32EqMatcherPtr,
            *const MatcherBase<*const i32, i32>,
            *const EqMatcher<i32>,
        >(
            m,
            MatcherBaseValuePolicyI32EqMatcher::get::<i32>(m),
        )) as *const MatcherDescriberInterface
    }
}

impl MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const MapI32UseCounterFeature>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_USE_COUNTER_FEATURE_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const MapI32UseCounterFeature, MapI32UseCounterFeature>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const MapI32UseCounterFeature>);
        Self::init::<
            *const MatcherInterfaceVtable<*const MapI32UseCounterFeature>,
            MatcherBaseValuePolicyUseCounterFeatureMapMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_USE_COUNTER_FEATURE_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_use_counter_feature(
        m: *const Self,
        value: *const MapI32UseCounterFeature,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyUseCounterFeatureMapMatcherInterfacePtr::get::<MapI32UseCounterFeature>(m);
        <UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature>>::match_and_explain(
            object as *const UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_use_counter_feature_map_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object =
                MatcherBaseValuePolicyUseCounterFeatureMapMatcherInterfacePtr::get::<MapI32UseCounterFeature>(m)
                    as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object =
                MatcherBaseValuePolicyUseCounterFeatureMapMatcherInterfacePtr::get::<MapI32UseCounterFeature>(m)
                    as *const MatcherDescriberInterface;
            <UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature>>::describe_to(
                object as *const UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_use_counter_feature_map_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<
            *const MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
            *const MatcherInterfaceVtable<*const MapI32UseCounterFeature>,
        >(&mut make_tuple::<
            *const MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
            *const MatcherInterfaceVtable<*const MapI32UseCounterFeature>,
            TupleUseCounterFeature,
            *const MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
            *const MatcherInterfaceVtable<*const MapI32UseCounterFeature>,
        >(
            m,
            MatcherBaseValuePolicyUseCounterFeatureMapMatcherInterfacePtr::get::<MapI32UseCounterFeature>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const MapI32UseCounterFeature, MapI32UseCounterFeature> {
        V_TABLE_USE_COUNTER_FEATURE_MAP_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBaseUseCounterFeature {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTableUseCounterFeature>(),
            buffer: rt::zeroed!(MatcherBaseBufferUseCounterFeature),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_USE_COUNTER_FEATURE_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_use_counter_feature(this: *mut Self, m: *mut EqMatcherUseCounterFeature) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_USE_COUNTER_FEATURE_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableUseCounterFeature>();
        (*this).buffer = rt::zeroed!(MatcherBaseBufferUseCounterFeature);
        // NOLINT
        Self::init::<EqMatcherUseCounterFeature, MatcherBaseValuePolicyUseCounterFeaturePairEqMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_USE_COUNTER_FEATURE_2_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTableUseCounterFeature>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_USE_COUNTER_FEATURE_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_use_counter_feature(
        p0: *const Self,
        p1: *const pair<UseCounterFeature, i32>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<pair<UseCounterFeature, i32>, MatcherBaseValuePolicyUseCounterFeaturePairEqMatcher>(
            p0, *p1, p2,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_use_counter_feature_pair_eq_matcher_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBaseUseCounterFeature::describe_negation_to_use_counter_feature(
                MatcherBaseValuePolicyUseCounterFeaturePairEqMatcher::get::<pair<UseCounterFeature, i32>>(m)
                    as *const ComparisonBaseUseCounterFeature,
                os,
            );
        } else {
            ComparisonBaseUseCounterFeature::describe_to_use_counter_feature(
                MatcherBaseValuePolicyUseCounterFeaturePairEqMatcher::get::<pair<UseCounterFeature, i32>>(m)
                    as *const ComparisonBaseUseCounterFeature,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_use_counter_feature_pair_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const Self, *const EqMatcherUseCounterFeature>(&mut make_tuple::<
            *const Self,
            *const EqMatcherUseCounterFeature,
            tuple_2<*const Self, *const EqMatcherUseCounterFeature>,
            *const Self,
            *const EqMatcherUseCounterFeature,
        >(
            m,
            MatcherBaseValuePolicyUseCounterFeaturePairEqMatcher::get::<pair<UseCounterFeature, i32>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableUseCounterFeature {
        V_TABLE_USE_COUNTER_FEATURE_PAIR_EQ_MATCHER_VALUE_POLICY.p()
    }
}

impl MatcherBaseI32Span {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceI32) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_I32_SPAN_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableI32Span>();
        (*this).buffer = rt::zeroed!(MatcherBaseBufferI32);
        Self::init::<*const MatcherInterfaceI32, MatcherBaseValuePolicyI32SpanMatcherInterfacePtr>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_I32_SPAN_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i32_span_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const span<i32, *const i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyI32SpanMatcherInterfacePtr::get::<span<i32, *const i32>>(m);
        ElementsAreMatcherImplI32::match_and_explain(object as *const ElementsAreMatcherImplI32, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_i32_span_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyI32SpanMatcherInterfacePtr::get::<span<i32, *const i32>>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyI32SpanMatcherInterfacePtr::get::<span<i32, *const i32>>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImplI32::describe_to(object as *const ElementsAreMatcherImplI32, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_i32_span_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceI32>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceI32,
            tuple_2<*const Self, *const MatcherInterfaceI32>,
            *const Self,
            *const MatcherInterfaceI32,
        >(
            m,
            MatcherBaseValuePolicyI32SpanMatcherInterfacePtr::get::<span<i32, *const i32>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableI32Span {
        V_TABLE_I32_SPAN_MATCHER_INTERFACE_PTR_VALUE_POLICY_2.p()
    }
}

impl MatcherBaseI32Span_2 {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const span<i32>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_I32_SPAN_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableI32Span_2>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const span<i32>>);
        Self::init::<*const MatcherInterfaceVtable<*const span<i32>>, MatcherBaseValuePolicyI32SpanMatcherInterfacePtr_2>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_I32_SPAN_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i32_span_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const span<i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyI32SpanMatcherInterfacePtr_2::get::<span<i32>>(m);
        <ElementsAreMatcherImpl<*const span<i32>>>::match_and_explain(
            object as *const ElementsAreMatcherImpl<*const span<i32>>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_i32_span_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyI32SpanMatcherInterfacePtr_2::get::<span<i32>>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyI32SpanMatcherInterfacePtr_2::get::<span<i32>>(m)
                as *const MatcherDescriberInterface;
            <ElementsAreMatcherImpl<*const span<i32>>>::describe_to(
                object as *const ElementsAreMatcherImpl<*const span<i32>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_i32_span_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const span<i32>>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const span<i32>>,
            TupleI32SpanMatcherInterfacePtr,
            *const Self,
            *const MatcherInterfaceVtable<*const span<i32>>,
        >(
            m,
            MatcherBaseValuePolicyI32SpanMatcherInterfacePtr_2::get::<span<i32>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableI32Span_2 {
        V_TABLE_I32_SPAN_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBase<*const tuple_5, tuple_5> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_tuple(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_TUPLE_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const tuple_5, tuple_5>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const tuple_5>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_TUPLE_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    /// If the implementation uses a listener, call that.
    #[inline]
    pub unsafe fn match_and_explain_impl_tuple(
        m: *const Self,
        value: tuple_5,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const tuple_5, AnythingMatcher>::get::<tuple_5>(m))
            .match_and_explain::<tuple_5>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn match_and_explain_impl_plain_anything_matcher(
        p0: *const Self,
        p1: *const tuple_5,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_tuple(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicy::<*const tuple_5, AnythingMatcher>::get::<tuple_5>(m)).describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicy::<*const tuple_5, AnythingMatcher>::get::<tuple_5>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const tuple_5, tuple_5>, *const AnythingMatcher>(&mut make_tuple::<
            *const MatcherBase<*const tuple_5, tuple_5>,
            *const AnythingMatcher,
            TupleAnythingMatcherTuple,
            *const MatcherBase<*const tuple_5, tuple_5>,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicy::<*const tuple_5, AnythingMatcher>::get::<tuple_5>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const tuple_5, tuple_5> {
        V_TABLE_ANYTHING_MATCHER_TUPLE.p()
    }
}

impl MatcherBaseEmbedderStackState {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_EMBEDDER_STACK_STATE_3_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBaseGCConfig {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_gc_config_tuple(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_GC_CONFIG_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableGCConfig>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const tuple<GCConfig>>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_GC_CONFIG_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_gc_config_tuple(
        m: *const Self,
        value: *const tuple<GCConfig>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicyAnythingMatcherGCConfig::get::<tuple<GCConfig>>(m))
            .match_and_explain::<*const tuple<GCConfig>>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicyAnythingMatcherGCConfig::get::<tuple<GCConfig>>(m)).describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicyAnythingMatcherGCConfig::get::<tuple<GCConfig>>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const Self, *const AnythingMatcher>(&mut make_tuple::<
            *const Self,
            *const AnythingMatcher,
            tuple_2<*const Self, *const AnythingMatcher>,
            *const Self,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicyAnythingMatcherGCConfig::get::<tuple<GCConfig>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableGCConfig {
        V_TABLE_ANYTHING_MATCHER_GC_CONFIG_TUPLE.p()
    }
}

impl MatcherBaseF64 {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_f64_tuple(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_F64_3_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableF64>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const tuple<f64>>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_F64_3_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_f64(
        m: *const Self,
        value: *const tuple<f64>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicyAnythingMatcherF64::get::<tuple<f64>>(m))
            .match_and_explain::<*const tuple<f64>>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicyAnythingMatcherF64::get::<tuple<f64>>(m)).describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicyAnythingMatcherF64::get::<tuple<f64>>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const Self, *const AnythingMatcher>(&mut make_tuple::<
            *const Self,
            *const AnythingMatcher,
            tuple_2<*const Self, *const AnythingMatcher>,
            *const Self,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicyAnythingMatcherF64::get::<tuple<f64>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableF64 { V_TABLE_ANYTHING_MATCHER_F64.p() }
}

impl MatcherBaseIdleTask {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_IDLE_TASK_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBaseTask {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_task_unique_ptr_tuple(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableTask>();
        (*this).buffer = rt::zeroed!(MatcherBaseBufferTask);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_TASK_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_task_unique_ptr_tuple(
        m: *const Self,
        value: *const tuple_2<UniquePtrTask, *const SourceLocation>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicyAnythingMatcherTask::get::<tuple_2<UniquePtrTask, *const SourceLocation>>(m))
            .match_and_explain::<*const tuple_2<UniquePtrTask, *const SourceLocation>>(
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicyAnythingMatcherTask::get::<tuple_2<UniquePtrTask, *const SourceLocation>>(m))
                .describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicyAnythingMatcherTask::get::<tuple_2<UniquePtrTask, *const SourceLocation>>(m))
                .describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const Self, *const AnythingMatcher>(&mut make_tuple::<
            *const Self,
            *const AnythingMatcher,
            tuple_2<*const Self, *const AnythingMatcher>,
            *const Self,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicyAnythingMatcherTask::get::<tuple_2<UniquePtrTask, *const SourceLocation>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableTask {
        V_TABLE_ANYTHING_MATCHER_TASK_UNIQUE_PTR_TUPLE.p()
    }
}

impl MatcherBase<*const TupleF64Task, TupleF64Task> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_TASK_UNIQUE_PTR_TUPLE_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBaseUsize {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_usize_tuple(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_USIZE_3_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableUsize>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const tuple<usize>>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_USIZE_3_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_usize(
        m: *const Self,
        value: *const tuple<usize>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicyAnythingMatcherUsize::get::<tuple<usize>>(m))
            .match_and_explain::<*const tuple<usize>>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicyAnythingMatcherUsize::get::<tuple<usize>>(m)).describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicyAnythingMatcherUsize::get::<tuple<usize>>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const Self, *const AnythingMatcher>(&mut make_tuple::<
            *const Self,
            *const AnythingMatcher,
            tuple_2<*const Self, *const AnythingMatcher>,
            *const Self,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicyAnythingMatcherUsize::get::<tuple<usize>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableUsize { V_TABLE_ANYTHING_MATCHER_USIZE.p() }
}

impl MatcherBaseIsolate {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_isolate(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_ISOLATE_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableIsolate>();
        (*this).buffer = rt::zeroed!(MatcherBaseBufferIsolate);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_ISOLATE_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_isolate_ptr_tuple(
        m: *const Self,
        value: *const tuple_2<*mut Isolate, u32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicyAnythingMatcherIsolate::get::<tuple_2<*mut Isolate, u32>>(m))
            .match_and_explain::<*const tuple_2<*mut Isolate, u32>>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicyAnythingMatcherIsolate::get::<tuple_2<*mut Isolate, u32>>(m))
                .describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicyAnythingMatcherIsolate::get::<tuple_2<*mut Isolate, u32>>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const Self, *const AnythingMatcher>(&mut make_tuple::<
            *const Self,
            *const AnythingMatcher,
            tuple_2<*const Self, *const AnythingMatcher>,
            *const Self,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicyAnythingMatcherIsolate::get::<tuple_2<*mut Isolate, u32>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableIsolate {
        V_TABLE_ANYTHING_MATCHER_ISOLATE_PTR_TUPLE_2.p()
    }
}

impl MatcherBase<*const TupleObjectLocal, TupleObjectLocal> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_isolate(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_ISOLATE_PTR_TUPLE_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TupleObjectLocal, TupleObjectLocal>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TupleObjectLocal>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_ISOLATE_PTR_TUPLE_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_isolate_ptr_tuple(
        m: *const Self,
        value: *const TupleObjectLocal,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const TupleObjectLocal, AnythingMatcher>::get::<TupleObjectLocal>(m))
            .match_and_explain::<*const TupleObjectLocal>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicy::<*const TupleObjectLocal, AnythingMatcher>::get::<TupleObjectLocal>(m))
                .describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicy::<*const TupleObjectLocal, AnythingMatcher>::get::<TupleObjectLocal>(m))
                .describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const TupleObjectLocal, TupleObjectLocal>, *const AnythingMatcher>(
            &mut make_tuple::<
                *const MatcherBase<*const TupleObjectLocal, TupleObjectLocal>,
                *const AnythingMatcher,
                TupleAnythingMatcherIsolatePtrTupleMatcherBasePtr,
                *const MatcherBase<*const TupleObjectLocal, TupleObjectLocal>,
                *const AnythingMatcher,
            >(
                m, MatcherBaseValuePolicy::<*const TupleObjectLocal, AnythingMatcher>::get::<TupleObjectLocal>(m)
            ),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TupleObjectLocal, TupleObjectLocal> {
        V_TABLE_ANYTHING_MATCHER_ISOLATE_PTR_TUPLE_3.p()
    }
}

impl MatcherBase<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_isolate(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_ISOLATE_PTR_TUPLE_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable =
            std::ptr::null::<MatcherBaseVTable<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TupleSharedArrayBufferLocal>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_ISOLATE_PTR_TUPLE_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_isolate_ptr_tuple(
        m: *const Self,
        value: *const TupleSharedArrayBufferLocal,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const TupleSharedArrayBufferLocal, AnythingMatcher>::get::<
            TupleSharedArrayBufferLocal,
        >(m))
        .match_and_explain::<*const TupleSharedArrayBufferLocal>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicy::<*const TupleSharedArrayBufferLocal, AnythingMatcher>::get::<
                TupleSharedArrayBufferLocal,
            >(m))
            .describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicy::<*const TupleSharedArrayBufferLocal, AnythingMatcher>::get::<
                TupleSharedArrayBufferLocal,
            >(m))
            .describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<
            *const MatcherBase<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>,
            *const AnythingMatcher,
        >(&mut make_tuple::<
            *const MatcherBase<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>,
            *const AnythingMatcher,
            TupleAnythingMatcherIsolatePtrTupleMatcherBasePtr_2,
            *const MatcherBase<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicy::<*const TupleSharedArrayBufferLocal, AnythingMatcher>::get::<
                TupleSharedArrayBufferLocal,
            >(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal> {
        V_TABLE_ANYTHING_MATCHER_ISOLATE_PTR_TUPLE_4.p()
    }
}

impl MatcherBaseIsolate_2 {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_isolate(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_ISOLATE_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableIsolate_2>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const tuple<*mut Isolate>>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_ISOLATE_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_isolate_ptr_tuple(
        m: *const Self,
        value: *const tuple<*mut Isolate>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicyAnythingMatcherIsolate_2::get::<tuple<*mut Isolate>>(m))
            .match_and_explain::<*const tuple<*mut Isolate>>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicyAnythingMatcherIsolate_2::get::<tuple<*mut Isolate>>(m)).describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicyAnythingMatcherIsolate_2::get::<tuple<*mut Isolate>>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const Self, *const AnythingMatcher>(&mut make_tuple::<
            *const Self,
            *const AnythingMatcher,
            tuple_2<*const Self, *const AnythingMatcher>,
            *const Self,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicyAnythingMatcherIsolate_2::get::<tuple<*mut Isolate>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableIsolate_2 {
        V_TABLE_ANYTHING_MATCHER_ISOLATE_PTR_TUPLE.p()
    }
}

impl MatcherBase<*const TupleFn, TupleFn> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_FN_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<*const TupleNodePtrNodeU32, TupleNodePtrNodeU32> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_TUPLE_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_node(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_TUPLE_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TupleNodePtrNodeNode_3>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_TUPLE_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_node_ptr_tuple(
        m: *const Self,
        value: *const TupleNodePtrNodeNode_3,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const TupleNodePtrNodeNode_3, AnythingMatcher>::get::<TupleNodePtrNodeNode_3>(m))
            .match_and_explain::<*const TupleNodePtrNodeNode_3>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicy::<*const TupleNodePtrNodeNode_3, AnythingMatcher>::get::<TupleNodePtrNodeNode_3>(
                m,
            ))
            .describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicy::<*const TupleNodePtrNodeNode_3, AnythingMatcher>::get::<TupleNodePtrNodeNode_3>(
                m,
            ))
            .describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>, *const AnythingMatcher>(
            &mut make_tuple::<
                *const MatcherBase<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>,
                *const AnythingMatcher,
                TupleAnythingMatcherNodePtrTupleMatcherBasePtr,
                *const MatcherBase<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>,
                *const AnythingMatcher,
            >(
                m,
                MatcherBaseValuePolicy::<*const TupleNodePtrNodeNode_3, AnythingMatcher>::get::<TupleNodePtrNodeNode_3>(
                    m,
                ),
            ),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3> {
        V_TABLE_ANYTHING_MATCHER_NODE_PTR_TUPLE_3.p()
    }
}

impl MatcherBaseNodePtrTuple {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_node(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_TUPLE_3_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableNodePtrTuple>();
        (*this).buffer = rt::zeroed!(MatcherBaseBufferNode);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_TUPLE_3_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_node_ptr_tuple(
        m: *const Self,
        value: *const tuple_2<*mut Node, *mut Node>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicyAnythingMatcherNode::get::<tuple_2<*mut Node, *mut Node>>(m))
            .match_and_explain::<*const tuple_2<*mut Node, *mut Node>>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicyAnythingMatcherNode::get::<tuple_2<*mut Node, *mut Node>>(m))
                .describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicyAnythingMatcherNode::get::<tuple_2<*mut Node, *mut Node>>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const Self, *const AnythingMatcher>(&mut make_tuple::<
            *const Self,
            *const AnythingMatcher,
            tuple_2<*const Self, *const AnythingMatcher>,
            *const Self,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicyAnythingMatcherNode::get::<tuple_2<*mut Node, *mut Node>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableNodePtrTuple {
        V_TABLE_ANYTHING_MATCHER_NODE_PTR_TUPLE_2.p()
    }
}

impl MatcherBaseNodePtrTuple_2 {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_node(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_TUPLE_4_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableNodePtrTuple_2>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const tuple<*mut Node>>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_TUPLE_4_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_node_ptr_tuple(
        m: *const Self,
        value: *const tuple<*mut Node>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicyAnythingMatcherNode_2::get::<tuple<*mut Node>>(m))
            .match_and_explain::<*const tuple<*mut Node>>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicyAnythingMatcherNode_2::get::<tuple<*mut Node>>(m)).describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicyAnythingMatcherNode_2::get::<tuple<*mut Node>>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const Self, *const AnythingMatcher>(&mut make_tuple::<
            *const Self,
            *const AnythingMatcher,
            tuple_2<*const Self, *const AnythingMatcher>,
            *const Self,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicyAnythingMatcherNode_2::get::<tuple<*mut Node>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableNodePtrTuple_2 {
        V_TABLE_ANYTHING_MATCHER_NODE_PTR_TUPLE.p()
    }
}

impl MatcherBase<*const UniquePtrTask, UniquePtrTask> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const UniquePtrTask>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_TASK_UNIQUE_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const UniquePtrTask, UniquePtrTask>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const UniquePtrTask>);
        Self::init::<*const MatcherInterfaceVtable<*const UniquePtrTask>, MatcherBaseValuePolicyTask>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_TASK_UNIQUE_PTR_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_task(
        m: *const Self,
        value: *const UniquePtrTask,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyTask::get::<UniquePtrTask>(m);
        PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const UniquePtrTask>::match_and_explain(
            object as *const PolymorphicMatcherMonomorphicImplVtable<IsNullMatcher, *const UniquePtrTask>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_task(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            let object = MatcherBaseValuePolicyTask::get::<UniquePtrTask>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyTask::get::<UniquePtrTask>(m) as *const MatcherDescriberInterface;
            PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const UniquePtrTask>::describe_to(
                object as *const PolymorphicMatcherMonomorphicImplVtable<IsNullMatcher, *const UniquePtrTask>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_task(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<
            *const MatcherBase<*const UniquePtrTask, UniquePtrTask>,
            *const MatcherInterfaceVtable<*const UniquePtrTask>,
        >(&mut make_tuple::<
            *const MatcherBase<*const UniquePtrTask, UniquePtrTask>,
            *const MatcherInterfaceVtable<*const UniquePtrTask>,
            TupleTask,
            *const MatcherBase<*const UniquePtrTask, UniquePtrTask>,
            *const MatcherInterfaceVtable<*const UniquePtrTask>,
        >(m, MatcherBaseValuePolicyTask::get::<UniquePtrTask>(m))) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const UniquePtrTask, UniquePtrTask> {
        V_TABLE_TASK.p()
    }
}

impl MatcherBase<*const UnorderedSetString, UnorderedSetString> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const UnorderedSetString>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_STRING_UNORDERED_SET_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const UnorderedSetString, UnorderedSetString>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const UnorderedSetString>);
        Self::init::<
            *const MatcherInterfaceVtable<*const UnorderedSetString>,
            MatcherBaseValuePolicyStringUnorderedSetMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_STRING_UNORDERED_SET_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_string_unordered_set_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const UnorderedSetString,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyStringUnorderedSetMatcherInterfacePtr::get::<UnorderedSetString>(m);
        PolymorphicMatcherMonomorphicImplVtable::<IsEmptyMatcher, *const UnorderedSetString>::match_and_explain(
            object as *const PolymorphicMatcherMonomorphicImplVtable<IsEmptyMatcher, *const UnorderedSetString>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_string_unordered_set_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyStringUnorderedSetMatcherInterfacePtr::get::<UnorderedSetString>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyStringUnorderedSetMatcherInterfacePtr::get::<UnorderedSetString>(m)
                as *const MatcherDescriberInterface;
            PolymorphicMatcherMonomorphicImplVtable::<IsEmptyMatcher, *const UnorderedSetString>::describe_to(
                object as *const PolymorphicMatcherMonomorphicImplVtable<IsEmptyMatcher, *const UnorderedSetString>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_string_unordered_set_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<
            *const MatcherBase<*const UnorderedSetString, UnorderedSetString>,
            *const MatcherInterfaceVtable<*const UnorderedSetString>,
        >(&mut make_tuple::<
            *const MatcherBase<*const UnorderedSetString, UnorderedSetString>,
            *const MatcherInterfaceVtable<*const UnorderedSetString>,
            TupleStringUnorderedSetMatcherInterfacePtr,
            *const MatcherBase<*const UnorderedSetString, UnorderedSetString>,
            *const MatcherInterfaceVtable<*const UnorderedSetString>,
        >(
            m, MatcherBaseValuePolicyStringUnorderedSetMatcherInterfacePtr::get::<UnorderedSetString>(m)
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const UnorderedSetString, UnorderedSetString> {
        V_TABLE_STRING_UNORDERED_SET_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBase<*const VectorI32Allocator, VectorI32Allocator> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const VectorI32Allocator>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_I32_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const VectorI32Allocator, VectorI32Allocator>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const VectorI32Allocator>);
        Self::init::<
            *const MatcherInterfaceVtable<*const VectorI32Allocator>,
            MatcherBaseValuePolicyI32VectorMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_I32_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i32_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const VectorI32Allocator,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyI32VectorMatcherInterfacePtr::get::<VectorI32Allocator>(m);
        <ElementsAreMatcherImpl<*const VectorI32Allocator>>::match_and_explain(
            object as *const ElementsAreMatcherImpl<*const VectorI32Allocator>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_i32_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyI32VectorMatcherInterfacePtr::get::<VectorI32Allocator>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyI32VectorMatcherInterfacePtr::get::<VectorI32Allocator>(m)
                as *const MatcherDescriberInterface;
            <ElementsAreMatcherImpl<*const VectorI32Allocator>>::describe_to(
                object as *const ElementsAreMatcherImpl<*const VectorI32Allocator>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_i32_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<
            *const MatcherBase<*const VectorI32Allocator, VectorI32Allocator>,
            *const MatcherInterfaceVtable<*const VectorI32Allocator>,
        >(&mut make_tuple::<
            *const MatcherBase<*const VectorI32Allocator, VectorI32Allocator>,
            *const MatcherInterfaceVtable<*const VectorI32Allocator>,
            TupleI32VectorMatcherInterfacePtr,
            *const MatcherBase<*const VectorI32Allocator, VectorI32Allocator>,
            *const MatcherInterfaceVtable<*const VectorI32Allocator>,
        >(m, MatcherBaseValuePolicyI32VectorMatcherInterfacePtr::get::<VectorI32Allocator>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const VectorI32Allocator, VectorI32Allocator> {
        V_TABLE_I32_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY_3.p()
    }
}

impl MatcherBase<*const VectorStringAllocator, VectorStringAllocator> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const VectorStringAllocator>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_STRING_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const VectorStringAllocator, VectorStringAllocator>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const VectorStringAllocator>);
        Self::init::<
            *const MatcherInterfaceVtable<*const VectorStringAllocator>,
            MatcherBaseValuePolicyStringVectorMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_STRING_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_string_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const VectorStringAllocator,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyStringVectorMatcherInterfacePtr::get::<VectorStringAllocator>(m);
        ElementsAreMatcherImpl::<*const VectorStringAllocator, MatcherString>::match_and_explain(
            object as *const ElementsAreMatcherImpl<*const VectorStringAllocator, MatcherString>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_string_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyStringVectorMatcherInterfacePtr::get::<VectorStringAllocator>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyStringVectorMatcherInterfacePtr::get::<VectorStringAllocator>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl::<*const VectorStringAllocator, MatcherString>::describe_to(
                object as *const ElementsAreMatcherImpl<*const VectorStringAllocator, MatcherString>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_string_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<
            *const MatcherBase<*const VectorStringAllocator, VectorStringAllocator>,
            *const MatcherInterfaceVtable<*const VectorStringAllocator>,
        >(&mut make_tuple::<
            *const MatcherBase<*const VectorStringAllocator, VectorStringAllocator>,
            *const MatcherInterfaceVtable<*const VectorStringAllocator>,
            TupleStringVectorMatcherInterfacePtr,
            *const MatcherBase<*const VectorStringAllocator, VectorStringAllocator>,
            *const MatcherInterfaceVtable<*const VectorStringAllocator>,
        >(
            m, MatcherBaseValuePolicyStringVectorMatcherInterfacePtr::get::<VectorStringAllocator>(m)
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const VectorStringAllocator, VectorStringAllocator> {
        V_TABLE_STRING_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBase<*const VectorWasmType, VectorWasmType> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const VectorWasmType>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_U8_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const VectorWasmType, VectorWasmType>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const VectorWasmType>);
        Self::init::<
            *const MatcherInterfaceVtable<*const VectorWasmType>,
            MatcherBaseValuePolicyU8VectorMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_U8_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_u8(
        m: *const Self,
        value: *const VectorWasmType,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyU8VectorMatcherInterfacePtr::get::<VectorWasmType>(m);
        ElementsAreMatcherImplU8::match_and_explain(object as *const ElementsAreMatcherImplU8, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_u8_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyU8VectorMatcherInterfacePtr::get::<VectorWasmType>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyU8VectorMatcherInterfacePtr::get::<VectorWasmType>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImplU8::describe_to(object as *const ElementsAreMatcherImplU8, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_u8_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<
            *const MatcherBase<*const VectorWasmType, VectorWasmType>,
            *const MatcherInterfaceVtable<*const VectorWasmType>,
        >(&mut make_tuple::<
            *const MatcherBase<*const VectorWasmType, VectorWasmType>,
            *const MatcherInterfaceVtable<*const VectorWasmType>,
            TupleU8VectorMatcherInterfacePtr,
            *const MatcherBase<*const VectorWasmType, VectorWasmType>,
            *const MatcherInterfaceVtable<*const VectorWasmType>,
        >(m, MatcherBaseValuePolicyU8VectorMatcherInterfacePtr::get::<VectorWasmType>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const VectorWasmType, VectorWasmType> {
        V_TABLE_U8_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBase<*const VectorU16Allocator, VectorU16Allocator> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const VectorU16Allocator>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_U16_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const VectorU16Allocator, VectorU16Allocator>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const VectorU16Allocator>);
        Self::init::<
            *const MatcherInterfaceVtable<*const VectorU16Allocator>,
            MatcherBaseValuePolicyU16VectorMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_U16_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_u16(
        m: *const Self,
        value: *const VectorU16Allocator,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyU16VectorMatcherInterfacePtr::get::<VectorU16Allocator>(m);
        ElementsAreMatcherImplU16::match_and_explain(object as *const ElementsAreMatcherImplU16, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_u16_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyU16VectorMatcherInterfacePtr::get::<VectorU16Allocator>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyU16VectorMatcherInterfacePtr::get::<VectorU16Allocator>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImplU16::describe_to(object as *const ElementsAreMatcherImplU16, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_u16_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<
            *const MatcherBase<*const VectorU16Allocator, VectorU16Allocator>,
            *const MatcherInterfaceVtable<*const VectorU16Allocator>,
        >(&mut make_tuple::<
            *const MatcherBase<*const VectorU16Allocator, VectorU16Allocator>,
            *const MatcherInterfaceVtable<*const VectorU16Allocator>,
            TupleU16VectorMatcherInterfacePtr,
            *const MatcherBase<*const VectorU16Allocator, VectorU16Allocator>,
            *const MatcherInterfaceVtable<*const VectorU16Allocator>,
        >(m, MatcherBaseValuePolicyU16VectorMatcherInterfacePtr::get::<VectorU16Allocator>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const VectorU16Allocator, VectorU16Allocator> {
        V_TABLE_U16_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBase<*const u8, u8> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const u8, u8>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const u8>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_U8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_u8(this: *mut Self, m: *mut EqMatcher<u8>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_U8_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const u8, u8>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const u8>);
        // NOLINT
        Self::init::<EqMatcher<u8>, MatcherBaseValuePolicyU8EqMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_U8_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_U8_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const u8, u8>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_U8_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_u8(
        p0: *const Self,
        p1: *const u8,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<u8, MatcherBaseValuePolicyU8EqMatcher>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_u8_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<u8>::describe_negation_to_u8(
                MatcherBaseValuePolicyU8EqMatcher::get::<u8>(m) as *const ComparisonBase<u8>,
                os,
            );
        } else {
            ComparisonBase::<u8>::describe_to_u8(
                MatcherBaseValuePolicyU8EqMatcher::get::<u8>(m) as *const ComparisonBase<u8>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_u8_eq_matcher_value_policy(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const u8, u8>, *const EqMatcher<u8>>(&mut make_tuple::<
            *const MatcherBase<*const u8, u8>,
            *const EqMatcher<u8>,
            TupleU8EqMatcherPtr,
            *const MatcherBase<*const u8, u8>,
            *const EqMatcher<u8>,
        >(
            m,
            MatcherBaseValuePolicyU8EqMatcher::get::<u8>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const u8, u8> {
        V_TABLE_U8_EQ_MATCHER_VALUE_POLICY.p()
    }
}

impl MatcherBase<*const u32, u32> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const u32, u32>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const u32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_U32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_u32(this: *mut Self, m: *mut EqMatcher<u32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_U32_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const u32, u32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const u32>);
        // NOLINT
        Self::init::<EqMatcher<u32>, MatcherBaseValuePolicyU32EqMatcherU32>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_U32_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_U32_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const u32, u32>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_U32_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_u32(
        p0: *const Self,
        p1: *const u32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<u32, MatcherBaseValuePolicyU32EqMatcherU32>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_u32_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<u32>::describe_negation_to_ostream_2(
                MatcherBaseValuePolicyU32EqMatcherU32::get::<u32>(m) as *const ComparisonBase<u32>,
                os,
            );
        } else {
            ComparisonBase::<u32>::describe_to_ostream_2(
                MatcherBaseValuePolicyU32EqMatcherU32::get::<u32>(m) as *const ComparisonBase<u32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_u32_eq_matcher_value_policy(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const u32, u32>, *const EqMatcher<u32>>(&mut make_tuple::<
            *const MatcherBase<*const u32, u32>,
            *const EqMatcher<u32>,
            TupleU32EqMatcherPtrU32,
            *const MatcherBase<*const u32, u32>,
            *const EqMatcher<u32>,
        >(
            m,
            MatcherBaseValuePolicyU32EqMatcherU32::get::<u32>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const u32, u32> {
        V_TABLE_U32_EQ_MATCHER_VALUE_POLICY_U32_2.p()
    }
}

impl MatcherBaseU32Array {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const [u32; 4]>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_U32_ARRAY_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableU32Array>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const [u32; 4]>);
        Self::init::<*const MatcherInterfaceVtable<*const [u32; 4]>, MatcherBaseValuePolicyU32ArrayMatcherInterfacePtr>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_U32_ARRAY_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_u32_array_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const [u32; 4],
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyU32ArrayMatcherInterfacePtr::get::<[u32; 4]>(m);
        ElementsAreMatcherImplU32Array::match_and_explain(
            object as *const ElementsAreMatcherImplU32Array,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_u32_array_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyU32ArrayMatcherInterfacePtr::get::<[u32; 4]>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyU32ArrayMatcherInterfacePtr::get::<[u32; 4]>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImplU32Array::describe_to(object as *const ElementsAreMatcherImplU32Array, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_u32_array_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const [u32; 4]>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const [u32; 4]>,
            TupleU32ArrayMatcherInterfacePtr,
            *const Self,
            *const MatcherInterfaceVtable<*const [u32; 4]>,
        >(
            m,
            MatcherBaseValuePolicyU32ArrayMatcherInterfacePtr::get::<[u32; 4]>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableU32Array {
        V_TABLE_U32_ARRAY_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBase<*const usize, usize> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_usize(this: *mut Self, m: *const EqMatcher<u32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_USIZE_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const usize, usize>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const usize>);
        // NOLINT
        Self::init_2::<EqMatcher<u32>>(this, m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_USIZE_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_u32(
        p0: *const Self,
        p1: *const usize,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<u32, MatcherBaseValuePolicyU32EqMatcherUsize>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_u32_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<u32>::describe_negation_to_ostream_2(
                MatcherBaseValuePolicyU32EqMatcherUsize::get::<usize>(m) as *const ComparisonBase<u32>,
                os,
            );
        } else {
            ComparisonBase::<u32>::describe_to_ostream_2(
                MatcherBaseValuePolicyU32EqMatcherUsize::get::<usize>(m) as *const ComparisonBase<u32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_u32_eq_matcher_value_policy(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const usize, usize>, *const EqMatcher<u32>>(&mut make_tuple::<
            *const MatcherBase<*const usize, usize>,
            *const EqMatcher<u32>,
            TupleU32EqMatcherPtrUsize,
            *const MatcherBase<*const usize, usize>,
            *const EqMatcher<u32>,
        >(
            m,
            MatcherBaseValuePolicyU32EqMatcherUsize::get::<usize>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const usize, usize> {
        V_TABLE_U32_EQ_MATCHER_VALUE_POLICY_USIZE.p()
    }
}

impl MatcherBase<*const u16, u16> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const u16, u16>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const u16>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_U16_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_u16(this: *mut Self, m: *mut EqMatcher<u16>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_U16_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const u16, u16>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const u16>);
        // NOLINT
        Self::init::<EqMatcher<u16>, MatcherBaseValuePolicyU16EqMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_U16_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const u16, u16>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_U16_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_u16(
        p0: *const Self,
        p1: *const u16,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<u16, MatcherBaseValuePolicyU16EqMatcher>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_u16_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<u16>::describe_negation_to_ostream_2(
                MatcherBaseValuePolicyU16EqMatcher::get::<u16>(m) as *const ComparisonBase<u16>,
                os,
            );
        } else {
            ComparisonBase::<u16>::describe_to_ostream_2(
                MatcherBaseValuePolicyU16EqMatcher::get::<u16>(m) as *const ComparisonBase<u16>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_u16_eq_matcher_value_policy(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const u16, u16>, *const EqMatcher<u16>>(&mut make_tuple::<
            *const MatcherBase<*const u16, u16>,
            *const EqMatcher<u16>,
            TupleU16EqMatcherPtr,
            *const MatcherBase<*const u16, u16>,
            *const EqMatcher<u16>,
        >(
            m,
            MatcherBaseValuePolicyU16EqMatcher::get::<u16>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const u16, u16> {
        V_TABLE_U16_EQ_MATCHER_VALUE_POLICY.p()
    }
}

impl MatcherBaseValue {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const Local<Value>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_VALUE_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableValue>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const Local<Value>>);
        Self::init::<*const MatcherInterfaceVtable<*const Local<Value>>, MatcherBaseValuePolicyValue>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_VALUE_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_value(
        m: *const Self,
        value: *const Local<Value>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyValue::get::<Local<Value>>(m);
        ((**(object as *const *const MatcherInterfaceVtable_2<*const Local<Value>>)).match_and_explain)(
            object, value, listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_value(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            let object = MatcherBaseValuePolicyValue::get::<Local<Value>>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyValue::get::<Local<Value>>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_to)(object, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_value(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const Local<Value>>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const Local<Value>>,
            TupleValueLocalMatcherInterfacePtr,
            *const Self,
            *const MatcherInterfaceVtable<*const Local<Value>>,
        >(
            m,
            MatcherBaseValuePolicyValue::get::<Local<Value>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableValue { V_TABLE_VALUE.p() }
}

impl MatcherBase<*const SourceLocation, SourceLocation> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_source_location(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_SOURCE_LOCATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const SourceLocation, SourceLocation>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const SourceLocation>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_SOURCE_LOCATION_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_SOURCE_LOCATION_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const SourceLocation, SourceLocation>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_SOURCE_LOCATION_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_source_location(
        m: *const Self,
        value: *const SourceLocation,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const SourceLocation, AnythingMatcher>::get::<SourceLocation>(m))
            .match_and_explain::<*const SourceLocation>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicy::<*const SourceLocation, AnythingMatcher>::get::<SourceLocation>(m))
                .describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicy::<*const SourceLocation, AnythingMatcher>::get::<SourceLocation>(m))
                .describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const SourceLocation, SourceLocation>, *const AnythingMatcher>(
            &mut make_tuple::<
                *const MatcherBase<*const SourceLocation, SourceLocation>,
                *const AnythingMatcher,
                TupleAnythingMatcherSourceLocation,
                *const MatcherBase<*const SourceLocation, SourceLocation>,
                *const AnythingMatcher,
            >(
                m, MatcherBaseValuePolicy::<*const SourceLocation, AnythingMatcher>::get::<SourceLocation>(m)
            ),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const SourceLocation, SourceLocation> {
        V_TABLE_ANYTHING_MATCHER_SOURCE_LOCATION.p()
    }
}

impl MatcherBaseI32Vector {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const ConstVector<i32>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_I32_VECTOR_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableI32Vector>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const ConstVector<i32>>);
        Self::init::<
            *const MatcherInterfaceVtable<*const ConstVector<i32>>,
            MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_2,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_I32_VECTOR_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i32_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const ConstVector<i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_2::get::<ConstVector<i32>>(m);
        <ElementsAreMatcherImpl<*const ConstVector<i32>>>::match_and_explain(
            object as *const ElementsAreMatcherImpl<*const ConstVector<i32>>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_i32_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_2::get::<ConstVector<i32>>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_2::get::<ConstVector<i32>>(m)
                as *const MatcherDescriberInterface;
            <ElementsAreMatcherImpl<*const ConstVector<i32>>>::describe_to(
                object as *const ElementsAreMatcherImpl<*const ConstVector<i32>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_i32_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const ConstVector<i32>>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const ConstVector<i32>>,
            TupleI32VectorMatcherInterfacePtr_2,
            *const Self,
            *const MatcherInterfaceVtable<*const ConstVector<i32>>,
        >(
            m,
            MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_2::get::<ConstVector<i32>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableI32Vector {
        V_TABLE_I32_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY_2.p()
    }
}

impl MatcherBaseI32Vector_2 {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const Vector<i32>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_I32_VECTOR_3_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableI32Vector_2>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const Vector<i32>>);
        Self::init::<
            *const MatcherInterfaceVtable<*const Vector<i32>>,
            MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_3,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_I32_VECTOR_3_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i32_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const Vector<i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_3::get::<Vector<i32>>(m);
        <ElementsAreMatcherImpl<*const Vector<i32>>>::match_and_explain(
            object as *const ElementsAreMatcherImpl<*const Vector<i32>>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_i32_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_3::get::<Vector<i32>>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_3::get::<Vector<i32>>(m)
                as *const MatcherDescriberInterface;
            <ElementsAreMatcherImpl<*const Vector<i32>>>::describe_to(
                object as *const ElementsAreMatcherImpl<*const Vector<i32>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_i32_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const Vector<i32>>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const Vector<i32>>,
            TupleI32VectorMatcherInterfacePtr_3,
            *const Self,
            *const MatcherInterfaceVtable<*const Vector<i32>>,
        >(
            m,
            MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_3::get::<Vector<i32>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableI32Vector_2 {
        V_TABLE_I32_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBaseContext {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const TNode<Context>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableContext>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<Context>>);
        Self::init::<
            *const MatcherInterfaceVtable<*const TNode<Context>>,
            MatcherBaseValuePolicyContextTNodeMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_context(
        m: *const Self,
        value: *const TNode<Context>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyContextTNodeMatcherInterfacePtr::get::<TNode<Context>>(m);
        MatcherCastImplImplContext::match_and_explain(object as *const MatcherCastImplImplContext, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_context_t_node_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyContextTNodeMatcherInterfacePtr::get::<TNode<Context>>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyContextTNodeMatcherInterfacePtr::get::<TNode<Context>>(m)
                as *const MatcherDescriberInterface;
            MatcherCastImplImplContext::describe_to(object as *const MatcherCastImplImplContext, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_context_t_node_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const TNode<Context>>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<Context>>,
            TupleContextTNodeMatcherInterfacePtr,
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<Context>>,
        >(
            m,
            MatcherBaseValuePolicyContextTNodeMatcherInterfacePtr::get::<TNode<Context>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableContext {
        V_TABLE_CONTEXT_T_NODE_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBaseInt32T {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const TNode<Int32T>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_INT32_T_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableInt32T>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<Int32T>>);
        Self::init::<*const MatcherInterfaceVtable<*const TNode<Int32T>>, MatcherBaseValuePolicyInt32T>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_INT32_T_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_int32_t(
        m: *const Self,
        value: *const TNode<Int32T>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyInt32T::get::<TNode<Int32T>>(m);
        MatcherCastImplImplInt32T::match_and_explain(object as *const MatcherCastImplImplInt32T, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_int32_t(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            let object = MatcherBaseValuePolicyInt32T::get::<TNode<Int32T>>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyInt32T::get::<TNode<Int32T>>(m) as *const MatcherDescriberInterface;
            MatcherCastImplImplInt32T::describe_to(object as *const MatcherCastImplImplInt32T, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_int32_t(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const TNode<Int32T>>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<Int32T>>,
            TupleInt32T,
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<Int32T>>,
        >(
            m,
            MatcherBaseValuePolicyInt32T::get::<TNode<Int32T>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableInt32T { V_TABLE_INT32_T.p() }
}

impl MatcherBaseIntPtrT {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const TNode<IntPtrT>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_INT_PTR_T_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableIntPtrT>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<IntPtrT>>);
        Self::init::<
            *const MatcherInterfaceVtable<*const TNode<IntPtrT>>,
            MatcherBaseValuePolicyIntPtrTTNodeMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_INT_PTR_T_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_int_ptr_t(
        m: *const Self,
        value: *const TNode<IntPtrT>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyIntPtrTTNodeMatcherInterfacePtr::get::<TNode<IntPtrT>>(m);
        MatcherCastImplImplIntPtrT::match_and_explain(object as *const MatcherCastImplImplIntPtrT, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_int_ptr_t_t_node_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyIntPtrTTNodeMatcherInterfacePtr::get::<TNode<IntPtrT>>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyIntPtrTTNodeMatcherInterfacePtr::get::<TNode<IntPtrT>>(m)
                as *const MatcherDescriberInterface;
            MatcherCastImplImplIntPtrT::describe_to(object as *const MatcherCastImplImplIntPtrT, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_int_ptr_t_t_node_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const TNode<IntPtrT>>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<IntPtrT>>,
            TupleIntPtrTTNodeMatcherInterfacePtr,
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<IntPtrT>>,
        >(
            m,
            MatcherBaseValuePolicyIntPtrTTNodeMatcherInterfacePtr::get::<TNode<IntPtrT>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableIntPtrT {
        V_TABLE_INT_PTR_T_T_NODE_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBaseObject {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const TNode<Object>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_OBJECT_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableObject>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<Object>>);
        Self::init::<
            *const MatcherInterfaceVtable<*const TNode<Object>>,
            MatcherBaseValuePolicyObjectTNodeMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_OBJECT_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_object(
        m: *const Self,
        value: *const TNode<Object>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyObjectTNodeMatcherInterfacePtr::get::<TNode<Object>>(m);
        MatcherCastImplImplObject::match_and_explain(object as *const MatcherCastImplImplObject, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_object_t_node_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyObjectTNodeMatcherInterfacePtr::get::<TNode<Object>>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyObjectTNodeMatcherInterfacePtr::get::<TNode<Object>>(m)
                as *const MatcherDescriberInterface;
            MatcherCastImplImplObject::describe_to(object as *const MatcherCastImplImplObject, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_object_t_node_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const TNode<Object>>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<Object>>,
            TupleObjectTNodeMatcherInterfacePtr,
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<Object>>,
        >(
            m,
            MatcherBaseValuePolicyObjectTNodeMatcherInterfacePtr::get::<TNode<Object>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableObject {
        V_TABLE_OBJECT_T_NODE_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBaseSmi {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const TNode<Smi>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_SMI_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableSmi>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<Smi>>);
        Self::init::<*const MatcherInterfaceVtable<*const TNode<Smi>>, MatcherBaseValuePolicySmi>(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_SMI_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_smi(
        m: *const Self,
        value: *const TNode<Smi>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicySmi::get::<TNode<Smi>>(m);
        MatcherCastImplImplSmi::match_and_explain(object as *const MatcherCastImplImplSmi, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_smi(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            let object = MatcherBaseValuePolicySmi::get::<TNode<Smi>>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicySmi::get::<TNode<Smi>>(m) as *const MatcherDescriberInterface;
            MatcherCastImplImplSmi::describe_to(object as *const MatcherCastImplImplSmi, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_smi(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const TNode<Smi>>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<Smi>>,
            TupleSmiTNodeMatcherInterfacePtr,
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<Smi>>,
        >(
            m,
            MatcherBaseValuePolicySmi::get::<TNode<Smi>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableSmi { V_TABLE_SMI.p() }
}

impl MatcherBaseUint32T {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const TNode<Uint32T>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_UINT32_T_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableUint32T>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<Uint32T>>);
        Self::init::<
            *const MatcherInterfaceVtable<*const TNode<Uint32T>>,
            MatcherBaseValuePolicyUint32TTNodeMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_UINT32_T_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_uint32_t(
        m: *const Self,
        value: *const TNode<Uint32T>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyUint32TTNodeMatcherInterfacePtr::get::<TNode<Uint32T>>(m);
        MatcherCastImplImplUint32T::match_and_explain(object as *const MatcherCastImplImplUint32T, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_uint32_t_t_node_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyUint32TTNodeMatcherInterfacePtr::get::<TNode<Uint32T>>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyUint32TTNodeMatcherInterfacePtr::get::<TNode<Uint32T>>(m)
                as *const MatcherDescriberInterface;
            MatcherCastImplImplUint32T::describe_to(object as *const MatcherCastImplImplUint32T, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_uint32_t_t_node_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const TNode<Uint32T>>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<Uint32T>>,
            TupleUint32TTNodeMatcherInterfacePtr,
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<Uint32T>>,
        >(
            m,
            MatcherBaseValuePolicyUint32TTNodeMatcherInterfacePtr::get::<TNode<Uint32T>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableUint32T {
        V_TABLE_UINT32_T_T_NODE_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBaseUintPtrT {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const TNode<UintPtrT>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_UINT_PTR_T_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableUintPtrT>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<UintPtrT>>);
        Self::init::<*const MatcherInterfaceVtable<*const TNode<UintPtrT>>, MatcherBaseValuePolicyUintPtrT>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_UINT_PTR_T_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_uint_ptr_t(
        m: *const Self,
        value: *const TNode<UintPtrT>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyUintPtrT::get::<TNode<UintPtrT>>(m);
        MatcherCastImplImplUintPtrT::match_and_explain(object as *const MatcherCastImplImplUintPtrT, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_uint_ptr_t(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            let object = MatcherBaseValuePolicyUintPtrT::get::<TNode<UintPtrT>>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyUintPtrT::get::<TNode<UintPtrT>>(m) as *const MatcherDescriberInterface;
            MatcherCastImplImplUintPtrT::describe_to(object as *const MatcherCastImplImplUintPtrT, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_uint_ptr_t(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const TNode<UintPtrT>>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<UintPtrT>>,
            TupleUintPtrT,
            *const Self,
            *const MatcherInterfaceVtable<*const TNode<UintPtrT>>,
        >(
            m,
            MatcherBaseValuePolicyUintPtrT::get::<TNode<UintPtrT>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableUintPtrT { V_TABLE_UINT_PTR_T.p() }
}

impl MatcherBase<*const TryAbortResult, TryAbortResult> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const TryAbortResult>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_TRY_ABORT_RESULT_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TryAbortResult>);
        Self::init::<
            *const MatcherInterfaceVtable<*const TryAbortResult>,
            MatcherBaseValuePolicyTryAbortResultMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn construct_from_m_try_abort_result(this: *mut Self, m: *const EqMatcher<TryAbortResult>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_TRY_ABORT_RESULT_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TryAbortResult>);
        // NOLINT
        Self::init_2::<EqMatcher<TryAbortResult>>(this, m);
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_TRY_ABORT_RESULT_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_TRY_ABORT_RESULT_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_try_abort_result(
        p0: *const Self,
        p1: *const TryAbortResult,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<TryAbortResult, MatcherBaseValuePolicyTryAbortResultEqMatcher>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_try_abort_result(
        m: *const Self,
        value: *const TryAbortResult,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyTryAbortResultMatcherInterfacePtr::get::<TryAbortResult>(m);
        <AnyOfMatcherImplVtable<*const TryAbortResult>>::match_and_explain(
            object as *const AnyOfMatcherImplVtable<*const TryAbortResult>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_try_abort_result_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyTryAbortResultMatcherInterfacePtr::get::<TryAbortResult>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyTryAbortResultMatcherInterfacePtr::get::<TryAbortResult>(m)
                as *const MatcherDescriberInterface;
            <AnyOfMatcherImplVtable<*const TryAbortResult>>::describe_to(
                object as *const AnyOfMatcherImplVtable<*const TryAbortResult>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn describe_impl_try_abort_result_eq_matcher_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<TryAbortResult>::describe_negation_to_ostream(
                MatcherBaseValuePolicyTryAbortResultEqMatcher::get::<TryAbortResult>(m)
                    as *const ComparisonBase<TryAbortResult>,
                os,
            );
        } else {
            ComparisonBase::<TryAbortResult>::describe_to_ostream(
                MatcherBaseValuePolicyTryAbortResultEqMatcher::get::<TryAbortResult>(m)
                    as *const ComparisonBase<TryAbortResult>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_try_abort_result_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<
            *const MatcherBase<*const TryAbortResult, TryAbortResult>,
            *const MatcherInterfaceVtable<*const TryAbortResult>,
        >(&mut make_tuple::<
            *const MatcherBase<*const TryAbortResult, TryAbortResult>,
            *const MatcherInterfaceVtable<*const TryAbortResult>,
            TupleTryAbortResultMatcherInterfacePtr,
            *const MatcherBase<*const TryAbortResult, TryAbortResult>,
            *const MatcherInterfaceVtable<*const TryAbortResult>,
        >(m, MatcherBaseValuePolicyTryAbortResultMatcherInterfacePtr::get::<TryAbortResult>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_try_abort_result_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const TryAbortResult, TryAbortResult>, *const EqMatcher<TryAbortResult>>(
            &mut make_tuple::<
                *const MatcherBase<*const TryAbortResult, TryAbortResult>,
                *const EqMatcher<TryAbortResult>,
                TupleTryAbortResultEqMatcherPtr,
                *const MatcherBase<*const TryAbortResult, TryAbortResult>,
                *const EqMatcher<TryAbortResult>,
            >(m, MatcherBaseValuePolicyTryAbortResultEqMatcher::get::<TryAbortResult>(m)),
        ) as *const MatcherDescriberInterface
    }
}

impl MatcherBaseBasicBlock {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut impl_: *const MatcherInterfaceVtable<*const ZoneVector<*mut BasicBlock>>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_BASIC_BLOCK_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableBasicBlock>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const ZoneVector<*mut BasicBlock>>);
        Self::init::<
            *const MatcherInterfaceVtable<*const ZoneVector<*mut BasicBlock>>,
            MatcherBaseValuePolicyBasicBlockPtrZoneVectorMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_BASIC_BLOCK_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_basic_block_ptr_zone_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const ZoneVector<*mut BasicBlock>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object =
            MatcherBaseValuePolicyBasicBlockPtrZoneVectorMatcherInterfacePtr::get::<ZoneVector<*mut BasicBlock>>(m);
        ElementsAreMatcherImplBasicBlockPtrZoneVector::match_and_explain(
            object as *const ElementsAreMatcherImplBasicBlockPtrZoneVector,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_basic_block_ptr_zone_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyBasicBlockPtrZoneVectorMatcherInterfacePtr::get::<
                ZoneVector<*mut BasicBlock>,
            >(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyBasicBlockPtrZoneVectorMatcherInterfacePtr::get::<
                ZoneVector<*mut BasicBlock>,
            >(m) as *const MatcherDescriberInterface;
            ElementsAreMatcherImplBasicBlockPtrZoneVector::describe_to(
                object as *const ElementsAreMatcherImplBasicBlockPtrZoneVector,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_basic_block_ptr_zone_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const ZoneVector<*mut BasicBlock>>>(
            &mut make_tuple::<
                *const Self,
                *const MatcherInterfaceVtable<*const ZoneVector<*mut BasicBlock>>,
                TupleBasicBlockPtrZoneVectorMatcherInterfacePtr,
                *const Self,
                *const MatcherInterfaceVtable<*const ZoneVector<*mut BasicBlock>>,
            >(
                m,
                MatcherBaseValuePolicyBasicBlockPtrZoneVectorMatcherInterfacePtr::get::<ZoneVector<*mut BasicBlock>>(m),
            ),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableBasicBlock {
        V_TABLE_BASIC_BLOCK_PTR_ZONE_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBaseNodePtrZoneVector {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const ZoneVector<*mut Node>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_ZONE_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableNodePtrZoneVector>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const ZoneVector<*mut Node>>);
        Self::init::<
            *const MatcherInterfaceVtable<*const ZoneVector<*mut Node>>,
            MatcherBaseValuePolicyNodePtrZoneVectorMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_ZONE_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_node_ptr_zone_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const ZoneVector<*mut Node>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyNodePtrZoneVectorMatcherInterfacePtr::get::<ZoneVector<*mut Node>>(m);
        ContainsMatcherImplVtable::<*const ZoneVector<*mut Node>>::match_and_explain(
            object as *const ContainsMatcherImplVtable<*const ZoneVector<*mut Node>>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_node_ptr_zone_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyNodePtrZoneVectorMatcherInterfacePtr::get::<ZoneVector<*mut Node>>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyNodePtrZoneVectorMatcherInterfacePtr::get::<ZoneVector<*mut Node>>(m)
                as *const MatcherDescriberInterface;
            ContainsMatcherImplVtable::<*const ZoneVector<*mut Node>>::describe_to(
                object as *const ContainsMatcherImplVtable<*const ZoneVector<*mut Node>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_node_ptr_zone_vector_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const ZoneVector<*mut Node>>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const ZoneVector<*mut Node>>,
            TupleNodePtrZoneVectorMatcherInterfacePtr,
            *const Self,
            *const MatcherInterfaceVtable<*const ZoneVector<*mut Node>>,
        >(
            m,
            MatcherBaseValuePolicyNodePtrZoneVectorMatcherInterfacePtr::get::<ZoneVector<*mut Node>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableNodePtrZoneVector {
        V_TABLE_NODE_PTR_ZONE_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBase<*const BasicBlock, BasicBlock> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const BasicBlock>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_BASIC_BLOCK_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const BasicBlock, BasicBlock>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const BasicBlock>);
        Self::init::<
            *const MatcherInterfaceVtable<*const BasicBlock>,
            MatcherBaseValuePolicyBasicBlockMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_BASIC_BLOCK_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_basic_block_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const BasicBlock,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyBasicBlockMatcherInterfacePtr::get::<BasicBlock>(m);
        ElementsAreMatcherImplBasicBlock::match_and_explain(
            object as *const ElementsAreMatcherImplBasicBlock,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_basic_block_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyBasicBlockMatcherInterfacePtr::get::<BasicBlock>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyBasicBlockMatcherInterfacePtr::get::<BasicBlock>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImplBasicBlock::describe_to(object as *const ElementsAreMatcherImplBasicBlock, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_basic_block_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<
            *const MatcherBase<*const BasicBlock, BasicBlock>,
            *const MatcherInterfaceVtable<*const BasicBlock>,
        >(&mut make_tuple::<
            *const MatcherBase<*const BasicBlock, BasicBlock>,
            *const MatcherInterfaceVtable<*const BasicBlock>,
            TupleBasicBlockMatcherInterfacePtr,
            *const MatcherBase<*const BasicBlock, BasicBlock>,
            *const MatcherInterfaceVtable<*const BasicBlock>,
        >(m, MatcherBaseValuePolicyBasicBlockMatcherInterfacePtr::get::<BasicBlock>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const BasicBlock, BasicBlock> {
        V_TABLE_BASIC_BLOCK_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBase<*const CallDescriptor> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_call_descriptor(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_CALL_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const CallDescriptor>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const CallDescriptor>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_CALL_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_CALL_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_call_descriptor(
        m: *const Self,
        value: *const *const CallDescriptor,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const CallDescriptor, AnythingMatcher>::get::<*const CallDescriptor>(m))
            .match_and_explain::<*const *const CallDescriptor>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicy::<*const CallDescriptor, AnythingMatcher>::get::<*const CallDescriptor>(m))
                .describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicy::<*const CallDescriptor, AnythingMatcher>::get::<*const CallDescriptor>(m))
                .describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const CallDescriptor>, *const AnythingMatcher>(&mut make_tuple::<
            *const MatcherBase<*const CallDescriptor>,
            *const AnythingMatcher,
            TupleAnythingMatcherCallDescriptor,
            *const MatcherBase<*const CallDescriptor>,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicy::<*const CallDescriptor, AnythingMatcher>::get::<*const CallDescriptor>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const CallDescriptor> {
        V_TABLE_ANYTHING_MATCHER_CALL_DESCRIPTOR.p()
    }
}

impl MatcherBase<*const NodeInputs, NodeInputs> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const NodeInputs>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_INPUTS_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const NodeInputs, NodeInputs>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const NodeInputs>);
        Self::init::<*const MatcherInterfaceVtable<*const NodeInputs>, MatcherBaseValuePolicyNodeInputs>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_INPUTS_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_node_inputs(
        m: *const Self,
        value: *const NodeInputs,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyNodeInputs::get::<NodeInputs>(m);
        ElementsAreMatcherImplNodeInputs::match_and_explain(
            object as *const ElementsAreMatcherImplNodeInputs,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_node_inputs(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            let object = MatcherBaseValuePolicyNodeInputs::get::<NodeInputs>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyNodeInputs::get::<NodeInputs>(m) as *const MatcherDescriberInterface;
            ElementsAreMatcherImplNodeInputs::describe_to(object as *const ElementsAreMatcherImplNodeInputs, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_node_inputs(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<
            *const MatcherBase<*const NodeInputs, NodeInputs>,
            *const MatcherInterfaceVtable<*const NodeInputs>,
        >(&mut make_tuple::<
            *const MatcherBase<*const NodeInputs, NodeInputs>,
            *const MatcherInterfaceVtable<*const NodeInputs>,
            TupleNodeInputs,
            *const MatcherBase<*const NodeInputs, NodeInputs>,
            *const MatcherInterfaceVtable<*const NodeInputs>,
        >(m, MatcherBaseValuePolicyNodeInputs::get::<NodeInputs>(m))) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const NodeInputs, NodeInputs> {
        V_TABLE_NODE_INPUTS.p()
    }
}

impl MatcherBase<*const NodeUses, NodeUses> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const NodeUses>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_USES_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const NodeUses, NodeUses>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const NodeUses>);
        Self::init::<*const MatcherInterfaceVtable<*const NodeUses>, MatcherBaseValuePolicyNodeUses>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_USES_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_node_uses(
        m: *const Self,
        value: *const NodeUses,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyNodeUses::get::<NodeUses>(m);
        ((**(object as *const *const MatcherInterfaceVtable_2<*const NodeUses>)).match_and_explain)(
            object, value, listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_node_uses(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            let object = MatcherBaseValuePolicyNodeUses::get::<NodeUses>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyNodeUses::get::<NodeUses>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_to)(object, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_node_uses(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const MatcherBase<*const NodeUses, NodeUses>, *const MatcherInterfaceVtable<*const NodeUses>>(
            &mut make_tuple::<
                *const MatcherBase<*const NodeUses, NodeUses>,
                *const MatcherInterfaceVtable<*const NodeUses>,
                TupleNodeUses,
                *const MatcherBase<*const NodeUses, NodeUses>,
                *const MatcherInterfaceVtable<*const NodeUses>,
            >(m, MatcherBaseValuePolicyNodeUses::get::<NodeUses>(m)),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const NodeUses, NodeUses> {
        V_TABLE_NODE_USES.p()
    }
}

impl MatcherBaseU32BitMask {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceU32) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_U32_BIT_MASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableU32BitMask>();
        (*this).buffer = rt::zeroed!(MatcherBaseBufferU32);
        Self::init::<*const MatcherInterfaceU32, MatcherBaseValuePolicyU32BitMaskMatcherInterfacePtr>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_U32_BIT_MASK_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_u32_bit_mask_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const BitMask<u32, 16>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyU32BitMaskMatcherInterfacePtr::get::<BitMask<u32, 16>>(m);
        ElementsAreMatcherImplU32BitMask::match_and_explain(
            object as *const ElementsAreMatcherImplU32BitMask,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_u32_bit_mask_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyU32BitMaskMatcherInterfacePtr::get::<BitMask<u32, 16>>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyU32BitMaskMatcherInterfacePtr::get::<BitMask<u32, 16>>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImplU32BitMask::describe_to(object as *const ElementsAreMatcherImplU32BitMask, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_u32_bit_mask_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceU32>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceU32,
            tuple_2<*const Self, *const MatcherInterfaceU32>,
            *const Self,
            *const MatcherInterfaceU32,
        >(
            m,
            MatcherBaseValuePolicyU32BitMaskMatcherInterfacePtr::get::<BitMask<u32, 16>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableU32BitMask {
        V_TABLE_U32_BIT_MASK_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBase<*const BitMaskUsize, BitMaskUsize> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const BitMaskUsize>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_USIZE_BIT_MASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const BitMaskUsize, BitMaskUsize>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const BitMaskUsize>);
        Self::init::<
            *const MatcherInterfaceVtable<*const BitMaskUsize>,
            MatcherBaseValuePolicyUsizeBitMaskMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_USIZE_BIT_MASK_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_usize(
        m: *const Self,
        value: *const BitMaskUsize,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyUsizeBitMaskMatcherInterfacePtr::get::<BitMaskUsize>(m);
        <ElementsAreMatcherImpl<*const BitMaskUsize>>::match_and_explain(
            object as *const ElementsAreMatcherImpl<*const BitMaskUsize>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_usize_bit_mask_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyUsizeBitMaskMatcherInterfacePtr::get::<BitMaskUsize>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyUsizeBitMaskMatcherInterfacePtr::get::<BitMaskUsize>(m)
                as *const MatcherDescriberInterface;
            <ElementsAreMatcherImpl<*const BitMaskUsize>>::describe_to(
                object as *const ElementsAreMatcherImpl<*const BitMaskUsize>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_usize_bit_mask_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<
            *const MatcherBase<*const BitMaskUsize, BitMaskUsize>,
            *const MatcherInterfaceVtable<*const BitMaskUsize>,
        >(&mut make_tuple::<
            *const MatcherBase<*const BitMaskUsize, BitMaskUsize>,
            *const MatcherInterfaceVtable<*const BitMaskUsize>,
            TupleUsizeBitMaskMatcherInterfacePtr,
            *const MatcherBase<*const BitMaskUsize, BitMaskUsize>,
            *const MatcherInterfaceVtable<*const BitMaskUsize>,
        >(m, MatcherBaseValuePolicyUsizeBitMaskMatcherInterfacePtr::get::<BitMaskUsize>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const BitMaskUsize, BitMaskUsize> {
        V_TABLE_USIZE_BIT_MASK_MATCHER_INTERFACE_PTR_VALUE_POLICY.p()
    }
}

impl MatcherBase<*const Status, Status> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const Status>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_STATUS_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const Status, Status>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const Status>);
        Self::init::<*const MatcherInterfaceVtable<*const Status>, MatcherBaseValuePolicyStatus>(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_STATUS_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_status(
        m: *const Self,
        value: *const Status,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyStatus::get::<Status>(m);
        MatcherCastImplImplStatus::match_and_explain(object as *const MatcherCastImplImplStatus, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_status(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            let object = MatcherBaseValuePolicyStatus::get::<Status>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyStatus::get::<Status>(m) as *const MatcherDescriberInterface;
            MatcherCastImplImplStatus::describe_to(object as *const MatcherCastImplImplStatus, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_status(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const MatcherBase<*const Status, Status>, *const MatcherInterfaceVtable<*const Status>>(
            &mut make_tuple::<
                *const MatcherBase<*const Status, Status>,
                *const MatcherInterfaceVtable<*const Status>,
                TupleStatus,
                *const MatcherBase<*const Status, Status>,
                *const MatcherInterfaceVtable<*const Status>,
            >(m, MatcherBaseValuePolicyStatus::get::<Status>(m)),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const Status, Status> {
        V_TABLE_STATUS_2.p()
    }
}

impl MatcherBase<EmbedderStackState> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_EMBEDDER_STACK_STATE_2_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_EMBEDDER_STACK_STATE_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<GCConfig> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const GCConfig>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_GC_CONFIG_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<GCConfig>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<GCConfig>);
        Self::init::<*const MatcherInterfaceVtable<*const GCConfig>, MatcherBaseValuePolicyGCConfig>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m_gc_config(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_GC_CONFIG_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<GCConfig>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<GCConfig>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_GC_CONFIG_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_GC_CONFIG_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<GCConfig>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_GC_CONFIG_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_gc_config(
        m: *const Self,
        value: *const GCConfig,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<GCConfig, AnythingMatcher>::get::<GCConfig>(m))
            .match_and_explain::<*const GCConfig>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_gc_config(
        m: *const Self,
        value: *const GCConfig,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyGCConfig::get::<GCConfig>(m);
        PolymorphicMatcherMonomorphicImplVtable::<FieldMatcher, *const GCConfig>::match_and_explain(
            object as *const PolymorphicMatcherMonomorphicImplVtable<FieldMatcher, *const GCConfig>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_gc_config(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            let object = MatcherBaseValuePolicyGCConfig::get::<GCConfig>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyGCConfig::get::<GCConfig>(m) as *const MatcherDescriberInterface;
            PolymorphicMatcherMonomorphicImplVtable::<FieldMatcher, *const GCConfig>::describe_to(
                object as *const PolymorphicMatcherMonomorphicImplVtable<FieldMatcher, *const GCConfig>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicy::<GCConfig, AnythingMatcher>::get::<GCConfig>(m)).describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicy::<GCConfig, AnythingMatcher>::get::<GCConfig>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_gc_config(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const MatcherBase<GCConfig>, *const MatcherInterfaceVtable<*const GCConfig>>(
            &mut make_tuple::<
                *const MatcherBase<GCConfig>,
                *const MatcherInterfaceVtable<*const GCConfig>,
                TupleGCConfig,
                *const MatcherBase<GCConfig>,
                *const MatcherInterfaceVtable<*const GCConfig>,
            >(m, MatcherBaseValuePolicyGCConfig::get::<GCConfig>(m)),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<GCConfig>, *const AnythingMatcher>(&mut make_tuple::<
            *const MatcherBase<GCConfig>,
            *const AnythingMatcher,
            TupleAnythingMatcherGCConfig,
            *const MatcherBase<GCConfig>,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicy::<GCConfig, AnythingMatcher>::get::<GCConfig>(m),
        )) as *const MatcherDescriberInterface
    }
}

impl MatcherBase<f64> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<f64>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<f64>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_F64_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_f64(this: *mut Self, m: *mut EqMatcher<f64>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_F64_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<f64>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<f64>);
        // NOLINT
        Self::init::<EqMatcher<f64>, MatcherBaseValuePolicyF64EqMatcher_2>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_F64_2_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_F64_2_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<f64>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_F64_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_f64(
        p0: *const Self,
        p1: *const f64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<f64, MatcherBaseValuePolicyF64EqMatcher_2>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_f64(
        m: *const Self,
        value: *const f64,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyF64MatcherInterfacePtr_2::get::<f64>(m);
        ((**(object as *const *const MatcherInterfaceVtable_2<*const f64>)).match_and_explain)(object, value, listener)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_f64_2(
        m: *const Self,
        value: f64,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyF64MatcherInterfacePtr_3::get::<f64>(m);
        FloatingEqMatcherImplVtable::<f64>::match_and_explain(
            object as *const FloatingEqMatcherImplVtable<f64>,
            value,
            listener,
        )
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface(
        p0: *const Self,
        p1: *const f64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface_f64_2(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_f64_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object =
                MatcherBaseValuePolicyF64MatcherInterfacePtr_2::get::<f64>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object =
                MatcherBaseValuePolicyF64MatcherInterfacePtr_2::get::<f64>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_to)(object, os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_f64_matcher_interface_ptr_value_policy_2(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object =
                MatcherBaseValuePolicyF64MatcherInterfacePtr_3::get::<f64>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object =
                MatcherBaseValuePolicyF64MatcherInterfacePtr_3::get::<f64>(m) as *const MatcherDescriberInterface;
            FloatingEqMatcherImplVtable::<f64>::describe_to(object as *const FloatingEqMatcherImplVtable<f64>, os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_f64_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<f64>::describe_negation_to_f64(
                MatcherBaseValuePolicyF64EqMatcher_2::get::<f64>(m) as *const ComparisonBase<f64>,
                os,
            );
        } else {
            ComparisonBase::<f64>::describe_to_f64(
                MatcherBaseValuePolicyF64EqMatcher_2::get::<f64>(m) as *const ComparisonBase<f64>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_f64_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const MatcherBase<f64>, *const MatcherInterfaceVtable<*const f64>>(&mut make_tuple::<
            *const MatcherBase<f64>,
            *const MatcherInterfaceVtable<*const f64>,
            TupleF64MatcherInterfacePtr_2,
            *const MatcherBase<f64>,
            *const MatcherInterfaceVtable<*const f64>,
        >(
            m,
            MatcherBaseValuePolicyF64MatcherInterfacePtr_2::get::<f64>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_f64_matcher_interface_ptr_value_policy_2(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const MatcherBase<f64>, *const MatcherInterfaceVtable<f64>>(&mut make_tuple::<
            *const MatcherBase<f64>,
            *const MatcherInterfaceVtable<f64>,
            TupleF64MatcherInterfacePtr_3,
            *const MatcherBase<f64>,
            *const MatcherInterfaceVtable<f64>,
        >(
            m,
            MatcherBaseValuePolicyF64MatcherInterfacePtr_3::get::<f64>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_f64_eq_matcher_value_policy(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<f64>, *const EqMatcher<f64>>(&mut make_tuple::<
            *const MatcherBase<f64>,
            *const EqMatcher<f64>,
            TupleF64EqMatcherPtr_2,
            *const MatcherBase<f64>,
            *const EqMatcher<f64>,
        >(
            m,
            MatcherBaseValuePolicyF64EqMatcher_2::get::<f64>(m),
        )) as *const MatcherDescriberInterface
    }
}

impl MatcherBase<f32> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<f32>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<f32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_F32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const f32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_F32_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<f32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<f32>);
        Self::init::<*const MatcherInterfaceVtable<*const f32>, MatcherBaseValuePolicyF32MatcherInterfacePtr>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m_f32(this: *mut Self, m: *mut EqMatcher<f32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_F32_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<f32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<f32>);
        // NOLINT
        Self::init::<EqMatcher<f32>, MatcherBaseValuePolicyF32EqMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_F32_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_F32_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_f32(
        p0: *const Self,
        p1: *const f32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<f32, MatcherBaseValuePolicyF32EqMatcher>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_f32(
        m: *const Self,
        value: *const f32,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyF32MatcherInterfacePtr::get::<f32>(m);
        GmockImplVtable::<f32, f32>::match_and_explain(object as *const GmockImplVtable<f32, f32>, value, listener)
    }

    #[inline]
    pub unsafe fn describe_impl_f32_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object =
                MatcherBaseValuePolicyF32MatcherInterfacePtr::get::<f32>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object =
                MatcherBaseValuePolicyF32MatcherInterfacePtr::get::<f32>(m) as *const MatcherDescriberInterface;
            GmockImplVtable::<f32, f32>::describe_to(object as *const GmockImplVtable<f32, f32>, os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_f32_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<f32>::describe_negation_to_f32(
                MatcherBaseValuePolicyF32EqMatcher::get::<f32>(m) as *const ComparisonBase<f32>,
                os,
            );
        } else {
            ComparisonBase::<f32>::describe_to_f32(
                MatcherBaseValuePolicyF32EqMatcher::get::<f32>(m) as *const ComparisonBase<f32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_f32_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const MatcherBase<f32>, *const MatcherInterfaceVtable<*const f32>>(&mut make_tuple::<
            *const MatcherBase<f32>,
            *const MatcherInterfaceVtable<*const f32>,
            TupleF32MatcherInterfacePtr,
            *const MatcherBase<f32>,
            *const MatcherInterfaceVtable<*const f32>,
        >(
            m,
            MatcherBaseValuePolicyF32MatcherInterfacePtr::get::<f32>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_f32_eq_matcher_value_policy(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<f32>, *const EqMatcher<f32>>(&mut make_tuple::<
            *const MatcherBase<f32>,
            *const EqMatcher<f32>,
            TupleF32EqMatcherPtr,
            *const MatcherBase<f32>,
            *const EqMatcher<f32>,
        >(
            m,
            MatcherBaseValuePolicyF32EqMatcher::get::<f32>(m),
        )) as *const MatcherDescriberInterface
    }
}

impl MatcherBase<i32> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<i32>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<i32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_I32_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_i32(this: *mut Self, m: *mut EqMatcher<i32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_I32_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<i32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<i32>);
        // NOLINT
        Self::init::<EqMatcher<i32>, MatcherBaseValuePolicyI32EqMatcher_2>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_I32_2_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_I32_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_i32(
        p0: *const Self,
        p1: *const i32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<i32, MatcherBaseValuePolicyI32EqMatcher_2>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_i32_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<i32>::describe_negation_to_ostream_2(
                MatcherBaseValuePolicyI32EqMatcher_2::get::<i32>(m) as *const ComparisonBase<i32>,
                os,
            );
        } else {
            ComparisonBase::<i32>::describe_to_ostream_2(
                MatcherBaseValuePolicyI32EqMatcher_2::get::<i32>(m) as *const ComparisonBase<i32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_i32_eq_matcher_value_policy(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<i32>, *const EqMatcher<i32>>(&mut make_tuple::<
            *const MatcherBase<i32>,
            *const EqMatcher<i32>,
            TupleI32EqMatcherPtr_2,
            *const MatcherBase<i32>,
            *const EqMatcher<i32>,
        >(
            m,
            MatcherBaseValuePolicyI32EqMatcher_2::get::<i32>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<i32> {
        V_TABLE_I32_EQ_MATCHER_VALUE_POLICY.p()
    }
}

impl MatcherBase<isize> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<isize>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<isize>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_ISIZE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_isize(this: *mut Self, m: *mut EqMatcher<isize>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_ISIZE_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<isize>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<isize>);
        // NOLINT
        Self::init::<EqMatcher<isize>, MatcherBaseValuePolicyIsize>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_ISIZE_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_ISIZE_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_isize(
        p0: *const Self,
        p1: *const isize,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<isize, MatcherBaseValuePolicyIsize>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_isize(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<isize>::describe_negation_to_ostream_2(
                MatcherBaseValuePolicyIsize::get::<isize>(m) as *const ComparisonBase<isize>,
                os,
            );
        } else {
            ComparisonBase::<isize>::describe_to_ostream_2(
                MatcherBaseValuePolicyIsize::get::<isize>(m) as *const ComparisonBase<isize>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_isize(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<isize>, *const EqMatcher<isize>>(&mut make_tuple::<
            *const MatcherBase<isize>,
            *const EqMatcher<isize>,
            TupleIsizeEqMatcherPtr,
            *const MatcherBase<isize>,
            *const EqMatcher<isize>,
        >(
            m,
            MatcherBaseValuePolicyIsize::get::<isize>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<isize> { V_TABLE_ISIZE.p() }
}

impl MatcherBase<UniquePtrIdleTask> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_IDLE_TASK_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_IDLE_TASK_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<UniquePtrTask> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_task_unique_ptr(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_TASK_UNIQUE_PTR_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<UniquePtrTask>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<UniquePtrTask>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_TASK_UNIQUE_PTR_TASK_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_TASK_UNIQUE_PTR_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<UniquePtrTask>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_TASK_UNIQUE_PTR_TASK_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_task_unique_ptr(
        m: *const Self,
        value: *const UniquePtrTask,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<UniquePtrTask, AnythingMatcher>::get::<UniquePtrTask>(m))
            .match_and_explain::<*const UniquePtrTask>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicy::<UniquePtrTask, AnythingMatcher>::get::<UniquePtrTask>(m))
                .describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicy::<UniquePtrTask, AnythingMatcher>::get::<UniquePtrTask>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<UniquePtrTask>, *const AnythingMatcher>(&mut make_tuple::<
            *const MatcherBase<UniquePtrTask>,
            *const AnythingMatcher,
            TupleAnythingMatcherTask,
            *const MatcherBase<UniquePtrTask>,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicy::<UniquePtrTask, AnythingMatcher>::get::<UniquePtrTask>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<UniquePtrTask> {
        V_TABLE_ANYTHING_MATCHER_TASK_UNIQUE_PTR.p()
    }
}

impl MatcherBase<u32> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<u32>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<u32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_U32_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_u32(this: *mut Self, m: *mut EqMatcher<u32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_U32_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<u32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<u32>);
        // NOLINT
        Self::init::<EqMatcher<u32>, MatcherBaseValuePolicyU32EqMatcherU32_2>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_U32_2_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_U32_2_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<u32>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_U32_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_u32(
        p0: *const Self,
        p1: *const u32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<u32, MatcherBaseValuePolicyU32EqMatcherU32_2>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_u32_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<u32>::describe_negation_to_ostream_2(
                MatcherBaseValuePolicyU32EqMatcherU32_2::get::<u32>(m) as *const ComparisonBase<u32>,
                os,
            );
        } else {
            ComparisonBase::<u32>::describe_to_ostream_2(
                MatcherBaseValuePolicyU32EqMatcherU32_2::get::<u32>(m) as *const ComparisonBase<u32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_u32_eq_matcher_value_policy(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<u32>, *const EqMatcher<u32>>(&mut make_tuple::<
            *const MatcherBase<u32>,
            *const EqMatcher<u32>,
            TupleU32EqMatcherPtrU32_2,
            *const MatcherBase<u32>,
            *const EqMatcher<u32>,
        >(
            m,
            MatcherBaseValuePolicyU32EqMatcherU32_2::get::<u32>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<u32> {
        V_TABLE_U32_EQ_MATCHER_VALUE_POLICY_U32.p()
    }
}

impl MatcherBase<usize> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<usize>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<usize>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_USIZE_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_usize(this: *mut Self, m: *mut EqMatcher<usize>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_USIZE_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<usize>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<usize>);
        // NOLINT
        Self::init::<EqMatcher<usize>, MatcherBaseValuePolicyUsizeEqMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_USIZE_2_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_USIZE_2_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<usize>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_USIZE_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_usize(
        p0: *const Self,
        p1: *const usize,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<usize, MatcherBaseValuePolicyUsizeEqMatcher>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_usize_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<usize>::describe_negation_to_ostream_2(
                MatcherBaseValuePolicyUsizeEqMatcher::get::<usize>(m) as *const ComparisonBase<usize>,
                os,
            );
        } else {
            ComparisonBase::<usize>::describe_to_ostream_2(
                MatcherBaseValuePolicyUsizeEqMatcher::get::<usize>(m) as *const ComparisonBase<usize>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_usize_eq_matcher_value_policy(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<usize>, *const EqMatcher<usize>>(&mut make_tuple::<
            *const MatcherBase<usize>,
            *const EqMatcher<usize>,
            TupleUsizeEqMatcherPtr,
            *const MatcherBase<usize>,
            *const EqMatcher<usize>,
        >(
            m,
            MatcherBaseValuePolicyUsizeEqMatcher::get::<usize>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<usize> {
        V_TABLE_USIZE_EQ_MATCHER_VALUE_POLICY.p()
    }
}

impl MatcherBase<*mut Isolate> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*mut Isolate>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*mut Isolate>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_ISOLATE_PTR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_ISOLATE_PTR_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_ISOLATE_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*mut Isolate>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_ISOLATE_PTR_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_isolate_ptr(
        m: *const Self,
        value: *const *mut Isolate,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*mut Isolate, AnythingMatcher>::get::<*mut Isolate>(m))
            .match_and_explain::<*const *mut Isolate>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn match_and_explain_impl_plain_isolate(
        p0: *const Self,
        p1: *const *mut Isolate,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<*mut Isolate, MatcherBaseValuePolicyIsolate>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicy::<*mut Isolate, AnythingMatcher>::get::<*mut Isolate>(m)).describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicy::<*mut Isolate, AnythingMatcher>::get::<*mut Isolate>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_isolate(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<*mut Isolate>::describe_negation_to_ostream_3(
                MatcherBaseValuePolicyIsolate::get::<*mut Isolate>(m) as *const ComparisonBase<*mut Isolate>,
                os,
            );
        } else {
            ComparisonBase::<*mut Isolate>::describe_to_ostream_3(
                MatcherBaseValuePolicyIsolate::get::<*mut Isolate>(m) as *const ComparisonBase<*mut Isolate>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*mut Isolate>, *const AnythingMatcher>(&mut make_tuple::<
            *const MatcherBase<*mut Isolate>,
            *const AnythingMatcher,
            TupleAnythingMatcherIsolatePtrMatcherBasePtr,
            *const MatcherBase<*mut Isolate>,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicy::<*mut Isolate, AnythingMatcher>::get::<*mut Isolate>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_isolate(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*mut Isolate>, *const EqMatcher<*mut Isolate>>(&mut make_tuple::<
            *const MatcherBase<*mut Isolate>,
            *const EqMatcher<*mut Isolate>,
            TupleIsolatePtrEqMatcherPtr,
            *const MatcherBase<*mut Isolate>,
            *const EqMatcher<*mut Isolate>,
        >(
            m,
            MatcherBaseValuePolicyIsolate::get::<*mut Isolate>(m),
        )) as *const MatcherDescriberInterface
    }
}

impl MatcherBase<Local<v8_object::Object>> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct_from_m_object(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<Local<v8_object::Object>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<Local<v8_object::Object>>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<Local<v8_object::Object>>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_object(
        m: *const Self,
        value: *const Local<v8_object::Object>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicyAnythingMatcherObject::get::<Local<v8_object::Object>>(m))
            .match_and_explain::<*const Local<v8_object::Object>>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicyAnythingMatcherObject::get::<Local<v8_object::Object>>(m)).describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicyAnythingMatcherObject::get::<Local<v8_object::Object>>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<Local<v8_object::Object>>, *const AnythingMatcher>(&mut make_tuple::<
            *const MatcherBase<Local<v8_object::Object>>,
            *const AnythingMatcher,
            TupleAnythingMatcherObject,
            *const MatcherBase<Local<v8_object::Object>>,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicyAnythingMatcherObject::get::<Local<v8_object::Object>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Local<v8_object::Object>> {
        V_TABLE_ANYTHING_MATCHER_OBJECT.p()
    }
}

impl MatcherBase<Local<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<Local<SharedArrayBuffer>>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Local<SharedArrayBuffer>>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_shared_array_buffer(this: *mut Self, m: *mut EqMatcher<Local<SharedArrayBuffer>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<Local<SharedArrayBuffer>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<Local<SharedArrayBuffer>>);
        // NOLINT
        Self::init::<EqMatcher<Local<SharedArrayBuffer>>, MatcherBaseValuePolicySharedArrayBuffer>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<Local<SharedArrayBuffer>>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_shared_array_buffer(
        m: *const Self,
        value: *const Local<SharedArrayBuffer>,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<Local<SharedArrayBuffer>>::match_and_explain_shared_array_buffer(
            MatcherBaseValuePolicySharedArrayBuffer::get::<Local<SharedArrayBuffer>>(m)
                as *const ComparisonBase<Local<SharedArrayBuffer>>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn describe_impl_shared_array_buffer(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<Local<SharedArrayBuffer>>::describe_negation_to_ostream(
                MatcherBaseValuePolicySharedArrayBuffer::get::<Local<SharedArrayBuffer>>(m)
                    as *const ComparisonBase<Local<SharedArrayBuffer>>,
                os,
            );
        } else {
            ComparisonBase::<Local<SharedArrayBuffer>>::describe_to_ostream(
                MatcherBaseValuePolicySharedArrayBuffer::get::<Local<SharedArrayBuffer>>(m)
                    as *const ComparisonBase<Local<SharedArrayBuffer>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_shared_array_buffer(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<Local<SharedArrayBuffer>>, *const EqMatcher<Local<SharedArrayBuffer>>>(
            &mut make_tuple::<
                *const MatcherBase<Local<SharedArrayBuffer>>,
                *const EqMatcher<Local<SharedArrayBuffer>>,
                TupleSharedArrayBufferLocalEqMatcherPtr,
                *const MatcherBase<Local<SharedArrayBuffer>>,
                *const EqMatcher<Local<SharedArrayBuffer>>,
            >(m, MatcherBaseValuePolicySharedArrayBuffer::get::<Local<SharedArrayBuffer>>(m)),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Local<SharedArrayBuffer>> {
        V_TABLE_SHARED_ARRAY_BUFFER.p()
    }
}

impl MatcherBaseFn {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_FN_2_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_FN_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<ExternalReference> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<ExternalReference>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<ExternalReference>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_external_reference(this: *mut Self, m: *mut EqMatcher<ExternalReference>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<ExternalReference>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<ExternalReference>);
        // NOLINT
        Self::init::<EqMatcher<ExternalReference>, MatcherBaseValuePolicyExternalReference>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_external_reference(
        p0: *const Self,
        p1: *const ExternalReference,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_base(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_external_reference(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<ExternalReference>::describe_negation_to(
                MatcherBaseValuePolicyExternalReference::get::<ExternalReference>(m)
                    as *const ComparisonBase<ExternalReference>,
                os,
            );
        } else {
            ComparisonBase::<ExternalReference>::describe_to(
                MatcherBaseValuePolicyExternalReference::get::<ExternalReference>(m)
                    as *const ComparisonBase<ExternalReference>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_external_reference(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<ExternalReference>, *const EqMatcher<ExternalReference>>(&mut make_tuple::<
            *const MatcherBase<ExternalReference>,
            *const EqMatcher<ExternalReference>,
            TupleExternalReferenceEqMatcherPtr,
            *const MatcherBase<ExternalReference>,
            *const EqMatcher<ExternalReference>,
        >(
            m,
            MatcherBaseValuePolicyExternalReference::get::<ExternalReference>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<ExternalReference> {
        V_TABLE_EXTERNAL_REFERENCE.p()
    }
}

impl MatcherBase<Handle<HeapObject>> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<Handle<HeapObject>>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Handle<HeapObject>>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_HEAP_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_heap_object(this: *mut Self, m: *mut EqMatcher<Handle<HeapObject>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_HEAP_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<Handle<HeapObject>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<Handle<HeapObject>>);
        // NOLINT
        Self::init::<EqMatcher<Handle<HeapObject>>, MatcherBaseValuePolicyHeapObjectHandleEqMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_HEAP_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_HEAP_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_heap_object_handle_eq_matcher_value_policy(
        p0: *const Self,
        p1: *const Handle<HeapObject>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<Handle<HeapObject>, MatcherBaseValuePolicyHeapObjectHandleEqMatcher>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_heap_object_handle_eq_matcher_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<Handle<HeapObject>>::describe_negation_to_heap_object(
                MatcherBaseValuePolicyHeapObjectHandleEqMatcher::get::<Handle<HeapObject>>(m)
                    as *const ComparisonBase<Handle<HeapObject>>,
                os,
            );
        } else {
            ComparisonBase::<Handle<HeapObject>>::describe_to_heap_object(
                MatcherBaseValuePolicyHeapObjectHandleEqMatcher::get::<Handle<HeapObject>>(m)
                    as *const ComparisonBase<Handle<HeapObject>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_heap_object_handle_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<Handle<HeapObject>>, *const EqMatcher<Handle<HeapObject>>>(&mut make_tuple::<
            *const MatcherBase<Handle<HeapObject>>,
            *const EqMatcher<Handle<HeapObject>>,
            TupleHeapObjectHandleEqMatcherPtr,
            *const MatcherBase<Handle<HeapObject>>,
            *const EqMatcher<Handle<HeapObject>>,
        >(
            m,
            MatcherBaseValuePolicyHeapObjectHandleEqMatcher::get::<Handle<HeapObject>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Handle<HeapObject>> {
        V_TABLE_HEAP_OBJECT_HANDLE_EQ_MATCHER_VALUE_POLICY.p()
    }
}

impl MatcherBase<MachineRepresentation> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<MachineRepresentation>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<MachineRepresentation>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_machine_representation(this: *mut Self, m: *mut EqMatcher<MachineRepresentation>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<MachineRepresentation>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<MachineRepresentation>);
        // NOLINT
        Self::init::<EqMatcher<MachineRepresentation>, MatcherBaseValuePolicyMachineRepresentation>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_machine_representation(
        p0: *const Self,
        p1: *const MachineRepresentation,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<MachineRepresentation, MatcherBaseValuePolicyMachineRepresentation>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_machine_representation(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<MachineRepresentation>::describe_negation_to(
                MatcherBaseValuePolicyMachineRepresentation::get::<MachineRepresentation>(m)
                    as *const ComparisonBase<MachineRepresentation>,
                os,
            );
        } else {
            ComparisonBase::<MachineRepresentation>::describe_to(
                MatcherBaseValuePolicyMachineRepresentation::get::<MachineRepresentation>(m)
                    as *const ComparisonBase<MachineRepresentation>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_machine_representation(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<MachineRepresentation>, *const EqMatcher<MachineRepresentation>>(
            &mut make_tuple::<
                *const MatcherBase<MachineRepresentation>,
                *const EqMatcher<MachineRepresentation>,
                TupleMachineRepresentationEqMatcherPtr,
                *const MatcherBase<MachineRepresentation>,
                *const EqMatcher<MachineRepresentation>,
            >(m, MatcherBaseValuePolicyMachineRepresentation::get::<MachineRepresentation>(m)),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<MachineRepresentation> {
        V_TABLE_MACHINE_REPRESENTATION.p()
    }
}

impl MatcherBase<MachineType> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<MachineType>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<MachineType>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_MACHINE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_machine_type(this: *mut Self, m: *mut EqMatcher<MachineType>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_MACHINE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<MachineType>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<MachineType>);
        // NOLINT
        Self::init::<EqMatcher<MachineType>, MatcherBaseValuePolicyMachineType>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_MACHINE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_MACHINE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_machine_type(
        p0: *const Self,
        p1: *const MachineType,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<MachineType, MatcherBaseValuePolicyMachineType>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_machine_type(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<MachineType>::describe_negation_to(
                MatcherBaseValuePolicyMachineType::get::<MachineType>(m) as *const ComparisonBase<MachineType>,
                os,
            );
        } else {
            ComparisonBase::<MachineType>::describe_to(
                MatcherBaseValuePolicyMachineType::get::<MachineType>(m) as *const ComparisonBase<MachineType>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_machine_type(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<MachineType>, *const EqMatcher<MachineType>>(&mut make_tuple::<
            *const MatcherBase<MachineType>,
            *const EqMatcher<MachineType>,
            TupleMachineTypeEqMatcherPtr,
            *const MatcherBase<MachineType>,
            *const EqMatcher<MachineType>,
        >(
            m,
            MatcherBaseValuePolicyMachineType::get::<MachineType>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<MachineType> { V_TABLE_MACHINE_TYPE.p() }
}

impl MatcherBase<*const *mut BasicBlock, *mut BasicBlock> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const *mut BasicBlock, *mut BasicBlock>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const *mut BasicBlock>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_basic_block(this: *mut Self, m: *mut EqMatcher<*mut BasicBlock>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const *mut BasicBlock, *mut BasicBlock>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const *mut BasicBlock>);
        // NOLINT
        Self::init::<EqMatcher<*mut BasicBlock>, MatcherBaseValuePolicyBasicBlockPtrEqMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const *mut BasicBlock, *mut BasicBlock>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_basic_block(
        p0: *const Self,
        p1: *const *mut BasicBlock,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<*mut BasicBlock, MatcherBaseValuePolicyBasicBlockPtrEqMatcher>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_basic_block_ptr_eq_matcher_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<*mut BasicBlock>::describe_negation_to_ostream_3(
                MatcherBaseValuePolicyBasicBlockPtrEqMatcher::get::<*mut BasicBlock>(m)
                    as *const ComparisonBase<*mut BasicBlock>,
                os,
            );
        } else {
            ComparisonBase::<*mut BasicBlock>::describe_to_ostream_3(
                MatcherBaseValuePolicyBasicBlockPtrEqMatcher::get::<*mut BasicBlock>(m)
                    as *const ComparisonBase<*mut BasicBlock>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_basic_block_ptr_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>, *const EqMatcher<*mut BasicBlock>>(
            &mut make_tuple::<
                *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
                *const EqMatcher<*mut BasicBlock>,
                TupleBasicBlockPtrEqMatcherPtr,
                *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
                *const EqMatcher<*mut BasicBlock>,
            >(m, MatcherBaseValuePolicyBasicBlockPtrEqMatcher::get::<*mut BasicBlock>(m)),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const *mut BasicBlock, *mut BasicBlock> {
        V_TABLE_BASIC_BLOCK_PTR_EQ_MATCHER_VALUE_POLICY.p()
    }
}

impl MatcherBase<ContextAccess> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_CONTEXT_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_CONTEXT_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<ElementAccess> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_ELEMENT_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_ELEMENT_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<FieldAccess> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<FieldAccess>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<FieldAccess>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_FIELD_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_field_access(this: *mut Self, m: *mut EqMatcher<FieldAccess>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_FIELD_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<FieldAccess>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<FieldAccess>);
        // NOLINT
        Self::init_eq_matcher::<*mut EqMatcher<FieldAccess>, FieldAccess, EqMatcher<FieldAccess>>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_FIELD_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_FIELD_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_field_access(
        m: *const Self,
        value: *const FieldAccess,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<FieldAccess>::match_and_explain_field_access(
            MatcherBaseValuePolicyFieldAccess::get::<FieldAccess>(m) as *const ComparisonBase<FieldAccess>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn describe_impl_field_access(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<FieldAccess>::describe_negation_to_field_access(
                MatcherBaseValuePolicyFieldAccess::get::<FieldAccess>(m) as *const ComparisonBase<FieldAccess>,
                os,
            );
        } else {
            ComparisonBase::<FieldAccess>::describe_to_field_access(
                MatcherBaseValuePolicyFieldAccess::get::<FieldAccess>(m) as *const ComparisonBase<FieldAccess>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_field_access(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<FieldAccess>, *const EqMatcher<FieldAccess>>(&mut make_tuple::<
            *const MatcherBase<FieldAccess>,
            *const EqMatcher<FieldAccess>,
            TupleFieldAccess,
            *const MatcherBase<FieldAccess>,
            *const EqMatcher<FieldAccess>,
        >(
            m,
            MatcherBaseValuePolicyFieldAccess::get::<FieldAccess>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<FieldAccess> { V_TABLE_FIELD_ACCESS.p() }
}

impl MatcherBase<IfValueParameters> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_IF_VALUE_PARAMETERS_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_IF_VALUE_PARAMETERS_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<*mut Node> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*mut Node>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*mut Node>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*mut Node>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_node_ptr(
        m: *const Self,
        value: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*mut Node, AnythingMatcher>::get::<*mut Node>(m))
            .match_and_explain::<*const *mut Node>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn match_and_explain_impl_plain_context(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<TNode<Context>, MatcherBaseValuePolicyContextTNodeEqMatcher>(p0, *p1, p2)
    }

    pub unsafe fn match_and_explain_impl_plain_heap_object_t_node_eq_matcher_value_policy(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<TNode<HeapObject>, MatcherBaseValuePolicyHeapObjectTNodeEqMatcher>(p0, *p1, p2)
    }

    pub unsafe fn match_and_explain_impl_plain_int_ptr_t(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<TNode<IntPtrT>, MatcherBaseValuePolicyIntPtrTTNodeEqMatcher>(p0, *p1, p2)
    }

    pub unsafe fn match_and_explain_impl_plain_object(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<TNode<Object>, MatcherBaseValuePolicyObjectTNodeEqMatcher>(p0, *p1, p2)
    }

    pub unsafe fn match_and_explain_impl_plain_uint32_t(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<TNode<Uint32T>, MatcherBaseValuePolicyUint32TTNodeEqMatcher>(p0, *p1, p2)
    }

    pub unsafe fn match_and_explain_impl_plain_word32_t(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<TNode<Word32T>, MatcherBaseValuePolicyWord32T>(p0, *p1, p2)
    }

    pub unsafe fn match_and_explain_impl_plain_node(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<*mut Node, MatcherBaseValuePolicyNodePtrEqMatcher>(p0, *p1, p2)
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_node_ptr_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_2::get::<*mut Node>(m);
        ((**(object as *const *const MatcherInterfaceVtable_2<*const *mut Node>)).match_and_explain)(
            object, value, listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_node_ptr_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyNodePtrMatcherInterfacePtr::get::<*mut Node>(m)
                as *const MatcherDescriberInterface;
            MatcherDescriberInterface::describe_negation_to(object, os);
        } else {
            let object = MatcherBaseValuePolicyNodePtrMatcherInterfacePtr::get::<*mut Node>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_to)(object, os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_node_ptr_matcher_interface_ptr_value_policy_2(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_2::get::<*mut Node>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_2::get::<*mut Node>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_to)(object, os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicy::<*mut Node, AnythingMatcher>::get::<*mut Node>(m)).describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicy::<*mut Node, AnythingMatcher>::get::<*mut Node>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_context_t_node_eq_matcher_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<TNode<Context>>::describe_negation_to(
                MatcherBaseValuePolicyContextTNodeEqMatcher::get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<Context>>,
                os,
            );
        } else {
            ComparisonBase::<TNode<Context>>::describe_to(
                MatcherBaseValuePolicyContextTNodeEqMatcher::get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<Context>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn describe_impl_heap_object_t_node_eq_matcher_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<TNode<HeapObject>>::describe_negation_to(
                MatcherBaseValuePolicyHeapObjectTNodeEqMatcher::get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<HeapObject>>,
                os,
            );
        } else {
            ComparisonBase::<TNode<HeapObject>>::describe_to(
                MatcherBaseValuePolicyHeapObjectTNodeEqMatcher::get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<HeapObject>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn describe_impl_int_ptr_t_t_node_eq_matcher_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<TNode<IntPtrT>>::describe_negation_to(
                MatcherBaseValuePolicyIntPtrTTNodeEqMatcher::get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<IntPtrT>>,
                os,
            );
        } else {
            ComparisonBase::<TNode<IntPtrT>>::describe_to(
                MatcherBaseValuePolicyIntPtrTTNodeEqMatcher::get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<IntPtrT>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn describe_impl_object_t_node_eq_matcher_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<TNode<Object>>::describe_negation_to(
                MatcherBaseValuePolicyObjectTNodeEqMatcher::get::<*mut Node>(m) as *const ComparisonBase<TNode<Object>>,
                os,
            );
        } else {
            ComparisonBase::<TNode<Object>>::describe_to(
                MatcherBaseValuePolicyObjectTNodeEqMatcher::get::<*mut Node>(m) as *const ComparisonBase<TNode<Object>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn describe_impl_uint32_t_t_node_eq_matcher_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<TNode<Uint32T>>::describe_negation_to(
                MatcherBaseValuePolicyUint32TTNodeEqMatcher::get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<Uint32T>>,
                os,
            );
        } else {
            ComparisonBase::<TNode<Uint32T>>::describe_to(
                MatcherBaseValuePolicyUint32TTNodeEqMatcher::get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<Uint32T>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn describe_impl_word32_t(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<TNode<Word32T>>::describe_negation_to(
                MatcherBaseValuePolicyWord32T::get::<*mut Node>(m) as *const ComparisonBase<TNode<Word32T>>,
                os,
            );
        } else {
            ComparisonBase::<TNode<Word32T>>::describe_to(
                MatcherBaseValuePolicyWord32T::get::<*mut Node>(m) as *const ComparisonBase<TNode<Word32T>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn describe_impl_node_ptr_eq_matcher_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<*mut Node>::describe_negation_to_ostream_3(
                MatcherBaseValuePolicyNodePtrEqMatcher::get::<*mut Node>(m) as *const ComparisonBase<*mut Node>,
                os,
            );
        } else {
            ComparisonBase::<*mut Node>::describe_to_ostream_3(
                MatcherBaseValuePolicyNodePtrEqMatcher::get::<*mut Node>(m) as *const ComparisonBase<*mut Node>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_node_ptr_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const MatcherBase<*mut Node>, *const MatcherInterfaceVtable<*mut Node>>(&mut make_tuple::<
            *const MatcherBase<*mut Node>,
            *const MatcherInterfaceVtable<*mut Node>,
            TupleNodePtrMatcherInterfacePtr,
            *const MatcherBase<*mut Node>,
            *const MatcherInterfaceVtable<*mut Node>,
        >(
            m,
            MatcherBaseValuePolicyNodePtrMatcherInterfacePtr::get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_node_ptr_matcher_interface_ptr_value_policy_2(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const MatcherBase<*mut Node>, *const MatcherInterfaceVtable<*const *mut Node>>(
            &mut make_tuple::<
                *const MatcherBase<*mut Node>,
                *const MatcherInterfaceVtable<*const *mut Node>,
                TupleNodePtrMatcherInterfacePtr_2,
                *const MatcherBase<*mut Node>,
                *const MatcherInterfaceVtable<*const *mut Node>,
            >(m, MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_2::get::<*mut Node>(m)),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_anything_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*mut Node>, *const AnythingMatcher>(&mut make_tuple::<
            *const MatcherBase<*mut Node>,
            *const AnythingMatcher,
            TupleAnythingMatcherNodePtrMatcherBasePtr,
            *const MatcherBase<*mut Node>,
            *const AnythingMatcher,
        >(
            m,
            MatcherBaseValuePolicy::<*mut Node, AnythingMatcher>::get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_context_t_node_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*mut Node>, *const EqMatcher<TNode<Context>>>(&mut make_tuple::<
            *const MatcherBase<*mut Node>,
            *const EqMatcher<TNode<Context>>,
            TupleContextTNodeEqMatcherPtr,
            *const MatcherBase<*mut Node>,
            *const EqMatcher<TNode<Context>>,
        >(
            m,
            MatcherBaseValuePolicyContextTNodeEqMatcher::get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_heap_object_t_node_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*mut Node>, *const EqMatcher<TNode<HeapObject>>>(&mut make_tuple::<
            *const MatcherBase<*mut Node>,
            *const EqMatcher<TNode<HeapObject>>,
            TupleHeapObjectTNodeEqMatcherPtr,
            *const MatcherBase<*mut Node>,
            *const EqMatcher<TNode<HeapObject>>,
        >(
            m,
            MatcherBaseValuePolicyHeapObjectTNodeEqMatcher::get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_int_ptr_t_t_node_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*mut Node>, *const EqMatcher<TNode<IntPtrT>>>(&mut make_tuple::<
            *const MatcherBase<*mut Node>,
            *const EqMatcher<TNode<IntPtrT>>,
            TupleIntPtrTTNodeEqMatcherPtr,
            *const MatcherBase<*mut Node>,
            *const EqMatcher<TNode<IntPtrT>>,
        >(
            m,
            MatcherBaseValuePolicyIntPtrTTNodeEqMatcher::get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_object_t_node_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*mut Node>, *const EqMatcher<TNode<Object>>>(&mut make_tuple::<
            *const MatcherBase<*mut Node>,
            *const EqMatcher<TNode<Object>>,
            TupleObjectTNodeEqMatcherPtr,
            *const MatcherBase<*mut Node>,
            *const EqMatcher<TNode<Object>>,
        >(
            m,
            MatcherBaseValuePolicyObjectTNodeEqMatcher::get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_uint32_t_t_node_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*mut Node>, *const EqMatcher<TNode<Uint32T>>>(&mut make_tuple::<
            *const MatcherBase<*mut Node>,
            *const EqMatcher<TNode<Uint32T>>,
            TupleUint32TTNodeEqMatcherPtr,
            *const MatcherBase<*mut Node>,
            *const EqMatcher<TNode<Uint32T>>,
        >(
            m,
            MatcherBaseValuePolicyUint32TTNodeEqMatcher::get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_word32_t(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*mut Node>, *const EqMatcher<TNode<Word32T>>>(&mut make_tuple::<
            *const MatcherBase<*mut Node>,
            *const EqMatcher<TNode<Word32T>>,
            TupleWord32T,
            *const MatcherBase<*mut Node>,
            *const EqMatcher<TNode<Word32T>>,
        >(
            m,
            MatcherBaseValuePolicyWord32T::get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_node_ptr_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*mut Node>, *const EqMatcher<*mut Node>>(&mut make_tuple::<
            *const MatcherBase<*mut Node>,
            *const EqMatcher<*mut Node>,
            TupleNodePtrEqMatcherPtr,
            *const MatcherBase<*mut Node>,
            *const EqMatcher<*mut Node>,
        >(
            m,
            MatcherBaseValuePolicyNodePtrEqMatcher::get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }
}

impl MatcherBase<*const *mut Node, *mut Node> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const *mut Node, *mut Node>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const *mut Node>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_NODE_PTR_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const *mut Node>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const *mut Node, *mut Node>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const *mut Node>);
        Self::init::<*const MatcherInterfaceVtable<*const *mut Node>, MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_3>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_NODE_PTR_2_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_NODE_PTR_2_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const *mut Node, *mut Node>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_node_ptr(
        m: *const Self,
        value: *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<*mut rt::c_void>::match_and_explain_mutrtcvoid(
            MatcherBaseValuePolicyMutrtcvoid::get::<*mut Node>(m) as *const ComparisonBase<*mut rt::c_void>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn match_and_explain_impl_plain_mutrtcvoid(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_node_ptr(p0, *p1, p2)
    }

    pub unsafe fn match_and_explain_impl_plain_node(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<*mut Node, MatcherBaseValuePolicyNodePtrEqMatcher_2>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_node_ptr_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_3::get::<*mut Node>(m);
        ((**(object as *const *const MatcherInterfaceVtable_2<*const *mut Node>)).match_and_explain)(
            object, value, listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_node_ptr_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_3::get::<*mut Node>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_3::get::<*mut Node>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_to)(object, os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_mutrtcvoid(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<*mut rt::c_void>::describe_negation_to_mutrtcvoid(
                MatcherBaseValuePolicyMutrtcvoid::get::<*mut Node>(m) as *const ComparisonBase<*mut rt::c_void>,
                os,
            );
        } else {
            ComparisonBase::<*mut rt::c_void>::describe_to_mutrtcvoid(
                MatcherBaseValuePolicyMutrtcvoid::get::<*mut Node>(m) as *const ComparisonBase<*mut rt::c_void>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn describe_impl_node_ptr_eq_matcher_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<*mut Node>::describe_negation_to_ostream_3(
                MatcherBaseValuePolicyNodePtrEqMatcher_2::get::<*mut Node>(m) as *const ComparisonBase<*mut Node>,
                os,
            );
        } else {
            ComparisonBase::<*mut Node>::describe_to_ostream_3(
                MatcherBaseValuePolicyNodePtrEqMatcher_2::get::<*mut Node>(m) as *const ComparisonBase<*mut Node>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_node_ptr_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const MatcherBase<*const *mut Node, *mut Node>, *const MatcherInterfaceVtable<*const *mut Node>>(
            &mut make_tuple::<
                *const MatcherBase<*const *mut Node, *mut Node>,
                *const MatcherInterfaceVtable<*const *mut Node>,
                TupleNodePtrMatcherInterfacePtr_3,
                *const MatcherBase<*const *mut Node, *mut Node>,
                *const MatcherInterfaceVtable<*const *mut Node>,
            >(m, MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_3::get::<*mut Node>(m)),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_mutrtcvoid(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const *mut Node, *mut Node>, *const EqMatcher<*mut rt::c_void>>(
            &mut make_tuple::<
                *const MatcherBase<*const *mut Node, *mut Node>,
                *const EqMatcher<*mut rt::c_void>,
                TupleMutrtcvoid,
                *const MatcherBase<*const *mut Node, *mut Node>,
                *const EqMatcher<*mut rt::c_void>,
            >(m, MatcherBaseValuePolicyMutrtcvoid::get::<*mut Node>(m)),
        ) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_node_ptr_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<*const *mut Node, *mut Node>, *const EqMatcher<*mut Node>>(&mut make_tuple::<
            *const MatcherBase<*const *mut Node, *mut Node>,
            *const EqMatcher<*mut Node>,
            TupleNodePtrEqMatcherPtr_2,
            *const MatcherBase<*const *mut Node, *mut Node>,
            *const EqMatcher<*mut Node>,
        >(
            m,
            MatcherBaseValuePolicyNodePtrEqMatcher_2::get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }
}

impl MatcherBase<NumberOperationHint> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<NumberOperationHint>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<NumberOperationHint>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_number_operation_hint(this: *mut Self, m: *mut EqMatcher<NumberOperationHint>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<NumberOperationHint>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<NumberOperationHint>);
        // NOLINT
        Self::init::<EqMatcher<NumberOperationHint>, MatcherBaseValuePolicyNumberOperationHint>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_number_operation_hint(
        p0: *const Self,
        p1: *const NumberOperationHint,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<NumberOperationHint, MatcherBaseValuePolicyNumberOperationHint>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_number_operation_hint(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<NumberOperationHint>::describe_negation_to(
                MatcherBaseValuePolicyNumberOperationHint::get::<NumberOperationHint>(m)
                    as *const ComparisonBase<NumberOperationHint>,
                os,
            );
        } else {
            ComparisonBase::<NumberOperationHint>::describe_to(
                MatcherBaseValuePolicyNumberOperationHint::get::<NumberOperationHint>(m)
                    as *const ComparisonBase<NumberOperationHint>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_number_operation_hint(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<NumberOperationHint>, *const EqMatcher<NumberOperationHint>>(&mut make_tuple::<
            *const MatcherBase<NumberOperationHint>,
            *const EqMatcher<NumberOperationHint>,
            TupleNumberOperationHint,
            *const MatcherBase<NumberOperationHint>,
            *const EqMatcher<NumberOperationHint>,
        >(
            m,
            MatcherBaseValuePolicyNumberOperationHint::get::<NumberOperationHint>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<NumberOperationHint> {
        V_TABLE_NUMBER_OPERATION_HINT.p()
    }
}

impl MatcherBase<ObjectAccess> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_OBJECT_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_OBJECT_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<StackSlotRepresentation> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_STACK_SLOT_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_STACK_SLOT_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<StoreRepresentation> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<StoreRepresentation>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<StoreRepresentation>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_STORE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_store_representation(this: *mut Self, m: *mut EqMatcher<StoreRepresentation>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_STORE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<StoreRepresentation>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<StoreRepresentation>);
        // NOLINT
        Self::init::<EqMatcher<StoreRepresentation>, MatcherBaseValuePolicyStoreRepresentation>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_STORE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_STORE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_store_representation(
        p0: *const Self,
        p1: *const StoreRepresentation,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_base(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_store_representation(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<StoreRepresentation>::describe_negation_to(
                MatcherBaseValuePolicyStoreRepresentation::get::<StoreRepresentation>(m)
                    as *const ComparisonBase<StoreRepresentation>,
                os,
            );
        } else {
            ComparisonBase::<StoreRepresentation>::describe_to(
                MatcherBaseValuePolicyStoreRepresentation::get::<StoreRepresentation>(m)
                    as *const ComparisonBase<StoreRepresentation>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_store_representation(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<StoreRepresentation>, *const EqMatcher<StoreRepresentation>>(&mut make_tuple::<
            *const MatcherBase<StoreRepresentation>,
            *const EqMatcher<StoreRepresentation>,
            TupleStoreRepresentation,
            *const MatcherBase<StoreRepresentation>,
            *const EqMatcher<StoreRepresentation>,
        >(
            m,
            MatcherBaseValuePolicyStoreRepresentation::get::<StoreRepresentation>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<StoreRepresentation> {
        V_TABLE_STORE_REPRESENTATION.p()
    }
}

impl MatcherBase<Status> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check_!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        gtest_check__2!(!(*this).vtable.is_null());
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<Status>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_STATUS_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<Status>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<Status>);
        Self::init::<*const MatcherInterfaceVtable<Status>, MatcherBaseValuePolicyStatus_2>(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_STATUS_2_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_STATUS_2_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<Status>>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_STATUS_2_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface(
        p0: *const Self,
        p1: *const Status,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_status(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            let object = MatcherBaseValuePolicyStatus_2::get::<Status>(m) as *const MatcherDescriberInterface;
            MatcherDescriberInterface::describe_negation_to(object, os);
        } else {
            let object = MatcherBaseValuePolicyStatus_2::get::<Status>(m) as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_to)(object, os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_status(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const MatcherBase<Status>, *const MatcherInterfaceVtable<Status>>(&mut make_tuple::<
            *const MatcherBase<Status>,
            *const MatcherInterfaceVtable<Status>,
            TupleStatus_2,
            *const MatcherBase<Status>,
            *const MatcherInterfaceVtable<Status>,
        >(
            m,
            MatcherBaseValuePolicyStatus_2::get::<Status>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Status> { V_TABLE_STATUS.p() }
}

impl MatcherBaseString {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<*const basic_string<i8>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_STRING_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableString>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const basic_string<i8>>);
        Self::init::<
            *const MatcherInterfaceVtable<*const basic_string<i8>>,
            MatcherBaseValuePolicyStringMatcherInterfacePtr,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn construct_from_m_string(this: *mut Self, m: *const EqMatcher<*const i8>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_STRING_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableString>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const basic_string<i8>>);
        // NOLINT
        Self::init_2::<EqMatcher<*const i8>>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_STRING_VTABLE.0.0.slots as *const rt::Table;
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_string_str(
        m: *const Self,
        value: *const basic_string<i8>,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<*const i8>::match_and_explain_str(
            MatcherBaseValuePolicyStr::get::<basic_string<i8>>(m) as *const ComparisonBase<*const i8>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_string_matcher_interface_ptr_value_policy(
        m: *const Self,
        value: *const basic_string<i8>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyStringMatcherInterfacePtr::get::<basic_string<i8>>(m);
        ((**(object as *const *const MatcherInterfaceVtable_2<*const basic_string<i8>>)).match_and_explain)(
            object, value, listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_string_matcher_interface_ptr_value_policy(
        m: *const Self,
        os: *mut basic_ostream,
        negation: bool,
    ) {
        if negation {
            let object = MatcherBaseValuePolicyStringMatcherInterfacePtr::get::<basic_string<i8>>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(object, os);
        } else {
            let object = MatcherBaseValuePolicyStringMatcherInterfacePtr::get::<basic_string<i8>>(m)
                as *const MatcherDescriberInterface;
            ((**(object as *const *const MatcherDescriberInterfaceVtable)).describe_to)(object, os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_str(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<*const i8>::describe_negation_to_str(
                MatcherBaseValuePolicyStr::get::<basic_string<i8>>(m) as *const ComparisonBase<*const i8>,
                os,
            );
        } else {
            ComparisonBase::<*const i8>::describe_to_str(
                MatcherBaseValuePolicyStr::get::<basic_string<i8>>(m) as *const ComparisonBase<*const i8>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_string_matcher_interface_ptr_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move_1_3::<*const Self, *const MatcherInterfaceVtable<*const basic_string<i8>>>(&mut make_tuple::<
            *const Self,
            *const MatcherInterfaceVtable<*const basic_string<i8>>,
            TupleStringMatcherInterfacePtr,
            *const Self,
            *const MatcherInterfaceVtable<*const basic_string<i8>>,
        >(
            m,
            MatcherBaseValuePolicyStringMatcherInterfacePtr::get::<basic_string<i8>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_describer_impl_str(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const Self, *const EqMatcher<*const i8>>(&mut make_tuple::<
            *const Self,
            *const EqMatcher<*const i8>,
            TupleStrEqMatcherPtr,
            *const Self,
            *const EqMatcher<*const i8>,
        >(
            m,
            MatcherBaseValuePolicyStr::get::<basic_string<i8>>(m),
        )) as *const MatcherDescriberInterface
    }
}

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE_PTR_TUPLE: rt::Const<MatcherBaseVTableIsolate_2> =
    rt::Const::new(MatcherBaseVTableIsolate_2 {
        match_and_explain: Some(MatcherBaseIsolate_2::match_and_explain_impl_isolate_ptr_tuple),
        describe: Some(MatcherBaseIsolate_2::describe_impl_anything_matcher),
        get_describer: Some(MatcherBaseIsolate_2::get_describer_impl_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_EMBEDDER_STACK_STATE: rt::Const<MatcherBaseVTable<*const EmbedderStackState, EmbedderStackState>> = rt::Const::new(MatcherBaseVTable::<*const EmbedderStackState, EmbedderStackState> { match_and_explain: Some(MatcherBase::<*const EmbedderStackState, EmbedderStackState>::match_and_explain_impl_plain_embedder_stack_state), describe: Some(MatcherBase::<*const EmbedderStackState, EmbedderStackState>::describe_impl_embedder_stack_state), get_describer: Some(MatcherBase::<*const EmbedderStackState, EmbedderStackState>::get_describer_impl_embedder_stack_state), shared_destroy: None, _of: std::marker::PhantomData });

pub static V_TABLE_ANYTHING_MATCHER_TASK_UNIQUE_PTR: rt::Const<MatcherBaseVTable<UniquePtrTask>> =
    rt::Const::new(MatcherBaseVTable::<UniquePtrTask, UniquePtrTask> {
        match_and_explain: Some(<MatcherBase<UniquePtrTask>>::match_and_explain_impl_task_unique_ptr),
        describe: Some(<MatcherBase<UniquePtrTask>>::describe_impl_anything_matcher),
        get_describer: Some(<MatcherBase<UniquePtrTask>>::get_describer_impl_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_BASIC_BLOCK_PTR_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<*const *mut BasicBlock, *mut BasicBlock>> = rt::Const::new(MatcherBaseVTable::<*const *mut BasicBlock, *mut BasicBlock> { match_and_explain: Some(MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::match_and_explain_impl_plain_basic_block), describe: Some(MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::describe_impl_basic_block_ptr_eq_matcher_value_policy), get_describer: Some(MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::get_describer_impl_basic_block_ptr_eq_matcher_value_policy), shared_destroy: None, _of: std::marker::PhantomData });

pub static V_TABLE_U32_ARRAY_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTableU32Array> =
    rt::Const::new(MatcherBaseVTableU32Array {
        match_and_explain: Some(
            MatcherBaseU32Array::match_and_explain_impl_matcher_interface_u32_array_matcher_interface_ptr_value_policy,
        ),
        describe: Some(MatcherBaseU32Array::describe_impl_u32_array_matcher_interface_ptr_value_policy),
        get_describer: Some(MatcherBaseU32Array::get_describer_impl_u32_array_matcher_interface_ptr_value_policy),
        shared_destroy: Some(SharedPayload::<UniquePtrU32ArrayMatcherInterfaceConst>::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_U32_EQ_MATCHER_VALUE_POLICY_U32_2: rt::Const<MatcherBaseVTable<*const u32, u32>> =
    rt::Const::new(MatcherBaseVTable::<*const u32, u32> {
        match_and_explain: Some(MatcherBase::<*const u32, u32>::match_and_explain_impl_plain_u32),
        describe: Some(MatcherBase::<*const u32, u32>::describe_impl_u32_eq_matcher_value_policy),
        get_describer: Some(MatcherBase::<*const u32, u32>::get_describer_impl_u32_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_NODE_PTR_TUPLE_3: rt::Const<
    MatcherBaseVTable<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>,
> = rt::Const::new(MatcherBaseVTable::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3> {
    match_and_explain: Some(
        MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::match_and_explain_impl_node_ptr_tuple,
    ),
    describe: Some(
        MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::describe_impl_anything_matcher,
    ),
    get_describer: Some(
        MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::get_describer_impl_anything_matcher,
    ),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_U8_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<*const u8, u8>> =
    rt::Const::new(MatcherBaseVTable::<*const u8, u8> {
        match_and_explain: Some(MatcherBase::<*const u8, u8>::match_and_explain_impl_plain_u8),
        describe: Some(MatcherBase::<*const u8, u8>::describe_impl_u8_eq_matcher_value_policy),
        get_describer: Some(MatcherBase::<*const u8, u8>::get_describer_impl_u8_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ISIZE: rt::Const<MatcherBaseVTable<isize>> = rt::Const::new(MatcherBaseVTable::<isize, isize> {
    match_and_explain: Some(<MatcherBase<isize>>::match_and_explain_impl_plain_isize),
    describe: Some(<MatcherBase<isize>>::describe_impl_isize),
    get_describer: Some(<MatcherBase<isize>>::get_describer_impl_isize),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE_PTR_TUPLE_2: rt::Const<MatcherBaseVTableIsolate> =
    rt::Const::new(MatcherBaseVTableIsolate {
        match_and_explain: Some(MatcherBaseIsolate::match_and_explain_impl_isolate_ptr_tuple),
        describe: Some(MatcherBaseIsolate::describe_impl_anything_matcher),
        get_describer: Some(MatcherBaseIsolate::get_describer_impl_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_NODE_PTR_ZONE_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTableNodePtrZoneVector> = rt::Const::new(MatcherBaseVTableNodePtrZoneVector { match_and_explain: Some(MatcherBaseNodePtrZoneVector::match_and_explain_impl_matcher_interface_node_ptr_zone_vector_matcher_interface_ptr_value_policy), describe: Some(MatcherBaseNodePtrZoneVector::describe_impl_node_ptr_zone_vector_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBaseNodePtrZoneVector::get_describer_impl_node_ptr_zone_vector_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayload::<UniquePtrNodePtrZoneVectorMatcherInterfaceConst>::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_HEAP_OBJECT_HANDLE_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<Handle<HeapObject>>> =
    rt::Const::new(MatcherBaseVTable::<Handle<HeapObject>, Handle<HeapObject>> {
        match_and_explain: Some(
            <MatcherBase<Handle<HeapObject>>>::match_and_explain_impl_plain_heap_object_handle_eq_matcher_value_policy,
        ),
        describe: Some(<MatcherBase<Handle<HeapObject>>>::describe_impl_heap_object_handle_eq_matcher_value_policy),
        get_describer: Some(
            <MatcherBase<Handle<HeapObject>>>::get_describer_impl_heap_object_handle_eq_matcher_value_policy,
        ),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_BASIC_BLOCK_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTable<*const BasicBlock, BasicBlock>> = rt::Const::new(MatcherBaseVTable::<*const BasicBlock, BasicBlock> { match_and_explain: Some(MatcherBase::<*const BasicBlock, BasicBlock>::match_and_explain_impl_matcher_interface_basic_block_matcher_interface_ptr_value_policy), describe: Some(MatcherBase::<*const BasicBlock, BasicBlock>::describe_impl_basic_block_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBase::<*const BasicBlock, BasicBlock>::get_describer_impl_basic_block_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayloadBasicBlock::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_MACHINE_TYPE: rt::Const<MatcherBaseVTable<MachineType>> =
    rt::Const::new(MatcherBaseVTable::<MachineType, MachineType> {
        match_and_explain: Some(<MatcherBase<MachineType>>::match_and_explain_impl_plain_machine_type),
        describe: Some(<MatcherBase<MachineType>>::describe_impl_machine_type),
        get_describer: Some(<MatcherBase<MachineType>>::get_describer_impl_machine_type),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_VALUE: rt::Const<MatcherBaseVTableValue> = rt::Const::new(MatcherBaseVTableValue {
    match_and_explain: Some(MatcherBaseValue::match_and_explain_impl_matcher_interface_value),
    describe: Some(MatcherBaseValue::describe_impl_value),
    get_describer: Some(MatcherBaseValue::get_describer_impl_value),
    shared_destroy: Some(SharedPayload::<UniquePtrValueLocalMatcherInterfaceConst>::destroy_with_shared),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_BASIC_BLOCK_PTR_ZONE_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTableBasicBlock> = rt::Const::new(MatcherBaseVTableBasicBlock { match_and_explain: Some(MatcherBaseBasicBlock::match_and_explain_impl_matcher_interface_basic_block_ptr_zone_vector_matcher_interface_ptr_value_policy), describe: Some(MatcherBaseBasicBlock::describe_impl_basic_block_ptr_zone_vector_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBaseBasicBlock::get_describer_impl_basic_block_ptr_zone_vector_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayload::<UniquePtrBasicBlockPtrZoneVectorMatcherInterfaceConst>::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_STATUS: rt::Const<MatcherBaseVTable<Status>> = rt::Const::new(MatcherBaseVTable::<Status, Status> {
    match_and_explain: Some(<MatcherBase<Status>>::match_and_explain_impl_plain_matcher_interface),
    describe: Some(<MatcherBase<Status>>::describe_impl_status),
    get_describer: Some(<MatcherBase<Status>>::get_describer_impl_status),
    shared_destroy: Some(SharedPayloadStatus_2::destroy_with_shared),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_U16_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTable<*const VectorU16Allocator, VectorU16Allocator>> = rt::Const::new(MatcherBaseVTable::<*const VectorU16Allocator, VectorU16Allocator> { match_and_explain: Some(MatcherBase::<*const VectorU16Allocator, VectorU16Allocator>::match_and_explain_impl_matcher_interface_u16), describe: Some(MatcherBase::<*const VectorU16Allocator, VectorU16Allocator>::describe_impl_u16_vector_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBase::<*const VectorU16Allocator, VectorU16Allocator>::get_describer_impl_u16_vector_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayloadU16::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_ANYTHING_MATCHER_GC_CONFIG: rt::Const<MatcherBaseVTable<GCConfig>> =
    rt::Const::new(MatcherBaseVTable::<GCConfig, GCConfig> {
        match_and_explain: Some(<MatcherBase<GCConfig>>::match_and_explain_impl_gc_config),
        describe: Some(<MatcherBase<GCConfig>>::describe_impl_anything_matcher),
        get_describer: Some(<MatcherBase<GCConfig>>::get_describer_impl_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_GC_CONFIG: rt::Const<MatcherBaseVTable<GCConfig>> =
    rt::Const::new(MatcherBaseVTable::<GCConfig, GCConfig> {
        match_and_explain: Some(<MatcherBase<GCConfig>>::match_and_explain_impl_matcher_interface_gc_config),
        describe: Some(<MatcherBase<GCConfig>>::describe_impl_gc_config),
        get_describer: Some(<MatcherBase<GCConfig>>::get_describer_impl_gc_config),
        shared_destroy: Some(SharedPayloadGCConfig::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_SHARED_ARRAY_BUFFER: rt::Const<MatcherBaseVTable<Local<SharedArrayBuffer>>> =
    rt::Const::new(MatcherBaseVTable::<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>> {
        match_and_explain: Some(<MatcherBase<Local<SharedArrayBuffer>>>::match_and_explain_impl_shared_array_buffer),
        describe: Some(<MatcherBase<Local<SharedArrayBuffer>>>::describe_impl_shared_array_buffer),
        get_describer: Some(<MatcherBase<Local<SharedArrayBuffer>>>::get_describer_impl_shared_array_buffer),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_NODE_PTR_TUPLE: rt::Const<MatcherBaseVTableNodePtrTuple_2> =
    rt::Const::new(MatcherBaseVTableNodePtrTuple_2 {
        match_and_explain: Some(MatcherBaseNodePtrTuple_2::match_and_explain_impl_node_ptr_tuple),
        describe: Some(MatcherBaseNodePtrTuple_2::describe_impl_anything_matcher),
        get_describer: Some(MatcherBaseNodePtrTuple_2::get_describer_impl_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_FIELD_ACCESS: rt::Const<MatcherBaseVTable<FieldAccess>> =
    rt::Const::new(MatcherBaseVTable::<FieldAccess, FieldAccess> {
        match_and_explain: Some(<MatcherBase<FieldAccess>>::match_and_explain_impl_field_access),
        describe: Some(<MatcherBase<FieldAccess>>::describe_impl_field_access),
        get_describer: Some(<MatcherBase<FieldAccess>>::get_describer_impl_field_access),
        shared_destroy: Some(SharedPayload::<EqMatcher<FieldAccess>>::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_NODE_PTR_TUPLE_2: rt::Const<MatcherBaseVTableNodePtrTuple> =
    rt::Const::new(MatcherBaseVTableNodePtrTuple {
        match_and_explain: Some(MatcherBaseNodePtrTuple::match_and_explain_impl_node_ptr_tuple),
        describe: Some(MatcherBaseNodePtrTuple::describe_impl_anything_matcher),
        get_describer: Some(MatcherBaseNodePtrTuple::get_describer_impl_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_F64_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<f64>> =
    rt::Const::new(MatcherBaseVTable::<f64, f64> {
        match_and_explain: Some(<MatcherBase<f64>>::match_and_explain_impl_plain_f64),
        describe: Some(<MatcherBase<f64>>::describe_impl_f64_eq_matcher_value_policy),
        get_describer: Some(<MatcherBase<f64>>::get_describer_impl_f64_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_F64_MATCHER_INTERFACE_PTR_VALUE_POLICY_2: rt::Const<MatcherBaseVTable<f64>> =
    rt::Const::new(MatcherBaseVTable::<f64, f64> {
        match_and_explain: Some(<MatcherBase<f64>>::match_and_explain_impl_matcher_interface_f64),
        describe: Some(<MatcherBase<f64>>::describe_impl_f64_matcher_interface_ptr_value_policy),
        get_describer: Some(<MatcherBase<f64>>::get_describer_impl_f64_matcher_interface_ptr_value_policy),
        shared_destroy: Some(SharedPayloadF64::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_F64_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTable<f64>> =
    rt::Const::new(MatcherBaseVTable::<f64, f64> {
        match_and_explain: Some(<MatcherBase<f64>>::match_and_explain_impl_plain_matcher_interface),
        describe: Some(<MatcherBase<f64>>::describe_impl_f64_matcher_interface_ptr_value_policy_2),
        get_describer: Some(<MatcherBase<f64>>::get_describer_impl_f64_matcher_interface_ptr_value_policy_2),
        shared_destroy: Some(SharedPayloadF64_2::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_TRY_ABORT_RESULT_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>> = rt::Const::new(MatcherBaseVTable::<*const TryAbortResult, TryAbortResult> { match_and_explain: Some(MatcherBase::<*const TryAbortResult, TryAbortResult>::match_and_explain_impl_plain_try_abort_result), describe: Some(MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_impl_try_abort_result_eq_matcher_value_policy), get_describer: Some(MatcherBase::<*const TryAbortResult, TryAbortResult>::get_describer_impl_try_abort_result_eq_matcher_value_policy), shared_destroy: None, _of: std::marker::PhantomData });

pub static V_TABLE_TRY_ABORT_RESULT_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>> = rt::Const::new(MatcherBaseVTable::<*const TryAbortResult, TryAbortResult> { match_and_explain: Some(MatcherBase::<*const TryAbortResult, TryAbortResult>::match_and_explain_impl_matcher_interface_try_abort_result), describe: Some(MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_impl_try_abort_result_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBase::<*const TryAbortResult, TryAbortResult>::get_describer_impl_try_abort_result_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayloadTryAbortResult::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_STORE_REPRESENTATION: rt::Const<MatcherBaseVTable<StoreRepresentation>> =
    rt::Const::new(MatcherBaseVTable::<StoreRepresentation, StoreRepresentation> {
        match_and_explain: Some(<MatcherBase<StoreRepresentation>>::match_and_explain_impl_plain_store_representation),
        describe: Some(<MatcherBase<StoreRepresentation>>::describe_impl_store_representation),
        get_describer: Some(<MatcherBase<StoreRepresentation>>::get_describer_impl_store_representation),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_I32_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY_2: rt::Const<MatcherBaseVTableI32Vector> = rt::Const::new(MatcherBaseVTableI32Vector { match_and_explain: Some(MatcherBaseI32Vector::match_and_explain_impl_matcher_interface_i32_vector_matcher_interface_ptr_value_policy), describe: Some(MatcherBaseI32Vector::describe_impl_i32_vector_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBaseI32Vector::get_describer_impl_i32_vector_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayload::<UniquePtrI32VectorMatcherInterfaceConst>::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_OBJECT_T_NODE_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTableObject> =
    rt::Const::new(MatcherBaseVTableObject {
        match_and_explain: Some(MatcherBaseObject::match_and_explain_impl_matcher_interface_object),
        describe: Some(MatcherBaseObject::describe_impl_object_t_node_matcher_interface_ptr_value_policy),
        get_describer: Some(MatcherBaseObject::get_describer_impl_object_t_node_matcher_interface_ptr_value_policy),
        shared_destroy: Some(SharedPayload::<UniquePtrObjectTNodeMatcherInterfaceConst>::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_STATUS_2: rt::Const<MatcherBaseVTable<*const Status, Status>> =
    rt::Const::new(MatcherBaseVTable::<*const Status, Status> {
        match_and_explain: Some(MatcherBase::<*const Status, Status>::match_and_explain_impl_matcher_interface_status),
        describe: Some(MatcherBase::<*const Status, Status>::describe_impl_status),
        get_describer: Some(MatcherBase::<*const Status, Status>::get_describer_impl_status),
        shared_destroy: Some(SharedPayloadStatus::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_CONTEXT_T_NODE_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTableContext> =
    rt::Const::new(MatcherBaseVTableContext {
        match_and_explain: Some(MatcherBaseContext::match_and_explain_impl_matcher_interface_context),
        describe: Some(MatcherBaseContext::describe_impl_context_t_node_matcher_interface_ptr_value_policy),
        get_describer: Some(MatcherBaseContext::get_describer_impl_context_t_node_matcher_interface_ptr_value_policy),
        shared_destroy: Some(SharedPayload::<UniquePtrContext>::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE_PTR: rt::Const<MatcherBaseVTable<*mut Isolate>> =
    rt::Const::new(MatcherBaseVTable::<*mut Isolate, *mut Isolate> {
        match_and_explain: Some(<MatcherBase<*mut Isolate>>::match_and_explain_impl_isolate_ptr),
        describe: Some(<MatcherBase<*mut Isolate>>::describe_impl_anything_matcher),
        get_describer: Some(<MatcherBase<*mut Isolate>>::get_describer_impl_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ISOLATE: rt::Const<MatcherBaseVTable<*mut Isolate>> =
    rt::Const::new(MatcherBaseVTable::<*mut Isolate, *mut Isolate> {
        match_and_explain: Some(<MatcherBase<*mut Isolate>>::match_and_explain_impl_plain_isolate),
        describe: Some(<MatcherBase<*mut Isolate>>::describe_impl_isolate),
        get_describer: Some(<MatcherBase<*mut Isolate>>::get_describer_impl_isolate),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_INT32_T: rt::Const<MatcherBaseVTableInt32T> = rt::Const::new(MatcherBaseVTableInt32T {
    match_and_explain: Some(MatcherBaseInt32T::match_and_explain_impl_matcher_interface_int32_t),
    describe: Some(MatcherBaseInt32T::describe_impl_int32_t),
    get_describer: Some(MatcherBaseInt32T::get_describer_impl_int32_t),
    shared_destroy: Some(SharedPayload::<UniquePtrInt32T>::destroy_with_shared),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_I8: rt::Const<MatcherBaseVTable<*const *mut i8, *mut i8>> =
    rt::Const::new(MatcherBaseVTable::<*const *mut i8, *mut i8> {
        match_and_explain: Some(MatcherBase::<*const *mut i8, *mut i8>::match_and_explain_impl_matcher_interface_i8),
        describe: Some(MatcherBase::<*const *mut i8, *mut i8>::describe_impl_i8),
        get_describer: Some(MatcherBase::<*const *mut i8, *mut i8>::get_describer_impl_i8),
        shared_destroy: Some(SharedPayloadI8::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_USIZE: rt::Const<MatcherBaseVTableUsize> = rt::Const::new(MatcherBaseVTableUsize {
    match_and_explain: Some(MatcherBaseUsize::match_and_explain_impl_usize),
    describe: Some(MatcherBaseUsize::describe_impl_anything_matcher),
    get_describer: Some(MatcherBaseUsize::get_describer_impl_anything_matcher),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_STRING_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTable<*const VectorStringAllocator, VectorStringAllocator>> = rt::Const::new(MatcherBaseVTable::<*const VectorStringAllocator, VectorStringAllocator> { match_and_explain: Some(MatcherBase::<*const VectorStringAllocator, VectorStringAllocator>::match_and_explain_impl_matcher_interface_string_vector_matcher_interface_ptr_value_policy), describe: Some(MatcherBase::<*const VectorStringAllocator, VectorStringAllocator>::describe_impl_string_vector_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBase::<*const VectorStringAllocator, VectorStringAllocator>::get_describer_impl_string_vector_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayloadStringVectorMatcherInterfaceUniquePtr::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_I32_SPAN_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTableI32Span_2> =
    rt::Const::new(MatcherBaseVTableI32Span_2 {
        match_and_explain: Some(
            MatcherBaseI32Span_2::match_and_explain_impl_matcher_interface_i32_span_matcher_interface_ptr_value_policy,
        ),
        describe: Some(MatcherBaseI32Span_2::describe_impl_i32_span_matcher_interface_ptr_value_policy),
        get_describer: Some(MatcherBaseI32Span_2::get_describer_impl_i32_span_matcher_interface_ptr_value_policy),
        shared_destroy: Some(SharedPayload::<UniquePtrI32SpanMatcherInterfaceConst>::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_I32_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY_3: rt::Const<MatcherBaseVTable<*const VectorI32Allocator, VectorI32Allocator>> = rt::Const::new(MatcherBaseVTable::<*const VectorI32Allocator, VectorI32Allocator> { match_and_explain: Some(MatcherBase::<*const VectorI32Allocator, VectorI32Allocator>::match_and_explain_impl_matcher_interface_i32_vector_matcher_interface_ptr_value_policy), describe: Some(MatcherBase::<*const VectorI32Allocator, VectorI32Allocator>::describe_impl_i32_vector_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBase::<*const VectorI32Allocator, VectorI32Allocator>::get_describer_impl_i32_vector_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayloadI32VectorMatcherInterfaceUniquePtr::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_USE_COUNTER_FEATURE_PAIR_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTableUseCounterFeature> =
    rt::Const::new(MatcherBaseVTableUseCounterFeature {
        match_and_explain: Some(MatcherBaseUseCounterFeature::match_and_explain_impl_plain_use_counter_feature),
        describe: Some(MatcherBaseUseCounterFeature::describe_impl_use_counter_feature_pair_eq_matcher_value_policy),
        get_describer: Some(
            MatcherBaseUseCounterFeature::get_describer_impl_use_counter_feature_pair_eq_matcher_value_policy,
        ),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_I32_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTableI32Vector_2> = rt::Const::new(MatcherBaseVTableI32Vector_2 { match_and_explain: Some(MatcherBaseI32Vector_2::match_and_explain_impl_matcher_interface_i32_vector_matcher_interface_ptr_value_policy), describe: Some(MatcherBaseI32Vector_2::describe_impl_i32_vector_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBaseI32Vector_2::get_describer_impl_i32_vector_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayload::<UniquePtrI32VectorMatcherInterfaceConst_2>::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_ANYTHING_MATCHER_SOURCE_LOCATION: rt::Const<
    MatcherBaseVTable<*const SourceLocation, SourceLocation>,
> = rt::Const::new(MatcherBaseVTable::<*const SourceLocation, SourceLocation> {
    match_and_explain: Some(
        MatcherBase::<*const SourceLocation, SourceLocation>::match_and_explain_impl_source_location,
    ),
    describe: Some(MatcherBase::<*const SourceLocation, SourceLocation>::describe_impl_anything_matcher),
    get_describer: Some(MatcherBase::<*const SourceLocation, SourceLocation>::get_describer_impl_anything_matcher),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_STRING_UNORDERED_SET_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTable<*const UnorderedSetString, UnorderedSetString>> = rt::Const::new(MatcherBaseVTable::<*const UnorderedSetString, UnorderedSetString> { match_and_explain: Some(MatcherBase::<*const UnorderedSetString, UnorderedSetString>::match_and_explain_impl_matcher_interface_string_unordered_set_matcher_interface_ptr_value_policy), describe: Some(MatcherBase::<*const UnorderedSetString, UnorderedSetString>::describe_impl_string_unordered_set_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBase::<*const UnorderedSetString, UnorderedSetString>::get_describer_impl_string_unordered_set_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayloadStringUnorderedSetMatcherInterfaceUniquePtr::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_USIZE_BIT_MASK_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTable<*const BitMaskUsize, BitMaskUsize>> = rt::Const::new(MatcherBaseVTable::<*const BitMaskUsize, BitMaskUsize> { match_and_explain: Some(MatcherBase::<*const BitMaskUsize, BitMaskUsize>::match_and_explain_impl_matcher_interface_usize), describe: Some(MatcherBase::<*const BitMaskUsize, BitMaskUsize>::describe_impl_usize_bit_mask_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBase::<*const BitMaskUsize, BitMaskUsize>::get_describer_impl_usize_bit_mask_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayloadUsize::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_NODE_PTR_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_matcher_interface),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_node_ptr_matcher_interface_ptr_value_policy),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_node_ptr_matcher_interface_ptr_value_policy),
        shared_destroy: Some(SharedPayloadNode::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_CONTEXT_T_NODE_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_context),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_context_t_node_eq_matcher_value_policy),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_context_t_node_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_UINT32_T_T_NODE_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_uint32_t),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_uint32_t_t_node_eq_matcher_value_policy),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_uint32_t_t_node_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_NODE_PTR: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_node_ptr),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_anything_matcher),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_WORD32_T: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_word32_t),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_word32_t),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_word32_t),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_INT_PTR_T_T_NODE_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_int_ptr_t),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_int_ptr_t_t_node_eq_matcher_value_policy),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_int_ptr_t_t_node_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_NODE_PTR_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_node),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_node_ptr_eq_matcher_value_policy),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_node_ptr_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_NODE_PTR_MATCHER_INTERFACE_PTR_VALUE_POLICY_2: rt::Const<MatcherBaseVTable<*mut Node>> = rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> { match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_matcher_interface_node_ptr_matcher_interface_ptr_value_policy), describe: Some(<MatcherBase<*mut Node>>::describe_impl_node_ptr_matcher_interface_ptr_value_policy_2), get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_node_ptr_matcher_interface_ptr_value_policy_2), shared_destroy: Some(SharedPayloadNode_2::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_OBJECT_T_NODE_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_object),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_object_t_node_eq_matcher_value_policy),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_object_t_node_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_HEAP_OBJECT_T_NODE_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(
            <MatcherBase<*mut Node>>::match_and_explain_impl_plain_heap_object_t_node_eq_matcher_value_policy,
        ),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_heap_object_t_node_eq_matcher_value_policy),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_heap_object_t_node_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_UINT_PTR_T: rt::Const<MatcherBaseVTableUintPtrT> = rt::Const::new(MatcherBaseVTableUintPtrT {
    match_and_explain: Some(MatcherBaseUintPtrT::match_and_explain_impl_matcher_interface_uint_ptr_t),
    describe: Some(MatcherBaseUintPtrT::describe_impl_uint_ptr_t),
    get_describer: Some(MatcherBaseUintPtrT::get_describer_impl_uint_ptr_t),
    shared_destroy: Some(SharedPayload::<UniquePtrUintPtrT>::destroy_with_shared),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_USIZE_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<usize>> =
    rt::Const::new(MatcherBaseVTable::<usize, usize> {
        match_and_explain: Some(<MatcherBase<usize>>::match_and_explain_impl_plain_usize),
        describe: Some(<MatcherBase<usize>>::describe_impl_usize_eq_matcher_value_policy),
        get_describer: Some(<MatcherBase<usize>>::get_describer_impl_usize_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_U32_EQ_MATCHER_VALUE_POLICY_U32: rt::Const<MatcherBaseVTable<u32>> =
    rt::Const::new(MatcherBaseVTable::<u32, u32> {
        match_and_explain: Some(<MatcherBase<u32>>::match_and_explain_impl_plain_u32),
        describe: Some(<MatcherBase<u32>>::describe_impl_u32_eq_matcher_value_policy),
        get_describer: Some(<MatcherBase<u32>>::get_describer_impl_u32_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_OBJECT: rt::Const<MatcherBaseVTable<Local<v8_object::Object>>> =
    rt::Const::new(MatcherBaseVTable::<Local<v8_object::Object>, Local<v8_object::Object>> {
        match_and_explain: Some(<MatcherBase<Local<v8_object::Object>>>::match_and_explain_impl_object),
        describe: Some(<MatcherBase<Local<v8_object::Object>>>::describe_impl_anything_matcher),
        get_describer: Some(<MatcherBase<Local<v8_object::Object>>>::get_describer_impl_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_I32_EQ_MATCHER_VALUE_POLICY_2: rt::Const<MatcherBaseVTable<*const i32, i32>> =
    rt::Const::new(MatcherBaseVTable::<*const i32, i32> {
        match_and_explain: Some(MatcherBase::<*const i32, i32>::match_and_explain_impl_plain_i32),
        describe: Some(MatcherBase::<*const i32, i32>::describe_impl_i32_eq_matcher_value_policy),
        get_describer: Some(MatcherBase::<*const i32, i32>::get_describer_impl_i32_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_I32_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTable<*const i32, i32>> = rt::Const::new(MatcherBaseVTable::<*const i32, i32> { match_and_explain: Some(MatcherBase::<*const i32, i32>::match_and_explain_impl_matcher_interface_i32_matcher_interface_ptr_value_policy), describe: Some(MatcherBase::<*const i32, i32>::describe_impl_i32_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBase::<*const i32, i32>::get_describer_impl_i32_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayloadI32MatcherInterfaceUniquePtr::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE_PTR_TUPLE_3: rt::Const<
    MatcherBaseVTable<*const TupleObjectLocal, TupleObjectLocal>,
> = rt::Const::new(MatcherBaseVTable::<*const TupleObjectLocal, TupleObjectLocal> {
    match_and_explain: Some(
        MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::match_and_explain_impl_isolate_ptr_tuple,
    ),
    describe: Some(MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::describe_impl_anything_matcher),
    get_describer: Some(MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::get_describer_impl_anything_matcher),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_MACHINE_REPRESENTATION: rt::Const<MatcherBaseVTable<MachineRepresentation>> =
    rt::Const::new(MatcherBaseVTable::<MachineRepresentation, MachineRepresentation> {
        match_and_explain: Some(
            <MatcherBase<MachineRepresentation>>::match_and_explain_impl_plain_machine_representation,
        ),
        describe: Some(<MatcherBase<MachineRepresentation>>::describe_impl_machine_representation),
        get_describer: Some(<MatcherBase<MachineRepresentation>>::get_describer_impl_machine_representation),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_TASK_UNIQUE_PTR_TUPLE: rt::Const<MatcherBaseVTableTask> =
    rt::Const::new(MatcherBaseVTableTask {
        match_and_explain: Some(MatcherBaseTask::match_and_explain_impl_task_unique_ptr_tuple),
        describe: Some(MatcherBaseTask::describe_impl_anything_matcher),
        get_describer: Some(MatcherBaseTask::get_describer_impl_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_NODE_USES: rt::Const<MatcherBaseVTable<*const NodeUses, NodeUses>> =
    rt::Const::new(MatcherBaseVTable::<*const NodeUses, NodeUses> {
        match_and_explain: Some(
            MatcherBase::<*const NodeUses, NodeUses>::match_and_explain_impl_matcher_interface_node_uses,
        ),
        describe: Some(MatcherBase::<*const NodeUses, NodeUses>::describe_impl_node_uses),
        get_describer: Some(MatcherBase::<*const NodeUses, NodeUses>::get_describer_impl_node_uses),
        shared_destroy: Some(SharedPayloadNodeUses::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_U32_EQ_MATCHER_VALUE_POLICY_USIZE: rt::Const<MatcherBaseVTable<*const usize, usize>> =
    rt::Const::new(MatcherBaseVTable::<*const usize, usize> {
        match_and_explain: Some(MatcherBase::<*const usize, usize>::match_and_explain_impl_plain_u32),
        describe: Some(MatcherBase::<*const usize, usize>::describe_impl_u32_eq_matcher_value_policy),
        get_describer: Some(MatcherBase::<*const usize, usize>::get_describer_impl_u32_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_STRING_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTableString> =
    rt::Const::new(MatcherBaseVTableString {
        match_and_explain: Some(
            MatcherBaseString::match_and_explain_impl_matcher_interface_string_matcher_interface_ptr_value_policy,
        ),
        describe: Some(MatcherBaseString::describe_impl_string_matcher_interface_ptr_value_policy),
        get_describer: Some(MatcherBaseString::get_describer_impl_string_matcher_interface_ptr_value_policy),
        shared_destroy: Some(SharedPayload::<UniquePtrStringMatcherInterfaceConst>::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_STR: rt::Const<MatcherBaseVTableString> = rt::Const::new(MatcherBaseVTableString {
    match_and_explain: Some(MatcherBaseString::match_and_explain_impl_string_str),
    describe: Some(MatcherBaseString::describe_impl_str),
    get_describer: Some(MatcherBaseString::get_describer_impl_str),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_MUTRTCVOID: rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*const *mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*const *mut Node, *mut Node>::match_and_explain_impl_plain_mutrtcvoid),
        describe: Some(MatcherBase::<*const *mut Node, *mut Node>::describe_impl_mutrtcvoid),
        get_describer: Some(MatcherBase::<*const *mut Node, *mut Node>::get_describer_impl_mutrtcvoid),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_NODE_PTR_MATCHER_INTERFACE_PTR_VALUE_POLICY_3: rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>> = rt::Const::new(MatcherBaseVTable::<*const *mut Node, *mut Node> { match_and_explain: Some(MatcherBase::<*const *mut Node, *mut Node>::match_and_explain_impl_matcher_interface_node_ptr_matcher_interface_ptr_value_policy), describe: Some(MatcherBase::<*const *mut Node, *mut Node>::describe_impl_node_ptr_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBase::<*const *mut Node, *mut Node>::get_describer_impl_node_ptr_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayloadNode_2::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_NODE_PTR_EQ_MATCHER_VALUE_POLICY_2: rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*const *mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*const *mut Node, *mut Node>::match_and_explain_impl_plain_node),
        describe: Some(MatcherBase::<*const *mut Node, *mut Node>::describe_impl_node_ptr_eq_matcher_value_policy),
        get_describer: Some(
            MatcherBase::<*const *mut Node, *mut Node>::get_describer_impl_node_ptr_eq_matcher_value_policy,
        ),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_U32_BIT_MASK_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTableU32BitMask> = rt::Const::new(MatcherBaseVTableU32BitMask { match_and_explain: Some(MatcherBaseU32BitMask::match_and_explain_impl_matcher_interface_u32_bit_mask_matcher_interface_ptr_value_policy), describe: Some(MatcherBaseU32BitMask::describe_impl_u32_bit_mask_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBaseU32BitMask::get_describer_impl_u32_bit_mask_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayload::<ConstUniquePtr<MatcherInterfaceU32>>::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_TASK: rt::Const<MatcherBaseVTable<*const UniquePtrTask, UniquePtrTask>> =
    rt::Const::new(MatcherBaseVTable::<*const UniquePtrTask, UniquePtrTask> {
        match_and_explain: Some(
            MatcherBase::<*const UniquePtrTask, UniquePtrTask>::match_and_explain_impl_matcher_interface_task,
        ),
        describe: Some(MatcherBase::<*const UniquePtrTask, UniquePtrTask>::describe_impl_task),
        get_describer: Some(MatcherBase::<*const UniquePtrTask, UniquePtrTask>::get_describer_impl_task),
        shared_destroy: Some(SharedPayloadTask::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_TUPLE: rt::Const<MatcherBaseVTable<*const tuple_5, tuple_5>> =
    rt::Const::new(MatcherBaseVTable::<*const tuple_5, tuple_5> {
        match_and_explain: Some(MatcherBase::<*const tuple_5, tuple_5>::match_and_explain_impl_plain_anything_matcher),
        describe: Some(MatcherBase::<*const tuple_5, tuple_5>::describe_impl_anything_matcher),
        get_describer: Some(MatcherBase::<*const tuple_5, tuple_5>::get_describer_impl_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_U16_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<*const u16, u16>> =
    rt::Const::new(MatcherBaseVTable::<*const u16, u16> {
        match_and_explain: Some(MatcherBase::<*const u16, u16>::match_and_explain_impl_plain_u16),
        describe: Some(MatcherBase::<*const u16, u16>::describe_impl_u16_eq_matcher_value_policy),
        get_describer: Some(MatcherBase::<*const u16, u16>::get_describer_impl_u16_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_SMI: rt::Const<MatcherBaseVTableSmi> = rt::Const::new(MatcherBaseVTableSmi {
    match_and_explain: Some(MatcherBaseSmi::match_and_explain_impl_matcher_interface_smi),
    describe: Some(MatcherBaseSmi::describe_impl_smi),
    get_describer: Some(MatcherBaseSmi::get_describer_impl_smi),
    shared_destroy: Some(SharedPayload::<UniquePtrSmiTNodeMatcherInterfaceConst>::destroy_with_shared),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_EXTERNAL_REFERENCE: rt::Const<MatcherBaseVTable<ExternalReference>> =
    rt::Const::new(MatcherBaseVTable::<ExternalReference, ExternalReference> {
        match_and_explain: Some(<MatcherBase<ExternalReference>>::match_and_explain_impl_plain_external_reference),
        describe: Some(<MatcherBase<ExternalReference>>::describe_impl_external_reference),
        get_describer: Some(<MatcherBase<ExternalReference>>::get_describer_impl_external_reference),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_USE_COUNTER_FEATURE_MAP_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTable<*const MapI32UseCounterFeature, MapI32UseCounterFeature>> = rt::Const::new(MatcherBaseVTable::<*const MapI32UseCounterFeature, MapI32UseCounterFeature> { match_and_explain: Some(MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::match_and_explain_impl_matcher_interface_use_counter_feature), describe: Some(MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::describe_impl_use_counter_feature_map_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::get_describer_impl_use_counter_feature_map_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayloadUseCounterFeature::destroy_with_shared), _of: std::marker::PhantomData });

pub static V_TABLE_F32_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<f32>> =
    rt::Const::new(MatcherBaseVTable::<f32, f32> {
        match_and_explain: Some(<MatcherBase<f32>>::match_and_explain_impl_plain_f32),
        describe: Some(<MatcherBase<f32>>::describe_impl_f32_eq_matcher_value_policy),
        get_describer: Some(<MatcherBase<f32>>::get_describer_impl_f32_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_F32_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTable<f32>> =
    rt::Const::new(MatcherBaseVTable::<f32, f32> {
        match_and_explain: Some(<MatcherBase<f32>>::match_and_explain_impl_matcher_interface_f32),
        describe: Some(<MatcherBase<f32>>::describe_impl_f32_matcher_interface_ptr_value_policy),
        get_describer: Some(<MatcherBase<f32>>::get_describer_impl_f32_matcher_interface_ptr_value_policy),
        shared_destroy: Some(SharedPayloadF32::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_NODE_INPUTS: rt::Const<MatcherBaseVTable<*const NodeInputs, NodeInputs>> =
    rt::Const::new(MatcherBaseVTable::<*const NodeInputs, NodeInputs> {
        match_and_explain: Some(
            MatcherBase::<*const NodeInputs, NodeInputs>::match_and_explain_impl_matcher_interface_node_inputs,
        ),
        describe: Some(MatcherBase::<*const NodeInputs, NodeInputs>::describe_impl_node_inputs),
        get_describer: Some(MatcherBase::<*const NodeInputs, NodeInputs>::get_describer_impl_node_inputs),
        shared_destroy: Some(SharedPayloadNodeInputs::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_CALL_DESCRIPTOR: rt::Const<MatcherBaseVTable<*const CallDescriptor>> =
    rt::Const::new(MatcherBaseVTable::<*const CallDescriptor, *const CallDescriptor> {
        match_and_explain: Some(<MatcherBase<*const CallDescriptor>>::match_and_explain_impl_call_descriptor),
        describe: Some(<MatcherBase<*const CallDescriptor>>::describe_impl_anything_matcher),
        get_describer: Some(<MatcherBase<*const CallDescriptor>>::get_describer_impl_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE_PTR_TUPLE_4: rt::Const<MatcherBaseVTable<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>> = rt::Const::new(MatcherBaseVTable::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal> { match_and_explain: Some(MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::match_and_explain_impl_isolate_ptr_tuple), describe: Some(MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::describe_impl_anything_matcher), get_describer: Some(MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::get_describer_impl_anything_matcher), shared_destroy: None, _of: std::marker::PhantomData });

pub static V_TABLE_ANYTHING_MATCHER_GC_CONFIG_TUPLE: rt::Const<MatcherBaseVTableGCConfig> =
    rt::Const::new(MatcherBaseVTableGCConfig {
        match_and_explain: Some(MatcherBaseGCConfig::match_and_explain_impl_gc_config_tuple),
        describe: Some(MatcherBaseGCConfig::describe_impl_anything_matcher),
        get_describer: Some(MatcherBaseGCConfig::get_describer_impl_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_I32_EQ_MATCHER_VALUE_POLICY: rt::Const<MatcherBaseVTable<i32>> =
    rt::Const::new(MatcherBaseVTable::<i32, i32> {
        match_and_explain: Some(<MatcherBase<i32>>::match_and_explain_impl_plain_i32),
        describe: Some(<MatcherBase<i32>>::describe_impl_i32_eq_matcher_value_policy),
        get_describer: Some(<MatcherBase<i32>>::get_describer_impl_i32_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_INT_PTR_T_T_NODE_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTableIntPtrT> =
    rt::Const::new(MatcherBaseVTableIntPtrT {
        match_and_explain: Some(MatcherBaseIntPtrT::match_and_explain_impl_matcher_interface_int_ptr_t),
        describe: Some(MatcherBaseIntPtrT::describe_impl_int_ptr_t_t_node_matcher_interface_ptr_value_policy),
        get_describer: Some(MatcherBaseIntPtrT::get_describer_impl_int_ptr_t_t_node_matcher_interface_ptr_value_policy),
        shared_destroy: Some(SharedPayload::<UniquePtrIntPtrT>::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_F64_MATCHER_INTERFACE_PTR_VALUE_POLICY_3: rt::Const<MatcherBaseVTable<*const f64, f64>> =
    rt::Const::new(MatcherBaseVTable::<*const f64, f64> {
        match_and_explain: Some(MatcherBase::<*const f64, f64>::match_and_explain_impl_matcher_interface_f64),
        describe: Some(MatcherBase::<*const f64, f64>::describe_impl_f64_matcher_interface_ptr_value_policy),
        get_describer: Some(MatcherBase::<*const f64, f64>::get_describer_impl_f64_matcher_interface_ptr_value_policy),
        shared_destroy: Some(SharedPayloadF64::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_F64_EQ_MATCHER_VALUE_POLICY_2: rt::Const<MatcherBaseVTable<*const f64, f64>> =
    rt::Const::new(MatcherBaseVTable::<*const f64, f64> {
        match_and_explain: Some(MatcherBase::<*const f64, f64>::match_and_explain_impl_plain_f64),
        describe: Some(MatcherBase::<*const f64, f64>::describe_impl_f64_eq_matcher_value_policy),
        get_describer: Some(MatcherBase::<*const f64, f64>::get_describer_impl_f64_eq_matcher_value_policy),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_UINT32_T_T_NODE_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTableUint32T> =
    rt::Const::new(MatcherBaseVTableUint32T {
        match_and_explain: Some(MatcherBaseUint32T::match_and_explain_impl_matcher_interface_uint32_t),
        describe: Some(MatcherBaseUint32T::describe_impl_uint32_t_t_node_matcher_interface_ptr_value_policy),
        get_describer: Some(MatcherBaseUint32T::get_describer_impl_uint32_t_t_node_matcher_interface_ptr_value_policy),
        shared_destroy: Some(SharedPayload::<UniquePtrUint32T>::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_NUMBER_OPERATION_HINT: rt::Const<MatcherBaseVTable<NumberOperationHint>> =
    rt::Const::new(MatcherBaseVTable::<NumberOperationHint, NumberOperationHint> {
        match_and_explain: Some(<MatcherBase<NumberOperationHint>>::match_and_explain_impl_plain_number_operation_hint),
        describe: Some(<MatcherBase<NumberOperationHint>>::describe_impl_number_operation_hint),
        get_describer: Some(<MatcherBase<NumberOperationHint>>::get_describer_impl_number_operation_hint),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_F64: rt::Const<MatcherBaseVTableF64> = rt::Const::new(MatcherBaseVTableF64 {
    match_and_explain: Some(MatcherBaseF64::match_and_explain_impl_f64),
    describe: Some(MatcherBaseF64::describe_impl_anything_matcher),
    get_describer: Some(MatcherBaseF64::get_describer_impl_anything_matcher),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_I32_SPAN_MATCHER_INTERFACE_PTR_VALUE_POLICY_2: rt::Const<MatcherBaseVTableI32Span> =
    rt::Const::new(MatcherBaseVTableI32Span {
        match_and_explain: Some(
            MatcherBaseI32Span::match_and_explain_impl_matcher_interface_i32_span_matcher_interface_ptr_value_policy,
        ),
        describe: Some(MatcherBaseI32Span::describe_impl_i32_span_matcher_interface_ptr_value_policy),
        get_describer: Some(MatcherBaseI32Span::get_describer_impl_i32_span_matcher_interface_ptr_value_policy),
        shared_destroy: Some(SharedPayload::<ConstUniquePtr<MatcherInterfaceI32>>::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_U8_VECTOR_MATCHER_INTERFACE_PTR_VALUE_POLICY: rt::Const<MatcherBaseVTable<*const VectorWasmType, VectorWasmType>> = rt::Const::new(MatcherBaseVTable::<*const VectorWasmType, VectorWasmType> { match_and_explain: Some(MatcherBase::<*const VectorWasmType, VectorWasmType>::match_and_explain_impl_matcher_interface_u8), describe: Some(MatcherBase::<*const VectorWasmType, VectorWasmType>::describe_impl_u8_vector_matcher_interface_ptr_value_policy), get_describer: Some(MatcherBase::<*const VectorWasmType, VectorWasmType>::get_describer_impl_u8_vector_matcher_interface_ptr_value_policy), shared_destroy: Some(SharedPayloadU8::destroy_with_shared), _of: std::marker::PhantomData });

/// An internal class for implementing Matcher<T>, which will derive
/// from it.  We put functionalities common to all Matcher<T>
/// specializations here to avoid code duplication.
pub static MATCHER_BASE_I8_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const *mut i8, *mut i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const *mut i8, *mut i8> {
            destroy: MatcherBase::<*const *mut i8, *mut i8>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const *mut i8, *mut i8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const *mut i8, *mut i8>::describe_to,
            describe_negation_to: MatcherBase::<*const *mut i8, *mut i8>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const EmbedderStackState, EmbedderStackState>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const EmbedderStackState, EmbedderStackState> {
        destroy: MatcherBase::<*const EmbedderStackState, EmbedderStackState>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const EmbedderStackState, EmbedderStackState>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const EmbedderStackState, EmbedderStackState>::describe_to,
        describe_negation_to: MatcherBase::<*const EmbedderStackState, EmbedderStackState>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_F64_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const f64, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const f64, f64> {
            destroy: MatcherBase::<*const f64, f64>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const f64, f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const f64, f64>::describe_to,
            describe_negation_to: MatcherBase::<*const f64, f64>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_I32_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const i32, i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const i32, i32> {
            destroy: MatcherBase::<*const i32, i32>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const i32, i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const i32, i32>::describe_to,
            describe_negation_to: MatcherBase::<*const i32, i32>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_USE_COUNTER_FEATURE_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const MapI32UseCounterFeature, MapI32UseCounterFeature>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const MapI32UseCounterFeature, MapI32UseCounterFeature> {
        destroy: MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::describe_to,
        describe_negation_to:
            MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_USE_COUNTER_FEATURE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableUseCounterFeature>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableUseCounterFeature {
            destroy: MatcherBaseUseCounterFeature::destroy,
            delete: |p0| unsafe {
                MatcherBaseUseCounterFeature::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseUseCounterFeature::describe_to,
            describe_negation_to: MatcherBaseUseCounterFeature::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_I32_SPAN_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableI32Span>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableI32Span {
            destroy: MatcherBaseI32Span::destroy,
            delete: |p0| unsafe {
                MatcherBaseI32Span::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseI32Span::describe_to,
            describe_negation_to: MatcherBaseI32Span::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_I32_SPAN_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableI32Span_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableI32Span_2 {
            destroy: MatcherBaseI32Span_2::destroy,
            delete: |p0| unsafe {
                MatcherBaseI32Span_2::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseI32Span_2::describe_to,
            describe_negation_to: MatcherBaseI32Span_2::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const tuple_5, tuple_5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const tuple_5, tuple_5> {
            destroy: MatcherBase::<*const tuple_5, tuple_5>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const tuple_5, tuple_5>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const tuple_5, tuple_5>::describe_to,
            describe_negation_to: MatcherBase::<*const tuple_5, tuple_5>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_EMBEDDER_STACK_STATE_3_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableEmbedderStackState>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableEmbedderStackState {
            destroy: MatcherBaseEmbedderStackState::destroy,
            delete: |p0| unsafe {
                MatcherBaseEmbedderStackState::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseEmbedderStackState::describe_to,
            describe_negation_to: MatcherBaseEmbedderStackState::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_GC_CONFIG_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableGCConfig>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableGCConfig {
            destroy: MatcherBaseGCConfig::destroy,
            delete: |p0| unsafe {
                MatcherBaseGCConfig::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseGCConfig::describe_to,
            describe_negation_to: MatcherBaseGCConfig::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_F64_3_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableF64>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtableF64 {
        destroy: MatcherBaseF64::destroy,
        delete: |p0| unsafe {
            MatcherBaseF64::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBaseF64::describe_to,
        describe_negation_to: MatcherBaseF64::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_IDLE_TASK_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableIdleTask>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableIdleTask {
            destroy: MatcherBaseIdleTask::destroy,
            delete: |p0| unsafe {
                MatcherBaseIdleTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseIdleTask::describe_to,
            describe_negation_to: MatcherBaseIdleTask::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_TASK_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableTask>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtableTask {
        destroy: MatcherBaseTask::destroy,
        delete: |p0| unsafe {
            MatcherBaseTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBaseTask::describe_to,
        describe_negation_to: MatcherBaseTask::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_TASK_UNIQUE_PTR_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const TupleF64Task, TupleF64Task>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const TupleF64Task, TupleF64Task> {
        destroy: MatcherBase::<*const TupleF64Task, TupleF64Task>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const TupleF64Task, TupleF64Task>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TupleF64Task, TupleF64Task>::describe_to,
        describe_negation_to: MatcherBase::<*const TupleF64Task, TupleF64Task>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_USIZE_3_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableUsize>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableUsize {
            destroy: MatcherBaseUsize::destroy,
            delete: |p0| unsafe {
                MatcherBaseUsize::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseUsize::describe_to,
            describe_negation_to: MatcherBaseUsize::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_ISOLATE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableIsolate>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableIsolate {
            destroy: MatcherBaseIsolate::destroy,
            delete: |p0| unsafe {
                MatcherBaseIsolate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseIsolate::describe_to,
            describe_negation_to: MatcherBaseIsolate::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_ISOLATE_PTR_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const TupleObjectLocal, TupleObjectLocal>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const TupleObjectLocal, TupleObjectLocal> {
        destroy: MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::describe_to,
        describe_negation_to: MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_ISOLATE_PTR_TUPLE_2_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal> {
        destroy: MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::describe_to,
        describe_negation_to:
            MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_ISOLATE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableIsolate_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableIsolate_2 {
            destroy: MatcherBaseIsolate_2::destroy,
            delete: |p0| unsafe {
                MatcherBaseIsolate_2::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseIsolate_2::describe_to,
            describe_negation_to: MatcherBaseIsolate_2::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_FN_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const TupleFn, TupleFn>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const TupleFn, TupleFn> {
            destroy: MatcherBase::<*const TupleFn, TupleFn>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const TupleFn, TupleFn>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const TupleFn, TupleFn>::describe_to,
            describe_negation_to: MatcherBase::<*const TupleFn, TupleFn>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_PTR_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const TupleNodePtrNodeU32, TupleNodePtrNodeU32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const TupleNodePtrNodeU32, TupleNodePtrNodeU32> {
        destroy: MatcherBase::<*const TupleNodePtrNodeU32, TupleNodePtrNodeU32>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const TupleNodePtrNodeU32, TupleNodePtrNodeU32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TupleNodePtrNodeU32, TupleNodePtrNodeU32>::describe_to,
        describe_negation_to: MatcherBase::<*const TupleNodePtrNodeU32, TupleNodePtrNodeU32>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_NODE_PTR_TUPLE_2_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3> {
        destroy: MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::describe_to,
        describe_negation_to:
            MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_NODE_PTR_TUPLE_3_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableNodePtrTuple>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableNodePtrTuple {
            destroy: MatcherBaseNodePtrTuple::destroy,
            delete: |p0| unsafe {
                MatcherBaseNodePtrTuple::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseNodePtrTuple::describe_to,
            describe_negation_to: MatcherBaseNodePtrTuple::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_PTR_TUPLE_4_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableNodePtrTuple_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableNodePtrTuple_2 {
            destroy: MatcherBaseNodePtrTuple_2::destroy,
            delete: |p0| unsafe {
                MatcherBaseNodePtrTuple_2::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseNodePtrTuple_2::describe_to,
            describe_negation_to: MatcherBaseNodePtrTuple_2::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_TASK_UNIQUE_PTR_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const UniquePtrTask, UniquePtrTask>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const UniquePtrTask, UniquePtrTask> {
        destroy: MatcherBase::<*const UniquePtrTask, UniquePtrTask>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const UniquePtrTask, UniquePtrTask>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const UniquePtrTask, UniquePtrTask>::describe_to,
        describe_negation_to: MatcherBase::<*const UniquePtrTask, UniquePtrTask>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_STRING_UNORDERED_SET_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const UnorderedSetString, UnorderedSetString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const UnorderedSetString, UnorderedSetString> {
        destroy: MatcherBase::<*const UnorderedSetString, UnorderedSetString>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const UnorderedSetString, UnorderedSetString>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const UnorderedSetString, UnorderedSetString>::describe_to,
        describe_negation_to: MatcherBase::<*const UnorderedSetString, UnorderedSetString>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_I32_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const VectorI32Allocator, VectorI32Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const VectorI32Allocator, VectorI32Allocator> {
        destroy: MatcherBase::<*const VectorI32Allocator, VectorI32Allocator>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const VectorI32Allocator, VectorI32Allocator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const VectorI32Allocator, VectorI32Allocator>::describe_to,
        describe_negation_to: MatcherBase::<*const VectorI32Allocator, VectorI32Allocator>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_STRING_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const VectorStringAllocator, VectorStringAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const VectorStringAllocator, VectorStringAllocator> {
        destroy: MatcherBase::<*const VectorStringAllocator, VectorStringAllocator>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const VectorStringAllocator, VectorStringAllocator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const VectorStringAllocator, VectorStringAllocator>::describe_to,
        describe_negation_to: MatcherBase::<*const VectorStringAllocator, VectorStringAllocator>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_U8_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const VectorWasmType, VectorWasmType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const VectorWasmType, VectorWasmType> {
        destroy: MatcherBase::<*const VectorWasmType, VectorWasmType>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const VectorWasmType, VectorWasmType>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const VectorWasmType, VectorWasmType>::describe_to,
        describe_negation_to: MatcherBase::<*const VectorWasmType, VectorWasmType>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_U16_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const VectorU16Allocator, VectorU16Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const VectorU16Allocator, VectorU16Allocator> {
        destroy: MatcherBase::<*const VectorU16Allocator, VectorU16Allocator>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const VectorU16Allocator, VectorU16Allocator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const VectorU16Allocator, VectorU16Allocator>::describe_to,
        describe_negation_to: MatcherBase::<*const VectorU16Allocator, VectorU16Allocator>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_U8_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const u8, u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const u8, u8> {
            destroy: MatcherBase::<*const u8, u8>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const u8, u8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const u8, u8>::describe_to,
            describe_negation_to: MatcherBase::<*const u8, u8>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_U32_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const u32, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const u32, u32> {
            destroy: MatcherBase::<*const u32, u32>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const u32, u32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const u32, u32>::describe_to,
            describe_negation_to: MatcherBase::<*const u32, u32>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_U32_ARRAY_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableU32Array>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableU32Array {
            destroy: MatcherBaseU32Array::destroy,
            delete: |p0| unsafe {
                MatcherBaseU32Array::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseU32Array::describe_to,
            describe_negation_to: MatcherBaseU32Array::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_USIZE_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const usize, usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const usize, usize> {
            destroy: MatcherBase::<*const usize, usize>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const usize, usize>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const usize, usize>::describe_to,
            describe_negation_to: MatcherBase::<*const usize, usize>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_U16_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const u16, u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const u16, u16> {
            destroy: MatcherBase::<*const u16, u16>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const u16, u16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const u16, u16>::describe_to,
            describe_negation_to: MatcherBase::<*const u16, u16>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_VALUE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableValue>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtableValue {
        destroy: MatcherBaseValue::destroy,
        delete: |p0| unsafe {
            MatcherBaseValue::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBaseValue::describe_to,
        describe_negation_to: MatcherBaseValue::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_SOURCE_LOCATION_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const SourceLocation, SourceLocation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const SourceLocation, SourceLocation> {
        destroy: MatcherBase::<*const SourceLocation, SourceLocation>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const SourceLocation, SourceLocation>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const SourceLocation, SourceLocation>::describe_to,
        describe_negation_to: MatcherBase::<*const SourceLocation, SourceLocation>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_I32_VECTOR_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableI32Vector>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableI32Vector {
            destroy: MatcherBaseI32Vector::destroy,
            delete: |p0| unsafe {
                MatcherBaseI32Vector::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseI32Vector::describe_to,
            describe_negation_to: MatcherBaseI32Vector::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_I32_VECTOR_3_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableI32Vector_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableI32Vector_2 {
            destroy: MatcherBaseI32Vector_2::destroy,
            delete: |p0| unsafe {
                MatcherBaseI32Vector_2::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseI32Vector_2::describe_to,
            describe_negation_to: MatcherBaseI32Vector_2::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_CONTEXT_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableContext>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableContext {
            destroy: MatcherBaseContext::destroy,
            delete: |p0| unsafe {
                MatcherBaseContext::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseContext::describe_to,
            describe_negation_to: MatcherBaseContext::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_INT32_T_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableInt32T>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableInt32T {
            destroy: MatcherBaseInt32T::destroy,
            delete: |p0| unsafe {
                MatcherBaseInt32T::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseInt32T::describe_to,
            describe_negation_to: MatcherBaseInt32T::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_INT_PTR_T_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableIntPtrT>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableIntPtrT {
            destroy: MatcherBaseIntPtrT::destroy,
            delete: |p0| unsafe {
                MatcherBaseIntPtrT::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseIntPtrT::describe_to,
            describe_negation_to: MatcherBaseIntPtrT::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_OBJECT_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableObject>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableObject {
            destroy: MatcherBaseObject::destroy,
            delete: |p0| unsafe {
                MatcherBaseObject::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseObject::describe_to,
            describe_negation_to: MatcherBaseObject::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_SMI_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableSmi>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtableSmi {
        destroy: MatcherBaseSmi::destroy,
        delete: |p0| unsafe {
            MatcherBaseSmi::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBaseSmi::describe_to,
        describe_negation_to: MatcherBaseSmi::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_UINT32_T_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableUint32T>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableUint32T {
            destroy: MatcherBaseUint32T::destroy,
            delete: |p0| unsafe {
                MatcherBaseUint32T::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseUint32T::describe_to,
            describe_negation_to: MatcherBaseUint32T::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_UINT_PTR_T_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableUintPtrT>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableUintPtrT {
            destroy: MatcherBaseUintPtrT::destroy,
            delete: |p0| unsafe {
                MatcherBaseUintPtrT::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseUintPtrT::describe_to,
            describe_negation_to: MatcherBaseUintPtrT::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_TRY_ABORT_RESULT_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const TryAbortResult, TryAbortResult>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const TryAbortResult, TryAbortResult> {
        destroy: MatcherBase::<*const TryAbortResult, TryAbortResult>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const TryAbortResult, TryAbortResult>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_to,
        describe_negation_to: MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_BASIC_BLOCK_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableBasicBlock>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableBasicBlock {
            destroy: MatcherBaseBasicBlock::destroy,
            delete: |p0| unsafe {
                MatcherBaseBasicBlock::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseBasicBlock::describe_to,
            describe_negation_to: MatcherBaseBasicBlock::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_PTR_ZONE_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableNodePtrZoneVector>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableNodePtrZoneVector {
            destroy: MatcherBaseNodePtrZoneVector::destroy,
            delete: |p0| unsafe {
                MatcherBaseNodePtrZoneVector::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseNodePtrZoneVector::describe_to,
            describe_negation_to: MatcherBaseNodePtrZoneVector::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_BASIC_BLOCK_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const BasicBlock, BasicBlock>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const BasicBlock, BasicBlock> {
            destroy: MatcherBase::<*const BasicBlock, BasicBlock>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const BasicBlock, BasicBlock>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const BasicBlock, BasicBlock>::describe_to,
            describe_negation_to: MatcherBase::<*const BasicBlock, BasicBlock>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_CALL_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const CallDescriptor>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const CallDescriptor, *const CallDescriptor> {
            destroy: <MatcherBase<*const CallDescriptor>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<*const CallDescriptor>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<*const CallDescriptor>>::describe_to,
            describe_negation_to: <MatcherBase<*const CallDescriptor>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_INPUTS_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const NodeInputs, NodeInputs>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const NodeInputs, NodeInputs> {
            destroy: MatcherBase::<*const NodeInputs, NodeInputs>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const NodeInputs, NodeInputs>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const NodeInputs, NodeInputs>::describe_to,
            describe_negation_to: MatcherBase::<*const NodeInputs, NodeInputs>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_USES_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const NodeUses, NodeUses>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const NodeUses, NodeUses> {
            destroy: MatcherBase::<*const NodeUses, NodeUses>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const NodeUses, NodeUses>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const NodeUses, NodeUses>::describe_to,
            describe_negation_to: MatcherBase::<*const NodeUses, NodeUses>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_U32_BIT_MASK_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableU32BitMask>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableU32BitMask {
            destroy: MatcherBaseU32BitMask::destroy,
            delete: |p0| unsafe {
                MatcherBaseU32BitMask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseU32BitMask::describe_to,
            describe_negation_to: MatcherBaseU32BitMask::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_USIZE_BIT_MASK_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const BitMaskUsize, BitMaskUsize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const BitMaskUsize, BitMaskUsize> {
        destroy: MatcherBase::<*const BitMaskUsize, BitMaskUsize>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const BitMaskUsize, BitMaskUsize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const BitMaskUsize, BitMaskUsize>::describe_to,
        describe_negation_to: MatcherBase::<*const BitMaskUsize, BitMaskUsize>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_STATUS_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const Status, Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const Status, Status> {
            destroy: MatcherBase::<*const Status, Status>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const Status, Status>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const Status, Status>::describe_to,
            describe_negation_to: MatcherBase::<*const Status, Status>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_EMBEDDER_STACK_STATE_2_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<EmbedderStackState>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<EmbedderStackState, EmbedderStackState> {
            destroy: <MatcherBase<EmbedderStackState>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<EmbedderStackState>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<EmbedderStackState>>::describe_to,
            describe_negation_to: <MatcherBase<EmbedderStackState>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_GC_CONFIG_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<GCConfig>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<GCConfig, GCConfig> {
            destroy: <MatcherBase<GCConfig>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<GCConfig>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<GCConfig>>::describe_to,
            describe_negation_to: <MatcherBase<GCConfig>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_F64_2_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<f64, f64> {
        destroy: <MatcherBase<f64>>::destroy,
        delete: |p0| unsafe {
            <MatcherBase<f64>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<f64>>::describe_to,
        describe_negation_to: <MatcherBase<f64>>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_F32_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<f32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<f32, f32> {
        destroy: <MatcherBase<f32>>::destroy,
        delete: |p0| unsafe {
            <MatcherBase<f32>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<f32>>::describe_to,
        describe_negation_to: <MatcherBase<f32>>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_I32_2_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<i32, i32> {
        destroy: <MatcherBase<i32>>::destroy,
        delete: |p0| unsafe {
            <MatcherBase<i32>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<i32>>::describe_to,
        describe_negation_to: <MatcherBase<i32>>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_ISIZE_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<isize, isize> {
        destroy: <MatcherBase<isize>>::destroy,
        delete: |p0| unsafe {
            <MatcherBase<isize>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<isize>>::describe_to,
        describe_negation_to: <MatcherBase<isize>>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_IDLE_TASK_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<UniquePtrIdleTask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<UniquePtrIdleTask, UniquePtrIdleTask> {
            destroy: <MatcherBase<UniquePtrIdleTask>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<UniquePtrIdleTask>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<UniquePtrIdleTask>>::describe_to,
            describe_negation_to: <MatcherBase<UniquePtrIdleTask>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_TASK_UNIQUE_PTR_TASK_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<UniquePtrTask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<UniquePtrTask, UniquePtrTask> {
            destroy: <MatcherBase<UniquePtrTask>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<UniquePtrTask>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<UniquePtrTask>>::describe_to,
            describe_negation_to: <MatcherBase<UniquePtrTask>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_U32_2_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<u32, u32> {
        destroy: <MatcherBase<u32>>::destroy,
        delete: |p0| unsafe {
            <MatcherBase<u32>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<u32>>::describe_to,
        describe_negation_to: <MatcherBase<u32>>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_USIZE_2_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<usize, usize> {
        destroy: <MatcherBase<usize>>::destroy,
        delete: |p0| unsafe {
            <MatcherBase<usize>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<usize>>::describe_to,
        describe_negation_to: <MatcherBase<usize>>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_ISOLATE_PTR_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*mut Isolate>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*mut Isolate, *mut Isolate> {
            destroy: <MatcherBase<*mut Isolate>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<*mut Isolate>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<*mut Isolate>>::describe_to,
            describe_negation_to: <MatcherBase<*mut Isolate>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_OBJECT_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<Local<v8_object::Object>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<Local<v8_object::Object>, Local<v8_object::Object>> {
            destroy: <MatcherBase<Local<v8_object::Object>>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<Local<v8_object::Object>>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<Local<v8_object::Object>>>::describe_to,
            describe_negation_to: <MatcherBase<Local<v8_object::Object>>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<Local<SharedArrayBuffer>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>> {
            destroy: <MatcherBase<Local<SharedArrayBuffer>>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<Local<SharedArrayBuffer>>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<Local<SharedArrayBuffer>>>::describe_to,
            describe_negation_to: <MatcherBase<Local<SharedArrayBuffer>>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_FN_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableFn>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtableFn {
        destroy: MatcherBaseFn::destroy,
        delete: |p0| unsafe {
            MatcherBaseFn::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBaseFn::describe_to,
        describe_negation_to: MatcherBaseFn::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<ExternalReference>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<ExternalReference, ExternalReference> {
            destroy: <MatcherBase<ExternalReference>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<ExternalReference>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<ExternalReference>>::describe_to,
            describe_negation_to: <MatcherBase<ExternalReference>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_HEAP_OBJECT_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<Handle<HeapObject>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<Handle<HeapObject>, Handle<HeapObject>> {
            destroy: <MatcherBase<Handle<HeapObject>>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<Handle<HeapObject>>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<Handle<HeapObject>>>::describe_to,
            describe_negation_to: <MatcherBase<Handle<HeapObject>>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<MachineRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<MachineRepresentation, MachineRepresentation> {
            destroy: <MatcherBase<MachineRepresentation>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<MachineRepresentation>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<MachineRepresentation>>::describe_to,
            describe_negation_to: <MatcherBase<MachineRepresentation>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_MACHINE_TYPE_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<MachineType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<MachineType, MachineType> {
            destroy: <MatcherBase<MachineType>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<MachineType>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<MachineType>>::describe_to,
            describe_negation_to: <MatcherBase<MachineType>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<*const *mut BasicBlock, *mut BasicBlock>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<*const *mut BasicBlock, *mut BasicBlock> {
        destroy: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::destroy,
        delete: |p0| unsafe {
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::describe_to,
        describe_negation_to: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_CONTEXT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<ContextAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<ContextAccess, ContextAccess> {
            destroy: <MatcherBase<ContextAccess>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<ContextAccess>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<ContextAccess>>::describe_to,
            describe_negation_to: <MatcherBase<ContextAccess>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_ELEMENT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<ElementAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<ElementAccess, ElementAccess> {
            destroy: <MatcherBase<ElementAccess>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<ElementAccess>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<ElementAccess>>::describe_to,
            describe_negation_to: <MatcherBase<ElementAccess>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_FIELD_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<FieldAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<FieldAccess, FieldAccess> {
            destroy: <MatcherBase<FieldAccess>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<FieldAccess>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<FieldAccess>>::describe_to,
            describe_negation_to: <MatcherBase<FieldAccess>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_IF_VALUE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<IfValueParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<IfValueParameters, IfValueParameters> {
            destroy: <MatcherBase<IfValueParameters>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<IfValueParameters>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<IfValueParameters>>::describe_to,
            describe_negation_to: <MatcherBase<IfValueParameters>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_PTR_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*mut Node, *mut Node> {
            destroy: <MatcherBase<*mut Node>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<*mut Node>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<*mut Node>>::describe_to,
            describe_negation_to: <MatcherBase<*mut Node>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_PTR_2_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<*const *mut Node, *mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<*const *mut Node, *mut Node> {
            destroy: MatcherBase::<*const *mut Node, *mut Node>::destroy,
            delete: |p0| unsafe {
                MatcherBase::<*const *mut Node, *mut Node>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const *mut Node, *mut Node>::describe_to,
            describe_negation_to: MatcherBase::<*const *mut Node, *mut Node>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<NumberOperationHint>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<NumberOperationHint, NumberOperationHint> {
            destroy: <MatcherBase<NumberOperationHint>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<NumberOperationHint>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<NumberOperationHint>>::describe_to,
            describe_negation_to: <MatcherBase<NumberOperationHint>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_OBJECT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<ObjectAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<ObjectAccess, ObjectAccess> {
            destroy: <MatcherBase<ObjectAccess>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<ObjectAccess>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<ObjectAccess>>::describe_to,
            describe_negation_to: <MatcherBase<ObjectAccess>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_STACK_SLOT_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_2<StackSlotRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_2::<StackSlotRepresentation, StackSlotRepresentation> {
        destroy: <MatcherBase<StackSlotRepresentation>>::destroy,
        delete: |p0| unsafe {
            <MatcherBase<StackSlotRepresentation>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<StackSlotRepresentation>>::describe_to,
        describe_negation_to: <MatcherBase<StackSlotRepresentation>>::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_STORE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<StoreRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<StoreRepresentation, StoreRepresentation> {
            destroy: <MatcherBase<StoreRepresentation>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<StoreRepresentation>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<StoreRepresentation>>::describe_to,
            describe_negation_to: <MatcherBase<StoreRepresentation>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_STATUS_2_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<Status, Status> {
            destroy: <MatcherBase<Status>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<Status>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<Status>>::describe_to,
            describe_negation_to: <MatcherBase<Status>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const *mut i8, *mut i8> {
    #[inline]
    pub unsafe fn destroy_i8(this: *mut Self) {
        MatcherBase::<*const *mut i8, *mut i8>::destroy(this as *mut MatcherBase<*const *mut i8, *mut i8>);
    }

    /// Constructs a matcher from its implementation.
    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const *mut i8>) {
        MatcherBase::<*const *mut i8, *mut i8>::construct(this as *mut MatcherBase<*const *mut i8, *mut i8>, impl_);
        (*this).base.base.vptr = &raw const MATCHER_I8_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const EmbedderStackState, EmbedderStackState> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const EmbedderStackState, EmbedderStackState>::new_copy(
                p1 as *const MatcherBase<*const EmbedderStackState, EmbedderStackState>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_EMBEDDER_STACK_STATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_embedder_stack_state(this: *mut Self) {
        MatcherBase::<*const EmbedderStackState, EmbedderStackState>::destroy(
            this as *mut MatcherBase<*const EmbedderStackState, EmbedderStackState>,
        );
    }

    /// NOLINT
    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<EmbedderStackState>) {
        MatcherBase::<*const EmbedderStackState, EmbedderStackState>::construct_from_m_embedder_stack_state(
            this as *mut MatcherBase<*const EmbedderStackState, EmbedderStackState>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_EMBEDDER_STACK_STATE_VTABLE.0.0.slots as *const rt::Table;
    }

    /// Implicit constructor here allows people to write
    /// EXPECT_CALL(foo, bar(5)) instead of EXPECT_CALL(foo, bar(Eq(5))) sometimes
    /// NOLINT
    /// Constructs a Matcher<T> from a 'value' of type T. The constructed
    /// matcher matches any value that's equal to 'value'.
    pub unsafe fn construct_from_value(this: *mut Self, value: EmbedderStackState) {
        *(this as *mut MatcherBase<*const EmbedderStackState, EmbedderStackState>) =
            MatcherBase::<*const EmbedderStackState, EmbedderStackState>::new();
        (*this).base.base.vptr = &raw const MATCHER_EMBEDDER_STACK_STATE_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<EmbedderStackState>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<EmbedderStackState>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<*const f64, f64> {
    #[inline]
    pub unsafe fn destroy_f64(this: *mut Self) {
        MatcherBase::<*const f64, f64>::destroy(this as *mut MatcherBase<*const f64, f64>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const f64>) {
        MatcherBase::<*const f64, f64>::construct(this as *mut MatcherBase<*const f64, f64>, impl_);
        (*this).base.base.vptr = &raw const MATCHER_F64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<f64>) {
        MatcherBase::<*const f64, f64>::construct_from_m_f64(this as *mut MatcherBase<*const f64, f64>, m);
        (*this).base.base.vptr = &raw const MATCHER_F64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: f64) {
        *(this as *mut MatcherBase<*const f64, f64>) = MatcherBase::<*const f64, f64>::new();
        (*this).base.base.vptr = &raw const MATCHER_F64_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<f64>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<f64>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<*const i32, i32> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const i32, i32>::new_copy(p1 as *const MatcherBase<*const i32, i32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_I32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const i32, i32>::new_move(p1 as *mut MatcherBase<*const i32, i32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_I32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        MatcherBase::<*const i32, i32>::destroy(this as *mut MatcherBase<*const i32, i32>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const i32>) {
        MatcherBase::<*const i32, i32>::construct(this as *mut MatcherBase<*const i32, i32>, impl_);
        (*this).base.base.vptr = &raw const MATCHER_I32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<i32>) {
        MatcherBase::<*const i32, i32>::construct_from_m_i32(this as *mut MatcherBase<*const i32, i32>, m);
        (*this).base.base.vptr = &raw const MATCHER_I32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: i32) {
        *(this as *mut MatcherBase<*const i32, i32>) = MatcherBase::<*const i32, i32>::new();
        (*this).base.base.vptr = &raw const MATCHER_I32_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<i32>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<i32>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature> {
    #[inline]
    pub unsafe fn destroy_use_counter_feature_map(this: *mut Self) {
        MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::destroy(
            this as *mut MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const MapI32UseCounterFeature>) {
        MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::construct(
            this as *mut MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
            impl_,
        );
        (*this).base.base.vptr = &raw const MATCHER_USE_COUNTER_FEATURE_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherUseCounterFeature {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBaseUseCounterFeature::new_move(p1 as *mut MatcherBaseUseCounterFeature),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_USE_COUNTER_FEATURE_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_use_counter_feature_pair(this: *mut Self) {
        MatcherBaseUseCounterFeature::destroy(this as *mut MatcherBaseUseCounterFeature);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcherUseCounterFeature) {
        MatcherBaseUseCounterFeature::construct_from_m_use_counter_feature(
            this as *mut MatcherBaseUseCounterFeature,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_USE_COUNTER_FEATURE_2_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: pair<UseCounterFeature, i32>) {
        *(this as *mut MatcherBaseUseCounterFeature) = MatcherBaseUseCounterFeature::new();
        (*this).base.base.vptr = &raw const MATCHER_USE_COUNTER_FEATURE_2_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcherUseCounterFeature);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<pair<UseCounterFeature, i32>>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl MatcherI32Span {
    #[inline]
    pub unsafe fn destroy_i32_span(this: *mut Self) { MatcherBaseI32Span::destroy(this as *mut MatcherBaseI32Span); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceI32) {
        MatcherBaseI32Span::construct(this as *mut MatcherBaseI32Span, impl_);
        (*this).base.base.vptr = &raw const MATCHER_I32_SPAN_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherI32Span_2 {
    #[inline]
    pub unsafe fn destroy_i32_span(this: *mut Self) {
        MatcherBaseI32Span_2::destroy(this as *mut MatcherBaseI32Span_2);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const span<i32>>) {
        MatcherBaseI32Span_2::construct(this as *mut MatcherBaseI32Span_2, impl_);
        (*this).base.base.vptr = &raw const MATCHER_I32_SPAN_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const tuple_5, tuple_5> {
    #[inline]
    pub unsafe fn destroy_tuple(this: *mut Self) {
        MatcherBase::<*const tuple_5, tuple_5>::destroy(this as *mut MatcherBase<*const tuple_5, tuple_5>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBase::<*const tuple_5, tuple_5>::construct_from_m_tuple(
            this as *mut MatcherBase<*const tuple_5, tuple_5>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_TUPLE_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherGCConfig {
    #[inline]
    pub unsafe fn destroy_gc_config_tuple(this: *mut Self) {
        MatcherBaseGCConfig::destroy(this as *mut MatcherBaseGCConfig);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBaseGCConfig::construct_from_m_gc_config_tuple(this as *mut MatcherBaseGCConfig, m);
        (*this).base.base.vptr = &raw const MATCHER_GC_CONFIG_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherF64 {
    #[inline]
    pub unsafe fn destroy_f64_tuple(this: *mut Self) { MatcherBaseF64::destroy(this as *mut MatcherBaseF64); }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBaseF64::construct_from_m_f64_tuple(this as *mut MatcherBaseF64, m);
        (*this).base.base.vptr = &raw const MATCHER_F64_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherTask {
    #[inline]
    pub unsafe fn destroy_task_unique_ptr_tuple(this: *mut Self) {
        MatcherBaseTask::destroy(this as *mut MatcherBaseTask);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBaseTask::construct_from_m_task_unique_ptr_tuple(this as *mut MatcherBaseTask, m);
        (*this).base.base.vptr = &raw const MATCHER_TASK_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherUsize {
    #[inline]
    pub unsafe fn destroy_usize_tuple(this: *mut Self) { MatcherBaseUsize::destroy(this as *mut MatcherBaseUsize); }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBaseUsize::construct_from_m_usize_tuple(this as *mut MatcherBaseUsize, m);
        (*this).base.base.vptr = &raw const MATCHER_USIZE_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherIsolate {
    #[inline]
    pub unsafe fn destroy_isolate_ptr_tuple(this: *mut Self) {
        MatcherBaseIsolate::destroy(this as *mut MatcherBaseIsolate);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBaseIsolate::construct_from_m_isolate(this as *mut MatcherBaseIsolate, m);
        (*this).base.base.vptr = &raw const MATCHER_ISOLATE_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const TupleObjectLocal, TupleObjectLocal> {
    #[inline]
    pub unsafe fn destroy_isolate_ptr_tuple(this: *mut Self) {
        MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::destroy(
            this as *mut MatcherBase<*const TupleObjectLocal, TupleObjectLocal>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::construct_from_m_isolate(
            this as *mut MatcherBase<*const TupleObjectLocal, TupleObjectLocal>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_ISOLATE_PTR_TUPLE_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal> {
    #[inline]
    pub unsafe fn destroy_isolate_ptr_tuple(this: *mut Self) {
        MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::destroy(
            this as *mut MatcherBase<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::construct_from_m_isolate(
            this as *mut MatcherBase<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_ISOLATE_PTR_TUPLE_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherIsolate_2 {
    #[inline]
    pub unsafe fn destroy_isolate_ptr_tuple(this: *mut Self) {
        MatcherBaseIsolate_2::destroy(this as *mut MatcherBaseIsolate_2);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBaseIsolate_2::construct_from_m_isolate(this as *mut MatcherBaseIsolate_2, m);
        (*this).base.base.vptr = &raw const MATCHER_ISOLATE_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3> {
    #[inline]
    pub unsafe fn destroy_node_ptr_tuple(this: *mut Self) {
        MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::destroy(
            this as *mut MatcherBase<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::construct_from_m_node(
            this as *mut MatcherBase<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_NODE_PTR_TUPLE_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherNodePtrTuple {
    #[inline]
    pub unsafe fn destroy_node_ptr_tuple(this: *mut Self) {
        MatcherBaseNodePtrTuple::destroy(this as *mut MatcherBaseNodePtrTuple);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBaseNodePtrTuple::construct_from_m_node(this as *mut MatcherBaseNodePtrTuple, m);
        (*this).base.base.vptr = &raw const MATCHER_NODE_PTR_TUPLE_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherNodePtrTuple_2 {
    #[inline]
    pub unsafe fn destroy_node_ptr_tuple(this: *mut Self) {
        MatcherBaseNodePtrTuple_2::destroy(this as *mut MatcherBaseNodePtrTuple_2);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBaseNodePtrTuple_2::construct_from_m_node(this as *mut MatcherBaseNodePtrTuple_2, m);
        (*this).base.base.vptr = &raw const MATCHER_NODE_PTR_TUPLE_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const UniquePtrTask, UniquePtrTask> {
    #[inline]
    pub unsafe fn destroy_task_unique_ptr(this: *mut Self) {
        MatcherBase::<*const UniquePtrTask, UniquePtrTask>::destroy(
            this as *mut MatcherBase<*const UniquePtrTask, UniquePtrTask>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const UniquePtrTask>) {
        MatcherBase::<*const UniquePtrTask, UniquePtrTask>::construct(
            this as *mut MatcherBase<*const UniquePtrTask, UniquePtrTask>,
            impl_,
        );
        (*this).base.base.vptr = &raw const MATCHER_TASK_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const UnorderedSetString, UnorderedSetString> {
    #[inline]
    pub unsafe fn destroy_string_unordered_set(this: *mut Self) {
        MatcherBase::<*const UnorderedSetString, UnorderedSetString>::destroy(
            this as *mut MatcherBase<*const UnorderedSetString, UnorderedSetString>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const UnorderedSetString>) {
        MatcherBase::<*const UnorderedSetString, UnorderedSetString>::construct(
            this as *mut MatcherBase<*const UnorderedSetString, UnorderedSetString>,
            impl_,
        );
        (*this).base.base.vptr = &raw const MATCHER_STRING_UNORDERED_SET_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const VectorI32Allocator, VectorI32Allocator> {
    #[inline]
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        MatcherBase::<*const VectorI32Allocator, VectorI32Allocator>::destroy(
            this as *mut MatcherBase<*const VectorI32Allocator, VectorI32Allocator>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const VectorI32Allocator>) {
        MatcherBase::<*const VectorI32Allocator, VectorI32Allocator>::construct(
            this as *mut MatcherBase<*const VectorI32Allocator, VectorI32Allocator>,
            impl_,
        );
        (*this).base.base.vptr = &raw const MATCHER_I32_VECTOR_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const VectorStringAllocator, VectorStringAllocator> {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        MatcherBase::<*const VectorStringAllocator, VectorStringAllocator>::destroy(
            this as *mut MatcherBase<*const VectorStringAllocator, VectorStringAllocator>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const VectorStringAllocator>) {
        MatcherBase::<*const VectorStringAllocator, VectorStringAllocator>::construct(
            this as *mut MatcherBase<*const VectorStringAllocator, VectorStringAllocator>,
            impl_,
        );
        (*this).base.base.vptr = &raw const MATCHER_STRING_VECTOR_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const VectorWasmType, VectorWasmType> {
    #[inline]
    pub unsafe fn destroy_u8_vector(this: *mut Self) {
        MatcherBase::<*const VectorWasmType, VectorWasmType>::destroy(
            this as *mut MatcherBase<*const VectorWasmType, VectorWasmType>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const VectorWasmType>) {
        MatcherBase::<*const VectorWasmType, VectorWasmType>::construct(
            this as *mut MatcherBase<*const VectorWasmType, VectorWasmType>,
            impl_,
        );
        (*this).base.base.vptr = &raw const MATCHER_U8_VECTOR_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const VectorU16Allocator, VectorU16Allocator> {
    #[inline]
    pub unsafe fn destroy_u16_vector(this: *mut Self) {
        MatcherBase::<*const VectorU16Allocator, VectorU16Allocator>::destroy(
            this as *mut MatcherBase<*const VectorU16Allocator, VectorU16Allocator>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const VectorU16Allocator>) {
        MatcherBase::<*const VectorU16Allocator, VectorU16Allocator>::construct(
            this as *mut MatcherBase<*const VectorU16Allocator, VectorU16Allocator>,
            impl_,
        );
        (*this).base.base.vptr = &raw const MATCHER_U16_VECTOR_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const u8, u8> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u8, u8>::new_copy(p1 as *const MatcherBase<*const u8, u8>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_U8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u8, u8>::new_move(p1 as *mut MatcherBase<*const u8, u8>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_U8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        MatcherBase::<*const u8, u8>::destroy(this as *mut MatcherBase<*const u8, u8>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<u8>) {
        MatcherBase::<*const u8, u8>::construct_from_m_u8(this as *mut MatcherBase<*const u8, u8>, m);
        (*this).base.base.vptr = &raw const MATCHER_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: u8) {
        *(this as *mut MatcherBase<*const u8, u8>) = MatcherBase::<*const u8, u8>::new();
        (*this).base.base.vptr = &raw const MATCHER_U8_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<u8>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<u8>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<*const u32, u32> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u32, u32>::new_copy(p1 as *const MatcherBase<*const u32, u32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_U32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u32, u32>::new_move(p1 as *mut MatcherBase<*const u32, u32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_U32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_u32(this: *mut Self) {
        MatcherBase::<*const u32, u32>::destroy(this as *mut MatcherBase<*const u32, u32>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<u32>) {
        MatcherBase::<*const u32, u32>::construct_from_m_u32(this as *mut MatcherBase<*const u32, u32>, m);
        (*this).base.base.vptr = &raw const MATCHER_U32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: u32) {
        *(this as *mut MatcherBase<*const u32, u32>) = MatcherBase::<*const u32, u32>::new();
        (*this).base.base.vptr = &raw const MATCHER_U32_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<u32>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<u32>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl MatcherU32Array {
    #[inline]
    pub unsafe fn destroy_u32_array(this: *mut Self) { MatcherBaseU32Array::destroy(this as *mut MatcherBaseU32Array); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const [u32; 4]>) {
        MatcherBaseU32Array::construct(this as *mut MatcherBaseU32Array, impl_);
        (*this).base.base.vptr = &raw const MATCHER_U32_ARRAY_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const usize, usize> {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        MatcherBase::<*const usize, usize>::destroy(this as *mut MatcherBase<*const usize, usize>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const EqMatcher<u32>) {
        MatcherBase::<*const usize, usize>::construct_from_m_usize(this as *mut MatcherBase<*const usize, usize>, m);
        (*this).base.base.vptr = &raw const MATCHER_USIZE_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const u16, u16> {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u16, u16>::new_move(p1 as *mut MatcherBase<*const u16, u16>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_U16_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_u16(this: *mut Self) {
        MatcherBase::<*const u16, u16>::destroy(this as *mut MatcherBase<*const u16, u16>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<u16>) {
        MatcherBase::<*const u16, u16>::construct_from_m_u16(this as *mut MatcherBase<*const u16, u16>, m);
        (*this).base.base.vptr = &raw const MATCHER_U16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: u16) {
        *(this as *mut MatcherBase<*const u16, u16>) = MatcherBase::<*const u16, u16>::new();
        (*this).base.base.vptr = &raw const MATCHER_U16_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<u16>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<u16>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl MatcherValue {
    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) { MatcherBaseValue::destroy(this as *mut MatcherBaseValue); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const Local<Value>>) {
        MatcherBaseValue::construct(this as *mut MatcherBaseValue, impl_);
        (*this).base.base.vptr = &raw const MATCHER_VALUE_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const SourceLocation, SourceLocation> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const SourceLocation, SourceLocation>::new_copy(
                p1 as *const MatcherBase<*const SourceLocation, SourceLocation>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_SOURCE_LOCATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const SourceLocation, SourceLocation>::new_move(
                p1 as *mut MatcherBase<*const SourceLocation, SourceLocation>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_SOURCE_LOCATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_source_location(this: *mut Self) {
        MatcherBase::<*const SourceLocation, SourceLocation>::destroy(
            this as *mut MatcherBase<*const SourceLocation, SourceLocation>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBase::<*const SourceLocation, SourceLocation>::construct_from_m_source_location(
            this as *mut MatcherBase<*const SourceLocation, SourceLocation>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_SOURCE_LOCATION_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherI32Vector {
    #[inline]
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        MatcherBaseI32Vector::destroy(this as *mut MatcherBaseI32Vector);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const ConstVector<i32>>) {
        MatcherBaseI32Vector::construct(this as *mut MatcherBaseI32Vector, impl_);
        (*this).base.base.vptr = &raw const MATCHER_I32_VECTOR_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherI32Vector_2 {
    #[inline]
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        MatcherBaseI32Vector_2::destroy(this as *mut MatcherBaseI32Vector_2);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const Vector<i32>>) {
        MatcherBaseI32Vector_2::construct(this as *mut MatcherBaseI32Vector_2, impl_);
        (*this).base.base.vptr = &raw const MATCHER_I32_VECTOR_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherContext {
    #[inline]
    pub unsafe fn destroy_context(this: *mut Self) { MatcherBaseContext::destroy(this as *mut MatcherBaseContext); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<Context>>) {
        MatcherBaseContext::construct(this as *mut MatcherBaseContext, impl_);
        (*this).base.base.vptr = &raw const MATCHER_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherInt32T {
    #[inline]
    pub unsafe fn destroy_int32_t(this: *mut Self) { MatcherBaseInt32T::destroy(this as *mut MatcherBaseInt32T); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<Int32T>>) {
        MatcherBaseInt32T::construct(this as *mut MatcherBaseInt32T, impl_);
        (*this).base.base.vptr = &raw const MATCHER_INT32_T_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherIntPtrT {
    #[inline]
    pub unsafe fn destroy_int_ptr_t(this: *mut Self) { MatcherBaseIntPtrT::destroy(this as *mut MatcherBaseIntPtrT); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<IntPtrT>>) {
        MatcherBaseIntPtrT::construct(this as *mut MatcherBaseIntPtrT, impl_);
        (*this).base.base.vptr = &raw const MATCHER_INT_PTR_T_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherObject {
    #[inline]
    pub unsafe fn destroy_object_t_node(this: *mut Self) { MatcherBaseObject::destroy(this as *mut MatcherBaseObject); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<Object>>) {
        MatcherBaseObject::construct(this as *mut MatcherBaseObject, impl_);
        (*this).base.base.vptr = &raw const MATCHER_OBJECT_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherSmi {
    #[inline]
    pub unsafe fn destroy_smi(this: *mut Self) { MatcherBaseSmi::destroy(this as *mut MatcherBaseSmi); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<Smi>>) {
        MatcherBaseSmi::construct(this as *mut MatcherBaseSmi, impl_);
        (*this).base.base.vptr = &raw const MATCHER_SMI_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherUint32T {
    #[inline]
    pub unsafe fn destroy_uint32_t(this: *mut Self) { MatcherBaseUint32T::destroy(this as *mut MatcherBaseUint32T); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<Uint32T>>) {
        MatcherBaseUint32T::construct(this as *mut MatcherBaseUint32T, impl_);
        (*this).base.base.vptr = &raw const MATCHER_UINT32_T_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherUintPtrT {
    #[inline]
    pub unsafe fn destroy_uint_ptr_t(this: *mut Self) {
        MatcherBaseUintPtrT::destroy(this as *mut MatcherBaseUintPtrT);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<UintPtrT>>) {
        MatcherBaseUintPtrT::construct(this as *mut MatcherBaseUintPtrT, impl_);
        (*this).base.base.vptr = &raw const MATCHER_UINT_PTR_T_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const TryAbortResult, TryAbortResult> {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const TryAbortResult, TryAbortResult>::new_move(
                p1 as *mut MatcherBase<*const TryAbortResult, TryAbortResult>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_TRY_ABORT_RESULT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_try_abort_result(this: *mut Self) {
        MatcherBase::<*const TryAbortResult, TryAbortResult>::destroy(
            this as *mut MatcherBase<*const TryAbortResult, TryAbortResult>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TryAbortResult>) {
        MatcherBase::<*const TryAbortResult, TryAbortResult>::construct(
            this as *mut MatcherBase<*const TryAbortResult, TryAbortResult>,
            impl_,
        );
        (*this).base.base.vptr = &raw const MATCHER_TRY_ABORT_RESULT_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const EqMatcher<TryAbortResult>) {
        MatcherBase::<*const TryAbortResult, TryAbortResult>::construct_from_m_try_abort_result(
            this as *mut MatcherBase<*const TryAbortResult, TryAbortResult>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_TRY_ABORT_RESULT_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherBasicBlock {
    #[inline]
    pub unsafe fn destroy_basic_block_ptr_zone_vector(this: *mut Self) {
        MatcherBaseBasicBlock::destroy(this as *mut MatcherBaseBasicBlock);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const ZoneVector<*mut BasicBlock>>) {
        MatcherBaseBasicBlock::construct(this as *mut MatcherBaseBasicBlock, impl_);
        (*this).base.base.vptr = &raw const MATCHER_BASIC_BLOCK_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherNodePtrZoneVector {
    #[inline]
    pub unsafe fn destroy_node_ptr_zone_vector(this: *mut Self) {
        MatcherBaseNodePtrZoneVector::destroy(this as *mut MatcherBaseNodePtrZoneVector);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const ZoneVector<*mut Node>>) {
        MatcherBaseNodePtrZoneVector::construct(this as *mut MatcherBaseNodePtrZoneVector, impl_);
        (*this).base.base.vptr = &raw const MATCHER_NODE_PTR_ZONE_VECTOR_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const BasicBlock, BasicBlock> {
    #[inline]
    pub unsafe fn destroy_basic_block(this: *mut Self) {
        MatcherBase::<*const BasicBlock, BasicBlock>::destroy(this as *mut MatcherBase<*const BasicBlock, BasicBlock>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const BasicBlock>) {
        MatcherBase::<*const BasicBlock, BasicBlock>::construct(
            this as *mut MatcherBase<*const BasicBlock, BasicBlock>,
            impl_,
        );
        (*this).base.base.vptr = &raw const MATCHER_BASIC_BLOCK_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const CallDescriptor> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<*const CallDescriptor>>::new_copy(p1 as *const MatcherBase<*const CallDescriptor>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_CALL_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_call_descriptor(this: *mut Self) {
        <MatcherBase<*const CallDescriptor>>::destroy(this as *mut MatcherBase<*const CallDescriptor>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        <MatcherBase<*const CallDescriptor>>::construct_from_m_call_descriptor(
            this as *mut MatcherBase<*const CallDescriptor>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_CALL_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const NodeInputs, NodeInputs> {
    #[inline]
    pub unsafe fn destroy_node_inputs(this: *mut Self) {
        MatcherBase::<*const NodeInputs, NodeInputs>::destroy(this as *mut MatcherBase<*const NodeInputs, NodeInputs>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const NodeInputs>) {
        MatcherBase::<*const NodeInputs, NodeInputs>::construct(
            this as *mut MatcherBase<*const NodeInputs, NodeInputs>,
            impl_,
        );
        (*this).base.base.vptr = &raw const MATCHER_NODE_INPUTS_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const NodeUses, NodeUses> {
    #[inline]
    pub unsafe fn destroy_node_uses(this: *mut Self) {
        MatcherBase::<*const NodeUses, NodeUses>::destroy(this as *mut MatcherBase<*const NodeUses, NodeUses>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const NodeUses>) {
        MatcherBase::<*const NodeUses, NodeUses>::construct(this as *mut MatcherBase<*const NodeUses, NodeUses>, impl_);
        (*this).base.base.vptr = &raw const MATCHER_NODE_USES_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl MatcherU32BitMask {
    #[inline]
    pub unsafe fn destroy_u32_bit_mask(this: *mut Self) {
        MatcherBaseU32BitMask::destroy(this as *mut MatcherBaseU32BitMask);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceU32) {
        MatcherBaseU32BitMask::construct(this as *mut MatcherBaseU32BitMask, impl_);
        (*this).base.base.vptr = &raw const MATCHER_U32_BIT_MASK_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const BitMaskUsize, BitMaskUsize> {
    #[inline]
    pub unsafe fn destroy_usize_bit_mask(this: *mut Self) {
        MatcherBase::<*const BitMaskUsize, BitMaskUsize>::destroy(
            this as *mut MatcherBase<*const BitMaskUsize, BitMaskUsize>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const BitMaskUsize>) {
        MatcherBase::<*const BitMaskUsize, BitMaskUsize>::construct(
            this as *mut MatcherBase<*const BitMaskUsize, BitMaskUsize>,
            impl_,
        );
        (*this).base.base.vptr = &raw const MATCHER_USIZE_BIT_MASK_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const Status, Status> {
    #[inline]
    pub unsafe fn destroy_status(this: *mut Self) {
        MatcherBase::<*const Status, Status>::destroy(this as *mut MatcherBase<*const Status, Status>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const Status>) {
        MatcherBase::<*const Status, Status>::construct(this as *mut MatcherBase<*const Status, Status>, impl_);
        (*this).base.base.vptr = &raw const MATCHER_STATUS_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<EmbedderStackState>>::new_copy(p1 as *const MatcherBase<EmbedderStackState>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_EMBEDDER_STACK_STATE_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_embedder_stack_state(this: *mut Self) {
        <MatcherBase<EmbedderStackState>>::destroy(this as *mut MatcherBase<EmbedderStackState>);
    }
}

impl Matcher<GCConfig> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<GCConfig>>::new_copy(p1 as *const MatcherBase<GCConfig>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_GC_CONFIG_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<GCConfig>>::new_move(p1 as *mut MatcherBase<GCConfig>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_GC_CONFIG_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_gc_config(this: *mut Self) {
        <MatcherBase<GCConfig>>::destroy(this as *mut MatcherBase<GCConfig>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const GCConfig>) {
        <MatcherBase<GCConfig>>::construct(this as *mut MatcherBase<GCConfig>, impl_);
        (*this).base.base.vptr = &raw const MATCHER_GC_CONFIG_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        <MatcherBase<GCConfig>>::construct_from_m_gc_config(this as *mut MatcherBase<GCConfig>, m);
        (*this).base.base.vptr = &raw const MATCHER_GC_CONFIG_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<f64> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this =
            Self { base: <MatcherBase<f64>>::new_copy(p1 as *const MatcherBase<f64>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const MATCHER_F64_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this =
            Self { base: <MatcherBase<f64>>::new_move(p1 as *mut MatcherBase<f64>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const MATCHER_F64_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_f64(this: *mut Self) { <MatcherBase<f64>>::destroy(this as *mut MatcherBase<f64>); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const f64>) {
        <MatcherBase<f64>>::construct::<*const f64>(this as *mut MatcherBase<f64>, impl_);
        (*this).base.base.vptr = &raw const MATCHER_F64_2_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_2(this: *mut Self, impl_: *const MatcherInterfaceVtable<f64>) {
        <MatcherBase<f64>>::construct::<f64>(this as *mut MatcherBase<f64>, impl_);
        (*this).base.base.vptr = &raw const MATCHER_F64_2_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<f64>) {
        <MatcherBase<f64>>::construct_from_m_f64(this as *mut MatcherBase<f64>, m);
        (*this).base.base.vptr = &raw const MATCHER_F64_2_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: f64) {
        *(this as *mut MatcherBase<f64>) = <MatcherBase<f64>>::new();
        (*this).base.base.vptr = &raw const MATCHER_F64_2_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<f64>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<f64>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<f32> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this =
            Self { base: <MatcherBase<f32>>::new_copy(p1 as *const MatcherBase<f32>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const MATCHER_F32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_f32(this: *mut Self) { <MatcherBase<f32>>::destroy(this as *mut MatcherBase<f32>); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const f32>) {
        <MatcherBase<f32>>::construct(this as *mut MatcherBase<f32>, impl_);
        (*this).base.base.vptr = &raw const MATCHER_F32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<f32>) {
        <MatcherBase<f32>>::construct_from_m_f32(this as *mut MatcherBase<f32>, m);
        (*this).base.base.vptr = &raw const MATCHER_F32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: f32) {
        *(this as *mut MatcherBase<f32>) = <MatcherBase<f32>>::new();
        (*this).base.base.vptr = &raw const MATCHER_F32_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<f32>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<f32>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<i32> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this =
            Self { base: <MatcherBase<i32>>::new_copy(p1 as *const MatcherBase<i32>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const MATCHER_I32_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) { <MatcherBase<i32>>::destroy(this as *mut MatcherBase<i32>); }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<i32>) {
        <MatcherBase<i32>>::construct_from_m_i32(this as *mut MatcherBase<i32>, m);
        (*this).base.base.vptr = &raw const MATCHER_I32_2_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: i32) {
        *(this as *mut MatcherBase<i32>) = <MatcherBase<i32>>::new();
        (*this).base.base.vptr = &raw const MATCHER_I32_2_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<i32>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<i32>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<isize> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<isize>>::new_copy(p1 as *const MatcherBase<isize>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_ISIZE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_isize(this: *mut Self) { <MatcherBase<isize>>::destroy(this as *mut MatcherBase<isize>); }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<isize>) {
        <MatcherBase<isize>>::construct_from_m_isize(this as *mut MatcherBase<isize>, m);
        (*this).base.base.vptr = &raw const MATCHER_ISIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: isize) {
        *(this as *mut MatcherBase<isize>) = <MatcherBase<isize>>::new();
        (*this).base.base.vptr = &raw const MATCHER_ISIZE_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<isize>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<isize>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<UniquePtrIdleTask> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<UniquePtrIdleTask>>::new_copy(p1 as *const MatcherBase<UniquePtrIdleTask>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_IDLE_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_idle_task(this: *mut Self) {
        <MatcherBase<UniquePtrIdleTask>>::destroy(this as *mut MatcherBase<UniquePtrIdleTask>);
    }
}

impl Matcher<UniquePtrTask> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<UniquePtrTask>>::new_copy(p1 as *const MatcherBase<UniquePtrTask>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_TASK_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<UniquePtrTask>>::new_move(p1 as *mut MatcherBase<UniquePtrTask>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_TASK_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_task_unique_ptr(this: *mut Self) {
        <MatcherBase<UniquePtrTask>>::destroy(this as *mut MatcherBase<UniquePtrTask>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        <MatcherBase<UniquePtrTask>>::construct_from_m_task_unique_ptr(this as *mut MatcherBase<UniquePtrTask>, m);
        (*this).base.base.vptr = &raw const MATCHER_TASK_TASK_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<u32> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this =
            Self { base: <MatcherBase<u32>>::new_copy(p1 as *const MatcherBase<u32>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const MATCHER_U32_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this =
            Self { base: <MatcherBase<u32>>::new_move(p1 as *mut MatcherBase<u32>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const MATCHER_U32_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_u32(this: *mut Self) { <MatcherBase<u32>>::destroy(this as *mut MatcherBase<u32>); }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<u32>) {
        <MatcherBase<u32>>::construct_from_m_u32(this as *mut MatcherBase<u32>, m);
        (*this).base.base.vptr = &raw const MATCHER_U32_2_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: u32) {
        *(this as *mut MatcherBase<u32>) = <MatcherBase<u32>>::new();
        (*this).base.base.vptr = &raw const MATCHER_U32_2_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<u32>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<u32>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<usize> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<usize>>::new_copy(p1 as *const MatcherBase<usize>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_USIZE_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this =
            Self { base: <MatcherBase<usize>>::new_move(p1 as *mut MatcherBase<usize>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const MATCHER_USIZE_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) { <MatcherBase<usize>>::destroy(this as *mut MatcherBase<usize>); }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<usize>) {
        <MatcherBase<usize>>::construct_from_m_usize(this as *mut MatcherBase<usize>, m);
        (*this).base.base.vptr = &raw const MATCHER_USIZE_2_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: usize) {
        *(this as *mut MatcherBase<usize>) = <MatcherBase<usize>>::new();
        (*this).base.base.vptr = &raw const MATCHER_USIZE_2_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<usize>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<usize>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<*mut Isolate> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<*mut Isolate>>::new_copy(p1 as *const MatcherBase<*mut Isolate>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_ISOLATE_PTR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<*mut Isolate>>::new_move(p1 as *mut MatcherBase<*mut Isolate>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_ISOLATE_PTR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_isolate_ptr(this: *mut Self) {
        <MatcherBase<*mut Isolate>>::destroy(this as *mut MatcherBase<*mut Isolate>);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: *mut Isolate) {
        *(this as *mut MatcherBase<*mut Isolate>) = <MatcherBase<*mut Isolate>>::new();
        (*this).base.base.vptr = &raw const MATCHER_ISOLATE_PTR_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<*mut Isolate>);
            rt::temp!(t_2, Self);
            Self::construct_from_m::<
                *mut EqMatcher<*mut Isolate>,
                EqMatcher<*mut Isolate>,
                MatcherBaseValuePolicyIsolate,
            >(t_2.p(), {
                t = eq::<*mut Isolate>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<Local<v8_object::Object>> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Local<v8_object::Object>>>::new_copy(p1 as *const MatcherBase<Local<v8_object::Object>>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Local<v8_object::Object>>>::new_move(p1 as *mut MatcherBase<Local<v8_object::Object>>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_object_local(this: *mut Self) {
        <MatcherBase<Local<v8_object::Object>>>::destroy(this as *mut MatcherBase<Local<v8_object::Object>>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        <MatcherBase<Local<v8_object::Object>>>::construct_from_m_object(
            this as *mut MatcherBase<Local<v8_object::Object>>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_OBJECT_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<Local<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Local<SharedArrayBuffer>>>::new_copy(p1 as *const MatcherBase<Local<SharedArrayBuffer>>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_SHARED_ARRAY_BUFFER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Local<SharedArrayBuffer>>>::new_move(p1 as *mut MatcherBase<Local<SharedArrayBuffer>>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_SHARED_ARRAY_BUFFER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_shared_array_buffer(this: *mut Self) {
        <MatcherBase<Local<SharedArrayBuffer>>>::destroy(this as *mut MatcherBase<Local<SharedArrayBuffer>>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<Local<SharedArrayBuffer>>) {
        <MatcherBase<Local<SharedArrayBuffer>>>::construct_from_m_shared_array_buffer(
            this as *mut MatcherBase<Local<SharedArrayBuffer>>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_SHARED_ARRAY_BUFFER_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: Local<SharedArrayBuffer>) {
        *(this as *mut MatcherBase<Local<SharedArrayBuffer>>) = <MatcherBase<Local<SharedArrayBuffer>>>::new();
        (*this).base.base.vptr = &raw const MATCHER_SHARED_ARRAY_BUFFER_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<Local<SharedArrayBuffer>>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<Local<SharedArrayBuffer>>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl MatcherFn {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this =
            Self { base: MatcherBaseFn::new_copy(p1 as *const MatcherBaseFn), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const MATCHER_FN_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) { MatcherBaseFn::destroy(this as *mut MatcherBaseFn); }
}

impl Matcher<ExternalReference> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<ExternalReference>>::new_copy(p1 as *const MatcherBase<ExternalReference>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_EXTERNAL_REFERENCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_external_reference(this: *mut Self) {
        <MatcherBase<ExternalReference>>::destroy(this as *mut MatcherBase<ExternalReference>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<ExternalReference>) {
        <MatcherBase<ExternalReference>>::construct_from_m_external_reference(
            this as *mut MatcherBase<ExternalReference>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_EXTERNAL_REFERENCE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: ExternalReference) {
        *(this as *mut MatcherBase<ExternalReference>) = <MatcherBase<ExternalReference>>::new();
        (*this).base.base.vptr = &raw const MATCHER_EXTERNAL_REFERENCE_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<ExternalReference>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<ExternalReference>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<Handle<HeapObject>> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Handle<HeapObject>>>::new_copy(p1 as *const MatcherBase<Handle<HeapObject>>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_HEAP_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_heap_object(this: *mut Self) {
        <MatcherBase<Handle<HeapObject>>>::destroy(this as *mut MatcherBase<Handle<HeapObject>>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<Handle<HeapObject>>) {
        <MatcherBase<Handle<HeapObject>>>::construct_from_m_heap_object(
            this as *mut MatcherBase<Handle<HeapObject>>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_HEAP_OBJECT_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: Handle<HeapObject>) {
        *(this as *mut MatcherBase<Handle<HeapObject>>) = <MatcherBase<Handle<HeapObject>>>::new();
        (*this).base.base.vptr = &raw const MATCHER_HEAP_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<Handle<HeapObject>>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<Handle<HeapObject>>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<MachineRepresentation> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<MachineRepresentation>>::new_copy(p1 as *const MatcherBase<MachineRepresentation>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_MACHINE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_machine_representation(this: *mut Self) {
        <MatcherBase<MachineRepresentation>>::destroy(this as *mut MatcherBase<MachineRepresentation>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<MachineRepresentation>) {
        <MatcherBase<MachineRepresentation>>::construct_from_m_machine_representation(
            this as *mut MatcherBase<MachineRepresentation>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_MACHINE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: MachineRepresentation) {
        *(this as *mut MatcherBase<MachineRepresentation>) = <MatcherBase<MachineRepresentation>>::new();
        (*this).base.base.vptr = &raw const MATCHER_MACHINE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<MachineRepresentation>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<MachineRepresentation>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<MachineType> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<MachineType>>::new_copy(p1 as *const MatcherBase<MachineType>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_MACHINE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_machine_type(this: *mut Self) {
        <MatcherBase<MachineType>>::destroy(this as *mut MatcherBase<MachineType>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<MachineType>) {
        <MatcherBase<MachineType>>::construct_from_m_machine_type(this as *mut MatcherBase<MachineType>, m);
        (*this).base.base.vptr = &raw const MATCHER_MACHINE_TYPE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: MachineType) {
        *(this as *mut MatcherBase<MachineType>) = <MatcherBase<MachineType>>::new();
        (*this).base.base.vptr = &raw const MATCHER_MACHINE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<MachineType>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<MachineType>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<*const *mut BasicBlock, *mut BasicBlock> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::new_copy(
                p1 as *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_BASIC_BLOCK_PTR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::new_move(
                p1 as *mut MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_BASIC_BLOCK_PTR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_basic_block_ptr(this: *mut Self) {
        MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::destroy(
            this as *mut MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<*mut BasicBlock>) {
        MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::construct_from_m_basic_block(
            this as *mut MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_BASIC_BLOCK_PTR_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: *mut BasicBlock) {
        *(this as *mut MatcherBase<*const *mut BasicBlock, *mut BasicBlock>) =
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::new();
        (*this).base.base.vptr = &raw const MATCHER_BASIC_BLOCK_PTR_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<*mut BasicBlock>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<*mut BasicBlock>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<ContextAccess> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<ContextAccess>>::new_copy(p1 as *const MatcherBase<ContextAccess>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_CONTEXT_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_context_access(this: *mut Self) {
        <MatcherBase<ContextAccess>>::destroy(this as *mut MatcherBase<ContextAccess>);
    }
}

impl Matcher<ElementAccess> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<ElementAccess>>::new_copy(p1 as *const MatcherBase<ElementAccess>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_ELEMENT_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_element_access(this: *mut Self) {
        <MatcherBase<ElementAccess>>::destroy(this as *mut MatcherBase<ElementAccess>);
    }
}

impl Matcher<FieldAccess> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<FieldAccess>>::new_copy(p1 as *const MatcherBase<FieldAccess>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_FIELD_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_field_access(this: *mut Self) {
        <MatcherBase<FieldAccess>>::destroy(this as *mut MatcherBase<FieldAccess>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<FieldAccess>) {
        <MatcherBase<FieldAccess>>::construct_from_m_field_access(this as *mut MatcherBase<FieldAccess>, m);
        (*this).base.base.vptr = &raw const MATCHER_FIELD_ACCESS_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: FieldAccess) {
        *(this as *mut MatcherBase<FieldAccess>) = <MatcherBase<FieldAccess>>::new();
        (*this).base.base.vptr = &raw const MATCHER_FIELD_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<FieldAccess>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq_2::<FieldAccess>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<IfValueParameters> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<IfValueParameters>>::new_copy(p1 as *const MatcherBase<IfValueParameters>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_IF_VALUE_PARAMETERS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_if_value_parameters(this: *mut Self) {
        <MatcherBase<IfValueParameters>>::destroy(this as *mut MatcherBase<IfValueParameters>);
    }
}

impl Matcher<*mut Node> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<*mut Node>>::new_copy(p1 as *const MatcherBase<*mut Node>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<*mut Node>>::new_move(p1 as *mut MatcherBase<*mut Node>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_node_ptr(this: *mut Self) {
        <MatcherBase<*mut Node>>::destroy(this as *mut MatcherBase<*mut Node>);
    }

    /// Constructs a null matcher.  Needed for storing Matcher objects in STL
    /// containers.  A default-constructed matcher is not yet initialized.  You
    /// cannot use it until a valid value has been assigned to it.
    /// NOLINT
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: <MatcherBase<*mut Node>>::new(), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const MATCHER_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const *mut Node>) {
        <MatcherBase<*mut Node>>::construct::<*const *mut Node>(this as *mut MatcherBase<*mut Node>, impl_);
        (*this).base.base.vptr = &raw const MATCHER_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_2(this: *mut Self, impl_: *const MatcherInterfaceVtable<*mut Node>) {
        <MatcherBase<*mut Node>>::construct::<*mut Node>(this as *mut MatcherBase<*mut Node>, impl_);
        (*this).base.base.vptr = &raw const MATCHER_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: *mut Node) {
        *(this as *mut MatcherBase<*mut Node>) = <MatcherBase<*mut Node>>::new();
        (*this).base.base.vptr = &raw const MATCHER_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<*mut Node>);
            rt::temp!(t_2, Self);
            Self::construct_from_m::<
                *mut EqMatcher<*mut Node>,
                EqMatcher<*mut Node>,
                MatcherBaseValuePolicyNodePtrEqMatcher,
            >(t_2.p(), {
                t = eq::<*mut Node>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<*const *mut Node, *mut Node> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const *mut Node, *mut Node>::new_copy(
                p1 as *const MatcherBase<*const *mut Node, *mut Node>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_NODE_PTR_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const *mut Node, *mut Node>::new_move(
                p1 as *mut MatcherBase<*const *mut Node, *mut Node>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_NODE_PTR_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_node_ptr(this: *mut Self) {
        MatcherBase::<*const *mut Node, *mut Node>::destroy(this as *mut MatcherBase<*const *mut Node, *mut Node>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const *mut Node>) {
        MatcherBase::<*const *mut Node, *mut Node>::construct(
            this as *mut MatcherBase<*const *mut Node, *mut Node>,
            impl_,
        );
        (*this).base.base.vptr = &raw const MATCHER_NODE_PTR_2_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: *mut Node) {
        *(this as *mut MatcherBase<*const *mut Node, *mut Node>) = MatcherBase::<*const *mut Node, *mut Node>::new();
        (*this).base.base.vptr = &raw const MATCHER_NODE_PTR_2_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<*mut Node>);
            rt::temp!(t_2, Self);
            Self::construct_from_m::<Node>(t_2.p(), {
                t = eq::<*mut Node>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }

    /// Implicit constructor here allows people to write
    /// EXPECT_THAT(foo, nullptr) instead of EXPECT_THAT(foo, IsNull()) for smart
    /// pointer types.
    ///
    /// The second argument is needed to avoid capturing literal '0'.
    pub unsafe fn construct_from_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void) {
        *(this as *mut MatcherBase<*const *mut Node, *mut Node>) = MatcherBase::<*const *mut Node, *mut Node>::new();
        (*this).base.base.vptr = &raw const MATCHER_NODE_PTR_2_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<*mut rt::c_void>);
            rt::temp!(t_2, Self);
            Self::construct_from_m::<rt::c_void>(t_2.p(), {
                t = eq_2::<*mut rt::c_void>(std::ptr::null_mut::<rt::c_void>());
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<NumberOperationHint> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<NumberOperationHint>>::new_copy(p1 as *const MatcherBase<NumberOperationHint>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_NUMBER_OPERATION_HINT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_number_operation_hint(this: *mut Self) {
        <MatcherBase<NumberOperationHint>>::destroy(this as *mut MatcherBase<NumberOperationHint>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<NumberOperationHint>) {
        <MatcherBase<NumberOperationHint>>::construct_from_m_number_operation_hint(
            this as *mut MatcherBase<NumberOperationHint>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_NUMBER_OPERATION_HINT_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: NumberOperationHint) {
        *(this as *mut MatcherBase<NumberOperationHint>) = <MatcherBase<NumberOperationHint>>::new();
        (*this).base.base.vptr = &raw const MATCHER_NUMBER_OPERATION_HINT_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<NumberOperationHint>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<NumberOperationHint>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<ObjectAccess> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<ObjectAccess>>::new_copy(p1 as *const MatcherBase<ObjectAccess>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_OBJECT_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_object_access(this: *mut Self) {
        <MatcherBase<ObjectAccess>>::destroy(this as *mut MatcherBase<ObjectAccess>);
    }
}

impl Matcher<StackSlotRepresentation> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<StackSlotRepresentation>>::new_copy(p1 as *const MatcherBase<StackSlotRepresentation>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_STACK_SLOT_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_stack_slot_representation(this: *mut Self) {
        <MatcherBase<StackSlotRepresentation>>::destroy(this as *mut MatcherBase<StackSlotRepresentation>);
    }
}

impl Matcher<StoreRepresentation> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<StoreRepresentation>>::new_copy(p1 as *const MatcherBase<StoreRepresentation>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_STORE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_store_representation(this: *mut Self) {
        <MatcherBase<StoreRepresentation>>::destroy(this as *mut MatcherBase<StoreRepresentation>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<StoreRepresentation>) {
        <MatcherBase<StoreRepresentation>>::construct_from_m_store_representation(
            this as *mut MatcherBase<StoreRepresentation>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_STORE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: StoreRepresentation) {
        *(this as *mut MatcherBase<StoreRepresentation>) = <MatcherBase<StoreRepresentation>>::new();
        (*this).base.base.vptr = &raw const MATCHER_STORE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(EqMatcher<StoreRepresentation>);
            rt::temp!(t_2, Self);
            Self::construct_from_m(t_2.p(), {
                t = eq::<StoreRepresentation>(value);
                &raw mut t
            });
            Self::assign_move(this, t_2.live());
        }
    }
}

impl Matcher<Status> {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Status>>::new_copy(p1 as *const MatcherBase<Status>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_STATUS_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Status>>::new_move(p1 as *mut MatcherBase<Status>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_STATUS_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_status(this: *mut Self) { <MatcherBase<Status>>::destroy(this as *mut MatcherBase<Status>); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<Status>) {
        <MatcherBase<Status>>::construct(this as *mut MatcherBase<Status>, impl_);
        (*this).base.base.vptr = &raw const MATCHER_STATUS_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

/// A Matcher<T> is a copyable and IMMUTABLE (except by assignment)
/// object that can check whether a value of type T matches.  The
/// implementation of Matcher<T> is just a std::shared_ptr to const
/// MatcherInterface<T>.  Don't inherit from Matcher!
impl rt::Destroy for Matcher<*const *mut i8, *mut i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const *mut i8, *mut i8>) {
        Matcher::<*const *mut i8, *mut i8>::destroy_i8(this)
    }
}

pub static MATCHER_I8_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const *mut i8, *mut i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const *mut i8, *mut i8> {
            destroy: Matcher::<*const *mut i8, *mut i8>::destroy_i8,
            delete: |p0| unsafe {
                Matcher::<*const *mut i8, *mut i8>::destroy_i8(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const *mut i8, *mut i8>::describe_to(
                    p0 as *const MatcherBase<*const *mut i8, *mut i8>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const *mut i8, *mut i8>::describe_negation_to(
                    p0 as *const MatcherBase<*const *mut i8, *mut i8>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const EmbedderStackState, EmbedderStackState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const EmbedderStackState, EmbedderStackState>) {
        Matcher::<*const EmbedderStackState, EmbedderStackState>::destroy_embedder_stack_state(this)
    }
}

pub static MATCHER_EMBEDDER_STACK_STATE_VTABLE: rt::Const<(
    rt::VTable<Matcher_2<*const EmbedderStackState, EmbedderStackState>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const EmbedderStackState, EmbedderStackState> {
        destroy: Matcher::<*const EmbedderStackState, EmbedderStackState>::destroy_embedder_stack_state,
        delete: |p0| unsafe {
            Matcher::<*const EmbedderStackState, EmbedderStackState>::destroy_embedder_stack_state(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const EmbedderStackState, EmbedderStackState>::describe_to(
                p0 as *const MatcherBase<*const EmbedderStackState, EmbedderStackState>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const EmbedderStackState, EmbedderStackState>::describe_negation_to(
                p0 as *const MatcherBase<*const EmbedderStackState, EmbedderStackState>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const f64, f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const f64, f64>) { Matcher::<*const f64, f64>::destroy_f64(this) }
}

pub static MATCHER_F64_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const f64, f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const f64, f64> {
        destroy: Matcher::<*const f64, f64>::destroy_f64,
        delete: |p0| unsafe {
            Matcher::<*const f64, f64>::destroy_f64(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const f64, f64>::describe_to(p0 as *const MatcherBase<*const f64, f64>, p1)
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const f64, f64>::describe_negation_to(p0 as *const MatcherBase<*const f64, f64>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const i32, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const i32, i32>) { Matcher::<*const i32, i32>::destroy_i32(this) }
}

pub static MATCHER_I32_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const i32, i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const i32, i32> {
        destroy: Matcher::<*const i32, i32>::destroy_i32,
        delete: |p0| unsafe {
            Matcher::<*const i32, i32>::destroy_i32(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const i32, i32>::describe_to(p0 as *const MatcherBase<*const i32, i32>, p1)
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const i32, i32>::describe_negation_to(p0 as *const MatcherBase<*const i32, i32>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>) {
        Matcher::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::destroy_use_counter_feature_map(this)
    }
}

pub static MATCHER_USE_COUNTER_FEATURE_VTABLE: rt::Const<(
    rt::VTable<Matcher_2<*const MapI32UseCounterFeature, MapI32UseCounterFeature>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const MapI32UseCounterFeature, MapI32UseCounterFeature> {
        destroy: Matcher::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::destroy_use_counter_feature_map,
        delete: |p0| unsafe {
            Matcher::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::destroy_use_counter_feature_map(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::describe_to(
                p0 as *const MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::describe_negation_to(
                p0 as *const MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherUseCounterFeature {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherUseCounterFeature) {
        MatcherUseCounterFeature::destroy_use_counter_feature_pair(this)
    }
}

pub static MATCHER_USE_COUNTER_FEATURE_2_VTABLE: rt::Const<(rt::VTable<MatcherVtableUseCounterFeature>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtableUseCounterFeature {
            destroy: MatcherUseCounterFeature::destroy_use_counter_feature_pair,
            delete: |p0| unsafe {
                MatcherUseCounterFeature::destroy_use_counter_feature_pair(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBaseUseCounterFeature::describe_to(p0 as *const MatcherBaseUseCounterFeature, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBaseUseCounterFeature::describe_negation_to(p0 as *const MatcherBaseUseCounterFeature, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for MatcherI32Span {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherI32Span) { MatcherI32Span::destroy_i32_span(this) }
}

pub static MATCHER_I32_SPAN_VTABLE: rt::Const<(rt::VTable<MatcherVtableI32Span>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableI32Span {
        destroy: MatcherI32Span::destroy_i32_span,
        delete: |p0| unsafe {
            MatcherI32Span::destroy_i32_span(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseI32Span::describe_to(p0 as *const MatcherBaseI32Span, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseI32Span::describe_negation_to(p0 as *const MatcherBaseI32Span, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherI32Span_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherI32Span_2) { MatcherI32Span_2::destroy_i32_span(this) }
}

pub static MATCHER_I32_SPAN_2_VTABLE: rt::Const<(rt::VTable<MatcherVtableI32Span_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableI32Span_2 {
        destroy: MatcherI32Span_2::destroy_i32_span,
        delete: |p0| unsafe {
            MatcherI32Span_2::destroy_i32_span(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseI32Span_2::describe_to(p0 as *const MatcherBaseI32Span_2, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseI32Span_2::describe_negation_to(p0 as *const MatcherBaseI32Span_2, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_TUPLE_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const tuple_5, tuple_5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const tuple_5, tuple_5> {
            destroy: Matcher::<*const tuple_5, tuple_5>::destroy_tuple,
            delete: |p0| unsafe {
                Matcher::<*const tuple_5, tuple_5>::destroy_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const tuple_5, tuple_5>::describe_to(
                    p0 as *const MatcherBase<*const tuple_5, tuple_5>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const tuple_5, tuple_5>::describe_negation_to(
                    p0 as *const MatcherBase<*const tuple_5, tuple_5>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_GC_CONFIG_2_VTABLE: rt::Const<(rt::VTable<MatcherVtableGCConfig>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableGCConfig {
        destroy: MatcherGCConfig::destroy_gc_config_tuple,
        delete: |p0| unsafe {
            MatcherGCConfig::destroy_gc_config_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseGCConfig::describe_to(p0 as *const MatcherBaseGCConfig, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseGCConfig::describe_negation_to(p0 as *const MatcherBaseGCConfig, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_F64_3_VTABLE: rt::Const<(rt::VTable<MatcherVtableF64>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableF64 {
        destroy: MatcherF64::destroy_f64_tuple,
        delete: |p0| unsafe {
            MatcherF64::destroy_f64_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseF64::describe_to(p0 as *const MatcherBaseF64, p1) },
        describe_negation_to: |p0, p1| unsafe { MatcherBaseF64::describe_negation_to(p0 as *const MatcherBaseF64, p1) },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_TASK_2_VTABLE: rt::Const<(rt::VTable<MatcherVtableTask>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableTask {
        destroy: MatcherTask::destroy_task_unique_ptr_tuple,
        delete: |p0| unsafe {
            MatcherTask::destroy_task_unique_ptr_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseTask::describe_to(p0 as *const MatcherBaseTask, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseTask::describe_negation_to(p0 as *const MatcherBaseTask, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_USIZE_3_VTABLE: rt::Const<(rt::VTable<MatcherVtableUsize>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableUsize {
        destroy: MatcherUsize::destroy_usize_tuple,
        delete: |p0| unsafe {
            MatcherUsize::destroy_usize_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseUsize::describe_to(p0 as *const MatcherBaseUsize, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseUsize::describe_negation_to(p0 as *const MatcherBaseUsize, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_ISOLATE_VTABLE: rt::Const<(rt::VTable<MatcherVtableIsolate>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableIsolate {
        destroy: MatcherIsolate::destroy_isolate_ptr_tuple,
        delete: |p0| unsafe {
            MatcherIsolate::destroy_isolate_ptr_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseIsolate::describe_to(p0 as *const MatcherBaseIsolate, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseIsolate::describe_negation_to(p0 as *const MatcherBaseIsolate, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_ISOLATE_PTR_TUPLE_VTABLE: rt::Const<(
    rt::VTable<Matcher_2<*const TupleObjectLocal, TupleObjectLocal>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const TupleObjectLocal, TupleObjectLocal> {
        destroy: Matcher::<*const TupleObjectLocal, TupleObjectLocal>::destroy_isolate_ptr_tuple,
        delete: |p0| unsafe {
            Matcher::<*const TupleObjectLocal, TupleObjectLocal>::destroy_isolate_ptr_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::describe_to(
                p0 as *const MatcherBase<*const TupleObjectLocal, TupleObjectLocal>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::describe_negation_to(
                p0 as *const MatcherBase<*const TupleObjectLocal, TupleObjectLocal>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_ISOLATE_PTR_TUPLE_2_VTABLE: rt::Const<(
    rt::VTable<Matcher_2<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal> {
        destroy: Matcher::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::destroy_isolate_ptr_tuple,
        delete: |p0| unsafe {
            Matcher::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::destroy_isolate_ptr_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::describe_to(
                p0 as *const MatcherBase<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::describe_negation_to(
                p0 as *const MatcherBase<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_ISOLATE_2_VTABLE: rt::Const<(rt::VTable<MatcherVtableIsolate_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableIsolate_2 {
        destroy: MatcherIsolate_2::destroy_isolate_ptr_tuple,
        delete: |p0| unsafe {
            MatcherIsolate_2::destroy_isolate_ptr_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseIsolate_2::describe_to(p0 as *const MatcherBaseIsolate_2, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseIsolate_2::describe_negation_to(p0 as *const MatcherBaseIsolate_2, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_NODE_PTR_TUPLE_VTABLE: rt::Const<(
    rt::VTable<Matcher_2<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3> {
        destroy: Matcher::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::destroy_node_ptr_tuple,
        delete: |p0| unsafe {
            Matcher::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::destroy_node_ptr_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::describe_to(
                p0 as *const MatcherBase<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::describe_negation_to(
                p0 as *const MatcherBase<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_NODE_PTR_TUPLE_2_VTABLE: rt::Const<(rt::VTable<MatcherVtableNodePtrTuple>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtableNodePtrTuple {
            destroy: MatcherNodePtrTuple::destroy_node_ptr_tuple,
            delete: |p0| unsafe {
                MatcherNodePtrTuple::destroy_node_ptr_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBaseNodePtrTuple::describe_to(p0 as *const MatcherBaseNodePtrTuple, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBaseNodePtrTuple::describe_negation_to(p0 as *const MatcherBaseNodePtrTuple, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_NODE_PTR_TUPLE_3_VTABLE: rt::Const<(rt::VTable<MatcherVtableNodePtrTuple_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtableNodePtrTuple_2 {
            destroy: MatcherNodePtrTuple_2::destroy_node_ptr_tuple,
            delete: |p0| unsafe {
                MatcherNodePtrTuple_2::destroy_node_ptr_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBaseNodePtrTuple_2::describe_to(p0 as *const MatcherBaseNodePtrTuple_2, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBaseNodePtrTuple_2::describe_negation_to(p0 as *const MatcherBaseNodePtrTuple_2, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const UniquePtrTask, UniquePtrTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const UniquePtrTask, UniquePtrTask>) {
        Matcher::<*const UniquePtrTask, UniquePtrTask>::destroy_task_unique_ptr(this)
    }
}

pub static MATCHER_TASK_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const UniquePtrTask, UniquePtrTask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const UniquePtrTask, UniquePtrTask> {
            destroy: Matcher::<*const UniquePtrTask, UniquePtrTask>::destroy_task_unique_ptr,
            delete: |p0| unsafe {
                Matcher::<*const UniquePtrTask, UniquePtrTask>::destroy_task_unique_ptr(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const UniquePtrTask, UniquePtrTask>::describe_to(
                    p0 as *const MatcherBase<*const UniquePtrTask, UniquePtrTask>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const UniquePtrTask, UniquePtrTask>::describe_negation_to(
                    p0 as *const MatcherBase<*const UniquePtrTask, UniquePtrTask>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const UnorderedSetString, UnorderedSetString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const UnorderedSetString, UnorderedSetString>) {
        Matcher::<*const UnorderedSetString, UnorderedSetString>::destroy_string_unordered_set(this)
    }
}

pub static MATCHER_STRING_UNORDERED_SET_VTABLE: rt::Const<(
    rt::VTable<Matcher_2<*const UnorderedSetString, UnorderedSetString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const UnorderedSetString, UnorderedSetString> {
        destroy: Matcher::<*const UnorderedSetString, UnorderedSetString>::destroy_string_unordered_set,
        delete: |p0| unsafe {
            Matcher::<*const UnorderedSetString, UnorderedSetString>::destroy_string_unordered_set(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const UnorderedSetString, UnorderedSetString>::describe_to(
                p0 as *const MatcherBase<*const UnorderedSetString, UnorderedSetString>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const UnorderedSetString, UnorderedSetString>::describe_negation_to(
                p0 as *const MatcherBase<*const UnorderedSetString, UnorderedSetString>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const VectorI32Allocator, VectorI32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const VectorI32Allocator, VectorI32Allocator>) {
        Matcher::<*const VectorI32Allocator, VectorI32Allocator>::destroy_i32_vector(this)
    }
}

pub static MATCHER_I32_VECTOR_VTABLE: rt::Const<(
    rt::VTable<Matcher_2<*const VectorI32Allocator, VectorI32Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const VectorI32Allocator, VectorI32Allocator> {
        destroy: Matcher::<*const VectorI32Allocator, VectorI32Allocator>::destroy_i32_vector,
        delete: |p0| unsafe {
            Matcher::<*const VectorI32Allocator, VectorI32Allocator>::destroy_i32_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const VectorI32Allocator, VectorI32Allocator>::describe_to(
                p0 as *const MatcherBase<*const VectorI32Allocator, VectorI32Allocator>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const VectorI32Allocator, VectorI32Allocator>::describe_negation_to(
                p0 as *const MatcherBase<*const VectorI32Allocator, VectorI32Allocator>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const VectorStringAllocator, VectorStringAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const VectorStringAllocator, VectorStringAllocator>) {
        Matcher::<*const VectorStringAllocator, VectorStringAllocator>::destroy_string_vector(this)
    }
}

pub static MATCHER_STRING_VECTOR_VTABLE: rt::Const<(
    rt::VTable<Matcher_2<*const VectorStringAllocator, VectorStringAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const VectorStringAllocator, VectorStringAllocator> {
        destroy: Matcher::<*const VectorStringAllocator, VectorStringAllocator>::destroy_string_vector,
        delete: |p0| unsafe {
            Matcher::<*const VectorStringAllocator, VectorStringAllocator>::destroy_string_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const VectorStringAllocator, VectorStringAllocator>::describe_to(
                p0 as *const MatcherBase<*const VectorStringAllocator, VectorStringAllocator>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const VectorStringAllocator, VectorStringAllocator>::describe_negation_to(
                p0 as *const MatcherBase<*const VectorStringAllocator, VectorStringAllocator>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const VectorWasmType, VectorWasmType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const VectorWasmType, VectorWasmType>) {
        Matcher::<*const VectorWasmType, VectorWasmType>::destroy_u8_vector(this)
    }
}

pub static MATCHER_U8_VECTOR_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const VectorWasmType, VectorWasmType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const VectorWasmType, VectorWasmType> {
            destroy: Matcher::<*const VectorWasmType, VectorWasmType>::destroy_u8_vector,
            delete: |p0| unsafe {
                Matcher::<*const VectorWasmType, VectorWasmType>::destroy_u8_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const VectorWasmType, VectorWasmType>::describe_to(
                    p0 as *const MatcherBase<*const VectorWasmType, VectorWasmType>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const VectorWasmType, VectorWasmType>::describe_negation_to(
                    p0 as *const MatcherBase<*const VectorWasmType, VectorWasmType>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const VectorU16Allocator, VectorU16Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const VectorU16Allocator, VectorU16Allocator>) {
        Matcher::<*const VectorU16Allocator, VectorU16Allocator>::destroy_u16_vector(this)
    }
}

pub static MATCHER_U16_VECTOR_VTABLE: rt::Const<(
    rt::VTable<Matcher_2<*const VectorU16Allocator, VectorU16Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const VectorU16Allocator, VectorU16Allocator> {
        destroy: Matcher::<*const VectorU16Allocator, VectorU16Allocator>::destroy_u16_vector,
        delete: |p0| unsafe {
            Matcher::<*const VectorU16Allocator, VectorU16Allocator>::destroy_u16_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const VectorU16Allocator, VectorU16Allocator>::describe_to(
                p0 as *const MatcherBase<*const VectorU16Allocator, VectorU16Allocator>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const VectorU16Allocator, VectorU16Allocator>::describe_negation_to(
                p0 as *const MatcherBase<*const VectorU16Allocator, VectorU16Allocator>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const u8, u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const u8, u8>) { Matcher::<*const u8, u8>::destroy_u8(this) }
}

pub static MATCHER_U8_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const u8, u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const u8, u8> {
        destroy: Matcher::<*const u8, u8>::destroy_u8,
        delete: |p0| unsafe {
            Matcher::<*const u8, u8>::destroy_u8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const u8, u8>::describe_to(p0 as *const MatcherBase<*const u8, u8>, p1)
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const u8, u8>::describe_negation_to(p0 as *const MatcherBase<*const u8, u8>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const u32, u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const u32, u32>) { Matcher::<*const u32, u32>::destroy_u32(this) }
}

pub static MATCHER_U32_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const u32, u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const u32, u32> {
        destroy: Matcher::<*const u32, u32>::destroy_u32,
        delete: |p0| unsafe {
            Matcher::<*const u32, u32>::destroy_u32(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const u32, u32>::describe_to(p0 as *const MatcherBase<*const u32, u32>, p1)
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const u32, u32>::describe_negation_to(p0 as *const MatcherBase<*const u32, u32>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherU32Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherU32Array) { MatcherU32Array::destroy_u32_array(this) }
}

pub static MATCHER_U32_ARRAY_VTABLE: rt::Const<(rt::VTable<MatcherVtableU32Array>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableU32Array {
        destroy: MatcherU32Array::destroy_u32_array,
        delete: |p0| unsafe {
            MatcherU32Array::destroy_u32_array(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseU32Array::describe_to(p0 as *const MatcherBaseU32Array, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseU32Array::describe_negation_to(p0 as *const MatcherBaseU32Array, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const usize, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const usize, usize>) { Matcher::<*const usize, usize>::destroy_usize(this) }
}

pub static MATCHER_USIZE_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const usize, usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const usize, usize> {
            destroy: Matcher::<*const usize, usize>::destroy_usize,
            delete: |p0| unsafe {
                Matcher::<*const usize, usize>::destroy_usize(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const usize, usize>::describe_to(p0 as *const MatcherBase<*const usize, usize>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const usize, usize>::describe_negation_to(
                    p0 as *const MatcherBase<*const usize, usize>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const u16, u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const u16, u16>) { Matcher::<*const u16, u16>::destroy_u16(this) }
}

pub static MATCHER_U16_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const u16, u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const u16, u16> {
        destroy: Matcher::<*const u16, u16>::destroy_u16,
        delete: |p0| unsafe {
            Matcher::<*const u16, u16>::destroy_u16(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const u16, u16>::describe_to(p0 as *const MatcherBase<*const u16, u16>, p1)
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const u16, u16>::describe_negation_to(p0 as *const MatcherBase<*const u16, u16>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherValue) { MatcherValue::destroy_value(this) }
}

pub static MATCHER_VALUE_VTABLE: rt::Const<(rt::VTable<MatcherVtableValue>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableValue {
        destroy: MatcherValue::destroy_value,
        delete: |p0| unsafe {
            MatcherValue::destroy_value(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseValue::describe_to(p0 as *const MatcherBaseValue, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseValue::describe_negation_to(p0 as *const MatcherBaseValue, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const SourceLocation, SourceLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const SourceLocation, SourceLocation>) {
        Matcher::<*const SourceLocation, SourceLocation>::destroy_source_location(this)
    }
}

pub static MATCHER_SOURCE_LOCATION_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const SourceLocation, SourceLocation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const SourceLocation, SourceLocation> {
            destroy: Matcher::<*const SourceLocation, SourceLocation>::destroy_source_location,
            delete: |p0| unsafe {
                Matcher::<*const SourceLocation, SourceLocation>::destroy_source_location(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const SourceLocation, SourceLocation>::describe_to(
                    p0 as *const MatcherBase<*const SourceLocation, SourceLocation>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const SourceLocation, SourceLocation>::describe_negation_to(
                    p0 as *const MatcherBase<*const SourceLocation, SourceLocation>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for MatcherI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherI32Vector) { MatcherI32Vector::destroy_i32_vector(this) }
}

pub static MATCHER_I32_VECTOR_2_VTABLE: rt::Const<(rt::VTable<MatcherVtableI32Vector>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtableI32Vector {
            destroy: MatcherI32Vector::destroy_i32_vector,
            delete: |p0| unsafe {
                MatcherI32Vector::destroy_i32_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe { MatcherBaseI32Vector::describe_to(p0 as *const MatcherBaseI32Vector, p1) },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBaseI32Vector::describe_negation_to(p0 as *const MatcherBaseI32Vector, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for MatcherI32Vector_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherI32Vector_2) { MatcherI32Vector_2::destroy_i32_vector(this) }
}

pub static MATCHER_I32_VECTOR_3_VTABLE: rt::Const<(rt::VTable<MatcherVtableI32Vector_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtableI32Vector_2 {
            destroy: MatcherI32Vector_2::destroy_i32_vector,
            delete: |p0| unsafe {
                MatcherI32Vector_2::destroy_i32_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBaseI32Vector_2::describe_to(p0 as *const MatcherBaseI32Vector_2, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBaseI32Vector_2::describe_negation_to(p0 as *const MatcherBaseI32Vector_2, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for MatcherContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherContext) { MatcherContext::destroy_context(this) }
}

pub static MATCHER_CONTEXT_VTABLE: rt::Const<(rt::VTable<MatcherVtableContext>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableContext {
        destroy: MatcherContext::destroy_context,
        delete: |p0| unsafe {
            MatcherContext::destroy_context(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseContext::describe_to(p0 as *const MatcherBaseContext, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseContext::describe_negation_to(p0 as *const MatcherBaseContext, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherInt32T {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherInt32T) { MatcherInt32T::destroy_int32_t(this) }
}

pub static MATCHER_INT32_T_VTABLE: rt::Const<(rt::VTable<MatcherVtableInt32T>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableInt32T {
        destroy: MatcherInt32T::destroy_int32_t,
        delete: |p0| unsafe {
            MatcherInt32T::destroy_int32_t(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseInt32T::describe_to(p0 as *const MatcherBaseInt32T, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseInt32T::describe_negation_to(p0 as *const MatcherBaseInt32T, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherIntPtrT {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherIntPtrT) { MatcherIntPtrT::destroy_int_ptr_t(this) }
}

pub static MATCHER_INT_PTR_T_VTABLE: rt::Const<(rt::VTable<MatcherVtableIntPtrT>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableIntPtrT {
        destroy: MatcherIntPtrT::destroy_int_ptr_t,
        delete: |p0| unsafe {
            MatcherIntPtrT::destroy_int_ptr_t(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseIntPtrT::describe_to(p0 as *const MatcherBaseIntPtrT, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseIntPtrT::describe_negation_to(p0 as *const MatcherBaseIntPtrT, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherObject) { MatcherObject::destroy_object_t_node(this) }
}

pub static MATCHER_OBJECT_2_VTABLE: rt::Const<(rt::VTable<MatcherVtableObject>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableObject {
        destroy: MatcherObject::destroy_object_t_node,
        delete: |p0| unsafe {
            MatcherObject::destroy_object_t_node(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseObject::describe_to(p0 as *const MatcherBaseObject, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseObject::describe_negation_to(p0 as *const MatcherBaseObject, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherSmi {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherSmi) { MatcherSmi::destroy_smi(this) }
}

pub static MATCHER_SMI_VTABLE: rt::Const<(rt::VTable<MatcherVtableSmi>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableSmi {
        destroy: MatcherSmi::destroy_smi,
        delete: |p0| unsafe {
            MatcherSmi::destroy_smi(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseSmi::describe_to(p0 as *const MatcherBaseSmi, p1) },
        describe_negation_to: |p0, p1| unsafe { MatcherBaseSmi::describe_negation_to(p0 as *const MatcherBaseSmi, p1) },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherUint32T {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherUint32T) { MatcherUint32T::destroy_uint32_t(this) }
}

pub static MATCHER_UINT32_T_VTABLE: rt::Const<(rt::VTable<MatcherVtableUint32T>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableUint32T {
        destroy: MatcherUint32T::destroy_uint32_t,
        delete: |p0| unsafe {
            MatcherUint32T::destroy_uint32_t(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseUint32T::describe_to(p0 as *const MatcherBaseUint32T, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseUint32T::describe_negation_to(p0 as *const MatcherBaseUint32T, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherUintPtrT {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherUintPtrT) { MatcherUintPtrT::destroy_uint_ptr_t(this) }
}

pub static MATCHER_UINT_PTR_T_VTABLE: rt::Const<(rt::VTable<MatcherVtableUintPtrT>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableUintPtrT {
        destroy: MatcherUintPtrT::destroy_uint_ptr_t,
        delete: |p0| unsafe {
            MatcherUintPtrT::destroy_uint_ptr_t(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseUintPtrT::describe_to(p0 as *const MatcherBaseUintPtrT, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseUintPtrT::describe_negation_to(p0 as *const MatcherBaseUintPtrT, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const TryAbortResult, TryAbortResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const TryAbortResult, TryAbortResult>) {
        Matcher::<*const TryAbortResult, TryAbortResult>::destroy_try_abort_result(this)
    }
}

pub static MATCHER_TRY_ABORT_RESULT_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const TryAbortResult, TryAbortResult>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const TryAbortResult, TryAbortResult> {
            destroy: Matcher::<*const TryAbortResult, TryAbortResult>::destroy_try_abort_result,
            delete: |p0| unsafe {
                Matcher::<*const TryAbortResult, TryAbortResult>::destroy_try_abort_result(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_to(
                    p0 as *const MatcherBase<*const TryAbortResult, TryAbortResult>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_negation_to(
                    p0 as *const MatcherBase<*const TryAbortResult, TryAbortResult>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for MatcherBasicBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherBasicBlock) { MatcherBasicBlock::destroy_basic_block_ptr_zone_vector(this) }
}

pub static MATCHER_BASIC_BLOCK_2_VTABLE: rt::Const<(rt::VTable<MatcherVtableBasicBlock>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtableBasicBlock {
            destroy: MatcherBasicBlock::destroy_basic_block_ptr_zone_vector,
            delete: |p0| unsafe {
                MatcherBasicBlock::destroy_basic_block_ptr_zone_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe { MatcherBaseBasicBlock::describe_to(p0 as *const MatcherBaseBasicBlock, p1) },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBaseBasicBlock::describe_negation_to(p0 as *const MatcherBaseBasicBlock, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for MatcherNodePtrZoneVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherNodePtrZoneVector) {
        MatcherNodePtrZoneVector::destroy_node_ptr_zone_vector(this)
    }
}

pub static MATCHER_NODE_PTR_ZONE_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherVtableNodePtrZoneVector>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtableNodePtrZoneVector {
            destroy: MatcherNodePtrZoneVector::destroy_node_ptr_zone_vector,
            delete: |p0| unsafe {
                MatcherNodePtrZoneVector::destroy_node_ptr_zone_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBaseNodePtrZoneVector::describe_to(p0 as *const MatcherBaseNodePtrZoneVector, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBaseNodePtrZoneVector::describe_negation_to(p0 as *const MatcherBaseNodePtrZoneVector, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const BasicBlock, BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const BasicBlock, BasicBlock>) {
        Matcher::<*const BasicBlock, BasicBlock>::destroy_basic_block(this)
    }
}

pub static MATCHER_BASIC_BLOCK_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const BasicBlock, BasicBlock>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const BasicBlock, BasicBlock> {
            destroy: Matcher::<*const BasicBlock, BasicBlock>::destroy_basic_block,
            delete: |p0| unsafe {
                Matcher::<*const BasicBlock, BasicBlock>::destroy_basic_block(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const BasicBlock, BasicBlock>::describe_to(
                    p0 as *const MatcherBase<*const BasicBlock, BasicBlock>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const BasicBlock, BasicBlock>::describe_negation_to(
                    p0 as *const MatcherBase<*const BasicBlock, BasicBlock>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const CallDescriptor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const CallDescriptor>) {
        <Matcher<*const CallDescriptor>>::destroy_call_descriptor(this)
    }
}

pub static MATCHER_CALL_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const CallDescriptor>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const CallDescriptor, *const CallDescriptor> {
            destroy: <Matcher<*const CallDescriptor>>::destroy_call_descriptor,
            delete: |p0| unsafe {
                <Matcher<*const CallDescriptor>>::destroy_call_descriptor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<*const CallDescriptor>>::describe_to(p0 as *const MatcherBase<*const CallDescriptor>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<*const CallDescriptor>>::describe_negation_to(
                    p0 as *const MatcherBase<*const CallDescriptor>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const NodeInputs, NodeInputs> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const NodeInputs, NodeInputs>) {
        Matcher::<*const NodeInputs, NodeInputs>::destroy_node_inputs(this)
    }
}

pub static MATCHER_NODE_INPUTS_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const NodeInputs, NodeInputs>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const NodeInputs, NodeInputs> {
            destroy: Matcher::<*const NodeInputs, NodeInputs>::destroy_node_inputs,
            delete: |p0| unsafe {
                Matcher::<*const NodeInputs, NodeInputs>::destroy_node_inputs(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const NodeInputs, NodeInputs>::describe_to(
                    p0 as *const MatcherBase<*const NodeInputs, NodeInputs>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const NodeInputs, NodeInputs>::describe_negation_to(
                    p0 as *const MatcherBase<*const NodeInputs, NodeInputs>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const NodeUses, NodeUses> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const NodeUses, NodeUses>) {
        Matcher::<*const NodeUses, NodeUses>::destroy_node_uses(this)
    }
}

pub static MATCHER_NODE_USES_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const NodeUses, NodeUses>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const NodeUses, NodeUses> {
            destroy: Matcher::<*const NodeUses, NodeUses>::destroy_node_uses,
            delete: |p0| unsafe {
                Matcher::<*const NodeUses, NodeUses>::destroy_node_uses(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const NodeUses, NodeUses>::describe_to(
                    p0 as *const MatcherBase<*const NodeUses, NodeUses>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const NodeUses, NodeUses>::describe_negation_to(
                    p0 as *const MatcherBase<*const NodeUses, NodeUses>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for MatcherU32BitMask {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherU32BitMask) { MatcherU32BitMask::destroy_u32_bit_mask(this) }
}

pub static MATCHER_U32_BIT_MASK_VTABLE: rt::Const<(rt::VTable<MatcherVtableU32BitMask>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtableU32BitMask {
            destroy: MatcherU32BitMask::destroy_u32_bit_mask,
            delete: |p0| unsafe {
                MatcherU32BitMask::destroy_u32_bit_mask(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe { MatcherBaseU32BitMask::describe_to(p0 as *const MatcherBaseU32BitMask, p1) },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBaseU32BitMask::describe_negation_to(p0 as *const MatcherBaseU32BitMask, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const BitMaskUsize, BitMaskUsize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const BitMaskUsize, BitMaskUsize>) {
        Matcher::<*const BitMaskUsize, BitMaskUsize>::destroy_usize_bit_mask(this)
    }
}

pub static MATCHER_USIZE_BIT_MASK_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const BitMaskUsize, BitMaskUsize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const BitMaskUsize, BitMaskUsize> {
            destroy: Matcher::<*const BitMaskUsize, BitMaskUsize>::destroy_usize_bit_mask,
            delete: |p0| unsafe {
                Matcher::<*const BitMaskUsize, BitMaskUsize>::destroy_usize_bit_mask(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const BitMaskUsize, BitMaskUsize>::describe_to(
                    p0 as *const MatcherBase<*const BitMaskUsize, BitMaskUsize>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const BitMaskUsize, BitMaskUsize>::describe_negation_to(
                    p0 as *const MatcherBase<*const BitMaskUsize, BitMaskUsize>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const Status, Status> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const Status, Status>) {
        Matcher::<*const Status, Status>::destroy_status(this)
    }
}

pub static MATCHER_STATUS_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const Status, Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const Status, Status> {
            destroy: Matcher::<*const Status, Status>::destroy_status,
            delete: |p0| unsafe {
                Matcher::<*const Status, Status>::destroy_status(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const Status, Status>::describe_to(p0 as *const MatcherBase<*const Status, Status>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const Status, Status>::describe_negation_to(
                    p0 as *const MatcherBase<*const Status, Status>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<EmbedderStackState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<EmbedderStackState>) {
        <Matcher<EmbedderStackState>>::destroy_embedder_stack_state(this)
    }
}

pub static MATCHER_EMBEDDER_STACK_STATE_2_VTABLE: rt::Const<(rt::VTable<Matcher_2<EmbedderStackState>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<EmbedderStackState, EmbedderStackState> {
            destroy: <Matcher<EmbedderStackState>>::destroy_embedder_stack_state,
            delete: |p0| unsafe {
                <Matcher<EmbedderStackState>>::destroy_embedder_stack_state(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<EmbedderStackState>>::describe_to(p0 as *const MatcherBase<EmbedderStackState>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<EmbedderStackState>>::describe_negation_to(
                    p0 as *const MatcherBase<EmbedderStackState>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<GCConfig> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<GCConfig>) { <Matcher<GCConfig>>::destroy_gc_config(this) }
}

pub static MATCHER_GC_CONFIG_VTABLE: rt::Const<(rt::VTable<Matcher_2<GCConfig>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<GCConfig, GCConfig> {
        destroy: <Matcher<GCConfig>>::destroy_gc_config,
        delete: |p0| unsafe {
            <Matcher<GCConfig>>::destroy_gc_config(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { <MatcherBase<GCConfig>>::describe_to(p0 as *const MatcherBase<GCConfig>, p1) },
        describe_negation_to: |p0, p1| unsafe {
            <MatcherBase<GCConfig>>::describe_negation_to(p0 as *const MatcherBase<GCConfig>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<f64>) { <Matcher<f64>>::destroy_f64(this) }
}

pub static MATCHER_F64_2_VTABLE: rt::Const<(rt::VTable<Matcher_2<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<f64, f64> {
        destroy: <Matcher<f64>>::destroy_f64,
        delete: |p0| unsafe {
            <Matcher<f64>>::destroy_f64(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { <MatcherBase<f64>>::describe_to(p0 as *const MatcherBase<f64>, p1) },
        describe_negation_to: |p0, p1| unsafe {
            <MatcherBase<f64>>::describe_negation_to(p0 as *const MatcherBase<f64>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<f32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<f32>) { <Matcher<f32>>::destroy_f32(this) }
}

pub static MATCHER_F32_VTABLE: rt::Const<(rt::VTable<Matcher_2<f32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<f32, f32> {
        destroy: <Matcher<f32>>::destroy_f32,
        delete: |p0| unsafe {
            <Matcher<f32>>::destroy_f32(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { <MatcherBase<f32>>::describe_to(p0 as *const MatcherBase<f32>, p1) },
        describe_negation_to: |p0, p1| unsafe {
            <MatcherBase<f32>>::describe_negation_to(p0 as *const MatcherBase<f32>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<i32>) { <Matcher<i32>>::destroy_i32(this) }
}

pub static MATCHER_I32_2_VTABLE: rt::Const<(rt::VTable<Matcher_2<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<i32, i32> {
        destroy: <Matcher<i32>>::destroy_i32,
        delete: |p0| unsafe {
            <Matcher<i32>>::destroy_i32(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { <MatcherBase<i32>>::describe_to(p0 as *const MatcherBase<i32>, p1) },
        describe_negation_to: |p0, p1| unsafe {
            <MatcherBase<i32>>::describe_negation_to(p0 as *const MatcherBase<i32>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<isize>) { <Matcher<isize>>::destroy_isize(this) }
}

pub static MATCHER_ISIZE_VTABLE: rt::Const<(rt::VTable<Matcher_2<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<isize, isize> {
        destroy: <Matcher<isize>>::destroy_isize,
        delete: |p0| unsafe {
            <Matcher<isize>>::destroy_isize(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { <MatcherBase<isize>>::describe_to(p0 as *const MatcherBase<isize>, p1) },
        describe_negation_to: |p0, p1| unsafe {
            <MatcherBase<isize>>::describe_negation_to(p0 as *const MatcherBase<isize>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<UniquePtrIdleTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<UniquePtrIdleTask>) { <Matcher<UniquePtrIdleTask>>::destroy_idle_task(this) }
}

pub static MATCHER_IDLE_TASK_VTABLE: rt::Const<(rt::VTable<Matcher_2<UniquePtrIdleTask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<UniquePtrIdleTask, UniquePtrIdleTask> {
            destroy: <Matcher<UniquePtrIdleTask>>::destroy_idle_task,
            delete: |p0| unsafe {
                <Matcher<UniquePtrIdleTask>>::destroy_idle_task(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<UniquePtrIdleTask>>::describe_to(p0 as *const MatcherBase<UniquePtrIdleTask>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<UniquePtrIdleTask>>::describe_negation_to(p0 as *const MatcherBase<UniquePtrIdleTask>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<UniquePtrTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<UniquePtrTask>) { <Matcher<UniquePtrTask>>::destroy_task_unique_ptr(this) }
}

pub static MATCHER_TASK_TASK_VTABLE: rt::Const<(rt::VTable<Matcher_2<UniquePtrTask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<UniquePtrTask, UniquePtrTask> {
            destroy: <Matcher<UniquePtrTask>>::destroy_task_unique_ptr,
            delete: |p0| unsafe {
                <Matcher<UniquePtrTask>>::destroy_task_unique_ptr(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<UniquePtrTask>>::describe_to(p0 as *const MatcherBase<UniquePtrTask>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<UniquePtrTask>>::describe_negation_to(p0 as *const MatcherBase<UniquePtrTask>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<u32>) { <Matcher<u32>>::destroy_u32(this) }
}

pub static MATCHER_U32_2_VTABLE: rt::Const<(rt::VTable<Matcher_2<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<u32, u32> {
        destroy: <Matcher<u32>>::destroy_u32,
        delete: |p0| unsafe {
            <Matcher<u32>>::destroy_u32(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { <MatcherBase<u32>>::describe_to(p0 as *const MatcherBase<u32>, p1) },
        describe_negation_to: |p0, p1| unsafe {
            <MatcherBase<u32>>::describe_negation_to(p0 as *const MatcherBase<u32>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<usize>) { <Matcher<usize>>::destroy_usize(this) }
}

pub static MATCHER_USIZE_2_VTABLE: rt::Const<(rt::VTable<Matcher_2<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<usize, usize> {
        destroy: <Matcher<usize>>::destroy_usize,
        delete: |p0| unsafe {
            <Matcher<usize>>::destroy_usize(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { <MatcherBase<usize>>::describe_to(p0 as *const MatcherBase<usize>, p1) },
        describe_negation_to: |p0, p1| unsafe {
            <MatcherBase<usize>>::describe_negation_to(p0 as *const MatcherBase<usize>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*mut Isolate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*mut Isolate>) { <Matcher<*mut Isolate>>::destroy_isolate_ptr(this) }
}

pub static MATCHER_ISOLATE_PTR_VTABLE: rt::Const<(rt::VTable<Matcher_2<*mut Isolate>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*mut Isolate, *mut Isolate> {
            destroy: <Matcher<*mut Isolate>>::destroy_isolate_ptr,
            delete: |p0| unsafe {
                <Matcher<*mut Isolate>>::destroy_isolate_ptr(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<*mut Isolate>>::describe_to(p0 as *const MatcherBase<*mut Isolate>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<*mut Isolate>>::describe_negation_to(p0 as *const MatcherBase<*mut Isolate>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<Local<v8_object::Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<Local<v8_object::Object>>) {
        <Matcher<Local<v8_object::Object>>>::destroy_object_local(this)
    }
}

pub static MATCHER_OBJECT_VTABLE: rt::Const<(rt::VTable<Matcher_2<Local<v8_object::Object>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<Local<v8_object::Object>, Local<v8_object::Object>> {
            destroy: <Matcher<Local<v8_object::Object>>>::destroy_object_local,
            delete: |p0| unsafe {
                <Matcher<Local<v8_object::Object>>>::destroy_object_local(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<Local<v8_object::Object>>>::describe_to(
                    p0 as *const MatcherBase<Local<v8_object::Object>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<Local<v8_object::Object>>>::describe_negation_to(
                    p0 as *const MatcherBase<Local<v8_object::Object>>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<Local<SharedArrayBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<Local<SharedArrayBuffer>>) {
        <Matcher<Local<SharedArrayBuffer>>>::destroy_shared_array_buffer(this)
    }
}

pub static MATCHER_SHARED_ARRAY_BUFFER_VTABLE: rt::Const<(rt::VTable<Matcher_2<Local<SharedArrayBuffer>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>> {
            destroy: <Matcher<Local<SharedArrayBuffer>>>::destroy_shared_array_buffer,
            delete: |p0| unsafe {
                <Matcher<Local<SharedArrayBuffer>>>::destroy_shared_array_buffer(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<Local<SharedArrayBuffer>>>::describe_to(
                    p0 as *const MatcherBase<Local<SharedArrayBuffer>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<Local<SharedArrayBuffer>>>::describe_negation_to(
                    p0 as *const MatcherBase<Local<SharedArrayBuffer>>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for MatcherFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherFn) { MatcherFn::destroy_fn(this) }
}

pub static MATCHER_FN_VTABLE: rt::Const<(rt::VTable<MatcherVtableFn>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableFn {
        destroy: MatcherFn::destroy_fn,
        delete: |p0| unsafe {
            MatcherFn::destroy_fn(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseFn::describe_to(p0 as *const MatcherBaseFn, p1) },
        describe_negation_to: |p0, p1| unsafe { MatcherBaseFn::describe_negation_to(p0 as *const MatcherBaseFn, p1) },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<ExternalReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<ExternalReference>) {
        <Matcher<ExternalReference>>::destroy_external_reference(this)
    }
}

pub static MATCHER_EXTERNAL_REFERENCE_VTABLE: rt::Const<(rt::VTable<Matcher_2<ExternalReference>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<ExternalReference, ExternalReference> {
            destroy: <Matcher<ExternalReference>>::destroy_external_reference,
            delete: |p0| unsafe {
                <Matcher<ExternalReference>>::destroy_external_reference(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<ExternalReference>>::describe_to(p0 as *const MatcherBase<ExternalReference>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<ExternalReference>>::describe_negation_to(p0 as *const MatcherBase<ExternalReference>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<Handle<HeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<Handle<HeapObject>>) {
        <Matcher<Handle<HeapObject>>>::destroy_heap_object(this)
    }
}

pub static MATCHER_HEAP_OBJECT_VTABLE: rt::Const<(rt::VTable<Matcher_2<Handle<HeapObject>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<Handle<HeapObject>, Handle<HeapObject>> {
            destroy: <Matcher<Handle<HeapObject>>>::destroy_heap_object,
            delete: |p0| unsafe {
                <Matcher<Handle<HeapObject>>>::destroy_heap_object(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<Handle<HeapObject>>>::describe_to(p0 as *const MatcherBase<Handle<HeapObject>>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<Handle<HeapObject>>>::describe_negation_to(
                    p0 as *const MatcherBase<Handle<HeapObject>>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<MachineRepresentation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<MachineRepresentation>) {
        <Matcher<MachineRepresentation>>::destroy_machine_representation(this)
    }
}

pub static MATCHER_MACHINE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<Matcher_2<MachineRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<MachineRepresentation, MachineRepresentation> {
            destroy: <Matcher<MachineRepresentation>>::destroy_machine_representation,
            delete: |p0| unsafe {
                <Matcher<MachineRepresentation>>::destroy_machine_representation(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<MachineRepresentation>>::describe_to(p0 as *const MatcherBase<MachineRepresentation>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<MachineRepresentation>>::describe_negation_to(
                    p0 as *const MatcherBase<MachineRepresentation>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<MachineType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<MachineType>) { <Matcher<MachineType>>::destroy_machine_type(this) }
}

pub static MATCHER_MACHINE_TYPE_VTABLE: rt::Const<(rt::VTable<Matcher_2<MachineType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<MachineType, MachineType> {
            destroy: <Matcher<MachineType>>::destroy_machine_type,
            delete: |p0| unsafe {
                <Matcher<MachineType>>::destroy_machine_type(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<MachineType>>::describe_to(p0 as *const MatcherBase<MachineType>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<MachineType>>::describe_negation_to(p0 as *const MatcherBase<MachineType>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const *mut BasicBlock, *mut BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>) {
        Matcher::<*const *mut BasicBlock, *mut BasicBlock>::destroy_basic_block_ptr(this)
    }
}

pub static MATCHER_BASIC_BLOCK_PTR_VTABLE: rt::Const<
    (rt::VTable<Matcher_2<*const *mut BasicBlock, *mut BasicBlock>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*const *mut BasicBlock, *mut BasicBlock> {
        destroy: Matcher::<*const *mut BasicBlock, *mut BasicBlock>::destroy_basic_block_ptr,
        delete: |p0| unsafe {
            Matcher::<*const *mut BasicBlock, *mut BasicBlock>::destroy_basic_block_ptr(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::describe_to(
                p0 as *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::describe_negation_to(
                p0 as *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_CONTEXT_ACCESS_VTABLE: rt::Const<(rt::VTable<Matcher_2<ContextAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<ContextAccess, ContextAccess> {
            destroy: <Matcher<ContextAccess>>::destroy_context_access,
            delete: |p0| unsafe {
                <Matcher<ContextAccess>>::destroy_context_access(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<ContextAccess>>::describe_to(p0 as *const MatcherBase<ContextAccess>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<ContextAccess>>::describe_negation_to(p0 as *const MatcherBase<ContextAccess>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_ELEMENT_ACCESS_VTABLE: rt::Const<(rt::VTable<Matcher_2<ElementAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<ElementAccess, ElementAccess> {
            destroy: <Matcher<ElementAccess>>::destroy_element_access,
            delete: |p0| unsafe {
                <Matcher<ElementAccess>>::destroy_element_access(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<ElementAccess>>::describe_to(p0 as *const MatcherBase<ElementAccess>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<ElementAccess>>::describe_negation_to(p0 as *const MatcherBase<ElementAccess>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<FieldAccess> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<FieldAccess>) { <Matcher<FieldAccess>>::destroy_field_access(this) }
}

pub static MATCHER_FIELD_ACCESS_VTABLE: rt::Const<(rt::VTable<Matcher_2<FieldAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<FieldAccess, FieldAccess> {
            destroy: <Matcher<FieldAccess>>::destroy_field_access,
            delete: |p0| unsafe {
                <Matcher<FieldAccess>>::destroy_field_access(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<FieldAccess>>::describe_to(p0 as *const MatcherBase<FieldAccess>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<FieldAccess>>::describe_negation_to(p0 as *const MatcherBase<FieldAccess>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_IF_VALUE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Matcher_2<IfValueParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<IfValueParameters, IfValueParameters> {
            destroy: <Matcher<IfValueParameters>>::destroy_if_value_parameters,
            delete: |p0| unsafe {
                <Matcher<IfValueParameters>>::destroy_if_value_parameters(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<IfValueParameters>>::describe_to(p0 as *const MatcherBase<IfValueParameters>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<IfValueParameters>>::describe_negation_to(p0 as *const MatcherBase<IfValueParameters>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*mut Node>) { <Matcher<*mut Node>>::destroy_node_ptr(this) }
}

pub static MATCHER_NODE_PTR_VTABLE: rt::Const<(rt::VTable<Matcher_2<*mut Node>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<*mut Node, *mut Node> {
        destroy: <Matcher<*mut Node>>::destroy_node_ptr,
        delete: |p0| unsafe {
            <Matcher<*mut Node>>::destroy_node_ptr(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { <MatcherBase<*mut Node>>::describe_to(p0 as *const MatcherBase<*mut Node>, p1) },
        describe_negation_to: |p0, p1| unsafe {
            <MatcherBase<*mut Node>>::describe_negation_to(p0 as *const MatcherBase<*mut Node>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const *mut Node, *mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const *mut Node, *mut Node>) {
        Matcher::<*const *mut Node, *mut Node>::destroy_node_ptr(this)
    }
}

pub static MATCHER_NODE_PTR_2_VTABLE: rt::Const<(rt::VTable<Matcher_2<*const *mut Node, *mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<*const *mut Node, *mut Node> {
            destroy: Matcher::<*const *mut Node, *mut Node>::destroy_node_ptr,
            delete: |p0| unsafe {
                Matcher::<*const *mut Node, *mut Node>::destroy_node_ptr(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const *mut Node, *mut Node>::describe_to(
                    p0 as *const MatcherBase<*const *mut Node, *mut Node>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const *mut Node, *mut Node>::describe_negation_to(
                    p0 as *const MatcherBase<*const *mut Node, *mut Node>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<NumberOperationHint> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<NumberOperationHint>) {
        <Matcher<NumberOperationHint>>::destroy_number_operation_hint(this)
    }
}

pub static MATCHER_NUMBER_OPERATION_HINT_VTABLE: rt::Const<(rt::VTable<Matcher_2<NumberOperationHint>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<NumberOperationHint, NumberOperationHint> {
            destroy: <Matcher<NumberOperationHint>>::destroy_number_operation_hint,
            delete: |p0| unsafe {
                <Matcher<NumberOperationHint>>::destroy_number_operation_hint(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<NumberOperationHint>>::describe_to(p0 as *const MatcherBase<NumberOperationHint>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<NumberOperationHint>>::describe_negation_to(
                    p0 as *const MatcherBase<NumberOperationHint>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_OBJECT_ACCESS_VTABLE: rt::Const<(rt::VTable<Matcher_2<ObjectAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<ObjectAccess, ObjectAccess> {
            destroy: <Matcher<ObjectAccess>>::destroy_object_access,
            delete: |p0| unsafe {
                <Matcher<ObjectAccess>>::destroy_object_access(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<ObjectAccess>>::describe_to(p0 as *const MatcherBase<ObjectAccess>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<ObjectAccess>>::describe_negation_to(p0 as *const MatcherBase<ObjectAccess>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_STACK_SLOT_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<Matcher_2<StackSlotRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<StackSlotRepresentation, StackSlotRepresentation> {
            destroy: <Matcher<StackSlotRepresentation>>::destroy_stack_slot_representation,
            delete: |p0| unsafe {
                <Matcher<StackSlotRepresentation>>::destroy_stack_slot_representation(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<StackSlotRepresentation>>::describe_to(
                    p0 as *const MatcherBase<StackSlotRepresentation>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<StackSlotRepresentation>>::describe_negation_to(
                    p0 as *const MatcherBase<StackSlotRepresentation>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<StoreRepresentation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<StoreRepresentation>) {
        <Matcher<StoreRepresentation>>::destroy_store_representation(this)
    }
}

pub static MATCHER_STORE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<Matcher_2<StoreRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_2::<StoreRepresentation, StoreRepresentation> {
            destroy: <Matcher<StoreRepresentation>>::destroy_store_representation,
            delete: |p0| unsafe {
                <Matcher<StoreRepresentation>>::destroy_store_representation(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<StoreRepresentation>>::describe_to(p0 as *const MatcherBase<StoreRepresentation>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<StoreRepresentation>>::describe_negation_to(
                    p0 as *const MatcherBase<StoreRepresentation>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<Status> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<Status>) { <Matcher<Status>>::destroy_status(this) }
}

pub static MATCHER_STATUS_2_VTABLE: rt::Const<(rt::VTable<Matcher_2<Status>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_2::<Status, Status> {
        destroy: <Matcher<Status>>::destroy_status,
        delete: |p0| unsafe {
            <Matcher<Status>>::destroy_status(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { <MatcherBase<Status>>::describe_to(p0 as *const MatcherBase<Status>, p1) },
        describe_negation_to: |p0, p1| unsafe {
            <MatcherBase<Status>>::describe_negation_to(p0 as *const MatcherBase<Status>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl MonomorphicImplStringEndsWithMatcher {
    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const EndsWithMatcher) {
        *(this as *mut MatcherInterfaceVtable<*const basic_string<i8>>) =
            MatcherInterfaceVtable::<*const basic_string<i8>>::new();
        (*this).base.base.vptr =
            &raw const MONOMORPHIC_IMPL_STRING_ENDS_WITH_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        EndsWithMatcher::construct_copy(&raw mut (*this).impl_, impl_);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        EndsWithMatcher::describe_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        EndsWithMatcher::describe_negation_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const basic_string<i8>,
        listener: *mut MatchResultListener,
    ) -> bool {
        EndsWithMatcher::match_and_explain(&raw const (*this).impl_, x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const MONOMORPHIC_IMPL_STRING_ENDS_WITH_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        EndsWithMatcher::destroy(&raw mut (*this).impl_);
        MatcherInterfaceVtable::<*const basic_string<i8>>::destroy(
            this as *mut MatcherInterfaceVtable<*const basic_string<i8>>,
        );
    }
}

impl PolymorphicMatcherMonomorphicImplVtable<FieldMatcher, *const GCConfig> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const FieldMatcher) {
        *(this as *mut MatcherInterfaceVtable<*const GCConfig>) = MatcherInterfaceVtable::<*const GCConfig>::new();
        (*this).base.base.vptr = &raw const MONOMORPHIC_IMPL_GC_CONFIG_VTABLE.0.0.slots as *const rt::Table;
        FieldMatcher::construct_copy(&raw mut (*this).impl_, impl_);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        FieldMatcher::describe_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        FieldMatcher::describe_negation_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, x: *const GCConfig, listener: *mut MatchResultListener) -> bool {
        FieldMatcher::match_and_explain(&raw const (*this).impl_, x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const MONOMORPHIC_IMPL_GC_CONFIG_VTABLE.0.0.slots as *const rt::Table;
        FieldMatcher::destroy(&raw mut (*this).impl_);
        MatcherInterfaceVtable::<*const GCConfig>::destroy(this as *mut MatcherInterfaceVtable<*const GCConfig>);
    }
}

impl MonomorphicImplStringHasSubstrMatcher {
    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const HasSubstrMatcher) {
        *(this as *mut MatcherInterfaceVtable<*const basic_string<i8>>) =
            MatcherInterfaceVtable::<*const basic_string<i8>>::new();
        (*this).base.base.vptr =
            &raw const MONOMORPHIC_IMPL_STRING_HAS_SUBSTR_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        HasSubstrMatcher::construct_copy(&raw mut (*this).impl_, impl_);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        HasSubstrMatcher::describe_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        HasSubstrMatcher::describe_negation_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const basic_string<i8>,
        listener: *mut MatchResultListener,
    ) -> bool {
        HasSubstrMatcher::match_and_explain(&raw const (*this).impl_, x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const MONOMORPHIC_IMPL_STRING_HAS_SUBSTR_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        HasSubstrMatcher::destroy(&raw mut (*this).impl_);
        MatcherInterfaceVtable::<*const basic_string<i8>>::destroy(
            this as *mut MatcherInterfaceVtable<*const basic_string<i8>>,
        );
    }
}

impl PolymorphicMatcherMonomorphicImplVtable<IsEmptyMatcher, *const UnorderedSetString> {
    #[inline]
    pub unsafe fn new(impl_: IsEmptyMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const UnorderedSetString>::new(),
            impl_,
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MONOMORPHIC_IMPL_STRING_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { (*this).impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        (*this).impl_.describe_negation_to(os);
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const UnorderedSetString,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*this).impl_.match_and_explain(x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*const UnorderedSetString>::destroy(
            this as *mut MatcherInterfaceVtable<*const UnorderedSetString>,
        );
    }
}

impl PolymorphicMatcherMonomorphicImplVtable<IsNullMatcher, *const UniquePtrTask> {
    #[inline]
    pub unsafe fn new(impl_: IsNullMatcher) -> Self {
        let mut this =
            Self { base: MatcherInterfaceVtable::<*const UniquePtrTask>::new(), impl_, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const MONOMORPHIC_IMPL_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { (*this).impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        (*this).impl_.describe_negation_to(os);
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const UniquePtrTask,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*this).impl_.match_and_explain_task(*x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*const UniquePtrTask>::destroy(
            this as *mut MatcherInterfaceVtable<*const UniquePtrTask>,
        );
    }
}

impl PolymorphicMatcherMonomorphicImplVtable<IsNullMatcher, *const *mut Node> {
    #[inline]
    pub unsafe fn new(impl_: IsNullMatcher) -> Self {
        let mut this =
            Self { base: MatcherInterfaceVtable::<*const *mut Node>::new(), impl_, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const MONOMORPHIC_IMPL_NODE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { (*this).impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        (*this).impl_.describe_negation_to(os);
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*this).impl_.match_and_explain_node(*x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*const *mut Node>::destroy(this as *mut MatcherInterfaceVtable<*const *mut Node>);
    }
}

impl MonomorphicImplMatchesRegexMatcher {
    #[inline]
    pub unsafe fn new(impl_: *const MatchesRegexMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const basic_string<i8>>::new(),
            impl_: MatchesRegexMatcher::new_copy(impl_),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MONOMORPHIC_IMPL_MATCHES_REGEX_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatchesRegexMatcher::describe_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        MatchesRegexMatcher::describe_negation_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const basic_string<i8>,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatchesRegexMatcher::match_and_explain(&raw const (*this).impl_, x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const MONOMORPHIC_IMPL_MATCHES_REGEX_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        MatchesRegexMatcher::destroy(&raw mut (*this).impl_);
        MatcherInterfaceVtable::<*const basic_string<i8>>::destroy(
            this as *mut MatcherInterfaceVtable<*const basic_string<i8>>,
        );
    }
}

impl MonomorphicImplStringStartsWithMatcher {
    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const StartsWithMatcher) {
        *(this as *mut MatcherInterfaceVtable<*const basic_string<i8>>) =
            MatcherInterfaceVtable::<*const basic_string<i8>>::new();
        (*this).base.base.vptr =
            &raw const MONOMORPHIC_IMPL_STRING_STARTS_WITH_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        StartsWithMatcher::construct_copy(&raw mut (*this).impl_, impl_);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        StartsWithMatcher::describe_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        StartsWithMatcher::describe_negation_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const basic_string<i8>,
        listener: *mut MatchResultListener,
    ) -> bool {
        StartsWithMatcher::match_and_explain(&raw const (*this).impl_, x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const MONOMORPHIC_IMPL_STRING_STARTS_WITH_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        StartsWithMatcher::destroy(&raw mut (*this).impl_);
        MatcherInterfaceVtable::<*const basic_string<i8>>::destroy(
            this as *mut MatcherInterfaceVtable<*const basic_string<i8>>,
        );
    }
}

impl PolymorphicMatcherMonomorphicImplVtable<StrEqualityMatcher, *const *mut i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const StrEqualityMatcher) {
        *(this as *mut MatcherInterfaceVtable<*const *mut i8>) = MatcherInterfaceVtable::<*const *mut i8>::new();
        (*this).base.base.vptr = &raw const MONOMORPHIC_IMPL_I8_VTABLE.0.0.slots as *const rt::Table;
        StrEqualityMatcher::construct_copy(&raw mut (*this).impl_, impl_);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        StrEqualityMatcher::describe_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        StrEqualityMatcher::describe_negation_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, x: *const *mut i8, listener: *mut MatchResultListener) -> bool {
        StrEqualityMatcher::match_and_explain(&raw const (*this).impl_, *x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const MONOMORPHIC_IMPL_I8_VTABLE.0.0.slots as *const rt::Table;
        StrEqualityMatcher::destroy(&raw mut (*this).impl_);
        MatcherInterfaceVtable::<*const *mut i8>::destroy(this as *mut MatcherInterfaceVtable<*const *mut i8>);
    }
}

impl PolymorphicMatcher<MatchesRegexMatcher> {
    #[inline]
    pub unsafe fn from_matches_regex_matcher(an_impl: *const MatchesRegexMatcher) -> Self {
        Self { impl_: MatchesRegexMatcher::new_copy(an_impl) }
    }

    #[inline]
    pub unsafe fn to_string_matcher_matches_regex_matcher(ret: *mut MatcherString, this: *const Self) {
        MatcherString::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<MonomorphicImplMatchesRegexMatcher>())
                    as *mut MonomorphicImplMatchesRegexMatcher,
                MonomorphicImplMatchesRegexMatcher::new(&raw const (*this).impl_),
            ) as *const MatcherInterfaceVtable<*const basic_string<i8>>,
        );
    }
}

impl PolymorphicMatcher<FieldMatcher> {
    #[inline]
    pub unsafe fn to_gc_config_matcher(ret: *mut Matcher<GCConfig>, this: *const Self) {
        let p = rt::operator_new(size_of::<PolymorphicMatcherMonomorphicImplVtable<FieldMatcher, *const GCConfig>>())
            as *mut PolymorphicMatcherMonomorphicImplVtable<FieldMatcher, *const GCConfig>;
        PolymorphicMatcherMonomorphicImplVtable::<FieldMatcher, *const GCConfig>::construct(
            p,
            &raw const (*this).impl_,
        );
        <Matcher<GCConfig>>::construct(ret, p as *const MatcherInterfaceVtable<*const GCConfig>);
    }
}

impl PolymorphicMatcher<IsEmptyMatcher> {
    #[inline]
    pub unsafe fn to_string_unordered_set_matcher(
        ret: *mut Matcher<*const UnorderedSetString, UnorderedSetString>,
        this: *const Self,
    ) {
        Matcher::<*const UnorderedSetString, UnorderedSetString>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<
                    PolymorphicMatcherMonomorphicImplVtable<IsEmptyMatcher, *const UnorderedSetString>,
                >())
                    as *mut PolymorphicMatcherMonomorphicImplVtable<IsEmptyMatcher, *const UnorderedSetString>,
                PolymorphicMatcherMonomorphicImplVtable::<IsEmptyMatcher, *const UnorderedSetString>::new(
                    (*this).impl_,
                ),
            ) as *const MatcherInterfaceVtable<*const UnorderedSetString>,
        );
    }
}

impl PolymorphicMatcher<IsNullMatcher> {
    #[inline]
    pub unsafe fn to_task_unique_ptr_matcher(
        ret: *mut Matcher<*const UniquePtrTask, UniquePtrTask>,
        this: *const Self,
    ) {
        Matcher::<*const UniquePtrTask, UniquePtrTask>::construct(
            ret,
            rt::new_at(
                rt::operator_new(
                    size_of::<PolymorphicMatcherMonomorphicImplVtable<IsNullMatcher, *const UniquePtrTask>>(),
                ) as *mut PolymorphicMatcherMonomorphicImplVtable<IsNullMatcher, *const UniquePtrTask>,
                PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const UniquePtrTask>::new((*this).impl_),
            ) as *const MatcherInterfaceVtable<*const UniquePtrTask>,
        );
    }

    #[inline]
    pub unsafe fn to_node_ptr_matcher(ret: *mut Matcher<*const *mut Node, *mut Node>, this: *const Self) {
        Matcher::<*const *mut Node, *mut Node>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<PolymorphicMatcherMonomorphicImplVtable<IsNullMatcher, *const *mut Node>>())
                    as *mut PolymorphicMatcherMonomorphicImplVtable<IsNullMatcher, *const *mut Node>,
                PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const *mut Node>::new((*this).impl_),
            ) as *const MatcherInterfaceVtable<*const *mut Node>,
        );
    }
}

impl PolymorphicMatcher<StrEqualityMatcher> {
    #[inline]
    pub unsafe fn to_i8_ptr_matcher(ret: *mut Matcher<*const *mut i8, *mut i8>, this: *const Self) {
        let p =
            rt::operator_new(size_of::<PolymorphicMatcherMonomorphicImplVtable<StrEqualityMatcher, *const *mut i8>>())
                as *mut PolymorphicMatcherMonomorphicImplVtable<StrEqualityMatcher, *const *mut i8>;
        PolymorphicMatcherMonomorphicImplVtable::<StrEqualityMatcher, *const *mut i8>::construct(
            p,
            &raw const (*this).impl_,
        );
        Matcher::<*const *mut i8, *mut i8>::construct(ret, p as *const MatcherInterfaceVtable<*const *mut i8>);
    }
}

pub static MONOMORPHIC_IMPL_STRING_ENDS_WITH_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtableStringEndsWithMatcher>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtableStringEndsWithMatcher {
        destroy: MonomorphicImplStringEndsWithMatcher::destroy,
        delete: |p0| unsafe {
            MonomorphicImplStringEndsWithMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MonomorphicImplStringEndsWithMatcher::describe_to,
        describe_negation_to: MonomorphicImplStringEndsWithMatcher::describe_negation_to,
        match_and_explain: MonomorphicImplStringEndsWithMatcher::match_and_explain,
    },
},));

pub static MONOMORPHIC_IMPL_GC_CONFIG_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable_2<FieldMatcher, *const GCConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable_2::<FieldMatcher, *const GCConfig> {
        destroy: PolymorphicMatcherMonomorphicImplVtable::<FieldMatcher, *const GCConfig>::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImplVtable::<FieldMatcher, *const GCConfig>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImplVtable::<FieldMatcher, *const GCConfig>::describe_to,
        describe_negation_to:
            PolymorphicMatcherMonomorphicImplVtable::<FieldMatcher, *const GCConfig>::describe_negation_to,
        match_and_explain: PolymorphicMatcherMonomorphicImplVtable::<FieldMatcher, *const GCConfig>::match_and_explain,
    },
},));

pub static MONOMORPHIC_IMPL_STRING_HAS_SUBSTR_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtableStringHasSubstrMatcher>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtableStringHasSubstrMatcher {
        destroy: MonomorphicImplStringHasSubstrMatcher::destroy,
        delete: |p0| unsafe {
            MonomorphicImplStringHasSubstrMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MonomorphicImplStringHasSubstrMatcher::describe_to,
        describe_negation_to: MonomorphicImplStringHasSubstrMatcher::describe_negation_to,
        match_and_explain: MonomorphicImplStringHasSubstrMatcher::match_and_explain,
    },
},));

pub static MONOMORPHIC_IMPL_STRING_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable_2<IsEmptyMatcher, *const UnorderedSetString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable_2::<IsEmptyMatcher, *const UnorderedSetString> {
        destroy: PolymorphicMatcherMonomorphicImplVtable::<IsEmptyMatcher, *const UnorderedSetString>::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImplVtable::<IsEmptyMatcher, *const UnorderedSetString>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImplVtable::<IsEmptyMatcher, *const UnorderedSetString>::describe_to,
        describe_negation_to:
            PolymorphicMatcherMonomorphicImplVtable::<IsEmptyMatcher, *const UnorderedSetString>::describe_negation_to,
        match_and_explain:
            PolymorphicMatcherMonomorphicImplVtable::<IsEmptyMatcher, *const UnorderedSetString>::match_and_explain,
    },
},));

pub static MONOMORPHIC_IMPL_TASK_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable_2<IsNullMatcher, *const UniquePtrTask>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable_2::<IsNullMatcher, *const UniquePtrTask> {
        destroy: PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const UniquePtrTask>::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const UniquePtrTask>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const UniquePtrTask>::describe_to,
        describe_negation_to:
            PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const UniquePtrTask>::describe_negation_to,
        match_and_explain:
            PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const UniquePtrTask>::match_and_explain,
    },
},));

pub static MONOMORPHIC_IMPL_NODE_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable_2<IsNullMatcher, *const *mut Node>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable_2::<IsNullMatcher, *const *mut Node> {
        destroy: PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const *mut Node>::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const *mut Node>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const *mut Node>::describe_to,
        describe_negation_to:
            PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const *mut Node>::describe_negation_to,
        match_and_explain:
            PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const *mut Node>::match_and_explain,
    },
},));

pub static MONOMORPHIC_IMPL_MATCHES_REGEX_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtableMatchesRegexMatcher>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtableMatchesRegexMatcher {
        destroy: MonomorphicImplMatchesRegexMatcher::destroy,
        delete: |p0| unsafe {
            MonomorphicImplMatchesRegexMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MonomorphicImplMatchesRegexMatcher::describe_to,
        describe_negation_to: MonomorphicImplMatchesRegexMatcher::describe_negation_to,
        match_and_explain: MonomorphicImplMatchesRegexMatcher::match_and_explain,
    },
},));

pub static MONOMORPHIC_IMPL_STRING_STARTS_WITH_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtableStringStartsWithMatcher>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtableStringStartsWithMatcher {
        destroy: MonomorphicImplStringStartsWithMatcher::destroy,
        delete: |p0| unsafe {
            MonomorphicImplStringStartsWithMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MonomorphicImplStringStartsWithMatcher::describe_to,
        describe_negation_to: MonomorphicImplStringStartsWithMatcher::describe_negation_to,
        match_and_explain: MonomorphicImplStringStartsWithMatcher::match_and_explain,
    },
},));

pub static MONOMORPHIC_IMPL_I8_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable_2<StrEqualityMatcher, *const *mut i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable_2::<StrEqualityMatcher, *const *mut i8> {
        destroy: PolymorphicMatcherMonomorphicImplVtable::<StrEqualityMatcher, *const *mut i8>::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImplVtable::<StrEqualityMatcher, *const *mut i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImplVtable::<StrEqualityMatcher, *const *mut i8>::describe_to,
        describe_negation_to:
            PolymorphicMatcherMonomorphicImplVtable::<StrEqualityMatcher, *const *mut i8>::describe_negation_to,
        match_and_explain:
            PolymorphicMatcherMonomorphicImplVtable::<StrEqualityMatcher, *const *mut i8>::match_and_explain,
    },
},));

/// Creates a matcher from its implementation.
/// DEPRECATED: Especially in the generic code, prefer:
///   Matcher<T>(new MyMatcherImpl<const T&>(...));
///
/// make_matcher may create a Matcher that accepts its argument by value, which
/// leads to unnecessary copies & lack of support for non-copyable types.
#[inline]
pub unsafe fn make_matcher(ret: *mut Matcher<*const f64, f64>, impl_: *const MatcherInterfaceVtable<*const f64>) {
    Matcher::<*const f64, f64>::construct(ret, impl_);
}

/// Creates a polymorphic matcher from its implementation.  This is
/// easier to use than the PolymorphicMatcher<Impl> constructor as it
/// doesn't require you to explicitly write the template argument, e.g.
///
///   make_polymorphic_matcher(foo);
/// vs
///   PolymorphicMatcher<TypeOfFoo>(foo);
#[inline]
pub unsafe fn make_polymorphic_matcher(impl_: *const MatchesRegexMatcher) -> PolymorphicMatcher<MatchesRegexMatcher> {
    PolymorphicMatcher::<MatchesRegexMatcher>::from_matches_regex_matcher(impl_)
}

impl ComparisonBase<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).rhs, &raw const (*p1).rhs);
    }
}

impl ComparisonBase<*mut rt::c_void> {
    #[inline]
    pub unsafe fn from_mutrtcvoid(rhs: *const *mut rt::c_void) -> Self {
        Self { rhs: std::ptr::null_mut::<rt::c_void>() }
    }

    #[inline]
    pub unsafe fn match_and_explain_mutrtcvoid(this: *const Self, lhs: *mut Node, p2: *mut basic_ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_node_mutrtcvoid(lhs, &raw const (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_mutrtcvoid(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<*mut rt::c_void>::desc()), c" ".as_ptr());
        universal_print_mutrtcvoid(&raw const (*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_mutrtcvoid(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<*mut rt::c_void>::negated_desc()), c" ".as_ptr());
        universal_print_mutrtcvoid(&raw const (*this).rhs, os);
    }
}

impl ComparisonBase<FieldAccess> {
    #[inline]
    pub unsafe fn from_field_access(rhs: *const FieldAccess) -> Self { Self { rhs: *rhs } }

    #[inline]
    pub unsafe fn match_and_explain_field_access(
        this: *const Self,
        lhs: *const FieldAccess,
        p2: *mut basic_ostream,
    ) -> bool {
        rt::zeroed!(EqualToVoid).call::<*const FieldAccess>(lhs, &raw const (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_field_access(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<FieldAccess>::desc()), c" ".as_ptr());
        universal_print_3::<*const FieldAccess, UniversalPrinter>(&raw const (*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_field_access(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<FieldAccess>::negated_desc()), c" ".as_ptr());
        universal_print_3::<*const FieldAccess, UniversalPrinter>(&raw const (*this).rhs, os);
    }
}

impl ComparisonBase<*const i8> {
    #[inline]
    pub unsafe fn match_and_explain_str(
        this: *const Self,
        lhs: *const basic_string<i8>,
        p2: *mut basic_ostream,
    ) -> bool {
        rt::zeroed!(EqualToVoid).call_string::<i8>(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_str(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<*const i8>::desc()), c" ".as_ptr());
        universal_print_str((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_str(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<*const i8>::negated_desc()), c" ".as_ptr());
        universal_print_str((*this).rhs, os);
    }
}

impl ComparisonBase<EmbedderStackState> {
    #[inline]
    pub unsafe fn match_and_explain_embedder_stack_state(
        this: *const Self,
        lhs: EmbedderStackState,
        p2: *mut basic_ostream,
    ) -> bool {
        rt::zeroed!(EqualToVoid).call_embedder_stack_state(lhs, (*this).rhs)
    }
}

impl ComparisonBase<f64> {
    #[inline]
    pub unsafe fn match_and_explain_f64(this: *const Self, lhs: f64, p2: *mut basic_ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_f64(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_f64(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<f64>::desc()), c" ".as_ptr());
        universal_print_f64((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_f64(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<f64>::negated_desc()), c" ".as_ptr());
        universal_print_f64((*this).rhs, os);
    }
}

impl ComparisonBase<f32> {
    #[inline]
    pub unsafe fn match_and_explain_f32(this: *const Self, lhs: f32, p2: *mut basic_ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_f32(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_f32(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<f32>::desc()), c" ".as_ptr());
        universal_print_f32((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_f32(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<f32>::negated_desc()), c" ".as_ptr());
        universal_print_f32((*this).rhs, os);
    }
}

impl ComparisonBase<i32> {
    #[inline]
    pub unsafe fn match_and_explain_i32(this: *const Self, lhs: i32, p2: *mut basic_ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_i32(lhs, (*this).rhs)
    }
}

impl ComparisonBase<isize> {
    #[inline]
    pub unsafe fn match_and_explain_isize(this: *const Self, lhs: isize, p2: *mut basic_ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_isize(lhs, (*this).rhs)
    }
}

impl ComparisonBaseUseCounterFeature {
    #[inline]
    pub unsafe fn match_and_explain_use_counter_feature(
        this: *const Self,
        lhs: pair<UseCounterFeature, i32>,
        p2: *mut basic_ostream,
    ) -> bool {
        rt::zeroed!(EqualToVoid).call_use_counter_feature(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_use_counter_feature(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcherUseCounterFeature::desc()), c" ".as_ptr());
        universal_print_5::<pair<UseCounterFeature, i32>, UseCounterFeature, i32>(&raw const (*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_use_counter_feature(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcherUseCounterFeature::negated_desc()), c" ".as_ptr());
        universal_print_5::<pair<UseCounterFeature, i32>, UseCounterFeature, i32>(&raw const (*this).rhs, os);
    }
}

impl ComparisonBase<u8> {
    #[inline]
    pub unsafe fn match_and_explain_u8(this: *const Self, lhs: u8, p2: *mut basic_ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_u8(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_u8(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<u8>::desc()), c" ".as_ptr());
        universal_print_u8((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_u8(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<u8>::negated_desc()), c" ".as_ptr());
        universal_print_u8((*this).rhs, os);
    }
}

impl ComparisonBase<u32> {
    #[inline]
    pub unsafe fn match_and_explain_u32_u32(this: *const Self, lhs: u32, p2: *mut basic_ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_u32(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn match_and_explain_u32_usize(this: *const Self, lhs: usize, p2: *mut basic_ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_usize_u32(lhs, (*this).rhs)
    }
}

impl ComparisonBase<usize> {
    #[inline]
    pub unsafe fn match_and_explain_usize(this: *const Self, lhs: usize, p2: *mut basic_ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_usize_usize(lhs, (*this).rhs)
    }
}

impl ComparisonBase<u16> {
    #[inline]
    pub unsafe fn match_and_explain_u16(this: *const Self, lhs: u16, p2: *mut basic_ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_u16(lhs, (*this).rhs)
    }
}

impl ComparisonBase<Local<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn match_and_explain_shared_array_buffer(
        this: *const Self,
        lhs: *const Local<SharedArrayBuffer>,
        p2: *mut basic_ostream,
    ) -> bool {
        rt::zeroed!(EqualToVoid).call_shared_array_buffer(lhs, &raw const (*this).rhs)
    }
}

impl ComparisonBase<Handle<HeapObject>> {
    #[inline]
    pub unsafe fn match_and_explain_heap_object(
        this: *const Self,
        lhs: Handle<HeapObject>,
        p2: *mut basic_ostream,
    ) -> bool {
        rt::zeroed!(EqualToVoid).call_heap_object(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_heap_object(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<Handle<HeapObject>>::desc()), c" ".as_ptr());
        universal_print_6::<Handle<HeapObject>, HeapObject>((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_heap_object(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<Handle<HeapObject>>::negated_desc()), c" ".as_ptr());
        universal_print_6::<Handle<HeapObject>, HeapObject>((*this).rhs, os);
    }
}

impl ComparisonBase<MachineRepresentation> {
    #[inline]
    pub unsafe fn match_and_explain_machine_representation(
        this: *const Self,
        lhs: MachineRepresentation,
        p2: *mut basic_ostream,
    ) -> bool {
        rt::zeroed!(EqualToVoid).call_machine_representation(lhs, (*this).rhs)
    }
}

impl ComparisonBase<MachineType> {
    #[inline]
    pub unsafe fn match_and_explain_machine_type(this: *const Self, lhs: MachineType, p2: *mut basic_ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_machine_type(lhs, (*this).rhs)
    }
}

impl ComparisonBase<TryAbortResult> {
    #[inline]
    pub unsafe fn match_and_explain_try_abort_result(
        this: *const Self,
        lhs: TryAbortResult,
        p2: *mut basic_ostream,
    ) -> bool {
        rt::zeroed!(EqualToVoid).call_try_abort_result(lhs, (*this).rhs)
    }
}

impl ComparisonBase<NumberOperationHint> {
    #[inline]
    pub unsafe fn match_and_explain_number_operation_hint(
        this: *const Self,
        lhs: NumberOperationHint,
        p2: *mut basic_ostream,
    ) -> bool {
        rt::zeroed!(EqualToVoid).call_number_operation_hint(lhs, (*this).rhs)
    }
}

impl EqMatcher<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        ComparisonBase::<basic_string<i8>>::construct_copy(
            this as *mut ComparisonBase<basic_string<i8>>,
            p1 as *const ComparisonBase<basic_string<i8>>,
        );
    }
}

impl EqMatcher<*mut rt::c_void> {
    #[inline]
    pub unsafe fn from_mutrtcvoid(rhs: *const *mut rt::c_void) -> Self {
        Self { base: ComparisonBase::<*mut rt::c_void>::from_mutrtcvoid(rhs) }
    }
}

impl EqMatcher<FieldAccess> {
    #[inline]
    pub unsafe fn from_field_access(rhs: *const FieldAccess) -> Self {
        Self { base: ComparisonBase::<FieldAccess>::from_field_access(rhs) }
    }
}

impl MatchesRegexMatcher {
    /// Matches anything that can convert to std::string.
    ///
    /// This is a template, not just a plain function with const std::string&,
    /// because std::string_view has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        s: *const basic_string<i8>,
        p2: *mut MatchResultListener,
    ) -> bool {
        rt::object!(basic_string<i8>, s2 = <basic_string<i8>>::construct_copy(s));
        if (*this).full_match {
            RE::full_match(s2, (*this).regex.deref())
        } else {
            RE::partial_match(s2, (*this).regex.deref())
        }
    }
}

pub unsafe fn contains_regex_str(regex: *const i8) -> PolymorphicMatcher<MatchesRegexMatcher> {
    rt::temp!(t, basic_string<i8>);
    let p = rt::operator_new(size_of::<RE>()) as *mut RE;
    <basic_string<i8>>::construct_with_s(t.p(), regex, rt::zeroed!(allocator<i8>));
    RE::construct(p, t.live());
    contains_regex(p)
}

pub unsafe fn contains_regex_string(regex: *const basic_string<i8>) -> PolymorphicMatcher<MatchesRegexMatcher> {
    rt::temp!(t, basic_string<i8>);
    let p = rt::operator_new(size_of::<RE>()) as *mut RE;
    <basic_string<i8>>::construct_copy(t.p(), regex);
    RE::construct(p, t.live());
    contains_regex(p)
}
