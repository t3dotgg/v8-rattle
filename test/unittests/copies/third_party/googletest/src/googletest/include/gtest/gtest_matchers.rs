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

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_object;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_platform::{IdleTask, Task};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::map::MapI32UseCounterFeature;
use crate::lib::memory::{
    UniquePtrBasicBlockDefaultDelete, UniquePtrBasicBlockVector, UniquePtrContext, UniquePtrF32MatcherInterface,
    UniquePtrF64MatcherInterface, UniquePtrF64MatcherInterface_2, UniquePtrGCConfig, UniquePtrI32MatcherInterface,
    UniquePtrI32Span, UniquePtrI32Vector, UniquePtrI32VectorMatcherInterface, UniquePtrI8Ptr, UniquePtrInt32T,
    UniquePtrIntPtrT, UniquePtrNodeInputs, UniquePtrNodeMatcherInterface, UniquePtrNodeMatcherInterface_2,
    UniquePtrNodeUses, UniquePtrNodeVector, UniquePtrObjectTNode, UniquePtrSmiTNode, UniquePtrStatus,
    UniquePtrStatus_2, UniquePtrStringMatcherInterface, UniquePtrStringUnorderedSet, UniquePtrStringVector,
    UniquePtrTaskMatcherInterface, UniquePtrTryAbortResult, UniquePtrU16MatcherInterface, UniquePtrU32Array,
    UniquePtrU32BitMask, UniquePtrU8VectorMatcherInterface, UniquePtrUint32T, UniquePtrUintPtrT,
    UniquePtrUseCounterFeature, UniquePtrUsizeBitMask, UniquePtrValueLocal, allocator, default_delete, unique_ptr,
};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tuple::{TupleIsolateLocal, TupleTask, TupleUniquePtr, tuple_0, tuple_1, tuple_1_3, tuple_2, tuple_4};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::vector::Vector;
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
use crate::src::handles::handles::Handle_2;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_hash_table_helpers::BitMask;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::zone::zone_containers::{BasicBlockVector, NodeVector};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MATCHER_BASE_STRING_VTABLE;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::universal_print_ptrrtcvoid;
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleF32, TupleF64, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher, FieldMatcher, HasSubstrMatcher, StartsWithMatcher, StrEqualityMatcher,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::universal_print_u8;
use crate::testing::gmock_support::BitEqMatcherPGmockImpl;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnyOfMatcherImpl, AnythingMatcher, ContainsMatcherImpl, ElementsAreMatcherImpl, ElementsAreMatcherImplString,
    ElementsAreMatcherImplU16, ElementsAreMatcherImplU32, ElementsAreMatcherImplU8, FloatingEqMatcherImpl,
    IsNullMatcher, MatcherCastImplImpl, UnorderedElementsAreMatcherImpl,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_more_matchers::IsEmptyMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    ComparisonBase, EqMatcher, MatchResultListener, Matcher, MatcherBase, MatcherBaseBuffer, MatcherBaseBufferNode,
    MatcherBaseBufferTask, MatcherBaseI32, MatcherBaseIdleTask, MatcherBaseIsolate, MatcherBaseIsolate_2,
    MatcherBaseNode, MatcherBaseNode_2, MatcherBaseNode_3, MatcherBaseString, MatcherBaseTask, MatcherBaseTaskTuple,
    MatcherBaseU16, MatcherBaseU32, MatcherBaseU8, MatcherBaseUseCounterFeature, MatcherBaseUsize, MatcherBaseVTable,
    MatcherBaseVTableI32, MatcherBaseVTableIsolate, MatcherBaseVTableIsolate_2, MatcherBaseVTableNode_2,
    MatcherBaseVTableNode_3, MatcherBaseVTableString, MatcherBaseVTableTask, MatcherBaseVTableTaskTuple,
    MatcherBaseVTableU16, MatcherBaseVTableU32, MatcherBaseVTableU8, MatcherBaseVTableUseCounterFeature,
    MatcherBaseVTableUsize, MatcherBaseValuePolicy, MatcherBaseValuePolicyEqMatcher, MatcherBaseValuePolicyHeapObject,
    MatcherBaseValuePolicyNode, MatcherBaseValuePolicyPtr, MatcherBaseValuePolicyPtrContext,
    MatcherBaseValuePolicyPtrI32Span, MatcherBaseValuePolicyPtrI32Vector, MatcherBaseValuePolicyPtrI32Vector_2,
    MatcherBaseValuePolicyPtrInt32T, MatcherBaseValuePolicyPtrIntPtrT, MatcherBaseValuePolicyPtrObject,
    MatcherBaseValuePolicyPtrSmi, MatcherBaseValuePolicyPtrString, MatcherBaseValuePolicyPtrTask,
    MatcherBaseValuePolicyPtrU16, MatcherBaseValuePolicyPtrU32Array, MatcherBaseValuePolicyPtrU32BitMask,
    MatcherBaseValuePolicyPtrU8, MatcherBaseValuePolicyPtrUint32T, MatcherBaseValuePolicyPtrUintPtrT,
    MatcherBaseValuePolicyPtrUsize, MatcherBaseValuePolicyPtrValue, MatcherBaseValuePolicySharedArrayBuffer,
    MatcherBaseValuePolicyTask, MatcherBaseValuePolicyTaskTuple, MatcherBaseValuePolicyUseCounterFeature,
    MatcherBaseVtable, MatcherBaseVtableI32, MatcherBaseVtableIdleTask, MatcherBaseVtableIsolate,
    MatcherBaseVtableIsolate_2, MatcherBaseVtableNode, MatcherBaseVtableNode_2, MatcherBaseVtableNode_3,
    MatcherBaseVtableString, MatcherBaseVtableTask, MatcherBaseVtableTaskTuple, MatcherBaseVtableU16,
    MatcherBaseVtableU32, MatcherBaseVtableU8, MatcherBaseVtableUseCounterFeature, MatcherBaseVtableUsize,
    MatcherDescriberInterface, MatcherInterface, MatcherInterfaceVtable, MatcherInterfaceVtableI32,
    MatcherInterfaceVtableString, MatcherInterfaceVtableTask, MatcherInterfaceVtableU16, MatcherInterfaceVtableU32,
    MatcherInterfaceVtableU8, MatcherInterfaceVtableUsize, MatcherIsolate, MatcherIsolate_2, MatcherNode_2,
    MatcherNode_3, MatcherStringVector, MatcherTask, MatcherTaskTuple, MatcherU16, MatcherU32, MatcherU8,
    MatcherUseCounterFeature, MatcherUsize, MatcherVtable, MatcherVtableContext, MatcherVtableI32Span,
    MatcherVtableI32Vector, MatcherVtableI32Vector_2, MatcherVtableInt32T, MatcherVtableIntPtrT, MatcherVtableIsolate,
    MatcherVtableNode, MatcherVtableNode_2, MatcherVtableObject, MatcherVtableSmi, MatcherVtableString,
    MatcherVtableTask, MatcherVtableTaskTuple, MatcherVtableU16, MatcherVtableU32, MatcherVtableU8,
    MatcherVtableUint32T, MatcherVtableUintPtrT, MatcherVtableUsize, MatcherVtableValue, MatchesRegexMatcher,
    MonomorphicImplVtable, PolymorphicMatcher, PolymorphicMatcherMonomorphicImpl,
    PolymorphicMatcherMonomorphicImplTask, PolymorphicMatcherMonomorphicImplVtable, SharedPayload, SharedPayloadBase,
    contains_regex, eq, eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinter, universal_print, universal_print_4, universal_print_5,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::RE;
use crate::third_party::inspector_protocol::crdtp::status::Status;
use rt::{Place as _, Ptr, Text as _};

impl MatcherInterface<Ptr<Ptr<i8>>> {
    #[inline]
    pub unsafe fn new_i8() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_I8_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<GCConfig>> {
    #[inline]
    pub unsafe fn new_gc_config() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_GC_CONFIG_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<f64>> {
    #[inline]
    pub unsafe fn new_f64() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_F64_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<f32>> {
    #[inline]
    pub unsafe fn new_f32() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_F32_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<i32>> {
    #[inline]
    pub unsafe fn new_i32() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_I32_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<MapI32UseCounterFeature>> {
    #[inline]
    pub unsafe fn new_use_counter_feature() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_USE_COUNTER_FEATURE_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<span<i32>>> {
    #[inline]
    pub unsafe fn new_i32_span() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_I32_SPAN_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_i32_span_2() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_I32_SPAN_2_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<string>> {
    #[inline]
    pub unsafe fn new_string() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_STRING_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<unique_ptr<Task, default_delete<Task>>>> {
    #[inline]
    pub unsafe fn new_task() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_TASK_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<UnorderedSetString>> {
    #[inline]
    pub unsafe fn new_string_unordered_set() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_STRING_UNORDERED_SET_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<vector<i32, allocator<i32>>>> {
    #[inline]
    pub unsafe fn new_i32_vector() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_I32_VECTOR_3_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<vector<string, allocator<string>>>> {
    #[inline]
    pub unsafe fn new_string_vector() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_STRING_VECTOR_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<vector<u8, allocator<u8>>>> {
    #[inline]
    pub unsafe fn new_u8() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_U8_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<vector<u16, allocator<u16>>>> {
    #[inline]
    pub unsafe fn new_u16() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_U16_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<[u32; 4]>> {
    #[inline]
    pub unsafe fn new_u32_array() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_U32_ARRAY_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<Local<Value>>> {
    #[inline]
    pub unsafe fn new_value() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_VALUE_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<Vector<i32>>> {
    #[inline]
    pub unsafe fn new_i32_vector() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_I32_VECTOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_i32_vector_2() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_I32_VECTOR_2_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<TNode<Context>>> {
    #[inline]
    pub unsafe fn new_context() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_CONTEXT_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<TNode<Int32T>>> {
    #[inline]
    pub unsafe fn new_int32_t() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_INT32_T_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<TNode<IntPtrT>>> {
    #[inline]
    pub unsafe fn new_int_ptr_t() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_INT_PTR_T_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<TNode<Object>>> {
    #[inline]
    pub unsafe fn new_object() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_OBJECT_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<TNode<Smi>>> {
    #[inline]
    pub unsafe fn new_smi() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_SMI_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<TNode<Uint32T>>> {
    #[inline]
    pub unsafe fn new_uint32_t() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_UINT32_T_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<TNode<UintPtrT>>> {
    #[inline]
    pub unsafe fn new_uint_ptr_t() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_UINT_PTR_T_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<TryAbortResult>> {
    #[inline]
    pub unsafe fn new_try_abort_result() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_TRY_ABORT_RESULT_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<BasicBlockVector>> {
    #[inline]
    pub unsafe fn new_basic_block_vector() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_BASIC_BLOCK_VECTOR_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<NodeVector>> {
    #[inline]
    pub unsafe fn new_node_vector() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_NODE_VECTOR_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<BasicBlock>> {
    #[inline]
    pub unsafe fn new_basic_block() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_BASIC_BLOCK_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<NodeInputs>> {
    #[inline]
    pub unsafe fn new_node_inputs() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_NODE_INPUTS_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<NodeUses>> {
    #[inline]
    pub unsafe fn new_node_uses() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_NODE_USES_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<BitMask<u32, 16>>> {
    #[inline]
    pub unsafe fn new_u32_bit_mask() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_U32_BIT_MASK_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<BitMask<usize, 8, 3>>> {
    #[inline]
    pub unsafe fn new_usize() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_USIZE_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<Status>> {
    #[inline]
    pub unsafe fn new_status() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_STATUS_VTABLE));
        this
    }
}

impl MatcherInterface<f64> {
    #[inline]
    pub unsafe fn new_f64() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_F64_2_VTABLE));
        this
    }
}

impl MatcherInterface<Ptr<Node>> {
    #[inline]
    pub unsafe fn new_node() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_NODE_VTABLE));
        this
    }

    /// Returns true if and only if the matcher matches x; also explains the
    /// match result to 'listener' if necessary (see the next paragraph), in
    /// the form of a non-restrictive relative clause ("which ...",
    /// "whose ...", etc) that describes x.  For example, the
    /// MatchAndExplain() method of the Pointee(...) matcher should
    /// generate an explanation like "which points to ...".
    ///
    /// Implementations of MatchAndExplain() should add an explanation of
    /// the match result *if and only if* they can provide additional
    /// information that's not already present (or not obvious) in the
    /// print-out of x and the matcher's description.  Whether the match
    /// succeeds is not a factor in deciding whether an explanation is
    /// needed, as sometimes the caller needs to print a failure message
    /// when the match succeeds (e.g. when the matcher is used inside
    /// not()).
    ///
    /// For example, a "has at least 10 elements" matcher should explain
    /// what the actual element count is, regardless of the match result,
    /// as it is useful information to the reader; on the other hand, an
    /// "is empty" matcher probably only needs to explain what the actual
    /// size is when the match fails, as it's redundant to say that the
    /// size is 0 when the value is already known to be empty.
    ///
    /// You should override this method when defining a new matcher.
    ///
    /// It's the responsibility of the caller (Google Test) to guarantee
    /// that 'listener' is not NULL.  This helps to simplify a matcher's
    /// implementation when it doesn't care about the performance, as it
    /// can talk to 'listener' without checking its validity first.
    /// However, in order to implement dummy listeners efficiently,
    /// listener->stream() may be NULL.
    #[inline(always)]
    pub unsafe fn match_and_explain_node(&self, x: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        ((*self.p().cast::<Ptr<MatcherInterfaceVtable<Ptr<Node>, *mut Node>>>()).match_and_explain)(
            self.p().raw(),
            x.raw(),
            listener.raw(),
        )
    }
}

impl MatcherInterface<Ptr<Ptr<Node>>> {
    #[inline]
    pub unsafe fn new_node() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_NODE_2_VTABLE));
        this
    }
}

impl MatcherInterface<Status> {
    #[inline]
    pub unsafe fn new_status() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_INTERFACE_STATUS_2_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn match_and_explain(&self, x: Status, listener: Ptr<MatchResultListener>) -> bool {
        ((*self.p().cast::<Ptr<MatcherInterfaceVtable<Status, Status>>>()).match_and_explain)(
            self.p().raw(),
            x,
            listener.raw(),
        )
    }
}

/// The implementation of a matcher.
pub static MATCHER_INTERFACE_I8_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<Ptr<Ptr<i8>>, *const Ptr<i8>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtable::<Ptr<Ptr<i8>>, *const Ptr<i8>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static MATCHER_INTERFACE_GC_CONFIG_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<GCConfig>, *const GCConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<GCConfig>, *const GCConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_F64_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<Ptr<f64>, *const f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtable::<Ptr<f64>, *const f64> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static MATCHER_INTERFACE_F32_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<Ptr<f32>, *const f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtable::<Ptr<f32>, *const f32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static MATCHER_INTERFACE_I32_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<Ptr<i32>, *const i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtable::<Ptr<i32>, *const i32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static MATCHER_INTERFACE_USE_COUNTER_FEATURE_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<MapI32UseCounterFeature>, *const MapI32UseCounterFeature>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<MapI32UseCounterFeature>, *const MapI32UseCounterFeature> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_I32_SPAN_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<span<i32>>, *const span<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<span<i32>>, *const span<i32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_I32_SPAN_2_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<span<i32>>, *const span<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<span<i32>>, *const span<i32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_STRING_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<string>, *const string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<string>, *const string> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_TASK_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtableTask>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtableTask {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static MATCHER_INTERFACE_STRING_UNORDERED_SET_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<UnorderedSetString>, *const UnorderedSetString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<UnorderedSetString>, *const UnorderedSetString> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_I32_VECTOR_3_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtableI32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtableI32 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static MATCHER_INTERFACE_STRING_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtableString>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtableString {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static MATCHER_INTERFACE_U8_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtableU8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtableU8 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static MATCHER_INTERFACE_U16_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtableU16>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtableU16 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static MATCHER_INTERFACE_U32_ARRAY_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<[u32; 4]>, *const [u32; 4]>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<[u32; 4]>, *const [u32; 4]> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_VALUE_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<Local<Value>>, *const Local<Value>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<Local<Value>>, *const Local<Value>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_I32_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<Vector<i32>>, *const Vector<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<Vector<i32>>, *const Vector<i32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_I32_VECTOR_2_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<Vector<i32>>, *const Vector<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<Vector<i32>>, *const Vector<i32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<TNode<Context>>, *const TNode<Context>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<TNode<Context>>, *const TNode<Context>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_INT32_T_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<TNode<Int32T>>, *const TNode<Int32T>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<TNode<Int32T>>, *const TNode<Int32T>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_INT_PTR_T_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<TNode<IntPtrT>>, *const TNode<IntPtrT>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<TNode<IntPtrT>>, *const TNode<IntPtrT>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_OBJECT_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<TNode<Object>>, *const TNode<Object>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<TNode<Object>>, *const TNode<Object>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_SMI_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<TNode<Smi>>, *const TNode<Smi>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<TNode<Smi>>, *const TNode<Smi>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_UINT32_T_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<TNode<Uint32T>>, *const TNode<Uint32T>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<TNode<Uint32T>>, *const TNode<Uint32T>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_UINT_PTR_T_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<TNode<UintPtrT>>, *const TNode<UintPtrT>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<TNode<UintPtrT>>, *const TNode<UintPtrT>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_TRY_ABORT_RESULT_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<TryAbortResult>, *const TryAbortResult>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<TryAbortResult>, *const TryAbortResult> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_BASIC_BLOCK_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<BasicBlockVector>, *const BasicBlockVector>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<BasicBlockVector>, *const BasicBlockVector> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_NODE_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<NodeVector>, *const NodeVector>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<NodeVector>, *const NodeVector> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_BASIC_BLOCK_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<BasicBlock>, *const BasicBlock>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<BasicBlock>, *const BasicBlock> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_NODE_INPUTS_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<NodeInputs>, *const NodeInputs>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<NodeInputs>, *const NodeInputs> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_NODE_USES_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<NodeUses>, *const NodeUses>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<NodeUses>, *const NodeUses> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_U32_BIT_MASK_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtableU32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtableU32 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static MATCHER_INTERFACE_USIZE_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtableUsize>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtableUsize {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static MATCHER_INTERFACE_STATUS_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<Status>, *const Status>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<Status>, *const Status> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_F64_2_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<f64, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtable::<f64, f64> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static MATCHER_INTERFACE_NODE_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<Ptr<Node>, *mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtable::<Ptr<Node>, *mut Node> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static MATCHER_INTERFACE_NODE_2_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<Ptr<Ptr<Node>>, *const Ptr<Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherInterfaceVtable::<Ptr<Ptr<Node>>, *const Ptr<Node>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static MATCHER_INTERFACE_STATUS_2_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<Status, Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherInterfaceVtable::<Status, Status> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

impl SharedPayload<EqMatcher<string>> {
    #[inline]
    pub unsafe fn new(v: Ptr<EqMatcher<string>>) -> Self {
        Self { base: SharedPayloadBase::new(), value: EqMatcher::<string>::new_copy(v) }
    }
}

impl SharedPayload<EqMatcher<FieldAccess>> {
    #[inline]
    pub unsafe fn from_move_field_access(v: Ptr<EqMatcher<FieldAccess>>) -> Self {
        Self { base: SharedPayloadBase::new(), value: *v }
    }

    #[inline]
    pub unsafe fn destroy_with_shared_field_access(shared: Ptr<SharedPayloadBase>) {
        if !shared.cast::<Self>().is_null() {
            rt::operator_delete(shared.cast::<rt::c_void>());
        }
    }

    pub unsafe fn destroy_plain_field_access(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared_field_access(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrI8Ptr> {
    pub unsafe fn destroy_plain_i8(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const Ptr<i8>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrGCConfig> {
    pub unsafe fn destroy_plain_gc_config(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const GCConfig>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrF64MatcherInterface> {
    pub unsafe fn destroy_plain_f64(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const f64>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrF32MatcherInterface> {
    pub unsafe fn destroy_plain_f32(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const f32>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrI32MatcherInterface> {
    pub unsafe fn destroy_plain_i32_matcher_interface(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const i32>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrUseCounterFeature> {
    pub unsafe fn destroy_plain_use_counter_feature(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const MapI32UseCounterFeature>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrI32Span> {
    pub unsafe fn destroy_plain_i32_span(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const span<i32>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_plain_i32_span_2(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const span<i32>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrStringMatcherInterface> {
    pub unsafe fn destroy_plain_string_matcher_interface(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const string>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrTaskMatcherInterface> {
    pub unsafe fn destroy_plain_task(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const unique_ptr<Task, default_delete<Task>>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrStringUnorderedSet> {
    pub unsafe fn destroy_plain_string_unordered_set(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const UnorderedSetString>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrI32VectorMatcherInterface> {
    pub unsafe fn destroy_plain_i32_vector(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const vector<i32, allocator<i32>>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrStringVector> {
    pub unsafe fn destroy_plain_string_vector(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const vector<string, allocator<string>>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrU8VectorMatcherInterface> {
    pub unsafe fn destroy_plain_u8(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const vector<u8, allocator<u8>>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrU16MatcherInterface> {
    pub unsafe fn destroy_plain_u16(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const vector<u16, allocator<u16>>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrU32Array> {
    pub unsafe fn destroy_plain_u32_array(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const [u32; 4]>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrValueLocal> {
    pub unsafe fn destroy_plain_value(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const Local<Value>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrI32Vector> {
    pub unsafe fn destroy_plain_i32_vector(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const Vector<i32>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_plain_i32_vector_2(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const Vector<i32>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrContext> {
    pub unsafe fn destroy_plain_context(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const TNode<Context>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrInt32T> {
    pub unsafe fn destroy_plain_int32_t(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const TNode<Int32T>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrIntPtrT> {
    pub unsafe fn destroy_plain_int_ptr_t(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const TNode<IntPtrT>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrObjectTNode> {
    pub unsafe fn destroy_plain_object(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const TNode<Object>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrSmiTNode> {
    pub unsafe fn destroy_plain_smi(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const TNode<Smi>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrUint32T> {
    pub unsafe fn destroy_plain_uint32_t(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const TNode<Uint32T>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrUintPtrT> {
    pub unsafe fn destroy_plain_uint_ptr_t(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const TNode<UintPtrT>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrTryAbortResult> {
    pub unsafe fn destroy_plain_try_abort_result(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const TryAbortResult>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrBasicBlockVector> {
    pub unsafe fn destroy_plain_basic_block_vector(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const BasicBlockVector>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrNodeVector> {
    pub unsafe fn destroy_plain_node_vector(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const NodeVector>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrBasicBlockDefaultDelete> {
    pub unsafe fn destroy_plain_basic_block(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const BasicBlock>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrNodeInputs> {
    pub unsafe fn destroy_plain_node_inputs(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const NodeInputs>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrNodeUses> {
    pub unsafe fn destroy_plain_node_uses(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const NodeUses>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrU32BitMask> {
    pub unsafe fn destroy_plain_u32_bit_mask(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const BitMask<u32, 16>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrUsizeBitMask> {
    pub unsafe fn destroy_plain_usize(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const BitMask<usize, 8, 3>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrStatus> {
    pub unsafe fn destroy_plain_status(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const Status>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrF64MatcherInterface_2> {
    pub unsafe fn destroy_plain_f64(p0: *mut SharedPayloadBase) { Self::destroy_with_shared::<f64>(Ptr::new(p0)) }
}

impl SharedPayload<UniquePtrNodeMatcherInterface> {
    pub unsafe fn destroy_plain_node(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*mut Node>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrNodeMatcherInterface_2> {
    pub unsafe fn destroy_plain_node(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<*const Ptr<Node>>(Ptr::new(p0))
    }
}

impl SharedPayload<UniquePtrStatus_2> {
    pub unsafe fn destroy_plain_status(p0: *mut SharedPayloadBase) { Self::destroy_with_shared::<Status>(Ptr::new(p0)) }
}

impl MatcherBaseValuePolicyEqMatcher<Ptr<string>, EqMatcher<string>> {
    #[inline]
    pub unsafe fn init_string(m: Ptr<MatcherBase<Ptr<string>, string>>, arg: Ptr<EqMatcher<string>>) {
        *m.buffer.shared().m() = rt::new_at(
            rt::operator_new(size_of::<SharedPayload<EqMatcher<string>>>()).cast::<SharedPayload<EqMatcher<string>>>(),
            SharedPayload::<EqMatcher<string>>::new(arg),
        )
        .cast();
    }
}

impl MatcherBase<Ptr<EmbedderStackState>, EmbedderStackState> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Ptr<EmbedderStackState>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<EmbedderStackState>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<EmbedderStackState>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<EmbedderStackState>, EqMatcher<EmbedderStackState>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_embedder_stack_state(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_embedder_stack_state(
        p0: *const Self,
        p1: *const EmbedderStackState,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, EmbedderStackState>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_embedder_stack_state(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher_3(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_embedder_stack_state(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<EmbedderStackState>, EqMatcher<EmbedderStackState>>,
            EqMatcher<EmbedderStackState>,
            MatcherBase<Ptr<EmbedderStackState>, EmbedderStackState>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<EmbedderStackState>, EmbedderStackState>> {
        V_TABLE_EMBEDDER_STACK_STATE.p()
    }
}

impl MatcherBase<Ptr<f64>, f64> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Ptr<f64>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_F64_VTABLE));
        this
    }

    /// Constructs a matcher from its implementation.
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<f64>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_F64_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<f64>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<f64>, Ptr<MatcherInterface<Ptr<f64>>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<f64>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_F64_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<f64>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<f64>, EqMatcher<f64>>>(m);
    }

    #[inline]
    pub unsafe fn destroy_f64(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_F64_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_f64(
        p0: *const Self,
        p1: *const f64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, f64>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_f64(
        p0: *const Self,
        p1: *const f64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface_matcher_interface_ptr_value_policy::<Ptr<f64>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_f64_matcher_interface(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<f64>, MatcherDescriberInterface, _>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_f64_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<f64>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_f64_matcher_interface(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<f64>, Ptr<MatcherInterface<Ptr<f64>>>>,
            MatcherInterface<Ptr<f64>>,
            MatcherInterface<Ptr<f64>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_f64_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<f64>, EqMatcher<f64>>,
            EqMatcher<f64>,
            MatcherBase<Ptr<f64>, f64>,
            0,
        >(Ptr::new(p0))
        .raw()
    }
}

impl MatcherBase<Ptr<i32>, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Ptr<i32>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<i32>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<i32>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<i32>, Ptr<MatcherInterface<Ptr<i32>>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<i32>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<i32>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<i32>, EqMatcher<i32>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_i32(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_i32(
        p0: *const Self,
        p1: *const i32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, i32>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_i32_matcher_interface(
        p0: *const Self,
        p1: *const i32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<Ptr<i32>, AnyOfMatcherImpl<Ptr<i32>, Matcher<Ptr<i32>, i32>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_i32_matcher_interface(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<i32>, AnyOfMatcherImpl<Ptr<i32>, Matcher<Ptr<i32>, i32>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn describe_impl_plain_i32_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher_2::<i32>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_i32_matcher_interface(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<i32>, Ptr<MatcherInterface<Ptr<i32>>>>,
            MatcherInterface<Ptr<i32>>,
            MatcherInterface<Ptr<i32>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_i32_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<i32>, EqMatcher<i32>>,
            EqMatcher<i32>,
            MatcherBase<Ptr<i32>, i32>,
            0,
        >(Ptr::new(p0))
        .raw()
    }
}

impl MatcherBaseUseCounterFeature {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Ptr<pair<UseCounterFeature, i32>>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_USE_COUNTER_FEATURE_PAIR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<pair<UseCounterFeature, i32>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_USE_COUNTER_FEATURE_PAIR_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<pair<UseCounterFeature, i32>>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicyUseCounterFeature>(m);
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_USE_COUNTER_FEATURE_PAIR_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_use_counter_feature_pair(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_USE_COUNTER_FEATURE_PAIR_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_use_counter_feature(
        p0: *const Self,
        p1: *const pair<UseCounterFeature, i32>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, pair<UseCounterFeature, i32>>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn describe_impl_use_counter_feature(m: Ptr<Self>, os: Ptr<ostream>, negation: bool) {
        if negation {
            MatcherBaseValuePolicyUseCounterFeature::get(m).describe_negation_to_use_counter_feature(os);
        } else {
            MatcherBaseValuePolicyUseCounterFeature::get(m).describe_to_use_counter_feature(os);
        }
    }

    pub unsafe fn describe_impl_plain_use_counter_feature_pair(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_use_counter_feature(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_use_counter_feature_pair(
        p0: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyUseCounterFeature,
            EqMatcher<pair<UseCounterFeature, i32>>,
            Self,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTableUseCounterFeature> { V_TABLE_USE_COUNTER_FEATURE_PAIR.p() }
}

impl MatcherBase<Ptr<u8>, u8> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Ptr<u8>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_U8_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<u8>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U8_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<u8>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<u8>, EqMatcher<u8>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_U8_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_U8_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_u8(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U8_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_u8(
        p0: *const Self,
        p1: *const u8,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, u8>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn describe_impl_u8(m: Ptr<Self>, os: Ptr<ostream>, negation: bool) {
        if negation {
            MatcherBaseValuePolicy::<Ptr<u8>, EqMatcher<u8>>::get(m).describe_negation_to_u8(os);
        } else {
            MatcherBaseValuePolicy::<Ptr<u8>, EqMatcher<u8>>::get(m).describe_to_u8(os);
        }
    }

    pub unsafe fn describe_impl_plain_u8_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_u8(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_u8_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<u8>, EqMatcher<u8>>,
            EqMatcher<u8>,
            MatcherBase<Ptr<u8>, u8>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<u8>, u8>> { V_TABLE_U8_EQ_MATCHER.p() }
}

impl MatcherBase<Ptr<u32>, u32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Ptr<u32>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<u32>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<u32>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<u32>, EqMatcher<u32>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_u32(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_u32(
        p0: *const Self,
        p1: *const u32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, u32>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_u32_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher_2::<u32>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_u32_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<u32>, EqMatcher<u32>>,
            EqMatcher<u32>,
            MatcherBase<Ptr<u32>, u32>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<u32>, u32>> { V_TABLE_U32_EQ_MATCHER_U32_2.p() }
}

impl MatcherBase<Ptr<u16>, u16> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Ptr<u16>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_U16_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<u16>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U16_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<u16>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<u16>, EqMatcher<u16>>>(m);
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_U16_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_u16(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U16_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_u16(
        p0: *const Self,
        p1: *const u16,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, u16>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_u16_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher_2::<u16>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_u16_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<u16>, EqMatcher<u16>>,
            EqMatcher<u16>,
            MatcherBase<Ptr<u16>, u16>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<u16>, u16>> { V_TABLE_U16_EQ_MATCHER.p() }
}

impl MatcherBase<f64> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<f64>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_F64_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<f64>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_F64_2_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<f64>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<f64, EqMatcher<f64>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_F64_2_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_F64_2_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_f64(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_F64_2_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_f64(
        p0: *const Self,
        p1: *const f64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, f64>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_f64(
        p0: *const Self,
        p1: *const f64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface_matcher_interface_ptr_value_policy::<Ptr<f64>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_f64_2(
        p0: *const Self,
        p1: *const f64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<_, FloatingEqMatcherImpl<f64>>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_f64_matcher_interface(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<f64>, MatcherDescriberInterface, _>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_f64_matcher_interface_2(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<f64, FloatingEqMatcherImpl<f64>, _>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_f64_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<f64>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_f64_matcher_interface(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<f64, Ptr<MatcherInterface<Ptr<f64>>>>,
            MatcherInterface<Ptr<f64>>,
            MatcherInterface<Ptr<f64>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_f64_matcher_interface_2(
        p0: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<f64, Ptr<MatcherInterface<f64>>>,
            MatcherInterface<f64>,
            MatcherInterface<f64>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_f64_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<MatcherBaseValuePolicy<f64, EqMatcher<f64>>, EqMatcher<f64>, MatcherBase<f64>, 0>(
            Ptr::new(p0),
        )
        .raw()
    }
}

impl MatcherBase<f32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<f32>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_F32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<f32>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_F32_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<f32>);
        self.init::<_, MatcherBaseValuePolicyPtr<f32, Ptr<MatcherInterface<Ptr<f32>>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<f32>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_F32_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<f32>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<f32, EqMatcher<f32>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_F32_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_f32(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_F32_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_f32(
        p0: *const Self,
        p1: *const f32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, f32>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_f32(
        p0: *const Self,
        p1: *const f32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<Ptr<f32>, BitEqMatcherPGmockImpl<f32, f32>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_f32_matcher_interface(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<f32>, BitEqMatcherPGmockImpl<f32, f32>, TupleF32>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_f32_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<f32>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_f32_matcher_interface(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<f32, Ptr<MatcherInterface<Ptr<f32>>>>,
            MatcherInterface<Ptr<f32>>,
            MatcherInterface<Ptr<f32>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_f32_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<MatcherBaseValuePolicy<f32, EqMatcher<f32>>, EqMatcher<f32>, MatcherBase<f32>, 0>(
            Ptr::new(p0),
        )
        .raw()
    }
}

impl MatcherBase<i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<i32>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<i32>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_2_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<i32>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<i32, EqMatcher<i32>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_2_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_i32(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_2_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_i32(
        p0: *const Self,
        p1: *const i32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, i32>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_i32_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher_2::<i32>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_i32_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<MatcherBaseValuePolicy<i32, EqMatcher<i32>>, EqMatcher<i32>, MatcherBase<i32>, 0>(
            Ptr::new(p0),
        )
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<i32>> { V_TABLE_I32_EQ_MATCHER.p() }
}

impl MatcherBase<isize> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<isize>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_ISIZE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<isize>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_ISIZE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<isize>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<isize, EqMatcher<isize>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_ISIZE_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_isize(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_ISIZE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_isize(
        p0: *const Self,
        p1: *const isize,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, isize>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_isize(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher_2::<isize>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_isize(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<isize, EqMatcher<isize>>,
            EqMatcher<isize>,
            MatcherBase<isize>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<isize>> { V_TABLE_ISIZE.p() }
}

impl MatcherBase<u32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<u32>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<u32>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_2_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<u32>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<u32, EqMatcher<u32>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_2_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_2_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_u32(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_2_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_u32(
        p0: *const Self,
        p1: *const u32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, u32>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_u32_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher_2::<u32>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_u32_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<MatcherBaseValuePolicy<u32, EqMatcher<u32>>, EqMatcher<u32>, MatcherBase<u32>, 0>(
            Ptr::new(p0),
        )
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<u32>> { V_TABLE_U32_EQ_MATCHER_U32.p() }
}

impl MatcherBase<usize> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<usize>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_USIZE_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<usize>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_USIZE_2_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<usize>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<usize, EqMatcher<usize>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_USIZE_2_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_USIZE_2_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_usize(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_USIZE_2_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_usize(
        p0: *const Self,
        p1: *const usize,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, usize>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_usize_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher_2::<usize>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_usize_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<usize, EqMatcher<usize>>,
            EqMatcher<usize>,
            MatcherBase<usize>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<usize>> { V_TABLE_USIZE_EQ_MATCHER.p() }
}

impl MatcherBase<Ptr<Isolate>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Ptr<Isolate>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_ISOLATE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_ISOLATE_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_ISOLATE_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_isolate(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_ISOLATE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_isolate_anything_matcher(
        p0: *const Self,
        p1: *const Ptr<Isolate>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<Ptr<Isolate>>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_isolate_isolate(
        p0: *const Self,
        p1: *const Ptr<Isolate>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, Ptr<Isolate>>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_isolate(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_ptr(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<Isolate>, AnythingMatcher>,
            AnythingMatcher,
            MatcherBase<Ptr<Isolate>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_isolate(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<Isolate>, EqMatcher<Ptr<Isolate>>>,
            EqMatcher<Ptr<Isolate>>,
            MatcherBase<Ptr<Isolate>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }
}

impl MatcherBase<Local<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Local<SharedArrayBuffer>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<Local<SharedArrayBuffer>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Local<SharedArrayBuffer>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicySharedArrayBuffer>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_shared_array_buffer(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_shared_array_buffer(
        p0: *const Self,
        p1: *const Local<SharedArrayBuffer>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_eq_matcher_value_policy::<
            MatcherBaseValuePolicySharedArrayBuffer,
            Ptr<Local<SharedArrayBuffer>>,
            Local<SharedArrayBuffer>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_shared_array_buffer(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher_3(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_shared_array_buffer(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicySharedArrayBuffer,
            EqMatcher<Local<SharedArrayBuffer>>,
            MatcherBase<Local<SharedArrayBuffer>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Local<SharedArrayBuffer>>> {
        V_TABLE_SHARED_ARRAY_BUFFER.p()
    }
}

impl MatcherBase<ExternalReference> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<ExternalReference>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<ExternalReference>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<ExternalReference>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<ExternalReference, EqMatcher<ExternalReference>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_external_reference(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_external_reference(
        p0: *const Self,
        p1: *const ExternalReference,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, ExternalReference>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_external_reference(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<ExternalReference>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_external_reference(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<ExternalReference, EqMatcher<ExternalReference>>,
            EqMatcher<ExternalReference>,
            MatcherBase<ExternalReference>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<ExternalReference>> { V_TABLE_EXTERNAL_REFERENCE.p() }
}

impl MatcherBase<Handle_2<HeapObject>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Handle_2<HeapObject>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_HEAP_OBJECT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<Handle_2<HeapObject>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_HEAP_OBJECT_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Handle_2<HeapObject>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicyHeapObject>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_HEAP_OBJECT_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_heap_object(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_HEAP_OBJECT_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_heap_object(
        p0: *const Self,
        p1: *const Handle_2<HeapObject>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, Handle_2<HeapObject>>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn describe_impl_heap_object(m: Ptr<Self>, os: Ptr<ostream>, negation: bool) {
        if negation {
            MatcherBaseValuePolicyHeapObject::get(m).describe_negation_to_heap_object(os);
        } else {
            MatcherBaseValuePolicyHeapObject::get(m).describe_to_heap_object(os);
        }
    }

    pub unsafe fn describe_impl_plain_heap_object_handle(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_heap_object(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_heap_object_handle(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyHeapObject,
            EqMatcher<Handle_2<HeapObject>>,
            MatcherBase<Handle_2<HeapObject>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Handle_2<HeapObject>>> { V_TABLE_HEAP_OBJECT_HANDLE.p() }
}

impl MatcherBase<MachineRepresentation> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<MachineRepresentation>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<MachineRepresentation>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<MachineRepresentation>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<MachineRepresentation, EqMatcher<MachineRepresentation>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_machine_representation(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_machine_representation(
        p0: *const Self,
        p1: *const MachineRepresentation,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, MachineRepresentation>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_machine_representation(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<MachineRepresentation>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_machine_representation(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<MachineRepresentation, EqMatcher<MachineRepresentation>>,
            EqMatcher<MachineRepresentation>,
            MatcherBase<MachineRepresentation>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<MachineRepresentation>> {
        V_TABLE_MACHINE_REPRESENTATION.p()
    }
}

impl MatcherBase<MachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<MachineType>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_MACHINE_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<MachineType>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_MACHINE_TYPE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<MachineType>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<MachineType, EqMatcher<MachineType>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_MACHINE_TYPE_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_machine_type(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_MACHINE_TYPE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_machine_type(
        p0: *const Self,
        p1: *const MachineType,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, MachineType>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_machine_type(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<MachineType>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_machine_type(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<MachineType, EqMatcher<MachineType>>,
            EqMatcher<MachineType>,
            MatcherBase<MachineType>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<MachineType>> { V_TABLE_MACHINE_TYPE.p() }
}

impl MatcherBase<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Ptr<Ptr<BasicBlock>>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<Ptr<BasicBlock>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<Ptr<BasicBlock>>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<Ptr<BasicBlock>>, EqMatcher<Ptr<BasicBlock>>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_basic_block_ptr(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_basic_block(
        p0: *const Self,
        p1: *const Ptr<BasicBlock>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, Ptr<BasicBlock>>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_basic_block_ptr(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_ptr(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_basic_block_ptr(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<Ptr<BasicBlock>>, EqMatcher<Ptr<BasicBlock>>>,
            EqMatcher<Ptr<BasicBlock>>,
            MatcherBase<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>> {
        V_TABLE_BASIC_BLOCK_PTR.p()
    }
}

impl MatcherBase<FieldAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<FieldAccess>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_FIELD_ACCESS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<FieldAccess>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_FIELD_ACCESS_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<FieldAccess>);
        // NOLINT
        self.init_eq_matcher::<EqMatcher<FieldAccess>, _>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_FIELD_ACCESS_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_field_access(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_FIELD_ACCESS_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_field_access(
        p0: *const Self,
        p1: *const FieldAccess,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_eq_matcher_value_policy::<
            MatcherBaseValuePolicyEqMatcher<FieldAccess, EqMatcher<FieldAccess>>,
            Ptr<FieldAccess>,
            FieldAccess,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn describe_impl_field_access(m: Ptr<Self>, os: Ptr<ostream>, negation: bool) {
        if negation {
            MatcherBaseValuePolicyEqMatcher::<FieldAccess, EqMatcher<FieldAccess>>::get(m)
                .describe_negation_to_field_access(os);
        } else {
            MatcherBaseValuePolicyEqMatcher::<FieldAccess, EqMatcher<FieldAccess>>::get(m).describe_to_field_access(os);
        }
    }

    pub unsafe fn describe_impl_plain_field_access(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_field_access(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_field_access(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyEqMatcher<FieldAccess, EqMatcher<FieldAccess>>,
            EqMatcher<FieldAccess>,
            MatcherBase<FieldAccess>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<FieldAccess>> { V_TABLE_FIELD_ACCESS.p() }
}

impl MatcherBase<Ptr<Node>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Ptr<Node>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_node(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_node_anything_matcher(
        p0: *const Self,
        p1: *const Ptr<Node>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<Ptr<Node>>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_node_context(
        p0: *const Self,
        p1: *const Ptr<Node>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, TNode<Context>>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_node_heap_object(
        p0: *const Self,
        p1: *const Ptr<Node>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, TNode<HeapObject>>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_node_int_ptr_t(
        p0: *const Self,
        p1: *const Ptr<Node>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, TNode<IntPtrT>>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_node_object(
        p0: *const Self,
        p1: *const Ptr<Node>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, TNode<Object>>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_node_uint32_t(
        p0: *const Self,
        p1: *const Ptr<Node>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, TNode<Uint32T>>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_node_word32_t(
        p0: *const Self,
        p1: *const Ptr<Node>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, TNode<Word32T>>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_node_node(
        p0: *const Self,
        p1: *const Ptr<Node>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, Ptr<Node>>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_node(
        m: Ptr<Self>,
        value: Ptr<Node>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        MatcherBaseValuePolicyPtr::<Ptr<Node>, Ptr<MatcherInterface<Ptr<Node>>>>::get(m)
            .match_and_explain_node(value, listener)
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_node(
        p0: *const Self,
        p1: *const Ptr<Node>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface_node(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_node_2(
        p0: *const Self,
        p1: *const Ptr<Node>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface_matcher_interface_ptr_value_policy::<Ptr<Ptr<Node>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_node_matcher_interface(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_matcher_interface(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_node_matcher_interface_2(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<Ptr<Node>>, MatcherDescriberInterface, _>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_context_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<TNode<Context>>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_heap_object_t_node(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<TNode<HeapObject>>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_int_ptr_t_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<TNode<IntPtrT>>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_object_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<TNode<Object>>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_uint32_t_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<TNode<Uint32T>>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_word32_t(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<TNode<Word32T>>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_node_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_ptr(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_node_matcher_interface(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<Node>, Ptr<MatcherInterface<Ptr<Node>>>>,
            MatcherInterface<Ptr<Node>>,
            MatcherInterface<Ptr<Node>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_node_matcher_interface_2(
        p0: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<Node>, Ptr<MatcherInterface<Ptr<Ptr<Node>>>>>,
            MatcherInterface<Ptr<Ptr<Node>>>,
            MatcherInterface<Ptr<Ptr<Node>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<Node>, AnythingMatcher>,
            AnythingMatcher,
            MatcherBase<Ptr<Node>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_context_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<TNode<Context>>>,
            EqMatcher<TNode<Context>>,
            MatcherBase<Ptr<Node>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_heap_object_t_node(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<TNode<HeapObject>>>,
            EqMatcher<TNode<HeapObject>>,
            MatcherBase<Ptr<Node>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_int_ptr_t_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<TNode<IntPtrT>>>,
            EqMatcher<TNode<IntPtrT>>,
            MatcherBase<Ptr<Node>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_object_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<TNode<Object>>>,
            EqMatcher<TNode<Object>>,
            MatcherBase<Ptr<Node>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_uint32_t_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<TNode<Uint32T>>>,
            EqMatcher<TNode<Uint32T>>,
            MatcherBase<Ptr<Node>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_word32_t(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<TNode<Word32T>>>,
            EqMatcher<TNode<Word32T>>,
            MatcherBase<Ptr<Node>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_node_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<Ptr<Node>>>,
            EqMatcher<Ptr<Node>>,
            MatcherBase<Ptr<Node>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }
}

impl MatcherBase<Ptr<Ptr<Node>>, Ptr<Node>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Ptr<Ptr<Node>>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<Ptr<Node>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_2_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<Ptr<Node>>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<Ptr<Node>>, Ptr<MatcherInterface<Ptr<Ptr<Node>>>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_2_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_2_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_node(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_2_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_node_ptrrtcvoid(
        p0: *const Self,
        p1: *const Ptr<Node>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_eq_matcher_value_policy::<
            MatcherBaseValuePolicy<Ptr<Ptr<Node>>, EqMatcher<Ptr<rt::c_void>>>,
            _,
            Ptr<rt::c_void>,
        >(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_node_node(
        p0: *const Self,
        p1: *const Ptr<Node>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, Ptr<Node>>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_node(
        p0: *const Self,
        p1: *const Ptr<Node>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface_matcher_interface_ptr_value_policy::<Ptr<Ptr<Node>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_node_matcher_interface(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<Ptr<Node>>, MatcherDescriberInterface, _>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    #[inline]
    pub unsafe fn describe_impl_ptrrtcvoid(m: Ptr<Self>, os: Ptr<ostream>, negation: bool) {
        if negation {
            MatcherBaseValuePolicy::<Ptr<Ptr<Node>>, EqMatcher<Ptr<rt::c_void>>>::get(m)
                .describe_negation_to_ptrrtcvoid(os);
        } else {
            MatcherBaseValuePolicy::<Ptr<Ptr<Node>>, EqMatcher<Ptr<rt::c_void>>>::get(m).describe_to_ptrrtcvoid(os);
        }
    }

    pub unsafe fn describe_impl_plain_ptrrtcvoid(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_ptrrtcvoid(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_node_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_ptr(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_node_matcher_interface(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<Ptr<Node>>, Ptr<MatcherInterface<Ptr<Ptr<Node>>>>>,
            MatcherInterface<Ptr<Ptr<Node>>>,
            MatcherInterface<Ptr<Ptr<Node>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_ptrrtcvoid(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<Ptr<Node>>, EqMatcher<Ptr<rt::c_void>>>,
            EqMatcher<Ptr<rt::c_void>>,
            MatcherBase<Ptr<Ptr<Node>>, Ptr<Node>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_node_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<Ptr<Node>>, EqMatcher<Ptr<Node>>>,
            EqMatcher<Ptr<Node>>,
            MatcherBase<Ptr<Ptr<Node>>, Ptr<Node>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }
}

impl MatcherBase<NumberOperationHint> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<NumberOperationHint>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<NumberOperationHint>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<NumberOperationHint>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<NumberOperationHint, EqMatcher<NumberOperationHint>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_number_operation_hint(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_number_operation_hint(
        p0: *const Self,
        p1: *const NumberOperationHint,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, NumberOperationHint>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_number_operation_hint(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<NumberOperationHint>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_number_operation_hint(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<NumberOperationHint, EqMatcher<NumberOperationHint>>,
            EqMatcher<NumberOperationHint>,
            MatcherBase<NumberOperationHint>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<NumberOperationHint>> {
        V_TABLE_NUMBER_OPERATION_HINT.p()
    }
}

impl MatcherBase<StoreRepresentation> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<StoreRepresentation>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_STORE_REPRESENTATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<StoreRepresentation>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STORE_REPRESENTATION_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<StoreRepresentation>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<StoreRepresentation, EqMatcher<StoreRepresentation>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_STORE_REPRESENTATION_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_store_representation(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STORE_REPRESENTATION_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_store_representation(
        p0: *const Self,
        p1: *const StoreRepresentation,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, StoreRepresentation>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_store_representation(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<StoreRepresentation>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_store_representation(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<StoreRepresentation, EqMatcher<StoreRepresentation>>,
            EqMatcher<StoreRepresentation>,
            MatcherBase<StoreRepresentation>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<StoreRepresentation>> { V_TABLE_STORE_REPRESENTATION.p() }
}

impl MatcherBase<Ptr<Ptr<i8>>, Ptr<i8>> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<Ptr<i8>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I8_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<Ptr<i8>>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<Ptr<i8>>, Ptr<MatcherInterface<Ptr<Ptr<i8>>>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_i8(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I8_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_i8(
        p0: *const Self,
        p1: *const Ptr<i8>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<Ptr<i8>>,
            PolymorphicMatcherMonomorphicImpl<StrEqualityMatcher, Ptr<Ptr<i8>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_i8(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<Ptr<i8>>, PolymorphicMatcherMonomorphicImpl<StrEqualityMatcher, Ptr<Ptr<i8>>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_i8(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<Ptr<i8>>, Ptr<MatcherInterface<Ptr<Ptr<i8>>>>>,
            MatcherInterface<Ptr<Ptr<i8>>>,
            MatcherInterface<Ptr<Ptr<i8>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<Ptr<i8>>, Ptr<i8>>> { V_TABLE_I8.p() }
}

impl MatcherBase<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<MapI32UseCounterFeature>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_USE_COUNTER_FEATURE_MAP_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<MapI32UseCounterFeature>>);
        self.init::<_, MatcherBaseValuePolicyPtr<
            Ptr<MapI32UseCounterFeature>,
            Ptr<MatcherInterface<Ptr<MapI32UseCounterFeature>>>,
        >>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_use_counter_feature_map(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_USE_COUNTER_FEATURE_MAP_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_use_counter_feature(
        p0: *const Self,
        p1: *const MapI32UseCounterFeature,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<MapI32UseCounterFeature>,
            UnorderedElementsAreMatcherImpl<Ptr<MapI32UseCounterFeature>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_use_counter_feature_map(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<
            Ptr<MapI32UseCounterFeature>,
            UnorderedElementsAreMatcherImpl<Ptr<MapI32UseCounterFeature>>,
            _,
        >(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_use_counter_feature_map(
        p0: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<
                Ptr<MapI32UseCounterFeature>,
                Ptr<MatcherInterface<Ptr<MapI32UseCounterFeature>>>,
            >,
            MatcherInterface<Ptr<MapI32UseCounterFeature>>,
            MatcherInterface<Ptr<MapI32UseCounterFeature>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>> {
        V_TABLE_USE_COUNTER_FEATURE_MAP.p()
    }
}

impl MatcherBase<Ptr<span<i32>>, span<i32>> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<span<i32>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_SPAN_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<span<i32>>>);
        self.init::<_, MatcherBaseValuePolicyPtrI32Span>(impl_.p());
    }

    #[inline]
    pub unsafe fn construct_from_span(&self, mut impl_: Ptr<MatcherInterface<Ptr<span<i32>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_SPAN_2_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<span<i32>>>);
        self.init_i32_span(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_i32_span(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_SPAN_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    #[inline]
    pub unsafe fn destroy_i32_span_2(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_SPAN_2_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_i32_span(
        p0: *const Self,
        p1: *const span<i32>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<Ptr<span<i32>>, ElementsAreMatcherImpl<Ptr<span<i32>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_i32_span_2(
        p0: *const Self,
        p1: *const span<i32>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<Ptr<span<i32>>, ElementsAreMatcherImpl<Ptr<span<i32>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_i32_span(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<span<i32>>, ElementsAreMatcherImpl<Ptr<span<i32>>>, i32>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn describe_impl_plain_i32_span_2(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<span<i32>>, ElementsAreMatcherImpl<Ptr<span<i32>>>, i32>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_i32_span(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrI32Span,
            MatcherInterface<Ptr<span<i32>>>,
            MatcherInterface<Ptr<span<i32>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_i32_span_2(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrI32Span,
            MatcherInterface<Ptr<span<i32>>>,
            MatcherInterface<Ptr<span<i32>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<span<i32>>, span<i32>>> { V_TABLE_I32_SPAN_2.p() }

    #[inline]
    pub unsafe fn get_v_table_span(&self) -> Ptr<MatcherBaseVTable<Ptr<span<i32>>, span<i32>>> { V_TABLE_I32_SPAN.p() }

    #[inline]
    pub unsafe fn init_i32_span(&self, m: Ptr<Ptr<MatcherInterface<Ptr<span<i32>>>>>) {
        self.m().vtable = self.get_v_table_span();
        MatcherBaseValuePolicyPtrI32Span::init(self.p(), *m);
    }
}

impl MatcherBase<Ptr<string>, string> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<string>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<string>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<string>, Ptr<MatcherInterface<Ptr<string>>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn construct_from_value_str(&self, m: Ptr<EqMatcher<Ptr<i8>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<string>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<string>, EqMatcher<Ptr<i8>>>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    pub unsafe fn match_and_explain_impl_plain_string_str(
        p0: *const Self,
        p1: *const string,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<Ptr<string>, Ptr<i8>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_string_matcher_interface(
        p0: *const Self,
        p1: *const string,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface_matcher_interface_ptr_value_policy::<Ptr<string>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_string_matcher_interface(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<string>, MatcherDescriberInterface, _>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn describe_impl_plain_str(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher::<Ptr<i8>>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_string_matcher_interface(
        p0: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<string>, Ptr<MatcherInterface<Ptr<string>>>>,
            MatcherInterface<Ptr<string>>,
            MatcherInterface<Ptr<string>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_str(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<string>, EqMatcher<Ptr<i8>>>,
            EqMatcher<Ptr<i8>>,
            MatcherBase<Ptr<string>, string>,
            0,
        >(Ptr::new(p0))
        .raw()
    }
}

impl MatcherBaseTask {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<unique_ptr<Task, default_delete<Task>>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_TASK_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<unique_ptr<Task, default_delete<Task>>>>);
        self.init::<_, MatcherBaseValuePolicyPtrTask>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_task(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_TASK_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_task(
        p0: *const Self,
        p1: *const unique_ptr<Task, default_delete<Task>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<unique_ptr<Task, default_delete<Task>>>,
            PolymorphicMatcherMonomorphicImplTask,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_task(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<unique_ptr<Task, default_delete<Task>>>, PolymorphicMatcherMonomorphicImplTask, _>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_task(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrTask,
            MatcherInterface<Ptr<unique_ptr<Task, default_delete<Task>>>>,
            MatcherInterface<Ptr<unique_ptr<Task, default_delete<Task>>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTableTask> { V_TABLE_TASK.p() }
}

impl MatcherBase<Ptr<UnorderedSetString>, UnorderedSetString> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<UnorderedSetString>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_UNORDERED_SET_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<UnorderedSetString>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<UnorderedSetString>, Ptr<MatcherInterface<Ptr<UnorderedSetString>>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_string_unordered_set(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_UNORDERED_SET_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_string_unordered_set(
        p0: *const Self,
        p1: *const UnorderedSetString,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<UnorderedSetString>,
            PolymorphicMatcherMonomorphicImpl<IsEmptyMatcher, Ptr<UnorderedSetString>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_string_unordered_set(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<
            Ptr<UnorderedSetString>,
            PolymorphicMatcherMonomorphicImpl<IsEmptyMatcher, Ptr<UnorderedSetString>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_string_unordered_set(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<UnorderedSetString>, Ptr<MatcherInterface<Ptr<UnorderedSetString>>>>,
            MatcherInterface<Ptr<UnorderedSetString>>,
            MatcherInterface<Ptr<UnorderedSetString>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<UnorderedSetString>, UnorderedSetString>> {
        V_TABLE_STRING_UNORDERED_SET.p()
    }
}

impl MatcherBaseI32 {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<vector<i32, allocator<i32>>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_VECTOR_3_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<vector<i32, allocator<i32>>>>);
        self.init::<_, MatcherBaseValuePolicyPtrI32Vector>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_i32_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_VECTOR_3_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_i32_vector(
        p0: *const Self,
        p1: *const vector<i32, allocator<i32>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<vector<i32, allocator<i32>>>,
            ElementsAreMatcherImpl<Ptr<vector<i32, allocator<i32>>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_i32_vector(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<
            Ptr<vector<i32, allocator<i32>>>,
            ElementsAreMatcherImpl<Ptr<vector<i32, allocator<i32>>>>,
            i32,
        >(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_i32_vector(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrI32Vector,
            MatcherInterface<Ptr<vector<i32, allocator<i32>>>>,
            MatcherInterface<Ptr<vector<i32, allocator<i32>>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTableI32> { V_TABLE_I32_VECTOR_3.p() }
}

impl MatcherBaseString {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<vector<string, allocator<string>>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VECTOR_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<vector<string, allocator<string>>>>);
        self.init::<_, MatcherBaseValuePolicyPtrString>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_string_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VECTOR_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_string_vector(
        p0: *const Self,
        p1: *const vector<string, allocator<string>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<vector<string, allocator<string>>>,
            ElementsAreMatcherImplString,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_string_vector(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<vector<string, allocator<string>>>, ElementsAreMatcherImplString, string>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_string_vector(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrString,
            MatcherInterface<Ptr<vector<string, allocator<string>>>>,
            MatcherInterface<Ptr<vector<string, allocator<string>>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTableString> { V_TABLE_STRING_VECTOR.p() }
}

impl MatcherBaseU8 {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<vector<u8, allocator<u8>>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U8_VECTOR_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<vector<u8, allocator<u8>>>>);
        self.init::<_, MatcherBaseValuePolicyPtrU8>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_u8_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U8_VECTOR_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_u8(
        m: Ptr<Self>,
        value: Ptr<vector<u8, allocator<u8>>>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        MatcherBaseValuePolicyPtrU8::get(m).cast::<ElementsAreMatcherImplU8>().match_and_explain_u8(value, listener)
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_u8(
        p0: *const Self,
        p1: *const vector<u8, allocator<u8>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface_u8(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_u8_vector(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<vector<u8, allocator<u8>>>, ElementsAreMatcherImplU8, u8>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_u8_vector(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrU8,
            MatcherInterface<Ptr<vector<u8, allocator<u8>>>>,
            MatcherInterface<Ptr<vector<u8, allocator<u8>>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTableU8> { V_TABLE_U8_VECTOR.p() }
}

impl MatcherBaseU16 {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<vector<u16, allocator<u16>>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U16_VECTOR_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<vector<u16, allocator<u16>>>>);
        self.init::<_, MatcherBaseValuePolicyPtrU16>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_u16_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U16_VECTOR_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_u16(
        p0: *const Self,
        p1: *const vector<u16, allocator<u16>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<Ptr<vector<u16, allocator<u16>>>, ElementsAreMatcherImplU16>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_u16_vector(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<vector<u16, allocator<u16>>>, ElementsAreMatcherImplU16, u16>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_u16_vector(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrU16,
            MatcherInterface<Ptr<vector<u16, allocator<u16>>>>,
            MatcherInterface<Ptr<vector<u16, allocator<u16>>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTableU16> { V_TABLE_U16_VECTOR.p() }
}

impl MatcherBase<Ptr<[u32; 4]>, [u32; 4]> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<[u32; 4]>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_ARRAY_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<[u32; 4]>>);
        self.init::<_, MatcherBaseValuePolicyPtrU32Array>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_u32_array(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_ARRAY_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_u32_array(
        p0: *const Self,
        p1: *const [u32; 4],
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<Ptr<[u32; 4]>, ElementsAreMatcherImplU32>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_u32_array(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<[u32; 4]>, ElementsAreMatcherImplU32, u32>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_u32_array(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrU32Array,
            MatcherInterface<Ptr<[u32; 4]>>,
            MatcherInterface<Ptr<[u32; 4]>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<[u32; 4]>, [u32; 4]>> { V_TABLE_U32_ARRAY.p() }
}

impl MatcherBase<Ptr<Local<Value>>, Local<Value>> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<Local<Value>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_VALUE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<Local<Value>>>);
        self.init::<_, MatcherBaseValuePolicyPtrValue>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_value(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_VALUE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_value(
        p0: *const Self,
        p1: *const Local<Value>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface_matcher_interface_ptr_value_policy::<Ptr<Local<Value>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_value(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<Local<Value>>, MatcherDescriberInterface, _>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_value(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrValue,
            MatcherInterface<Ptr<Local<Value>>>,
            MatcherInterface<Ptr<Local<Value>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<Local<Value>>, Local<Value>>> { V_TABLE_VALUE.p() }
}

impl MatcherBase<Ptr<Vector<i32>>, Vector<i32>> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<Vector<i32>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_VECTOR_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<Vector<i32>>>);
        self.init::<_, MatcherBaseValuePolicyPtrI32Vector_2>(impl_.p());
    }

    #[inline]
    pub unsafe fn construct_from_vector(&self, mut impl_: Ptr<MatcherInterface<Ptr<Vector<i32>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_VECTOR_2_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<Vector<i32>>>);
        self.init_i32_vector(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_i32_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_VECTOR_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    #[inline]
    pub unsafe fn destroy_i32_vector_2(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_I32_VECTOR_2_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_i32_vector(
        p0: *const Self,
        p1: *const Vector<i32>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<Ptr<Vector<i32>>, ElementsAreMatcherImpl<Ptr<Vector<i32>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_i32_vector_2(
        p0: *const Self,
        p1: *const Vector<i32>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<Ptr<Vector<i32>>, ElementsAreMatcherImpl<Ptr<Vector<i32>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_i32_vector(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<Vector<i32>>, ElementsAreMatcherImpl<Ptr<Vector<i32>>>, i32>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn describe_impl_plain_i32_vector_2(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<Vector<i32>>, ElementsAreMatcherImpl<Ptr<Vector<i32>>>, i32>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_i32_vector(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrI32Vector_2,
            MatcherInterface<Ptr<Vector<i32>>>,
            MatcherInterface<Ptr<Vector<i32>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_i32_vector_2(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrI32Vector_2,
            MatcherInterface<Ptr<Vector<i32>>>,
            MatcherInterface<Ptr<Vector<i32>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<Vector<i32>>, Vector<i32>>> {
        V_TABLE_I32_VECTOR_2.p()
    }

    #[inline]
    pub unsafe fn get_v_table_vector(&self) -> Ptr<MatcherBaseVTable<Ptr<Vector<i32>>, Vector<i32>>> {
        V_TABLE_I32_VECTOR.p()
    }

    #[inline]
    pub unsafe fn init_i32_vector(&self, m: Ptr<Ptr<MatcherInterface<Ptr<Vector<i32>>>>>) {
        self.m().vtable = self.get_v_table_vector();
        MatcherBaseValuePolicyPtrI32Vector_2::init(self.p(), *m);
    }
}

impl MatcherBase<Ptr<TNode<Context>>, TNode<Context>> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<TNode<Context>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_CONTEXT_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TNode<Context>>>);
        self.init::<_, MatcherBaseValuePolicyPtrContext>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_context(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_CONTEXT_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_context(
        p0: *const Self,
        p1: *const TNode<Context>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<TNode<Context>>,
            MatcherCastImplImpl<Ptr<TNode<Context>>, Matcher<Ptr<Node>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_context_matcher_interface(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<TNode<Context>>, MatcherCastImplImpl<Ptr<TNode<Context>>, Matcher<Ptr<Node>>>, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_context_matcher_interface(
        p0: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrContext,
            MatcherInterface<Ptr<TNode<Context>>>,
            MatcherInterface<Ptr<TNode<Context>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<Context>>, TNode<Context>>> {
        V_TABLE_CONTEXT_MATCHER_INTERFACE.p()
    }
}

impl MatcherBase<Ptr<TNode<Int32T>>, TNode<Int32T>> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<TNode<Int32T>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_INT32_T_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TNode<Int32T>>>);
        self.init::<_, MatcherBaseValuePolicyPtrInt32T>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_int32_t(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_INT32_T_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_int32_t(
        p0: *const Self,
        p1: *const TNode<Int32T>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<TNode<Int32T>>,
            MatcherCastImplImpl<Ptr<TNode<Int32T>>, Matcher<Ptr<Node>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_int32_t(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<TNode<Int32T>>, MatcherCastImplImpl<Ptr<TNode<Int32T>>, Matcher<Ptr<Node>>>, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_int32_t(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrInt32T,
            MatcherInterface<Ptr<TNode<Int32T>>>,
            MatcherInterface<Ptr<TNode<Int32T>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<Int32T>>, TNode<Int32T>>> {
        V_TABLE_INT32_T.p()
    }
}

impl MatcherBase<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<TNode<IntPtrT>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_INT_PTR_T_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TNode<IntPtrT>>>);
        self.init::<_, MatcherBaseValuePolicyPtrIntPtrT>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_int_ptr_t(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_INT_PTR_T_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_int_ptr_t(
        p0: *const Self,
        p1: *const TNode<IntPtrT>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<TNode<IntPtrT>>,
            MatcherCastImplImpl<Ptr<TNode<IntPtrT>>, Matcher<Ptr<Node>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_int_ptr_t_matcher_interface(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<TNode<IntPtrT>>, MatcherCastImplImpl<Ptr<TNode<IntPtrT>>, Matcher<Ptr<Node>>>, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_int_ptr_t_matcher_interface(
        p0: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrIntPtrT,
            MatcherInterface<Ptr<TNode<IntPtrT>>>,
            MatcherInterface<Ptr<TNode<IntPtrT>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>>> {
        V_TABLE_INT_PTR_T_MATCHER_INTERFACE.p()
    }
}

impl MatcherBase<Ptr<TNode<Object>>, TNode<Object>> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<TNode<Object>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_OBJECT_T_NODE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TNode<Object>>>);
        self.init::<_, MatcherBaseValuePolicyPtrObject>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_object_t_node(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_OBJECT_T_NODE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_object(
        p0: *const Self,
        p1: *const TNode<Object>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<TNode<Object>>,
            MatcherCastImplImpl<Ptr<TNode<Object>>, Matcher<Ptr<Node>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_object_matcher_interface(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<TNode<Object>>, MatcherCastImplImpl<Ptr<TNode<Object>>, Matcher<Ptr<Node>>>, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_object_matcher_interface(
        p0: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrObject,
            MatcherInterface<Ptr<TNode<Object>>>,
            MatcherInterface<Ptr<TNode<Object>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<Object>>, TNode<Object>>> {
        V_TABLE_OBJECT_MATCHER_INTERFACE.p()
    }
}

impl MatcherBase<Ptr<TNode<Smi>>, TNode<Smi>> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<TNode<Smi>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_SMI_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TNode<Smi>>>);
        self.init::<_, MatcherBaseValuePolicyPtrSmi>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_smi(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_SMI_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_smi(
        p0: *const Self,
        p1: *const TNode<Smi>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<TNode<Smi>>,
            MatcherCastImplImpl<Ptr<TNode<Smi>>, Matcher<Ptr<Node>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_smi(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<TNode<Smi>>, MatcherCastImplImpl<Ptr<TNode<Smi>>, Matcher<Ptr<Node>>>, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_smi(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrSmi,
            MatcherInterface<Ptr<TNode<Smi>>>,
            MatcherInterface<Ptr<TNode<Smi>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<Smi>>, TNode<Smi>>> { V_TABLE_SMI.p() }
}

impl MatcherBase<Ptr<TNode<Uint32T>>, TNode<Uint32T>> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<TNode<Uint32T>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_UINT32_T_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TNode<Uint32T>>>);
        self.init::<_, MatcherBaseValuePolicyPtrUint32T>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_uint32_t(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_UINT32_T_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_uint32_t(
        p0: *const Self,
        p1: *const TNode<Uint32T>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<TNode<Uint32T>>,
            MatcherCastImplImpl<Ptr<TNode<Uint32T>>, Matcher<Ptr<Node>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_uint32_t_matcher_interface(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<TNode<Uint32T>>, MatcherCastImplImpl<Ptr<TNode<Uint32T>>, Matcher<Ptr<Node>>>, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_uint32_t_matcher_interface(
        p0: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrUint32T,
            MatcherInterface<Ptr<TNode<Uint32T>>>,
            MatcherInterface<Ptr<TNode<Uint32T>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<Uint32T>>, TNode<Uint32T>>> {
        V_TABLE_UINT32_T_MATCHER_INTERFACE.p()
    }
}

impl MatcherBase<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<TNode<UintPtrT>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_UINT_PTR_T_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TNode<UintPtrT>>>);
        self.init::<_, MatcherBaseValuePolicyPtrUintPtrT>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_uint_ptr_t(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_UINT_PTR_T_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_uint_ptr_t(
        p0: *const Self,
        p1: *const TNode<UintPtrT>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<TNode<UintPtrT>>,
            MatcherCastImplImpl<Ptr<TNode<UintPtrT>>, Matcher<Ptr<Node>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_uint_ptr_t(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<TNode<UintPtrT>>, MatcherCastImplImpl<Ptr<TNode<UintPtrT>>, Matcher<Ptr<Node>>>, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_uint_ptr_t(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrUintPtrT,
            MatcherInterface<Ptr<TNode<UintPtrT>>>,
            MatcherInterface<Ptr<TNode<UintPtrT>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>>> {
        V_TABLE_UINT_PTR_T.p()
    }
}

impl MatcherBase<Ptr<TryAbortResult>, TryAbortResult> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<TryAbortResult>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_TRY_ABORT_RESULT_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TryAbortResult>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<TryAbortResult>, Ptr<MatcherInterface<Ptr<TryAbortResult>>>>>(
            impl_.p(),
        );
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<TryAbortResult>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_TRY_ABORT_RESULT_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TryAbortResult>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<TryAbortResult>, EqMatcher<TryAbortResult>>>(m);
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_TRY_ABORT_RESULT_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_try_abort_result(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_TRY_ABORT_RESULT_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_try_abort_result(
        p0: *const Self,
        p1: *const TryAbortResult,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, TryAbortResult>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_try_abort_result(
        p0: *const Self,
        p1: *const TryAbortResult,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<Ptr<TryAbortResult>, AnyOfMatcherImpl<Ptr<TryAbortResult>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_try_abort_result_matcher_interface(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<TryAbortResult>, AnyOfMatcherImpl<Ptr<TryAbortResult>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn describe_impl_plain_try_abort_result_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher_3(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_try_abort_result_matcher_interface(
        p0: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<TryAbortResult>, Ptr<MatcherInterface<Ptr<TryAbortResult>>>>,
            MatcherInterface<Ptr<TryAbortResult>>,
            MatcherInterface<Ptr<TryAbortResult>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_try_abort_result_eq_matcher(
        p0: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<TryAbortResult>, EqMatcher<TryAbortResult>>,
            EqMatcher<TryAbortResult>,
            MatcherBase<Ptr<TryAbortResult>, TryAbortResult>,
            0,
        >(Ptr::new(p0))
        .raw()
    }
}

impl MatcherBase<Ptr<BasicBlockVector>, BasicBlockVector> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<BasicBlockVector>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_BASIC_BLOCK_VECTOR_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<BasicBlockVector>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<BasicBlockVector>, Ptr<MatcherInterface<Ptr<BasicBlockVector>>>>>(
            impl_.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy_basic_block_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_BASIC_BLOCK_VECTOR_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_basic_block_vector(
        p0: *const Self,
        p1: *const BasicBlockVector,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<BasicBlockVector>,
            ElementsAreMatcherImpl<Ptr<BasicBlockVector>, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_basic_block_vector(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<
            Ptr<BasicBlockVector>,
            ElementsAreMatcherImpl<Ptr<BasicBlockVector>, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>,
            Ptr<BasicBlock>,
        >(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_basic_block_vector(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<BasicBlockVector>, Ptr<MatcherInterface<Ptr<BasicBlockVector>>>>,
            MatcherInterface<Ptr<BasicBlockVector>>,
            MatcherInterface<Ptr<BasicBlockVector>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<BasicBlockVector>, BasicBlockVector>> {
        V_TABLE_BASIC_BLOCK_VECTOR.p()
    }
}

impl MatcherBase<Ptr<NodeVector>, NodeVector> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<NodeVector>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_VECTOR_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<NodeVector>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<NodeVector>, Ptr<MatcherInterface<Ptr<NodeVector>>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_node_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_VECTOR_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_node_vector(
        p0: *const Self,
        p1: *const NodeVector,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<Ptr<NodeVector>, ContainsMatcherImpl<Ptr<NodeVector>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_node_vector(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<NodeVector>, ContainsMatcherImpl<Ptr<NodeVector>>, _>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_node_vector(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<NodeVector>, Ptr<MatcherInterface<Ptr<NodeVector>>>>,
            MatcherInterface<Ptr<NodeVector>>,
            MatcherInterface<Ptr<NodeVector>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<NodeVector>, NodeVector>> { V_TABLE_NODE_VECTOR.p() }
}

impl MatcherBase<Ptr<BasicBlock>, BasicBlock> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<BasicBlock>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_BASIC_BLOCK_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<BasicBlock>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<BasicBlock>, Ptr<MatcherInterface<Ptr<BasicBlock>>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_basic_block(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_BASIC_BLOCK_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_basic_block(
        p0: *const Self,
        p1: *const BasicBlock,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<BasicBlock>,
            ElementsAreMatcherImpl<Ptr<BasicBlock>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_basic_block_matcher_interface(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<
            Ptr<BasicBlock>,
            ElementsAreMatcherImpl<Ptr<BasicBlock>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
            Ptr<Node>,
        >(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_basic_block_matcher_interface(
        p0: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<BasicBlock>, Ptr<MatcherInterface<Ptr<BasicBlock>>>>,
            MatcherInterface<Ptr<BasicBlock>>,
            MatcherInterface<Ptr<BasicBlock>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<BasicBlock>, BasicBlock>> {
        V_TABLE_BASIC_BLOCK_MATCHER_INTERFACE.p()
    }
}

impl MatcherBase<Ptr<NodeInputs>, NodeInputs> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<NodeInputs>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_INPUTS_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<NodeInputs>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<NodeInputs>, Ptr<MatcherInterface<Ptr<NodeInputs>>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_node_inputs(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_INPUTS_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_node_inputs(
        p0: *const Self,
        p1: *const NodeInputs,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<NodeInputs>,
            ElementsAreMatcherImpl<Ptr<NodeInputs>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_node_inputs(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<
            Ptr<NodeInputs>,
            ElementsAreMatcherImpl<Ptr<NodeInputs>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
            Ptr<Node>,
        >(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_node_inputs(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<NodeInputs>, Ptr<MatcherInterface<Ptr<NodeInputs>>>>,
            MatcherInterface<Ptr<NodeInputs>>,
            MatcherInterface<Ptr<NodeInputs>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<NodeInputs>, NodeInputs>> { V_TABLE_NODE_INPUTS.p() }
}

impl MatcherBase<Ptr<NodeUses>, NodeUses> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<NodeUses>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_USES_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<NodeUses>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<NodeUses>, Ptr<MatcherInterface<Ptr<NodeUses>>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_node_uses(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_USES_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_node_uses(
        p0: *const Self,
        p1: *const NodeUses,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface_matcher_interface_ptr_value_policy::<Ptr<NodeUses>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_node_uses(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<NodeUses>, MatcherDescriberInterface, _>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_node_uses(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<NodeUses>, Ptr<MatcherInterface<Ptr<NodeUses>>>>,
            MatcherInterface<Ptr<NodeUses>>,
            MatcherInterface<Ptr<NodeUses>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<NodeUses>, NodeUses>> { V_TABLE_NODE_USES.p() }
}

impl MatcherBaseU32 {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<BitMask<u32, 16>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_BIT_MASK_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<BitMask<u32, 16>>>);
        self.init::<_, MatcherBaseValuePolicyPtrU32BitMask>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_u32_bit_mask(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_U32_BIT_MASK_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_u32_bit_mask(
        p0: *const Self,
        p1: *const BitMask<u32, 16>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<BitMask<u32, 16>>,
            ElementsAreMatcherImpl<Ptr<BitMask<u32, 16>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_u32_bit_mask(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<BitMask<u32, 16>>, ElementsAreMatcherImpl<Ptr<BitMask<u32, 16>>>, i32>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_u32_bit_mask(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrU32BitMask,
            MatcherInterface<Ptr<BitMask<u32, 16>>>,
            MatcherInterface<Ptr<BitMask<u32, 16>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTableU32> { V_TABLE_U32_BIT_MASK.p() }
}

impl MatcherBaseUsize {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<BitMask<usize, 8, 3>>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_USIZE_BIT_MASK_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<BitMask<usize, 8, 3>>>);
        self.init::<_, MatcherBaseValuePolicyPtrUsize>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_usize_bit_mask(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_USIZE_BIT_MASK_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_usize(
        p0: *const Self,
        p1: *const BitMask<usize, 8, 3>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<BitMask<usize, 8, 3>>,
            ElementsAreMatcherImpl<Ptr<BitMask<usize, 8, 3>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_usize_bit_mask(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<BitMask<usize, 8, 3>>, ElementsAreMatcherImpl<Ptr<BitMask<usize, 8, 3>>>, i32>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_usize_bit_mask(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtrUsize,
            MatcherInterface<Ptr<BitMask<usize, 8, 3>>>,
            MatcherInterface<Ptr<BitMask<usize, 8, 3>>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTableUsize> { V_TABLE_USIZE_BIT_MASK.p() }
}

impl MatcherBase<Ptr<Status>, Status> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<Status>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STATUS_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<Status>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<Status>, Ptr<MatcherInterface<Ptr<Status>>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn destroy_status(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STATUS_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_status(
        m: Ptr<Self>,
        value: Ptr<Status>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        MatcherBaseValuePolicyPtr::<Ptr<Status>, Ptr<MatcherInterface<Ptr<Status>>>>::get(m)
            .cast::<MatcherCastImplImpl<Ptr<Status>, Matcher<Status>>>()
            .match_and_explain_2(value, listener)
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_status(
        p0: *const Self,
        p1: *const Status,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface_status(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_status(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<Status>, MatcherCastImplImpl<Ptr<Status>, Matcher<Status>>, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn get_describer_impl_plain_status(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Ptr<Status>, Ptr<MatcherInterface<Ptr<Status>>>>,
            MatcherInterface<Ptr<Status>>,
            MatcherInterface<Ptr<Status>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<Status>, Status>> { V_TABLE_STATUS_2.p() }
}

impl MatcherBase<GCConfig> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Ptr<GCConfig>>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_GC_CONFIG_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<GCConfig>);
        self.init::<_, MatcherBaseValuePolicyPtr<GCConfig, Ptr<MatcherInterface<Ptr<GCConfig>>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_GC_CONFIG_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<GCConfig>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<GCConfig, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_GC_CONFIG_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_GC_CONFIG_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_gc_config(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_GC_CONFIG_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_gc_config(
        p0: *const Self,
        p1: *const GCConfig,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<GCConfig>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_gc_config(
        p0: *const Self,
        p1: *const GCConfig,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface::<
            Ptr<GCConfig>,
            PolymorphicMatcherMonomorphicImpl<FieldMatcher, Ptr<GCConfig>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_gc_config(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl::<Ptr<GCConfig>, PolymorphicMatcherMonomorphicImpl<FieldMatcher, Ptr<GCConfig>>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
        )
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_gc_config(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<GCConfig, Ptr<MatcherInterface<Ptr<GCConfig>>>>,
            MatcherInterface<Ptr<GCConfig>>,
            MatcherInterface<Ptr<GCConfig>>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<GCConfig, AnythingMatcher>,
            AnythingMatcher,
            MatcherBase<GCConfig>,
            0,
        >(Ptr::new(p0))
        .raw()
    }
}

impl MatcherBase<Status> {
    #[inline]
    pub unsafe fn construct(&self, mut impl_: Ptr<MatcherInterface<Status>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STATUS_2_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Status>);
        self.init::<_, MatcherBaseValuePolicyPtr<Status, Ptr<MatcherInterface<Status>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_STATUS_2_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_STATUS_2_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_status(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STATUS_2_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface_status(
        p0: *const Self,
        p1: *const Status,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface_matcher_interface_ptr_value_policy(
            Ptr::new(p0),
            *p1,
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_status(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_matcher_interface(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_status(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyPtr<Status, Ptr<MatcherInterface<Status>>>,
            MatcherInterface<Status>,
            MatcherInterface<Status>,
            1,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Status>> { V_TABLE_STATUS.p() }
}

impl MatcherBase<Ptr<tuple_0>, tuple_0> {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_TUPLE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<tuple_0>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<tuple_0>, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn destroy_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_TUPLE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_tuple(
        p0: *const Self,
        p1: *const tuple_0,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<tuple_0>, AnythingMatcher>,
            AnythingMatcher,
            MatcherBase<Ptr<tuple_0>, tuple_0>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<tuple_0>, tuple_0>> {
        V_TABLE_ANYTHING_MATCHER_TUPLE.p()
    }
}

impl MatcherBase<Ptr<TupleGCConfig>, TupleGCConfig> {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_GC_CONFIG_TUPLE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TupleGCConfig>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<TupleGCConfig>, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn destroy_gc_config_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_GC_CONFIG_TUPLE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_gc_config_tuple(
        p0: *const Self,
        p1: *const TupleGCConfig,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<TupleGCConfig>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<TupleGCConfig>, AnythingMatcher>,
            AnythingMatcher,
            MatcherBase<Ptr<TupleGCConfig>, TupleGCConfig>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TupleGCConfig>, TupleGCConfig>> {
        V_TABLE_ANYTHING_MATCHER_GC_CONFIG_TUPLE.p()
    }
}

impl MatcherBase<Ptr<TupleF64>, TupleF64> {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_F64_TUPLE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TupleF64>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<TupleF64>, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn destroy_f64_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_F64_TUPLE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_f64_tuple(
        p0: *const Self,
        p1: *const TupleF64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<TupleF64>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<TupleF64>, AnythingMatcher>,
            AnythingMatcher,
            MatcherBase<Ptr<TupleF64>, TupleF64>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TupleF64>, TupleF64>> {
        V_TABLE_ANYTHING_MATCHER_F64.p()
    }
}

impl MatcherBaseTaskTuple {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_TASK_TUPLE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBufferTask);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicyTaskTuple>(m);
    }

    #[inline]
    pub unsafe fn destroy_task_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_TASK_TUPLE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_task_tuple(
        p0: *const Self,
        p1: *const TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<MatcherBaseValuePolicyTaskTuple, AnythingMatcher, Self, 0>(Ptr::new(p0)).raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTableTaskTuple> { V_TABLE_ANYTHING_MATCHER_TASK_TUPLE.p() }
}

impl MatcherBase<Ptr<tuple_1_3>, tuple_1_3> {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_USIZE_TUPLE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<tuple_1_3>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<tuple_1_3>, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn destroy_usize_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_USIZE_TUPLE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_usize_tuple(
        p0: *const Self,
        p1: *const tuple_1_3,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<tuple_1_3>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<tuple_1_3>, AnythingMatcher>,
            AnythingMatcher,
            MatcherBase<Ptr<tuple_1_3>, tuple_1_3>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<tuple_1_3>, tuple_1_3>> {
        V_TABLE_ANYTHING_MATCHER_USIZE.p()
    }
}

impl MatcherBase<Ptr<TupleIsolateU32>, TupleIsolateU32> {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_ISOLATE_TUPLE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TupleIsolateU32>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<TupleIsolateU32>, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn destroy_isolate_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_ISOLATE_TUPLE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_isolate_tuple(
        p0: *const Self,
        p1: *const TupleIsolateU32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<TupleIsolateU32>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<TupleIsolateU32>, AnythingMatcher>,
            AnythingMatcher,
            MatcherBase<Ptr<TupleIsolateU32>, TupleIsolateU32>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TupleIsolateU32>, TupleIsolateU32>> {
        V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE_2.p()
    }
}

impl MatcherBaseIsolate {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_ISOLATE_TUPLE_2_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TupleIsolateLocal<Local<v8_object::Object>>>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<TupleIsolateLocal<Local<v8_object::Object>>>, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn destroy_isolate_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_ISOLATE_TUPLE_2_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_isolate_tuple(
        p0: *const Self,
        p1: *const TupleIsolateLocal<Local<v8_object::Object>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<TupleIsolateLocal<Local<v8_object::Object>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<TupleIsolateLocal<Local<v8_object::Object>>>, AnythingMatcher>,
            AnythingMatcher,
            Self,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTableIsolate> { V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE_3.p() }
}

impl MatcherBaseIsolate_2 {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_ISOLATE_TUPLE_3_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn destroy_isolate_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_ISOLATE_TUPLE_3_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_isolate_tuple(
        p0: *const Self,
        p1: *const TupleIsolateLocal<Local<SharedArrayBuffer>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>, AnythingMatcher>,
            AnythingMatcher,
            Self,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTableIsolate_2> { V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE_4.p() }
}

impl MatcherBase<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>> {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_ISOLATE_TUPLE_4_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<tuple_1<Ptr<Isolate>>>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<tuple_1<Ptr<Isolate>>>, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn destroy_isolate_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_ISOLATE_TUPLE_4_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_isolate_tuple(
        p0: *const Self,
        p1: *const tuple_1<Ptr<Isolate>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<tuple_1<Ptr<Isolate>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<tuple_1<Ptr<Isolate>>>, AnythingMatcher>,
            AnythingMatcher,
            MatcherBase<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>>> {
        V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE.p()
    }
}

impl MatcherBaseNode_2 {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_TUPLE_2_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBufferNode);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicyNode>(m);
    }

    #[inline]
    pub unsafe fn destroy_node_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_TUPLE_2_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_node_tuple(
        p0: *const Self,
        p1: *const tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<MatcherBaseValuePolicyNode, AnythingMatcher, Self, 0>(Ptr::new(p0)).raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTableNode_2> { V_TABLE_ANYTHING_MATCHER_NODE_TUPLE_3.p() }
}

impl MatcherBaseNode_3 {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_TUPLE_3_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn destroy_node_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_TUPLE_3_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_node_tuple(
        p0: *const Self,
        p1: *const tuple_2<Ptr<Node>, Ptr<Node>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, AnythingMatcher>,
            AnythingMatcher,
            Self,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTableNode_3> { V_TABLE_ANYTHING_MATCHER_NODE_TUPLE_2.p() }
}

impl MatcherBase<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>> {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_TUPLE_4_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<tuple_1<Ptr<Node>>>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<tuple_1<Ptr<Node>>>, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn destroy_node_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_TUPLE_4_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_node_tuple(
        p0: *const Self,
        p1: *const tuple_1<Ptr<Node>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<tuple_1<Ptr<Node>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<tuple_1<Ptr<Node>>>, AnythingMatcher>,
            AnythingMatcher,
            MatcherBase<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>>> {
        V_TABLE_ANYTHING_MATCHER_NODE_TUPLE.p()
    }
}

impl MatcherBase<Ptr<usize>, usize> {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<u32>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_USIZE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<usize>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<usize>, EqMatcher<u32>>>(m);
    }

    #[inline]
    pub unsafe fn destroy_usize(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_USIZE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_usize(
        p0: *const Self,
        p1: *const usize,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<_, u32>(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_u32_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_eq_matcher_2::<u32>(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_u32_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<usize>, EqMatcher<u32>>,
            EqMatcher<u32>,
            MatcherBase<Ptr<usize>, usize>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<usize>, usize>> { V_TABLE_U32_EQ_MATCHER_USIZE.p() }
}

impl MatcherBase<Ptr<SourceLocation>, SourceLocation> {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_SOURCE_LOCATION_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<SourceLocation>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<SourceLocation>, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_SOURCE_LOCATION_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_SOURCE_LOCATION_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_source_location(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_SOURCE_LOCATION_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_source_location(
        p0: *const Self,
        p1: *const SourceLocation,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<SourceLocation>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<SourceLocation>, AnythingMatcher>,
            AnythingMatcher,
            MatcherBase<Ptr<SourceLocation>, SourceLocation>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<SourceLocation>, SourceLocation>> {
        V_TABLE_ANYTHING_MATCHER_SOURCE_LOCATION.p()
    }
}

impl MatcherBase<Ptr<CallDescriptor>> {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_CALL_DESCRIPTOR_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<CallDescriptor>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<CallDescriptor>, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_CALL_DESCRIPTOR_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_call_descriptor(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_CALL_DESCRIPTOR_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_call_descriptor(
        p0: *const Self,
        p1: *const Ptr<CallDescriptor>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<Ptr<CallDescriptor>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Ptr<CallDescriptor>, AnythingMatcher>,
            AnythingMatcher,
            MatcherBase<Ptr<CallDescriptor>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<CallDescriptor>>> {
        V_TABLE_ANYTHING_MATCHER_CALL_DESCRIPTOR.p()
    }
}

impl MatcherBase<unique_ptr<Task, default_delete<Task>>> {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_TASK_TASK_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<unique_ptr<Task, default_delete<Task>>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicyTask>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_TASK_TASK_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_TASK_TASK_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_task(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_TASK_TASK_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_task(
        p0: *const Self,
        p1: *const unique_ptr<Task, default_delete<Task>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<unique_ptr<Task, default_delete<Task>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyTask,
            AnythingMatcher,
            MatcherBase<unique_ptr<Task, default_delete<Task>>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<unique_ptr<Task, default_delete<Task>>>> {
        V_TABLE_ANYTHING_MATCHER_TASK.p()
    }
}

impl MatcherBase<Local<v8_object::Object>> {
    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<AnythingMatcher>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_OBJECT_LOCAL_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Local<v8_object::Object>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Local<v8_object::Object>, AnythingMatcher>>(m);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_OBJECT_LOCAL_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_OBJECT_LOCAL_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_object_local(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_OBJECT_LOCAL_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_object(
        p0: *const Self,
        p1: *const Local<v8_object::Object>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_anything_matcher::<Ptr<Local<v8_object::Object>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn describe_impl_plain_anything_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_anything_matcher(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_anything_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicy<Local<v8_object::Object>, AnythingMatcher>,
            AnythingMatcher,
            MatcherBase<Local<v8_object::Object>>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Local<v8_object::Object>>> {
        V_TABLE_ANYTHING_MATCHER_OBJECT.p()
    }
}

impl MatcherBase<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_2_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_embedder_stack_state(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_2_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }
}

impl MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_IDLE_TASK_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_idle_task(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_IDLE_TASK_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }
}

impl MatcherBase<FunctionRef<unsafe fn(usize) -> bool>> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_FN_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_fn(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_FN_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }
}

impl MatcherBase<ContextAccess> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_CONTEXT_ACCESS_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_context_access(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_CONTEXT_ACCESS_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }
}

impl MatcherBase<ElementAccess> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_ELEMENT_ACCESS_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_element_access(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_ELEMENT_ACCESS_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }
}

impl MatcherBase<IfValueParameters> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_IF_VALUE_PARAMETERS_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_if_value_parameters(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_IF_VALUE_PARAMETERS_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }
}

impl MatcherBase<ObjectAccess> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_OBJECT_ACCESS_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_object_access(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_OBJECT_ACCESS_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }
}

impl MatcherBase<StackSlotRepresentation> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_STACK_SLOT_REPRESENTATION_VTABLE));
        if this.is_shared() {
            (*this.buffer.shared()).ref_();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_stack_slot_representation(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STACK_SLOT_REPRESENTATION_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }
}

impl MatcherBase<Ptr<TupleEmbedderStackState>, TupleEmbedderStackState> {
    #[inline]
    pub unsafe fn destroy_embedder_stack_state_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_TUPLE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }
}

impl MatcherBaseIdleTask {
    #[inline]
    pub unsafe fn destroy_idle_task_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_IDLE_TASK_TUPLE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }
}

impl MatcherBase<Ptr<TupleTask>, TupleTask> {
    #[inline]
    pub unsafe fn destroy_task_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_TASK_TUPLE_2_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }
}

impl MatcherBase<Ptr<TupleFnFunctionRef>, TupleFnFunctionRef> {
    #[inline]
    pub unsafe fn destroy_fn_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_FN_TUPLE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }
}

impl MatcherBaseNode {
    #[inline]
    pub unsafe fn destroy_node_tuple(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_TUPLE_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }
}

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE: rt::Const<
    MatcherBaseVTable<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>>,
> = rt::Const::new(MatcherBaseVTable::<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>> {
    match_and_explain: Some(
        MatcherBase::<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>>::match_and_explain_impl_plain_isolate_tuple,
    ),
    describe: Some(
        MatcherBase::<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>>::describe_impl_plain_anything_matcher,
    ),
    get_describer: Some(
        MatcherBase::<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>>::get_describer_impl_plain_anything_matcher,
    ),
    shared_destroy: None,
    _of: PhantomData,
});

pub static V_TABLE_EMBEDDER_STACK_STATE: rt::Const<MatcherBaseVTable<Ptr<EmbedderStackState>, EmbedderStackState>> = rt::Const::new(MatcherBaseVTable::<Ptr<EmbedderStackState>, EmbedderStackState> { match_and_explain: Some(MatcherBase::<Ptr<EmbedderStackState>, EmbedderStackState>::match_and_explain_impl_plain_embedder_stack_state), describe: Some(MatcherBase::<Ptr<EmbedderStackState>, EmbedderStackState>::describe_impl_plain_embedder_stack_state), get_describer: Some(MatcherBase::<Ptr<EmbedderStackState>, EmbedderStackState>::get_describer_impl_plain_embedder_stack_state), shared_destroy: None, _of: PhantomData });

pub static V_TABLE_ANYTHING_MATCHER_TASK: rt::Const<MatcherBaseVTable<unique_ptr<Task, default_delete<Task>>>> =
    rt::Const::new(
        MatcherBaseVTable::<unique_ptr<Task, default_delete<Task>>, unique_ptr<Task, default_delete<Task>>> {
            match_and_explain: Some(
                <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::match_and_explain_impl_plain_task,
            ),
            describe: Some(<MatcherBase<unique_ptr<Task, default_delete<Task>>>>::describe_impl_plain_anything_matcher),
            get_describer: Some(
                <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::get_describer_impl_plain_anything_matcher,
            ),
            shared_destroy: None,
            _of: PhantomData,
        },
    );

pub static V_TABLE_BASIC_BLOCK_PTR: rt::Const<MatcherBaseVTable<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>> {
        match_and_explain: Some(
            MatcherBase::<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>::match_and_explain_impl_plain_basic_block,
        ),
        describe: Some(MatcherBase::<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>::describe_impl_plain_basic_block_ptr),
        get_describer: Some(
            MatcherBase::<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>::get_describer_impl_plain_basic_block_ptr,
        ),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_U32_ARRAY: rt::Const<MatcherBaseVTable<Ptr<[u32; 4]>, [u32; 4]>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<[u32; 4]>, [u32; 4]> {
        match_and_explain: Some(
            MatcherBase::<Ptr<[u32; 4]>, [u32; 4]>::match_and_explain_impl_plain_matcher_interface_u32_array,
        ),
        describe: Some(MatcherBase::<Ptr<[u32; 4]>, [u32; 4]>::describe_impl_plain_u32_array),
        get_describer: Some(MatcherBase::<Ptr<[u32; 4]>, [u32; 4]>::get_describer_impl_plain_u32_array),
        shared_destroy: Some(SharedPayload::<UniquePtrU32Array>::destroy_plain_u32_array),
        _of: PhantomData,
    });

pub static V_TABLE_U32_EQ_MATCHER_U32_2: rt::Const<MatcherBaseVTable<Ptr<u32>, u32>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<u32>, u32> {
        match_and_explain: Some(MatcherBase::<Ptr<u32>, u32>::match_and_explain_impl_plain_u32),
        describe: Some(MatcherBase::<Ptr<u32>, u32>::describe_impl_plain_u32_eq_matcher),
        get_describer: Some(MatcherBase::<Ptr<u32>, u32>::get_describer_impl_plain_u32_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_NODE_TUPLE_3: rt::Const<MatcherBaseVTableNode_2> =
    rt::Const::new(MatcherBaseVTableNode_2 {
        match_and_explain: Some(MatcherBaseNode_2::match_and_explain_impl_plain_node_tuple),
        describe: Some(MatcherBaseNode_2::describe_impl_plain_anything_matcher),
        get_describer: Some(MatcherBaseNode_2::get_describer_impl_plain_anything_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_U8_EQ_MATCHER: rt::Const<MatcherBaseVTable<Ptr<u8>, u8>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<u8>, u8> {
        match_and_explain: Some(MatcherBase::<Ptr<u8>, u8>::match_and_explain_impl_plain_u8),
        describe: Some(MatcherBase::<Ptr<u8>, u8>::describe_impl_plain_u8_eq_matcher),
        get_describer: Some(MatcherBase::<Ptr<u8>, u8>::get_describer_impl_plain_u8_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_ISIZE: rt::Const<MatcherBaseVTable<isize>> = rt::Const::new(MatcherBaseVTable::<isize, isize> {
    match_and_explain: Some(<MatcherBase<isize>>::match_and_explain_impl_plain_isize),
    describe: Some(<MatcherBase<isize>>::describe_impl_plain_isize),
    get_describer: Some(<MatcherBase<isize>>::get_describer_impl_plain_isize),
    shared_destroy: None,
    _of: PhantomData,
});

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE_2: rt::Const<
    MatcherBaseVTable<Ptr<TupleIsolateU32>, TupleIsolateU32>,
> = rt::Const::new(MatcherBaseVTable::<Ptr<TupleIsolateU32>, TupleIsolateU32> {
    match_and_explain: Some(
        MatcherBase::<Ptr<TupleIsolateU32>, TupleIsolateU32>::match_and_explain_impl_plain_isolate_tuple,
    ),
    describe: Some(MatcherBase::<Ptr<TupleIsolateU32>, TupleIsolateU32>::describe_impl_plain_anything_matcher),
    get_describer: Some(
        MatcherBase::<Ptr<TupleIsolateU32>, TupleIsolateU32>::get_describer_impl_plain_anything_matcher,
    ),
    shared_destroy: None,
    _of: PhantomData,
});

pub static V_TABLE_NODE_VECTOR: rt::Const<MatcherBaseVTable<Ptr<NodeVector>, NodeVector>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<NodeVector>, NodeVector> {
        match_and_explain: Some(
            MatcherBase::<Ptr<NodeVector>, NodeVector>::match_and_explain_impl_plain_matcher_interface_node_vector,
        ),
        describe: Some(MatcherBase::<Ptr<NodeVector>, NodeVector>::describe_impl_plain_node_vector),
        get_describer: Some(MatcherBase::<Ptr<NodeVector>, NodeVector>::get_describer_impl_plain_node_vector),
        shared_destroy: Some(SharedPayload::<UniquePtrNodeVector>::destroy_plain_node_vector),
        _of: PhantomData,
    });

pub static V_TABLE_HEAP_OBJECT_HANDLE: rt::Const<MatcherBaseVTable<Handle_2<HeapObject>>> =
    rt::Const::new(MatcherBaseVTable::<Handle_2<HeapObject>, Handle_2<HeapObject>> {
        match_and_explain: Some(<MatcherBase<Handle_2<HeapObject>>>::match_and_explain_impl_plain_heap_object),
        describe: Some(<MatcherBase<Handle_2<HeapObject>>>::describe_impl_plain_heap_object_handle),
        get_describer: Some(<MatcherBase<Handle_2<HeapObject>>>::get_describer_impl_plain_heap_object_handle),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_BASIC_BLOCK_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<Ptr<BasicBlock>, BasicBlock>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<BasicBlock>, BasicBlock> {
        match_and_explain: Some(
            MatcherBase::<Ptr<BasicBlock>, BasicBlock>::match_and_explain_impl_plain_matcher_interface_basic_block,
        ),
        describe: Some(MatcherBase::<Ptr<BasicBlock>, BasicBlock>::describe_impl_plain_basic_block_matcher_interface),
        get_describer: Some(
            MatcherBase::<Ptr<BasicBlock>, BasicBlock>::get_describer_impl_plain_basic_block_matcher_interface,
        ),
        shared_destroy: Some(SharedPayload::<UniquePtrBasicBlockDefaultDelete>::destroy_plain_basic_block),
        _of: PhantomData,
    });

pub static V_TABLE_MACHINE_TYPE: rt::Const<MatcherBaseVTable<MachineType>> =
    rt::Const::new(MatcherBaseVTable::<MachineType, MachineType> {
        match_and_explain: Some(<MatcherBase<MachineType>>::match_and_explain_impl_plain_machine_type),
        describe: Some(<MatcherBase<MachineType>>::describe_impl_plain_machine_type),
        get_describer: Some(<MatcherBase<MachineType>>::get_describer_impl_plain_machine_type),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_VALUE: rt::Const<MatcherBaseVTable<Ptr<Local<Value>>, Local<Value>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Local<Value>>, Local<Value>> {
        match_and_explain: Some(
            MatcherBase::<Ptr<Local<Value>>, Local<Value>>::match_and_explain_impl_plain_matcher_interface_value,
        ),
        describe: Some(MatcherBase::<Ptr<Local<Value>>, Local<Value>>::describe_impl_plain_value),
        get_describer: Some(MatcherBase::<Ptr<Local<Value>>, Local<Value>>::get_describer_impl_plain_value),
        shared_destroy: Some(SharedPayload::<UniquePtrValueLocal>::destroy_plain_value),
        _of: PhantomData,
    });

pub static V_TABLE_BASIC_BLOCK_VECTOR: rt::Const<MatcherBaseVTable<Ptr<BasicBlockVector>, BasicBlockVector>> = rt::Const::new(MatcherBaseVTable::<Ptr<BasicBlockVector>, BasicBlockVector> { match_and_explain: Some(MatcherBase::<Ptr<BasicBlockVector>, BasicBlockVector>::match_and_explain_impl_plain_matcher_interface_basic_block_vector), describe: Some(MatcherBase::<Ptr<BasicBlockVector>, BasicBlockVector>::describe_impl_plain_basic_block_vector), get_describer: Some(MatcherBase::<Ptr<BasicBlockVector>, BasicBlockVector>::get_describer_impl_plain_basic_block_vector), shared_destroy: Some(SharedPayload::<UniquePtrBasicBlockVector>::destroy_plain_basic_block_vector), _of: PhantomData });

pub static V_TABLE_STATUS: rt::Const<MatcherBaseVTable<Status>> = rt::Const::new(MatcherBaseVTable::<Status, Status> {
    match_and_explain: Some(<MatcherBase<Status>>::match_and_explain_impl_plain_matcher_interface_status),
    describe: Some(<MatcherBase<Status>>::describe_impl_plain_status),
    get_describer: Some(<MatcherBase<Status>>::get_describer_impl_plain_status),
    shared_destroy: Some(SharedPayload::<UniquePtrStatus_2>::destroy_plain_status),
    _of: PhantomData,
});

pub static V_TABLE_U16_VECTOR: rt::Const<MatcherBaseVTableU16> = rt::Const::new(MatcherBaseVTableU16 {
    match_and_explain: Some(MatcherBaseU16::match_and_explain_impl_plain_matcher_interface_u16),
    describe: Some(MatcherBaseU16::describe_impl_plain_u16_vector),
    get_describer: Some(MatcherBaseU16::get_describer_impl_plain_u16_vector),
    shared_destroy: Some(SharedPayload::<UniquePtrU16MatcherInterface>::destroy_plain_u16),
    _of: PhantomData,
});

pub static V_TABLE_ANYTHING_MATCHER_GC_CONFIG: rt::Const<MatcherBaseVTable<GCConfig>> =
    rt::Const::new(MatcherBaseVTable::<GCConfig, GCConfig> {
        match_and_explain: Some(<MatcherBase<GCConfig>>::match_and_explain_impl_plain_gc_config),
        describe: Some(<MatcherBase<GCConfig>>::describe_impl_plain_anything_matcher),
        get_describer: Some(<MatcherBase<GCConfig>>::get_describer_impl_plain_anything_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_GC_CONFIG: rt::Const<MatcherBaseVTable<GCConfig>> =
    rt::Const::new(MatcherBaseVTable::<GCConfig, GCConfig> {
        match_and_explain: Some(<MatcherBase<GCConfig>>::match_and_explain_impl_plain_matcher_interface_gc_config),
        describe: Some(<MatcherBase<GCConfig>>::describe_impl_plain_gc_config),
        get_describer: Some(<MatcherBase<GCConfig>>::get_describer_impl_plain_gc_config),
        shared_destroy: Some(SharedPayload::<UniquePtrGCConfig>::destroy_plain_gc_config),
        _of: PhantomData,
    });

pub static V_TABLE_SHARED_ARRAY_BUFFER: rt::Const<MatcherBaseVTable<Local<SharedArrayBuffer>>> =
    rt::Const::new(MatcherBaseVTable::<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>> {
        match_and_explain: Some(
            <MatcherBase<Local<SharedArrayBuffer>>>::match_and_explain_impl_plain_shared_array_buffer,
        ),
        describe: Some(<MatcherBase<Local<SharedArrayBuffer>>>::describe_impl_plain_shared_array_buffer),
        get_describer: Some(<MatcherBase<Local<SharedArrayBuffer>>>::get_describer_impl_plain_shared_array_buffer),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_NODE_TUPLE: rt::Const<
    MatcherBaseVTable<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>>,
> = rt::Const::new(MatcherBaseVTable::<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>> {
    match_and_explain: Some(
        MatcherBase::<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>>::match_and_explain_impl_plain_node_tuple,
    ),
    describe: Some(MatcherBase::<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>>::describe_impl_plain_anything_matcher),
    get_describer: Some(
        MatcherBase::<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>>::get_describer_impl_plain_anything_matcher,
    ),
    shared_destroy: None,
    _of: PhantomData,
});

pub static V_TABLE_FIELD_ACCESS: rt::Const<MatcherBaseVTable<FieldAccess>> =
    rt::Const::new(MatcherBaseVTable::<FieldAccess, FieldAccess> {
        match_and_explain: Some(<MatcherBase<FieldAccess>>::match_and_explain_impl_plain_field_access),
        describe: Some(<MatcherBase<FieldAccess>>::describe_impl_plain_field_access),
        get_describer: Some(<MatcherBase<FieldAccess>>::get_describer_impl_plain_field_access),
        shared_destroy: Some(SharedPayload::<EqMatcher<FieldAccess>>::destroy_plain_field_access),
        _of: PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_NODE_TUPLE_2: rt::Const<MatcherBaseVTableNode_3> =
    rt::Const::new(MatcherBaseVTableNode_3 {
        match_and_explain: Some(MatcherBaseNode_3::match_and_explain_impl_plain_node_tuple),
        describe: Some(MatcherBaseNode_3::describe_impl_plain_anything_matcher),
        get_describer: Some(MatcherBaseNode_3::get_describer_impl_plain_anything_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_F64_EQ_MATCHER: rt::Const<MatcherBaseVTable<f64>> = rt::Const::new(MatcherBaseVTable::<f64, f64> {
    match_and_explain: Some(<MatcherBase<f64>>::match_and_explain_impl_plain_f64),
    describe: Some(<MatcherBase<f64>>::describe_impl_plain_f64_eq_matcher),
    get_describer: Some(<MatcherBase<f64>>::get_describer_impl_plain_f64_eq_matcher),
    shared_destroy: None,
    _of: PhantomData,
});

pub static V_TABLE_F64_MATCHER_INTERFACE_2: rt::Const<MatcherBaseVTable<f64>> =
    rt::Const::new(MatcherBaseVTable::<f64, f64> {
        match_and_explain: Some(<MatcherBase<f64>>::match_and_explain_impl_plain_matcher_interface_f64),
        describe: Some(<MatcherBase<f64>>::describe_impl_plain_f64_matcher_interface),
        get_describer: Some(<MatcherBase<f64>>::get_describer_impl_plain_f64_matcher_interface),
        shared_destroy: Some(SharedPayload::<UniquePtrF64MatcherInterface>::destroy_plain_f64),
        _of: PhantomData,
    });

pub static V_TABLE_F64_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<f64>> =
    rt::Const::new(MatcherBaseVTable::<f64, f64> {
        match_and_explain: Some(<MatcherBase<f64>>::match_and_explain_impl_plain_matcher_interface_f64_2),
        describe: Some(<MatcherBase<f64>>::describe_impl_plain_f64_matcher_interface_2),
        get_describer: Some(<MatcherBase<f64>>::get_describer_impl_plain_f64_matcher_interface_2),
        shared_destroy: Some(SharedPayload::<UniquePtrF64MatcherInterface_2>::destroy_plain_f64),
        _of: PhantomData,
    });

pub static V_TABLE_TRY_ABORT_RESULT_EQ_MATCHER: rt::Const<MatcherBaseVTable<Ptr<TryAbortResult>, TryAbortResult>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<TryAbortResult>, TryAbortResult> {
        match_and_explain: Some(
            MatcherBase::<Ptr<TryAbortResult>, TryAbortResult>::match_and_explain_impl_plain_try_abort_result,
        ),
        describe: Some(
            MatcherBase::<Ptr<TryAbortResult>, TryAbortResult>::describe_impl_plain_try_abort_result_eq_matcher,
        ),
        get_describer: Some(
            MatcherBase::<Ptr<TryAbortResult>, TryAbortResult>::get_describer_impl_plain_try_abort_result_eq_matcher,
        ),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_TRY_ABORT_RESULT_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<Ptr<TryAbortResult>, TryAbortResult>> = rt::Const::new(MatcherBaseVTable::<Ptr<TryAbortResult>, TryAbortResult> { match_and_explain: Some(MatcherBase::<Ptr<TryAbortResult>, TryAbortResult>::match_and_explain_impl_plain_matcher_interface_try_abort_result), describe: Some(MatcherBase::<Ptr<TryAbortResult>, TryAbortResult>::describe_impl_plain_try_abort_result_matcher_interface), get_describer: Some(MatcherBase::<Ptr<TryAbortResult>, TryAbortResult>::get_describer_impl_plain_try_abort_result_matcher_interface), shared_destroy: Some(SharedPayload::<UniquePtrTryAbortResult>::destroy_plain_try_abort_result), _of: PhantomData });

pub static V_TABLE_STORE_REPRESENTATION: rt::Const<MatcherBaseVTable<StoreRepresentation>> =
    rt::Const::new(MatcherBaseVTable::<StoreRepresentation, StoreRepresentation> {
        match_and_explain: Some(<MatcherBase<StoreRepresentation>>::match_and_explain_impl_plain_store_representation),
        describe: Some(<MatcherBase<StoreRepresentation>>::describe_impl_plain_store_representation),
        get_describer: Some(<MatcherBase<StoreRepresentation>>::get_describer_impl_plain_store_representation),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_I32_VECTOR_2: rt::Const<MatcherBaseVTable<Ptr<Vector<i32>>, Vector<i32>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Vector<i32>>, Vector<i32>> {
        match_and_explain: Some(
            MatcherBase::<Ptr<Vector<i32>>, Vector<i32>>::match_and_explain_impl_plain_matcher_interface_i32_vector,
        ),
        describe: Some(MatcherBase::<Ptr<Vector<i32>>, Vector<i32>>::describe_impl_plain_i32_vector),
        get_describer: Some(MatcherBase::<Ptr<Vector<i32>>, Vector<i32>>::get_describer_impl_plain_i32_vector),
        shared_destroy: Some(SharedPayload::<UniquePtrI32Vector>::destroy_plain_i32_vector),
        _of: PhantomData,
    });

pub static V_TABLE_OBJECT_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<Ptr<TNode<Object>>, TNode<Object>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<TNode<Object>>, TNode<Object>> {
        match_and_explain: Some(
            MatcherBase::<Ptr<TNode<Object>>, TNode<Object>>::match_and_explain_impl_plain_matcher_interface_object,
        ),
        describe: Some(MatcherBase::<Ptr<TNode<Object>>, TNode<Object>>::describe_impl_plain_object_matcher_interface),
        get_describer: Some(
            MatcherBase::<Ptr<TNode<Object>>, TNode<Object>>::get_describer_impl_plain_object_matcher_interface,
        ),
        shared_destroy: Some(SharedPayload::<UniquePtrObjectTNode>::destroy_plain_object),
        _of: PhantomData,
    });

pub static V_TABLE_STATUS_2: rt::Const<MatcherBaseVTable<Ptr<Status>, Status>> = rt::Const::new(MatcherBaseVTable::<
    Ptr<Status>,
    Status,
> {
    match_and_explain: Some(MatcherBase::<Ptr<Status>, Status>::match_and_explain_impl_plain_matcher_interface_status),
    describe: Some(MatcherBase::<Ptr<Status>, Status>::describe_impl_plain_status),
    get_describer: Some(MatcherBase::<Ptr<Status>, Status>::get_describer_impl_plain_status),
    shared_destroy: Some(SharedPayload::<UniquePtrStatus>::destroy_plain_status),
    _of: PhantomData,
});

pub static V_TABLE_CONTEXT_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<Ptr<TNode<Context>>, TNode<Context>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<TNode<Context>>, TNode<Context>> {
        match_and_explain: Some(
            MatcherBase::<Ptr<TNode<Context>>, TNode<Context>>::match_and_explain_impl_plain_matcher_interface_context,
        ),
        describe: Some(
            MatcherBase::<Ptr<TNode<Context>>, TNode<Context>>::describe_impl_plain_context_matcher_interface,
        ),
        get_describer: Some(
            MatcherBase::<Ptr<TNode<Context>>, TNode<Context>>::get_describer_impl_plain_context_matcher_interface,
        ),
        shared_destroy: Some(SharedPayload::<UniquePtrContext>::destroy_plain_context),
        _of: PhantomData,
    });

pub static V_TABLE_ISOLATE: rt::Const<MatcherBaseVTable<Ptr<Isolate>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Isolate>, Ptr<Isolate>> {
        match_and_explain: Some(<MatcherBase<Ptr<Isolate>>>::match_and_explain_impl_plain_isolate_isolate),
        describe: Some(<MatcherBase<Ptr<Isolate>>>::describe_impl_plain_isolate),
        get_describer: Some(<MatcherBase<Ptr<Isolate>>>::get_describer_impl_plain_isolate),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE: rt::Const<MatcherBaseVTable<Ptr<Isolate>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Isolate>, Ptr<Isolate>> {
        match_and_explain: Some(<MatcherBase<Ptr<Isolate>>>::match_and_explain_impl_plain_isolate_anything_matcher),
        describe: Some(<MatcherBase<Ptr<Isolate>>>::describe_impl_plain_anything_matcher),
        get_describer: Some(<MatcherBase<Ptr<Isolate>>>::get_describer_impl_plain_anything_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_INT32_T: rt::Const<MatcherBaseVTable<Ptr<TNode<Int32T>>, TNode<Int32T>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<TNode<Int32T>>, TNode<Int32T>> {
        match_and_explain: Some(
            MatcherBase::<Ptr<TNode<Int32T>>, TNode<Int32T>>::match_and_explain_impl_plain_matcher_interface_int32_t,
        ),
        describe: Some(MatcherBase::<Ptr<TNode<Int32T>>, TNode<Int32T>>::describe_impl_plain_int32_t),
        get_describer: Some(MatcherBase::<Ptr<TNode<Int32T>>, TNode<Int32T>>::get_describer_impl_plain_int32_t),
        shared_destroy: Some(SharedPayload::<UniquePtrInt32T>::destroy_plain_int32_t),
        _of: PhantomData,
    });

pub static V_TABLE_I8: rt::Const<MatcherBaseVTable<Ptr<Ptr<i8>>, Ptr<i8>>> = rt::Const::new(MatcherBaseVTable::<
    Ptr<Ptr<i8>>,
    Ptr<i8>,
> {
    match_and_explain: Some(MatcherBase::<Ptr<Ptr<i8>>, Ptr<i8>>::match_and_explain_impl_plain_matcher_interface_i8),
    describe: Some(MatcherBase::<Ptr<Ptr<i8>>, Ptr<i8>>::describe_impl_plain_i8),
    get_describer: Some(MatcherBase::<Ptr<Ptr<i8>>, Ptr<i8>>::get_describer_impl_plain_i8),
    shared_destroy: Some(SharedPayload::<UniquePtrI8Ptr>::destroy_plain_i8),
    _of: PhantomData,
});

pub static V_TABLE_ANYTHING_MATCHER_USIZE: rt::Const<MatcherBaseVTable<Ptr<tuple_1_3>, tuple_1_3>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<tuple_1_3>, tuple_1_3> {
        match_and_explain: Some(MatcherBase::<Ptr<tuple_1_3>, tuple_1_3>::match_and_explain_impl_plain_usize_tuple),
        describe: Some(MatcherBase::<Ptr<tuple_1_3>, tuple_1_3>::describe_impl_plain_anything_matcher),
        get_describer: Some(MatcherBase::<Ptr<tuple_1_3>, tuple_1_3>::get_describer_impl_plain_anything_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_STRING_VECTOR: rt::Const<MatcherBaseVTableString> = rt::Const::new(MatcherBaseVTableString {
    match_and_explain: Some(MatcherBaseString::match_and_explain_impl_plain_matcher_interface_string_vector),
    describe: Some(MatcherBaseString::describe_impl_plain_string_vector),
    get_describer: Some(MatcherBaseString::get_describer_impl_plain_string_vector),
    shared_destroy: Some(SharedPayload::<UniquePtrStringVector>::destroy_plain_string_vector),
    _of: PhantomData,
});

pub static V_TABLE_I32_SPAN: rt::Const<MatcherBaseVTable<Ptr<span<i32>>, span<i32>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<span<i32>>, span<i32>> {
        match_and_explain: Some(
            MatcherBase::<Ptr<span<i32>>, span<i32>>::match_and_explain_impl_plain_matcher_interface_i32_span_2,
        ),
        describe: Some(MatcherBase::<Ptr<span<i32>>, span<i32>>::describe_impl_plain_i32_span_2),
        get_describer: Some(MatcherBase::<Ptr<span<i32>>, span<i32>>::get_describer_impl_plain_i32_span_2),
        shared_destroy: Some(SharedPayload::<UniquePtrI32Span>::destroy_plain_i32_span_2),
        _of: PhantomData,
    });

pub static V_TABLE_I32_VECTOR_3: rt::Const<MatcherBaseVTableI32> = rt::Const::new(MatcherBaseVTableI32 {
    match_and_explain: Some(MatcherBaseI32::match_and_explain_impl_plain_matcher_interface_i32_vector),
    describe: Some(MatcherBaseI32::describe_impl_plain_i32_vector),
    get_describer: Some(MatcherBaseI32::get_describer_impl_plain_i32_vector),
    shared_destroy: Some(SharedPayload::<UniquePtrI32VectorMatcherInterface>::destroy_plain_i32_vector),
    _of: PhantomData,
});

pub static V_TABLE_USE_COUNTER_FEATURE_PAIR: rt::Const<MatcherBaseVTableUseCounterFeature> =
    rt::Const::new(MatcherBaseVTableUseCounterFeature {
        match_and_explain: Some(MatcherBaseUseCounterFeature::match_and_explain_impl_plain_use_counter_feature),
        describe: Some(MatcherBaseUseCounterFeature::describe_impl_plain_use_counter_feature_pair),
        get_describer: Some(MatcherBaseUseCounterFeature::get_describer_impl_plain_use_counter_feature_pair),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_I32_VECTOR: rt::Const<MatcherBaseVTable<Ptr<Vector<i32>>, Vector<i32>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Vector<i32>>, Vector<i32>> {
        match_and_explain: Some(
            MatcherBase::<Ptr<Vector<i32>>, Vector<i32>>::match_and_explain_impl_plain_matcher_interface_i32_vector_2,
        ),
        describe: Some(MatcherBase::<Ptr<Vector<i32>>, Vector<i32>>::describe_impl_plain_i32_vector_2),
        get_describer: Some(MatcherBase::<Ptr<Vector<i32>>, Vector<i32>>::get_describer_impl_plain_i32_vector_2),
        shared_destroy: Some(SharedPayload::<UniquePtrI32Vector>::destroy_plain_i32_vector_2),
        _of: PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_SOURCE_LOCATION: rt::Const<MatcherBaseVTable<Ptr<SourceLocation>, SourceLocation>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<SourceLocation>, SourceLocation> {
        match_and_explain: Some(
            MatcherBase::<Ptr<SourceLocation>, SourceLocation>::match_and_explain_impl_plain_source_location,
        ),
        describe: Some(MatcherBase::<Ptr<SourceLocation>, SourceLocation>::describe_impl_plain_anything_matcher),
        get_describer: Some(
            MatcherBase::<Ptr<SourceLocation>, SourceLocation>::get_describer_impl_plain_anything_matcher,
        ),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_STRING_UNORDERED_SET: rt::Const<MatcherBaseVTable<Ptr<UnorderedSetString>, UnorderedSetString>> = rt::Const::new(MatcherBaseVTable::<Ptr<UnorderedSetString>, UnorderedSetString> { match_and_explain: Some(MatcherBase::<Ptr<UnorderedSetString>, UnorderedSetString>::match_and_explain_impl_plain_matcher_interface_string_unordered_set), describe: Some(MatcherBase::<Ptr<UnorderedSetString>, UnorderedSetString>::describe_impl_plain_string_unordered_set), get_describer: Some(MatcherBase::<Ptr<UnorderedSetString>, UnorderedSetString>::get_describer_impl_plain_string_unordered_set), shared_destroy: Some(SharedPayload::<UniquePtrStringUnorderedSet>::destroy_plain_string_unordered_set), _of: PhantomData });

pub static V_TABLE_USIZE_BIT_MASK: rt::Const<MatcherBaseVTableUsize> = rt::Const::new(MatcherBaseVTableUsize {
    match_and_explain: Some(MatcherBaseUsize::match_and_explain_impl_plain_matcher_interface_usize),
    describe: Some(MatcherBaseUsize::describe_impl_plain_usize_bit_mask),
    get_describer: Some(MatcherBaseUsize::get_describer_impl_plain_usize_bit_mask),
    shared_destroy: Some(SharedPayload::<UniquePtrUsizeBitMask>::destroy_plain_usize),
    _of: PhantomData,
});

pub static V_TABLE_NODE_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<Ptr<Node>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Node>, Ptr<Node>> {
        match_and_explain: Some(<MatcherBase<Ptr<Node>>>::match_and_explain_impl_plain_matcher_interface_node),
        describe: Some(<MatcherBase<Ptr<Node>>>::describe_impl_plain_node_matcher_interface),
        get_describer: Some(<MatcherBase<Ptr<Node>>>::get_describer_impl_plain_node_matcher_interface),
        shared_destroy: Some(SharedPayload::<UniquePtrNodeMatcherInterface>::destroy_plain_node),
        _of: PhantomData,
    });

pub static V_TABLE_CONTEXT_EQ_MATCHER: rt::Const<MatcherBaseVTable<Ptr<Node>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Node>, Ptr<Node>> {
        match_and_explain: Some(<MatcherBase<Ptr<Node>>>::match_and_explain_impl_plain_node_context),
        describe: Some(<MatcherBase<Ptr<Node>>>::describe_impl_plain_context_eq_matcher),
        get_describer: Some(<MatcherBase<Ptr<Node>>>::get_describer_impl_plain_context_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_UINT32_T_EQ_MATCHER: rt::Const<MatcherBaseVTable<Ptr<Node>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Node>, Ptr<Node>> {
        match_and_explain: Some(<MatcherBase<Ptr<Node>>>::match_and_explain_impl_plain_node_uint32_t),
        describe: Some(<MatcherBase<Ptr<Node>>>::describe_impl_plain_uint32_t_eq_matcher),
        get_describer: Some(<MatcherBase<Ptr<Node>>>::get_describer_impl_plain_uint32_t_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_NODE: rt::Const<MatcherBaseVTable<Ptr<Node>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Node>, Ptr<Node>> {
        match_and_explain: Some(<MatcherBase<Ptr<Node>>>::match_and_explain_impl_plain_node_anything_matcher),
        describe: Some(<MatcherBase<Ptr<Node>>>::describe_impl_plain_anything_matcher),
        get_describer: Some(<MatcherBase<Ptr<Node>>>::get_describer_impl_plain_anything_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_WORD32_T: rt::Const<MatcherBaseVTable<Ptr<Node>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Node>, Ptr<Node>> {
        match_and_explain: Some(<MatcherBase<Ptr<Node>>>::match_and_explain_impl_plain_node_word32_t),
        describe: Some(<MatcherBase<Ptr<Node>>>::describe_impl_plain_word32_t),
        get_describer: Some(<MatcherBase<Ptr<Node>>>::get_describer_impl_plain_word32_t),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_INT_PTR_T_EQ_MATCHER: rt::Const<MatcherBaseVTable<Ptr<Node>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Node>, Ptr<Node>> {
        match_and_explain: Some(<MatcherBase<Ptr<Node>>>::match_and_explain_impl_plain_node_int_ptr_t),
        describe: Some(<MatcherBase<Ptr<Node>>>::describe_impl_plain_int_ptr_t_eq_matcher),
        get_describer: Some(<MatcherBase<Ptr<Node>>>::get_describer_impl_plain_int_ptr_t_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_NODE_MATCHER_INTERFACE_2: rt::Const<MatcherBaseVTable<Ptr<Node>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Node>, Ptr<Node>> {
        match_and_explain: Some(<MatcherBase<Ptr<Node>>>::match_and_explain_impl_plain_matcher_interface_node_2),
        describe: Some(<MatcherBase<Ptr<Node>>>::describe_impl_plain_node_matcher_interface_2),
        get_describer: Some(<MatcherBase<Ptr<Node>>>::get_describer_impl_plain_node_matcher_interface_2),
        shared_destroy: Some(SharedPayload::<UniquePtrNodeMatcherInterface_2>::destroy_plain_node),
        _of: PhantomData,
    });

pub static V_TABLE_NODE_EQ_MATCHER: rt::Const<MatcherBaseVTable<Ptr<Node>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Node>, Ptr<Node>> {
        match_and_explain: Some(<MatcherBase<Ptr<Node>>>::match_and_explain_impl_plain_node_node),
        describe: Some(<MatcherBase<Ptr<Node>>>::describe_impl_plain_node_eq_matcher),
        get_describer: Some(<MatcherBase<Ptr<Node>>>::get_describer_impl_plain_node_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_OBJECT_EQ_MATCHER: rt::Const<MatcherBaseVTable<Ptr<Node>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Node>, Ptr<Node>> {
        match_and_explain: Some(<MatcherBase<Ptr<Node>>>::match_and_explain_impl_plain_node_object),
        describe: Some(<MatcherBase<Ptr<Node>>>::describe_impl_plain_object_eq_matcher),
        get_describer: Some(<MatcherBase<Ptr<Node>>>::get_describer_impl_plain_object_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_HEAP_OBJECT_T_NODE: rt::Const<MatcherBaseVTable<Ptr<Node>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Node>, Ptr<Node>> {
        match_and_explain: Some(<MatcherBase<Ptr<Node>>>::match_and_explain_impl_plain_node_heap_object),
        describe: Some(<MatcherBase<Ptr<Node>>>::describe_impl_plain_heap_object_t_node),
        get_describer: Some(<MatcherBase<Ptr<Node>>>::get_describer_impl_plain_heap_object_t_node),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_UINT_PTR_T: rt::Const<MatcherBaseVTable<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>>> = rt::Const::new(MatcherBaseVTable::<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>> { match_and_explain: Some(MatcherBase::<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>>::match_and_explain_impl_plain_matcher_interface_uint_ptr_t), describe: Some(MatcherBase::<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>>::describe_impl_plain_uint_ptr_t), get_describer: Some(MatcherBase::<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>>::get_describer_impl_plain_uint_ptr_t), shared_destroy: Some(SharedPayload::<UniquePtrUintPtrT>::destroy_plain_uint_ptr_t), _of: PhantomData });

pub static V_TABLE_USIZE_EQ_MATCHER: rt::Const<MatcherBaseVTable<usize>> =
    rt::Const::new(MatcherBaseVTable::<usize, usize> {
        match_and_explain: Some(<MatcherBase<usize>>::match_and_explain_impl_plain_usize),
        describe: Some(<MatcherBase<usize>>::describe_impl_plain_usize_eq_matcher),
        get_describer: Some(<MatcherBase<usize>>::get_describer_impl_plain_usize_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_U32_EQ_MATCHER_U32: rt::Const<MatcherBaseVTable<u32>> =
    rt::Const::new(MatcherBaseVTable::<u32, u32> {
        match_and_explain: Some(<MatcherBase<u32>>::match_and_explain_impl_plain_u32),
        describe: Some(<MatcherBase<u32>>::describe_impl_plain_u32_eq_matcher),
        get_describer: Some(<MatcherBase<u32>>::get_describer_impl_plain_u32_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_OBJECT: rt::Const<MatcherBaseVTable<Local<v8_object::Object>>> =
    rt::Const::new(MatcherBaseVTable::<Local<v8_object::Object>, Local<v8_object::Object>> {
        match_and_explain: Some(<MatcherBase<Local<v8_object::Object>>>::match_and_explain_impl_plain_object),
        describe: Some(<MatcherBase<Local<v8_object::Object>>>::describe_impl_plain_anything_matcher),
        get_describer: Some(<MatcherBase<Local<v8_object::Object>>>::get_describer_impl_plain_anything_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_I32_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<Ptr<i32>, i32>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<i32>, i32> {
        match_and_explain: Some(
            MatcherBase::<Ptr<i32>, i32>::match_and_explain_impl_plain_matcher_interface_i32_matcher_interface,
        ),
        describe: Some(MatcherBase::<Ptr<i32>, i32>::describe_impl_plain_i32_matcher_interface),
        get_describer: Some(MatcherBase::<Ptr<i32>, i32>::get_describer_impl_plain_i32_matcher_interface),
        shared_destroy: Some(SharedPayload::<UniquePtrI32MatcherInterface>::destroy_plain_i32_matcher_interface),
        _of: PhantomData,
    });

pub static V_TABLE_I32_EQ_MATCHER_2: rt::Const<MatcherBaseVTable<Ptr<i32>, i32>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<i32>, i32> {
        match_and_explain: Some(MatcherBase::<Ptr<i32>, i32>::match_and_explain_impl_plain_i32),
        describe: Some(MatcherBase::<Ptr<i32>, i32>::describe_impl_plain_i32_eq_matcher),
        get_describer: Some(MatcherBase::<Ptr<i32>, i32>::get_describer_impl_plain_i32_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE_3: rt::Const<MatcherBaseVTableIsolate> =
    rt::Const::new(MatcherBaseVTableIsolate {
        match_and_explain: Some(MatcherBaseIsolate::match_and_explain_impl_plain_isolate_tuple),
        describe: Some(MatcherBaseIsolate::describe_impl_plain_anything_matcher),
        get_describer: Some(MatcherBaseIsolate::get_describer_impl_plain_anything_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_MACHINE_REPRESENTATION: rt::Const<MatcherBaseVTable<MachineRepresentation>> =
    rt::Const::new(MatcherBaseVTable::<MachineRepresentation, MachineRepresentation> {
        match_and_explain: Some(
            <MatcherBase<MachineRepresentation>>::match_and_explain_impl_plain_machine_representation,
        ),
        describe: Some(<MatcherBase<MachineRepresentation>>::describe_impl_plain_machine_representation),
        get_describer: Some(<MatcherBase<MachineRepresentation>>::get_describer_impl_plain_machine_representation),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_TASK_TUPLE: rt::Const<MatcherBaseVTableTaskTuple> =
    rt::Const::new(MatcherBaseVTableTaskTuple {
        match_and_explain: Some(MatcherBaseTaskTuple::match_and_explain_impl_plain_task_tuple),
        describe: Some(MatcherBaseTaskTuple::describe_impl_plain_anything_matcher),
        get_describer: Some(MatcherBaseTaskTuple::get_describer_impl_plain_anything_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_NODE_USES: rt::Const<MatcherBaseVTable<Ptr<NodeUses>, NodeUses>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<NodeUses>, NodeUses> {
        match_and_explain: Some(
            MatcherBase::<Ptr<NodeUses>, NodeUses>::match_and_explain_impl_plain_matcher_interface_node_uses,
        ),
        describe: Some(MatcherBase::<Ptr<NodeUses>, NodeUses>::describe_impl_plain_node_uses),
        get_describer: Some(MatcherBase::<Ptr<NodeUses>, NodeUses>::get_describer_impl_plain_node_uses),
        shared_destroy: Some(SharedPayload::<UniquePtrNodeUses>::destroy_plain_node_uses),
        _of: PhantomData,
    });

pub static V_TABLE_U32_EQ_MATCHER_USIZE: rt::Const<MatcherBaseVTable<Ptr<usize>, usize>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<usize>, usize> {
        match_and_explain: Some(MatcherBase::<Ptr<usize>, usize>::match_and_explain_impl_plain_usize),
        describe: Some(MatcherBase::<Ptr<usize>, usize>::describe_impl_plain_u32_eq_matcher),
        get_describer: Some(MatcherBase::<Ptr<usize>, usize>::get_describer_impl_plain_u32_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_STR: rt::Const<MatcherBaseVTable<Ptr<string>, string>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<string>, string> {
        match_and_explain: Some(MatcherBase::<Ptr<string>, string>::match_and_explain_impl_plain_string_str),
        describe: Some(MatcherBase::<Ptr<string>, string>::describe_impl_plain_str),
        get_describer: Some(MatcherBase::<Ptr<string>, string>::get_describer_impl_plain_str),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_STRING_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<Ptr<string>, string>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<string>, string> {
        match_and_explain: Some(
            MatcherBase::<Ptr<string>, string>::match_and_explain_impl_plain_matcher_interface_string_matcher_interface,
        ),
        describe: Some(MatcherBase::<Ptr<string>, string>::describe_impl_plain_string_matcher_interface),
        get_describer: Some(MatcherBase::<Ptr<string>, string>::get_describer_impl_plain_string_matcher_interface),
        shared_destroy: Some(SharedPayload::<UniquePtrStringMatcherInterface>::destroy_plain_string_matcher_interface),
        _of: PhantomData,
    });

pub static V_TABLE_PTRRTCVOID: rt::Const<MatcherBaseVTable<Ptr<Ptr<Node>>, Ptr<Node>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Ptr<Node>>, Ptr<Node>> {
        match_and_explain: Some(MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::match_and_explain_impl_plain_node_ptrrtcvoid),
        describe: Some(MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::describe_impl_plain_ptrrtcvoid),
        get_describer: Some(MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::get_describer_impl_plain_ptrrtcvoid),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_NODE_EQ_MATCHER_2: rt::Const<MatcherBaseVTable<Ptr<Ptr<Node>>, Ptr<Node>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Ptr<Node>>, Ptr<Node>> {
        match_and_explain: Some(MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::match_and_explain_impl_plain_node_node),
        describe: Some(MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::describe_impl_plain_node_eq_matcher),
        get_describer: Some(MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::get_describer_impl_plain_node_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_NODE_MATCHER_INTERFACE_3: rt::Const<MatcherBaseVTable<Ptr<Ptr<Node>>, Ptr<Node>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<Ptr<Node>>, Ptr<Node>> {
        match_and_explain: Some(
            MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::match_and_explain_impl_plain_matcher_interface_node,
        ),
        describe: Some(MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::describe_impl_plain_node_matcher_interface),
        get_describer: Some(MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::get_describer_impl_plain_node_matcher_interface),
        shared_destroy: Some(SharedPayload::<UniquePtrNodeMatcherInterface_2>::destroy_plain_node),
        _of: PhantomData,
    });

pub static V_TABLE_U32_BIT_MASK: rt::Const<MatcherBaseVTableU32> = rt::Const::new(MatcherBaseVTableU32 {
    match_and_explain: Some(MatcherBaseU32::match_and_explain_impl_plain_matcher_interface_u32_bit_mask),
    describe: Some(MatcherBaseU32::describe_impl_plain_u32_bit_mask),
    get_describer: Some(MatcherBaseU32::get_describer_impl_plain_u32_bit_mask),
    shared_destroy: Some(SharedPayload::<UniquePtrU32BitMask>::destroy_plain_u32_bit_mask),
    _of: PhantomData,
});

pub static V_TABLE_TASK: rt::Const<MatcherBaseVTableTask> = rt::Const::new(MatcherBaseVTableTask {
    match_and_explain: Some(MatcherBaseTask::match_and_explain_impl_plain_matcher_interface_task),
    describe: Some(MatcherBaseTask::describe_impl_plain_task),
    get_describer: Some(MatcherBaseTask::get_describer_impl_plain_task),
    shared_destroy: Some(SharedPayload::<UniquePtrTaskMatcherInterface>::destroy_plain_task),
    _of: PhantomData,
});

pub static V_TABLE_ANYTHING_MATCHER_TUPLE: rt::Const<MatcherBaseVTable<Ptr<tuple_0>, tuple_0>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<tuple_0>, tuple_0> {
        match_and_explain: Some(MatcherBase::<Ptr<tuple_0>, tuple_0>::match_and_explain_impl_plain_tuple),
        describe: Some(MatcherBase::<Ptr<tuple_0>, tuple_0>::describe_impl_plain_anything_matcher),
        get_describer: Some(MatcherBase::<Ptr<tuple_0>, tuple_0>::get_describer_impl_plain_anything_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_U16_EQ_MATCHER: rt::Const<MatcherBaseVTable<Ptr<u16>, u16>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<u16>, u16> {
        match_and_explain: Some(MatcherBase::<Ptr<u16>, u16>::match_and_explain_impl_plain_u16),
        describe: Some(MatcherBase::<Ptr<u16>, u16>::describe_impl_plain_u16_eq_matcher),
        get_describer: Some(MatcherBase::<Ptr<u16>, u16>::get_describer_impl_plain_u16_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_SMI: rt::Const<MatcherBaseVTable<Ptr<TNode<Smi>>, TNode<Smi>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<TNode<Smi>>, TNode<Smi>> {
        match_and_explain: Some(
            MatcherBase::<Ptr<TNode<Smi>>, TNode<Smi>>::match_and_explain_impl_plain_matcher_interface_smi,
        ),
        describe: Some(MatcherBase::<Ptr<TNode<Smi>>, TNode<Smi>>::describe_impl_plain_smi),
        get_describer: Some(MatcherBase::<Ptr<TNode<Smi>>, TNode<Smi>>::get_describer_impl_plain_smi),
        shared_destroy: Some(SharedPayload::<UniquePtrSmiTNode>::destroy_plain_smi),
        _of: PhantomData,
    });

pub static V_TABLE_EXTERNAL_REFERENCE: rt::Const<MatcherBaseVTable<ExternalReference>> =
    rt::Const::new(MatcherBaseVTable::<ExternalReference, ExternalReference> {
        match_and_explain: Some(<MatcherBase<ExternalReference>>::match_and_explain_impl_plain_external_reference),
        describe: Some(<MatcherBase<ExternalReference>>::describe_impl_plain_external_reference),
        get_describer: Some(<MatcherBase<ExternalReference>>::get_describer_impl_plain_external_reference),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_USE_COUNTER_FEATURE_MAP: rt::Const<MatcherBaseVTable<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>> = rt::Const::new(MatcherBaseVTable::<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature> { match_and_explain: Some(MatcherBase::<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>::match_and_explain_impl_plain_matcher_interface_use_counter_feature), describe: Some(MatcherBase::<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>::describe_impl_plain_use_counter_feature_map), get_describer: Some(MatcherBase::<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>::get_describer_impl_plain_use_counter_feature_map), shared_destroy: Some(SharedPayload::<UniquePtrUseCounterFeature>::destroy_plain_use_counter_feature), _of: PhantomData });

pub static V_TABLE_F32_EQ_MATCHER: rt::Const<MatcherBaseVTable<f32>> = rt::Const::new(MatcherBaseVTable::<f32, f32> {
    match_and_explain: Some(<MatcherBase<f32>>::match_and_explain_impl_plain_f32),
    describe: Some(<MatcherBase<f32>>::describe_impl_plain_f32_eq_matcher),
    get_describer: Some(<MatcherBase<f32>>::get_describer_impl_plain_f32_eq_matcher),
    shared_destroy: None,
    _of: PhantomData,
});

pub static V_TABLE_F32_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<f32>> =
    rt::Const::new(MatcherBaseVTable::<f32, f32> {
        match_and_explain: Some(<MatcherBase<f32>>::match_and_explain_impl_plain_matcher_interface_f32),
        describe: Some(<MatcherBase<f32>>::describe_impl_plain_f32_matcher_interface),
        get_describer: Some(<MatcherBase<f32>>::get_describer_impl_plain_f32_matcher_interface),
        shared_destroy: Some(SharedPayload::<UniquePtrF32MatcherInterface>::destroy_plain_f32),
        _of: PhantomData,
    });

pub static V_TABLE_NODE_INPUTS: rt::Const<MatcherBaseVTable<Ptr<NodeInputs>, NodeInputs>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<NodeInputs>, NodeInputs> {
        match_and_explain: Some(
            MatcherBase::<Ptr<NodeInputs>, NodeInputs>::match_and_explain_impl_plain_matcher_interface_node_inputs,
        ),
        describe: Some(MatcherBase::<Ptr<NodeInputs>, NodeInputs>::describe_impl_plain_node_inputs),
        get_describer: Some(MatcherBase::<Ptr<NodeInputs>, NodeInputs>::get_describer_impl_plain_node_inputs),
        shared_destroy: Some(SharedPayload::<UniquePtrNodeInputs>::destroy_plain_node_inputs),
        _of: PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_CALL_DESCRIPTOR: rt::Const<MatcherBaseVTable<Ptr<CallDescriptor>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<CallDescriptor>, Ptr<CallDescriptor>> {
        match_and_explain: Some(<MatcherBase<Ptr<CallDescriptor>>>::match_and_explain_impl_plain_call_descriptor),
        describe: Some(<MatcherBase<Ptr<CallDescriptor>>>::describe_impl_plain_anything_matcher),
        get_describer: Some(<MatcherBase<Ptr<CallDescriptor>>>::get_describer_impl_plain_anything_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE_4: rt::Const<MatcherBaseVTableIsolate_2> =
    rt::Const::new(MatcherBaseVTableIsolate_2 {
        match_and_explain: Some(MatcherBaseIsolate_2::match_and_explain_impl_plain_isolate_tuple),
        describe: Some(MatcherBaseIsolate_2::describe_impl_plain_anything_matcher),
        get_describer: Some(MatcherBaseIsolate_2::get_describer_impl_plain_anything_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_GC_CONFIG_TUPLE: rt::Const<MatcherBaseVTable<Ptr<TupleGCConfig>, TupleGCConfig>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<TupleGCConfig>, TupleGCConfig> {
        match_and_explain: Some(
            MatcherBase::<Ptr<TupleGCConfig>, TupleGCConfig>::match_and_explain_impl_plain_gc_config_tuple,
        ),
        describe: Some(MatcherBase::<Ptr<TupleGCConfig>, TupleGCConfig>::describe_impl_plain_anything_matcher),
        get_describer: Some(
            MatcherBase::<Ptr<TupleGCConfig>, TupleGCConfig>::get_describer_impl_plain_anything_matcher,
        ),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_I32_EQ_MATCHER: rt::Const<MatcherBaseVTable<i32>> = rt::Const::new(MatcherBaseVTable::<i32, i32> {
    match_and_explain: Some(<MatcherBase<i32>>::match_and_explain_impl_plain_i32),
    describe: Some(<MatcherBase<i32>>::describe_impl_plain_i32_eq_matcher),
    get_describer: Some(<MatcherBase<i32>>::get_describer_impl_plain_i32_eq_matcher),
    shared_destroy: None,
    _of: PhantomData,
});

pub static V_TABLE_INT_PTR_T_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>>> = rt::Const::new(MatcherBaseVTable::<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>> { match_and_explain: Some(MatcherBase::<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>>::match_and_explain_impl_plain_matcher_interface_int_ptr_t), describe: Some(MatcherBase::<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>>::describe_impl_plain_int_ptr_t_matcher_interface), get_describer: Some(MatcherBase::<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>>::get_describer_impl_plain_int_ptr_t_matcher_interface), shared_destroy: Some(SharedPayload::<UniquePtrIntPtrT>::destroy_plain_int_ptr_t), _of: PhantomData });

pub static V_TABLE_F64_MATCHER_INTERFACE_3: rt::Const<MatcherBaseVTable<Ptr<f64>, f64>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<f64>, f64> {
        match_and_explain: Some(MatcherBase::<Ptr<f64>, f64>::match_and_explain_impl_plain_matcher_interface_f64),
        describe: Some(MatcherBase::<Ptr<f64>, f64>::describe_impl_plain_f64_matcher_interface),
        get_describer: Some(MatcherBase::<Ptr<f64>, f64>::get_describer_impl_plain_f64_matcher_interface),
        shared_destroy: Some(SharedPayload::<UniquePtrF64MatcherInterface>::destroy_plain_f64),
        _of: PhantomData,
    });

pub static V_TABLE_F64_EQ_MATCHER_2: rt::Const<MatcherBaseVTable<Ptr<f64>, f64>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<f64>, f64> {
        match_and_explain: Some(MatcherBase::<Ptr<f64>, f64>::match_and_explain_impl_plain_f64),
        describe: Some(MatcherBase::<Ptr<f64>, f64>::describe_impl_plain_f64_eq_matcher),
        get_describer: Some(MatcherBase::<Ptr<f64>, f64>::get_describer_impl_plain_f64_eq_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_UINT32_T_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<Ptr<TNode<Uint32T>>, TNode<Uint32T>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<TNode<Uint32T>>, TNode<Uint32T>> {
        match_and_explain: Some(
            MatcherBase::<Ptr<TNode<Uint32T>>, TNode<Uint32T>>::match_and_explain_impl_plain_matcher_interface_uint32_t,
        ),
        describe: Some(
            MatcherBase::<Ptr<TNode<Uint32T>>, TNode<Uint32T>>::describe_impl_plain_uint32_t_matcher_interface,
        ),
        get_describer: Some(
            MatcherBase::<Ptr<TNode<Uint32T>>, TNode<Uint32T>>::get_describer_impl_plain_uint32_t_matcher_interface,
        ),
        shared_destroy: Some(SharedPayload::<UniquePtrUint32T>::destroy_plain_uint32_t),
        _of: PhantomData,
    });

pub static V_TABLE_NUMBER_OPERATION_HINT: rt::Const<MatcherBaseVTable<NumberOperationHint>> =
    rt::Const::new(MatcherBaseVTable::<NumberOperationHint, NumberOperationHint> {
        match_and_explain: Some(<MatcherBase<NumberOperationHint>>::match_and_explain_impl_plain_number_operation_hint),
        describe: Some(<MatcherBase<NumberOperationHint>>::describe_impl_plain_number_operation_hint),
        get_describer: Some(<MatcherBase<NumberOperationHint>>::get_describer_impl_plain_number_operation_hint),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_F64: rt::Const<MatcherBaseVTable<Ptr<TupleF64>, TupleF64>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<TupleF64>, TupleF64> {
        match_and_explain: Some(MatcherBase::<Ptr<TupleF64>, TupleF64>::match_and_explain_impl_plain_f64_tuple),
        describe: Some(MatcherBase::<Ptr<TupleF64>, TupleF64>::describe_impl_plain_anything_matcher),
        get_describer: Some(MatcherBase::<Ptr<TupleF64>, TupleF64>::get_describer_impl_plain_anything_matcher),
        shared_destroy: None,
        _of: PhantomData,
    });

pub static V_TABLE_I32_SPAN_2: rt::Const<MatcherBaseVTable<Ptr<span<i32>>, span<i32>>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<span<i32>>, span<i32>> {
        match_and_explain: Some(
            MatcherBase::<Ptr<span<i32>>, span<i32>>::match_and_explain_impl_plain_matcher_interface_i32_span,
        ),
        describe: Some(MatcherBase::<Ptr<span<i32>>, span<i32>>::describe_impl_plain_i32_span),
        get_describer: Some(MatcherBase::<Ptr<span<i32>>, span<i32>>::get_describer_impl_plain_i32_span),
        shared_destroy: Some(SharedPayload::<UniquePtrI32Span>::destroy_plain_i32_span),
        _of: PhantomData,
    });

pub static V_TABLE_U8_VECTOR: rt::Const<MatcherBaseVTableU8> = rt::Const::new(MatcherBaseVTableU8 {
    match_and_explain: Some(MatcherBaseU8::match_and_explain_impl_plain_matcher_interface_u8),
    describe: Some(MatcherBaseU8::describe_impl_plain_u8_vector),
    get_describer: Some(MatcherBaseU8::get_describer_impl_plain_u8_vector),
    shared_destroy: Some(SharedPayload::<UniquePtrU8VectorMatcherInterface>::destroy_plain_u8),
    _of: PhantomData,
});

/// An internal class for implementing Matcher<T>, which will derive
/// from it.  We put functionalities common to all Matcher<T>
/// specializations here to avoid code duplication.
pub static MATCHER_BASE_I8_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<Ptr<i8>>, Ptr<i8>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<Ptr<i8>>, Ptr<i8>> {
            destroy: |p0| unsafe { (*p0).destroy_i8() },
            delete: |p0| unsafe {
                (*p0).destroy_i8();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<EmbedderStackState>, EmbedderStackState>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<EmbedderStackState>, EmbedderStackState> {
        destroy: |p0| unsafe { (*p0).destroy_embedder_stack_state() },
        delete: |p0| unsafe {
            (*p0).destroy_embedder_stack_state();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_F64_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<f64>, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<f64>, f64> {
            destroy: |p0| unsafe { (*p0).destroy_f64() },
            delete: |p0| unsafe {
                (*p0).destroy_f64();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_I32_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<i32>, i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<i32>, i32> {
            destroy: |p0| unsafe { (*p0).destroy_i32() },
            delete: |p0| unsafe {
                (*p0).destroy_i32();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_USE_COUNTER_FEATURE_MAP_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature> {
        destroy: |p0| unsafe { (*p0).destroy_use_counter_feature_map() },
        delete: |p0| unsafe {
            (*p0).destroy_use_counter_feature_map();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_USE_COUNTER_FEATURE_PAIR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableUseCounterFeature>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableUseCounterFeature {
            destroy: |p0| unsafe { (*p0).destroy_use_counter_feature_pair() },
            delete: |p0| unsafe {
                (*p0).destroy_use_counter_feature_pair();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_I32_SPAN_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<span<i32>>, span<i32>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<span<i32>>, span<i32>> {
            destroy: |p0| unsafe { (*p0).destroy_i32_span() },
            delete: |p0| unsafe {
                (*p0).destroy_i32_span();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_I32_SPAN_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<span<i32>>, span<i32>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<span<i32>>, span<i32>> {
            destroy: |p0| unsafe { (*p0).destroy_i32_span_2() },
            delete: |p0| unsafe {
                (*p0).destroy_i32_span_2();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<tuple_0>, tuple_0>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<tuple_0>, tuple_0> {
            destroy: |p0| unsafe { (*p0).destroy_tuple() },
            delete: |p0| unsafe {
                (*p0).destroy_tuple();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_EMBEDDER_STACK_STATE_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<TupleEmbedderStackState>, TupleEmbedderStackState>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<TupleEmbedderStackState>, TupleEmbedderStackState> {
        destroy: |p0| unsafe { (*p0).destroy_embedder_stack_state_tuple() },
        delete: |p0| unsafe {
            (*p0).destroy_embedder_stack_state_tuple();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_GC_CONFIG_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<TupleGCConfig>, TupleGCConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<TupleGCConfig>, TupleGCConfig> {
        destroy: |p0| unsafe { (*p0).destroy_gc_config_tuple() },
        delete: |p0| unsafe {
            (*p0).destroy_gc_config_tuple();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_F64_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<TupleF64>, TupleF64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<TupleF64>, TupleF64> {
            destroy: |p0| unsafe { (*p0).destroy_f64_tuple() },
            delete: |p0| unsafe {
                (*p0).destroy_f64_tuple();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_IDLE_TASK_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableIdleTask>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableIdleTask {
            destroy: |p0| unsafe { (*p0).destroy_idle_task_tuple() },
            delete: |p0| unsafe {
                (*p0).destroy_idle_task_tuple();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_TASK_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableTaskTuple>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableTaskTuple {
            destroy: |p0| unsafe { (*p0).destroy_task_tuple() },
            delete: |p0| unsafe {
                (*p0).destroy_task_tuple();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_TASK_TUPLE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<TupleTask>, TupleTask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<TupleTask>, TupleTask> {
            destroy: |p0| unsafe { (*p0).destroy_task_tuple() },
            delete: |p0| unsafe {
                (*p0).destroy_task_tuple();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_USIZE_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<tuple_1_3>, tuple_1_3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<tuple_1_3>, tuple_1_3> {
            destroy: |p0| unsafe { (*p0).destroy_usize_tuple() },
            delete: |p0| unsafe {
                (*p0).destroy_usize_tuple();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_ISOLATE_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<TupleIsolateU32>, TupleIsolateU32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<TupleIsolateU32>, TupleIsolateU32> {
        destroy: |p0| unsafe { (*p0).destroy_isolate_tuple() },
        delete: |p0| unsafe {
            (*p0).destroy_isolate_tuple();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_ISOLATE_TUPLE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableIsolate>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableIsolate {
            destroy: |p0| unsafe { (*p0).destroy_isolate_tuple() },
            delete: |p0| unsafe {
                (*p0).destroy_isolate_tuple();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_ISOLATE_TUPLE_3_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableIsolate_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableIsolate_2 {
            destroy: |p0| unsafe { (*p0).destroy_isolate_tuple() },
            delete: |p0| unsafe {
                (*p0).destroy_isolate_tuple();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_ISOLATE_TUPLE_4_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>> {
        destroy: |p0| unsafe { (*p0).destroy_isolate_tuple() },
        delete: |p0| unsafe {
            (*p0).destroy_isolate_tuple();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_FN_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<TupleFnFunctionRef>, TupleFnFunctionRef>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<TupleFnFunctionRef>, TupleFnFunctionRef> {
        destroy: |p0| unsafe { (*p0).destroy_fn_tuple() },
        delete: |p0| unsafe {
            (*p0).destroy_fn_tuple();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_NODE_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableNode>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableNode {
            destroy: |p0| unsafe { (*p0).destroy_node_tuple() },
            delete: |p0| unsafe {
                (*p0).destroy_node_tuple();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_TUPLE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableNode_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableNode_2 {
            destroy: |p0| unsafe { (*p0).destroy_node_tuple() },
            delete: |p0| unsafe {
                (*p0).destroy_node_tuple();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_TUPLE_3_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableNode_3>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableNode_3 {
            destroy: |p0| unsafe { (*p0).destroy_node_tuple() },
            delete: |p0| unsafe {
                (*p0).destroy_node_tuple();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_TUPLE_4_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>> {
        destroy: |p0| unsafe { (*p0).destroy_node_tuple() },
        delete: |p0| unsafe {
            (*p0).destroy_node_tuple();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_TASK_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableTask>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtableTask {
        destroy: |p0| unsafe { (*p0).destroy_task() },
        delete: |p0| unsafe {
            (*p0).destroy_task();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_STRING_UNORDERED_SET_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<UnorderedSetString>, UnorderedSetString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<UnorderedSetString>, UnorderedSetString> {
        destroy: |p0| unsafe { (*p0).destroy_string_unordered_set() },
        delete: |p0| unsafe {
            (*p0).destroy_string_unordered_set();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_I32_VECTOR_3_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableI32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableI32 {
            destroy: |p0| unsafe { (*p0).destroy_i32_vector() },
            delete: |p0| unsafe {
                (*p0).destroy_i32_vector();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_STRING_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableString>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableString {
            destroy: |p0| unsafe { (*p0).destroy_string_vector() },
            delete: |p0| unsafe {
                (*p0).destroy_string_vector();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_U8_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableU8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableU8 {
            destroy: |p0| unsafe { (*p0).destroy_u8_vector() },
            delete: |p0| unsafe {
                (*p0).destroy_u8_vector();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_U16_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableU16>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableU16 {
            destroy: |p0| unsafe { (*p0).destroy_u16_vector() },
            delete: |p0| unsafe {
                (*p0).destroy_u16_vector();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_U8_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<u8>, u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<u8>, u8> {
            destroy: |p0| unsafe { (*p0).destroy_u8() },
            delete: |p0| unsafe {
                (*p0).destroy_u8();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_U32_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<u32>, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<u32>, u32> {
            destroy: |p0| unsafe { (*p0).destroy_u32() },
            delete: |p0| unsafe {
                (*p0).destroy_u32();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_U32_ARRAY_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<[u32; 4]>, [u32; 4]>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<[u32; 4]>, [u32; 4]> {
            destroy: |p0| unsafe { (*p0).destroy_u32_array() },
            delete: |p0| unsafe {
                (*p0).destroy_u32_array();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_USIZE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<usize>, usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<usize>, usize> {
            destroy: |p0| unsafe { (*p0).destroy_usize() },
            delete: |p0| unsafe {
                (*p0).destroy_usize();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_U16_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<u16>, u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<u16>, u16> {
            destroy: |p0| unsafe { (*p0).destroy_u16() },
            delete: |p0| unsafe {
                (*p0).destroy_u16();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_VALUE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<Local<Value>>, Local<Value>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<Local<Value>>, Local<Value>> {
            destroy: |p0| unsafe { (*p0).destroy_value() },
            delete: |p0| unsafe {
                (*p0).destroy_value();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_SOURCE_LOCATION_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<SourceLocation>, SourceLocation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<SourceLocation>, SourceLocation> {
        destroy: |p0| unsafe { (*p0).destroy_source_location() },
        delete: |p0| unsafe {
            (*p0).destroy_source_location();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_I32_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<Vector<i32>>, Vector<i32>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<Vector<i32>>, Vector<i32>> {
            destroy: |p0| unsafe { (*p0).destroy_i32_vector() },
            delete: |p0| unsafe {
                (*p0).destroy_i32_vector();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_I32_VECTOR_2_VTABLE: rt::Const<
    (rt::VTable<MatcherBaseVtable<Ptr<Vector<i32>>, Vector<i32>>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<Vector<i32>>, Vector<i32>> {
        destroy: |p0| unsafe { (*p0).destroy_i32_vector_2() },
        delete: |p0| unsafe {
            (*p0).destroy_i32_vector_2();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<TNode<Context>>, TNode<Context>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<TNode<Context>>, TNode<Context>> {
        destroy: |p0| unsafe { (*p0).destroy_context() },
        delete: |p0| unsafe {
            (*p0).destroy_context();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_INT32_T_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<TNode<Int32T>>, TNode<Int32T>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<TNode<Int32T>>, TNode<Int32T>> {
            destroy: |p0| unsafe { (*p0).destroy_int32_t() },
            delete: |p0| unsafe {
                (*p0).destroy_int32_t();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_INT_PTR_T_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>> {
        destroy: |p0| unsafe { (*p0).destroy_int_ptr_t() },
        delete: |p0| unsafe {
            (*p0).destroy_int_ptr_t();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_OBJECT_T_NODE_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<TNode<Object>>, TNode<Object>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<TNode<Object>>, TNode<Object>> {
        destroy: |p0| unsafe { (*p0).destroy_object_t_node() },
        delete: |p0| unsafe {
            (*p0).destroy_object_t_node();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_SMI_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<TNode<Smi>>, TNode<Smi>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<TNode<Smi>>, TNode<Smi>> {
            destroy: |p0| unsafe { (*p0).destroy_smi() },
            delete: |p0| unsafe {
                (*p0).destroy_smi();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_UINT32_T_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<TNode<Uint32T>>, TNode<Uint32T>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<TNode<Uint32T>>, TNode<Uint32T>> {
        destroy: |p0| unsafe { (*p0).destroy_uint32_t() },
        delete: |p0| unsafe {
            (*p0).destroy_uint32_t();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_UINT_PTR_T_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>> {
        destroy: |p0| unsafe { (*p0).destroy_uint_ptr_t() },
        delete: |p0| unsafe {
            (*p0).destroy_uint_ptr_t();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_TRY_ABORT_RESULT_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<TryAbortResult>, TryAbortResult>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<TryAbortResult>, TryAbortResult> {
        destroy: |p0| unsafe { (*p0).destroy_try_abort_result() },
        delete: |p0| unsafe {
            (*p0).destroy_try_abort_result();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_BASIC_BLOCK_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<BasicBlockVector>, BasicBlockVector>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<BasicBlockVector>, BasicBlockVector> {
        destroy: |p0| unsafe { (*p0).destroy_basic_block_vector() },
        delete: |p0| unsafe {
            (*p0).destroy_basic_block_vector();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_NODE_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<NodeVector>, NodeVector>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<NodeVector>, NodeVector> {
            destroy: |p0| unsafe { (*p0).destroy_node_vector() },
            delete: |p0| unsafe {
                (*p0).destroy_node_vector();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_BASIC_BLOCK_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<BasicBlock>, BasicBlock>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<BasicBlock>, BasicBlock> {
            destroy: |p0| unsafe { (*p0).destroy_basic_block() },
            delete: |p0| unsafe {
                (*p0).destroy_basic_block();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_CALL_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<CallDescriptor>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<CallDescriptor>, Ptr<CallDescriptor>> {
            destroy: |p0| unsafe { (*p0).destroy_call_descriptor() },
            delete: |p0| unsafe {
                (*p0).destroy_call_descriptor();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_INPUTS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<NodeInputs>, NodeInputs>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<NodeInputs>, NodeInputs> {
            destroy: |p0| unsafe { (*p0).destroy_node_inputs() },
            delete: |p0| unsafe {
                (*p0).destroy_node_inputs();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_USES_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<NodeUses>, NodeUses>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<NodeUses>, NodeUses> {
            destroy: |p0| unsafe { (*p0).destroy_node_uses() },
            delete: |p0| unsafe {
                (*p0).destroy_node_uses();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_U32_BIT_MASK_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableU32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableU32 {
            destroy: |p0| unsafe { (*p0).destroy_u32_bit_mask() },
            delete: |p0| unsafe {
                (*p0).destroy_u32_bit_mask();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_USIZE_BIT_MASK_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableUsize>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtableUsize {
            destroy: |p0| unsafe { (*p0).destroy_usize_bit_mask() },
            delete: |p0| unsafe {
                (*p0).destroy_usize_bit_mask();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_STATUS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<Status>, Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<Status>, Status> {
            destroy: |p0| unsafe { (*p0).destroy_status() },
            delete: |p0| unsafe {
                (*p0).destroy_status();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_EMBEDDER_STACK_STATE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<EmbedderStackState>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<EmbedderStackState, EmbedderStackState> {
            destroy: |p0| unsafe { (*p0).destroy_embedder_stack_state() },
            delete: |p0| unsafe {
                (*p0).destroy_embedder_stack_state();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_GC_CONFIG_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<GCConfig>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<GCConfig, GCConfig> {
            destroy: |p0| unsafe { (*p0).destroy_gc_config() },
            delete: |p0| unsafe {
                (*p0).destroy_gc_config();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_F64_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<f64, f64> {
        destroy: |p0| unsafe { (*p0).destroy_f64() },
        delete: |p0| unsafe {
            (*p0).destroy_f64();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_F32_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<f32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<f32, f32> {
        destroy: |p0| unsafe { (*p0).destroy_f32() },
        delete: |p0| unsafe {
            (*p0).destroy_f32();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_I32_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy_i32() },
        delete: |p0| unsafe {
            (*p0).destroy_i32();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_ISIZE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<isize, isize> {
            destroy: |p0| unsafe { (*p0).destroy_isize() },
            delete: |p0| unsafe {
                (*p0).destroy_isize();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_IDLE_TASK_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<unique_ptr<IdleTask, default_delete<IdleTask>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<
        unique_ptr<IdleTask, default_delete<IdleTask>>,
        unique_ptr<IdleTask, default_delete<IdleTask>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_idle_task() },
        delete: |p0| unsafe {
            (*p0).destroy_idle_task();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_TASK_TASK_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<unique_ptr<Task, default_delete<Task>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<unique_ptr<Task, default_delete<Task>>, unique_ptr<Task, default_delete<Task>>> {
        destroy: |p0| unsafe { (*p0).destroy_task() },
        delete: |p0| unsafe {
            (*p0).destroy_task();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_U32_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<u32, u32> {
        destroy: |p0| unsafe { (*p0).destroy_u32() },
        delete: |p0| unsafe {
            (*p0).destroy_u32();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_USIZE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<usize, usize> {
            destroy: |p0| unsafe { (*p0).destroy_usize() },
            delete: |p0| unsafe {
                (*p0).destroy_usize();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_ISOLATE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<Isolate>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<Isolate>, Ptr<Isolate>> {
            destroy: |p0| unsafe { (*p0).destroy_isolate() },
            delete: |p0| unsafe {
                (*p0).destroy_isolate();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_OBJECT_LOCAL_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Local<v8_object::Object>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Local<v8_object::Object>, Local<v8_object::Object>> {
            destroy: |p0| unsafe { (*p0).destroy_object_local() },
            delete: |p0| unsafe {
                (*p0).destroy_object_local();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Local<SharedArrayBuffer>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>> {
        destroy: |p0| unsafe { (*p0).destroy_shared_array_buffer() },
        delete: |p0| unsafe {
            (*p0).destroy_shared_array_buffer();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_FN_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<FunctionRef<unsafe fn(usize) -> bool>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<FunctionRef<unsafe fn(usize) -> bool>, FunctionRef<unsafe fn(usize) -> bool>> {
            destroy: |p0| unsafe { (*p0).destroy_fn() },
            delete: |p0| unsafe {
                (*p0).destroy_fn();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<ExternalReference>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<ExternalReference, ExternalReference> {
            destroy: |p0| unsafe { (*p0).destroy_external_reference() },
            delete: |p0| unsafe {
                (*p0).destroy_external_reference();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_HEAP_OBJECT_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Handle_2<HeapObject>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Handle_2<HeapObject>, Handle_2<HeapObject>> {
            destroy: |p0| unsafe { (*p0).destroy_heap_object() },
            delete: |p0| unsafe {
                (*p0).destroy_heap_object();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<MachineRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<MachineRepresentation, MachineRepresentation> {
        destroy: |p0| unsafe { (*p0).destroy_machine_representation() },
        delete: |p0| unsafe {
            (*p0).destroy_machine_representation();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_MACHINE_TYPE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<MachineType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<MachineType, MachineType> {
            destroy: |p0| unsafe { (*p0).destroy_machine_type() },
            delete: |p0| unsafe {
                (*p0).destroy_machine_type();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>> {
        destroy: |p0| unsafe { (*p0).destroy_basic_block_ptr() },
        delete: |p0| unsafe {
            (*p0).destroy_basic_block_ptr();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_CONTEXT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<ContextAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<ContextAccess, ContextAccess> {
            destroy: |p0| unsafe { (*p0).destroy_context_access() },
            delete: |p0| unsafe {
                (*p0).destroy_context_access();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_ELEMENT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<ElementAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<ElementAccess, ElementAccess> {
            destroy: |p0| unsafe { (*p0).destroy_element_access() },
            delete: |p0| unsafe {
                (*p0).destroy_element_access();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_FIELD_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<FieldAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<FieldAccess, FieldAccess> {
            destroy: |p0| unsafe { (*p0).destroy_field_access() },
            delete: |p0| unsafe {
                (*p0).destroy_field_access();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_IF_VALUE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<IfValueParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<IfValueParameters, IfValueParameters> {
            destroy: |p0| unsafe { (*p0).destroy_if_value_parameters() },
            delete: |p0| unsafe {
                (*p0).destroy_if_value_parameters();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<Node>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<Node>, Ptr<Node>> {
            destroy: |p0| unsafe { (*p0).destroy_node() },
            delete: |p0| unsafe {
                (*p0).destroy_node();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<Ptr<Node>>, Ptr<Node>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<Ptr<Node>>, Ptr<Node>> {
            destroy: |p0| unsafe { (*p0).destroy_node() },
            delete: |p0| unsafe {
                (*p0).destroy_node();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<NumberOperationHint>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<NumberOperationHint, NumberOperationHint> {
            destroy: |p0| unsafe { (*p0).destroy_number_operation_hint() },
            delete: |p0| unsafe {
                (*p0).destroy_number_operation_hint();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_OBJECT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<ObjectAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<ObjectAccess, ObjectAccess> {
            destroy: |p0| unsafe { (*p0).destroy_object_access() },
            delete: |p0| unsafe {
                (*p0).destroy_object_access();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_STACK_SLOT_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<StackSlotRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<StackSlotRepresentation, StackSlotRepresentation> {
        destroy: |p0| unsafe { (*p0).destroy_stack_slot_representation() },
        delete: |p0| unsafe {
            (*p0).destroy_stack_slot_representation();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_STORE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<StoreRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<StoreRepresentation, StoreRepresentation> {
            destroy: |p0| unsafe { (*p0).destroy_store_representation() },
            delete: |p0| unsafe {
                (*p0).destroy_store_representation();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_STATUS_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Status, Status> {
            destroy: |p0| unsafe { (*p0).destroy_status() },
            delete: |p0| unsafe {
                (*p0).destroy_status();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

impl Matcher<Ptr<EmbedderStackState>, EmbedderStackState> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherBase::<Ptr<EmbedderStackState>, EmbedderStackState>::new_copy(other.cast()),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_EMBEDDER_STACK_STATE_VTABLE));
        this
    }

    /// NOLINT
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<EmbedderStackState>>) {
        MatcherBase::<Ptr<EmbedderStackState>, EmbedderStackState>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_EMBEDDER_STACK_STATE_VTABLE));
    }

    /// Implicit constructor here allows people to write
    /// EXPECT_CALL(foo, bar(5)) instead of EXPECT_CALL(foo, bar(Eq(5))) sometimes
    /// NOLINT
    /// Constructs a Matcher<T> from a 'value' of type T. The constructed
    /// matcher matches any value that's equal to 'value'.
    pub unsafe fn construct_from_value(&self, value: EmbedderStackState) {
        *self.p().cast::<MatcherBase<Ptr<EmbedderStackState>, EmbedderStackState>>().m() =
            MatcherBase::<Ptr<EmbedderStackState>, EmbedderStackState>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_EMBEDDER_STACK_STATE_VTABLE));
        let mut t = rt::room!(EqMatcher<EmbedderStackState>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<Ptr<i32>, i32> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: MatcherBase::<Ptr<i32>, i32>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_I32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: MatcherBase::<Ptr<i32>, i32>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_I32_VTABLE));
        this
    }

    /// Constructs a matcher from its implementation.
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<i32>>>) {
        MatcherBase::<Ptr<i32>, i32>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_I32_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<i32>>) {
        MatcherBase::<Ptr<i32>, i32>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_I32_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: i32) {
        *self.p().cast::<MatcherBase<Ptr<i32>, i32>>().m() = MatcherBase::<Ptr<i32>, i32>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_I32_VTABLE));
        let mut t = rt::room!(EqMatcher<i32>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl MatcherUseCounterFeature {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: MatcherBaseUseCounterFeature::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_USE_COUNTER_FEATURE_PAIR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<pair<UseCounterFeature, i32>>>) {
        MatcherBaseUseCounterFeature::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_USE_COUNTER_FEATURE_PAIR_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: pair<UseCounterFeature, i32>) {
        *self.p().cast::<MatcherBaseUseCounterFeature>().m() = MatcherBaseUseCounterFeature::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_USE_COUNTER_FEATURE_PAIR_VTABLE));
        let mut t = rt::room!(EqMatcher<pair<UseCounterFeature, i32>>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

/// A Matcher<T> is a copyable and IMMUTABLE (except by assignment)
/// object that can check whether a value of type T matches.  The
/// implementation of Matcher<T> is just a std::shared_ptr to const
/// MatcherInterface<T>.  Don't inherit from Matcher!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherI32Span {
    pub base: MatcherBase<Ptr<span<i32>>, span<i32>>,
}

rt::derives!(MatcherI32Span, base: MatcherBase<Ptr<span<i32>>, span<i32>>);

impl MatcherI32Span {
    #[inline]
    pub unsafe fn destroy(&self) { MatcherBase::<Ptr<span<i32>>, span<i32>>::destroy_i32_span_2(self); }

    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<span<i32>>>>) {
        MatcherBase::<Ptr<span<i32>>, span<i32>>::construct_from_span(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_I32_SPAN_2_VTABLE));
    }
}

impl Matcher<Ptr<u8>, u8> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: MatcherBase::<Ptr<u8>, u8>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_U8_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: MatcherBase::<Ptr<u8>, u8>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_U8_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<u8>>) {
        MatcherBase::<Ptr<u8>, u8>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_U8_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: u8) {
        *self.p().cast::<MatcherBase<Ptr<u8>, u8>>().m() = MatcherBase::<Ptr<u8>, u8>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_U8_VTABLE));
        let mut t = rt::room!(EqMatcher<u8>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<Ptr<u32>, u32> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: MatcherBase::<Ptr<u32>, u32>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_U32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: MatcherBase::<Ptr<u32>, u32>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_U32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<u32>>) {
        MatcherBase::<Ptr<u32>, u32>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_U32_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: u32) {
        *self.p().cast::<MatcherBase<Ptr<u32>, u32>>().m() = MatcherBase::<Ptr<u32>, u32>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_U32_VTABLE));
        let mut t = rt::room!(EqMatcher<u32>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<Ptr<u16>, u16> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: MatcherBase::<Ptr<u16>, u16>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_U16_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<u16>>) {
        MatcherBase::<Ptr<u16>, u16>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_U16_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: u16) {
        *self.p().cast::<MatcherBase<Ptr<u16>, u16>>().m() = MatcherBase::<Ptr<u16>, u16>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_U16_VTABLE));
        let mut t = rt::room!(EqMatcher<u16>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<Ptr<SourceLocation>, SourceLocation> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this =
            Self { base: MatcherBase::<Ptr<SourceLocation>, SourceLocation>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_SOURCE_LOCATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this =
            Self { base: MatcherBase::<Ptr<SourceLocation>, SourceLocation>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_SOURCE_LOCATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        MatcherBase::<Ptr<SourceLocation>, SourceLocation>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_SOURCE_LOCATION_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherI32Vector {
    pub base: MatcherBase<Ptr<Vector<i32>>, Vector<i32>>,
}

rt::derives!(MatcherI32Vector, base: MatcherBase<Ptr<Vector<i32>>, Vector<i32>>);

impl MatcherI32Vector {
    #[inline]
    pub unsafe fn destroy(&self) { MatcherBase::<Ptr<Vector<i32>>, Vector<i32>>::destroy_i32_vector_2(self); }

    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<Vector<i32>>>>) {
        MatcherBase::<Ptr<Vector<i32>>, Vector<i32>>::construct_from_vector(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_I32_VECTOR_3_VTABLE));
    }
}

impl Matcher<Ptr<TryAbortResult>, TryAbortResult> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this =
            Self { base: MatcherBase::<Ptr<TryAbortResult>, TryAbortResult>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_TRY_ABORT_RESULT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<TryAbortResult>>>) {
        MatcherBase::<Ptr<TryAbortResult>, TryAbortResult>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_TRY_ABORT_RESULT_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<TryAbortResult>>) {
        MatcherBase::<Ptr<TryAbortResult>, TryAbortResult>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_TRY_ABORT_RESULT_VTABLE));
    }
}

impl Matcher<Ptr<CallDescriptor>> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<Ptr<CallDescriptor>>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_CALL_DESCRIPTOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        <MatcherBase<Ptr<CallDescriptor>>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_CALL_DESCRIPTOR_VTABLE));
    }
}

impl Matcher<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<EmbedderStackState>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_EMBEDDER_STACK_STATE_2_VTABLE));
        this
    }
}

impl Matcher<GCConfig> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<GCConfig>>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_GC_CONFIG_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<GCConfig>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_GC_CONFIG_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<GCConfig>>>) {
        <MatcherBase<GCConfig>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_GC_CONFIG_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        <MatcherBase<GCConfig>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_GC_CONFIG_VTABLE));
    }
}

impl Matcher<f64> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<f64>>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_F64_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<f64>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_F64_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<f64>>>) {
        <MatcherBase<f64>>::construct::<Ptr<f64>>(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_F64_2_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_from_as(&self, impl_: Ptr<MatcherInterface<f64>>) {
        <MatcherBase<f64>>::construct::<f64>(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_F64_2_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<f64>>) {
        <MatcherBase<f64>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_F64_2_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: f64) {
        *self.p().cast::<MatcherBase<f64>>().m() = <MatcherBase<f64>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_F64_2_VTABLE));
        let mut t = rt::room!(EqMatcher<f64>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<f32> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<f32>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_F32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<f32>>>) {
        <MatcherBase<f32>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_F32_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<f32>>) {
        <MatcherBase<f32>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_F32_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: f32) {
        *self.p().cast::<MatcherBase<f32>>().m() = <MatcherBase<f32>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_F32_VTABLE));
        let mut t = rt::room!(EqMatcher<f32>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<i32> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<i32>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_I32_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<i32>>) {
        <MatcherBase<i32>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_I32_2_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: i32) {
        *self.p().cast::<MatcherBase<i32>>().m() = <MatcherBase<i32>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_I32_2_VTABLE));
        let mut t = rt::room!(EqMatcher<i32>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<isize> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<isize>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_ISIZE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<isize>>) {
        <MatcherBase<isize>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_ISIZE_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: isize) {
        *self.p().cast::<MatcherBase<isize>>().m() = <MatcherBase<isize>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_ISIZE_VTABLE));
        let mut t = rt::room!(EqMatcher<isize>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: <MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>>::new_copy(other.cast()),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_IDLE_TASK_VTABLE));
        this
    }
}

impl Matcher<unique_ptr<Task, default_delete<Task>>> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::new_copy(other.cast()),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_TASK_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::new_move(other.cast()),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_TASK_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_TASK_TASK_VTABLE));
    }
}

impl Matcher<u32> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<u32>>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_U32_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<u32>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_U32_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<u32>>) {
        <MatcherBase<u32>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_U32_2_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: u32) {
        *self.p().cast::<MatcherBase<u32>>().m() = <MatcherBase<u32>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_U32_2_VTABLE));
        let mut t = rt::room!(EqMatcher<u32>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<usize> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<usize>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_USIZE_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<usize>>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_USIZE_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<usize>>) {
        <MatcherBase<usize>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_USIZE_2_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: usize) {
        *self.p().cast::<MatcherBase<usize>>().m() = <MatcherBase<usize>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_USIZE_2_VTABLE));
        let mut t = rt::room!(EqMatcher<usize>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<Ptr<Isolate>> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<Ptr<Isolate>>>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_ISOLATE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<Ptr<Isolate>>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_ISOLATE_VTABLE));
        this
    }

    pub unsafe fn construct_from_value(&self, value: Ptr<Isolate>) {
        *self.p().cast::<MatcherBase<Ptr<Isolate>>>().m() = <MatcherBase<Ptr<Isolate>>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_ISOLATE_VTABLE));
        let mut t = rt::room!(EqMatcher<Ptr<Isolate>>);
        rt::object!(
            Self,
            t_2 = Self::construct_from_value_void::<EqMatcher<Ptr<Isolate>>>({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<Local<v8_object::Object>> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<Local<v8_object::Object>>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_OBJECT_LOCAL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<Local<v8_object::Object>>>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_OBJECT_LOCAL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        <MatcherBase<Local<v8_object::Object>>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_OBJECT_LOCAL_VTABLE));
    }
}

impl Matcher<Local<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<Local<SharedArrayBuffer>>>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_SHARED_ARRAY_BUFFER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<Local<SharedArrayBuffer>>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_SHARED_ARRAY_BUFFER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<Local<SharedArrayBuffer>>>) {
        <MatcherBase<Local<SharedArrayBuffer>>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_SHARED_ARRAY_BUFFER_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: Local<SharedArrayBuffer>) {
        *self.p().cast::<MatcherBase<Local<SharedArrayBuffer>>>().m() = <MatcherBase<Local<SharedArrayBuffer>>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_SHARED_ARRAY_BUFFER_VTABLE));
        let mut t = rt::room!(EqMatcher<Local<SharedArrayBuffer>>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<FunctionRef<unsafe fn(usize) -> bool>> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: <MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>>::new_copy(other.cast()),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_FN_VTABLE));
        this
    }
}

impl Matcher<ExternalReference> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<ExternalReference>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_EXTERNAL_REFERENCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<ExternalReference>>) {
        <MatcherBase<ExternalReference>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_EXTERNAL_REFERENCE_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: ExternalReference) {
        *self.p().cast::<MatcherBase<ExternalReference>>().m() = <MatcherBase<ExternalReference>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_EXTERNAL_REFERENCE_VTABLE));
        let mut t = rt::room!(EqMatcher<ExternalReference>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<Handle_2<HeapObject>> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<Handle_2<HeapObject>>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_HEAP_OBJECT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<Handle_2<HeapObject>>>) {
        <MatcherBase<Handle_2<HeapObject>>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_HEAP_OBJECT_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: Handle_2<HeapObject>) {
        *self.p().cast::<MatcherBase<Handle_2<HeapObject>>>().m() = <MatcherBase<Handle_2<HeapObject>>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_HEAP_OBJECT_VTABLE));
        let mut t = rt::room!(EqMatcher<Handle_2<HeapObject>>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<MachineRepresentation> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<MachineRepresentation>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_MACHINE_REPRESENTATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<MachineRepresentation>>) {
        <MatcherBase<MachineRepresentation>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_MACHINE_REPRESENTATION_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: MachineRepresentation) {
        *self.p().cast::<MatcherBase<MachineRepresentation>>().m() = <MatcherBase<MachineRepresentation>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_MACHINE_REPRESENTATION_VTABLE));
        let mut t = rt::room!(EqMatcher<MachineRepresentation>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<MachineType> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<MachineType>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_MACHINE_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<MachineType>>) {
        <MatcherBase<MachineType>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_MACHINE_TYPE_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: MachineType) {
        *self.p().cast::<MatcherBase<MachineType>>().m() = <MatcherBase<MachineType>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_MACHINE_TYPE_VTABLE));
        let mut t = rt::room!(EqMatcher<MachineType>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherBase::<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>::new_copy(other.cast()),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASIC_BLOCK_PTR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherBase::<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>::new_move(other.cast()),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASIC_BLOCK_PTR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<Ptr<BasicBlock>>>) {
        MatcherBase::<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASIC_BLOCK_PTR_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: Ptr<BasicBlock>) {
        *self.p().cast::<MatcherBase<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>().m() =
            MatcherBase::<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASIC_BLOCK_PTR_VTABLE));
        let mut t = rt::room!(EqMatcher<Ptr<BasicBlock>>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<ContextAccess> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<ContextAccess>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_CONTEXT_ACCESS_VTABLE));
        this
    }
}

impl Matcher<ElementAccess> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<ElementAccess>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_ELEMENT_ACCESS_VTABLE));
        this
    }
}

impl Matcher<FieldAccess> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<FieldAccess>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_FIELD_ACCESS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<FieldAccess>>) {
        <MatcherBase<FieldAccess>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_FIELD_ACCESS_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: FieldAccess) {
        *self.p().cast::<MatcherBase<FieldAccess>>().m() = <MatcherBase<FieldAccess>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_FIELD_ACCESS_VTABLE));
        let mut t = rt::room!(EqMatcher<FieldAccess>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq_2(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<IfValueParameters> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<IfValueParameters>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_IF_VALUE_PARAMETERS_VTABLE));
        this
    }
}

impl Matcher<Ptr<Node>> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<Ptr<Node>>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_NODE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<Ptr<Node>>>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_NODE_VTABLE));
        this
    }

    /// Constructs a null matcher.  Needed for storing Matcher objects in STL
    /// containers.  A default-constructed matcher is not yet initialized.  You
    /// cannot use it until a valid value has been assigned to it.
    /// NOLINT
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: <MatcherBase<Ptr<Node>>>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_NODE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<Ptr<Node>>>>) {
        <MatcherBase<Ptr<Node>>>::construct::<Ptr<Node>>(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_from_as(&self, impl_: Ptr<MatcherInterface<Ptr<Node>>>) {
        <MatcherBase<Ptr<Node>>>::construct::<Node>(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: Ptr<Node>) {
        *self.p().cast::<MatcherBase<Ptr<Node>>>().m() = <MatcherBase<Ptr<Node>>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_VTABLE));
        let mut t = rt::room!(EqMatcher<Ptr<Node>>);
        rt::object!(
            Self,
            t_2 = Self::construct_from_value_void::<EqMatcher<Ptr<Node>>>({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<Ptr<Ptr<Node>>, Ptr<Node>> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this =
            Self { base: MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_NODE_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this =
            Self { base: MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_NODE_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<Ptr<Node>>>>) {
        MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_2_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: Ptr<Node>) {
        *self.p().cast::<MatcherBase<Ptr<Ptr<Node>>, Ptr<Node>>>().m() =
            MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_2_VTABLE));
        let mut t = rt::room!(EqMatcher<Ptr<Node>>);
        rt::object!(
            Self,
            t_2 = Self::construct_from_value_void::<Node>({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }

    /// Implicit constructor here allows people to write
    /// EXPECT_THAT(foo, nullptr) instead of EXPECT_THAT(foo, is_null()) for smart
    /// pointer types.
    ///
    /// The second argument is needed to avoid capturing literal '0'.
    pub unsafe fn construct_from_ptrrtcvoid(&self, p1: Ptr<rt::c_void>) {
        *self.p().cast::<MatcherBase<Ptr<Ptr<Node>>, Ptr<Node>>>().m() =
            MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_2_VTABLE));
        let mut t = rt::room!(EqMatcher<Ptr<rt::c_void>>);
        rt::object!(
            Self,
            t_2 = Self::construct_from_value_void::<rt::c_void>({
                t = eq_2::<Ptr<rt::c_void>>(Ptr::null());
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<NumberOperationHint> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<NumberOperationHint>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_NUMBER_OPERATION_HINT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<NumberOperationHint>>) {
        <MatcherBase<NumberOperationHint>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NUMBER_OPERATION_HINT_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: NumberOperationHint) {
        *self.p().cast::<MatcherBase<NumberOperationHint>>().m() = <MatcherBase<NumberOperationHint>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NUMBER_OPERATION_HINT_VTABLE));
        let mut t = rt::room!(EqMatcher<NumberOperationHint>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<ObjectAccess> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<ObjectAccess>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_OBJECT_ACCESS_VTABLE));
        this
    }
}

impl Matcher<StackSlotRepresentation> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<StackSlotRepresentation>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_STACK_SLOT_REPRESENTATION_VTABLE));
        this
    }
}

impl Matcher<StoreRepresentation> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<StoreRepresentation>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_STORE_REPRESENTATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<StoreRepresentation>>) {
        <MatcherBase<StoreRepresentation>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_STORE_REPRESENTATION_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: StoreRepresentation) {
        *self.p().cast::<MatcherBase<StoreRepresentation>>().m() = <MatcherBase<StoreRepresentation>>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_STORE_REPRESENTATION_VTABLE));
        let mut t = rt::room!(EqMatcher<StoreRepresentation>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<Status> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<Status>>::new_copy(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_STATUS_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: <MatcherBase<Status>>::new_move(other.cast()), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(MATCHER_STATUS_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_as(&self, impl_: Ptr<MatcherInterface<Status>>) {
        <MatcherBase<Status>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_STATUS_2_VTABLE));
    }
}

impl Matcher<Ptr<Ptr<i8>>, Ptr<i8>> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<Ptr<i8>>>>) {
        MatcherBase::<Ptr<Ptr<i8>>, Ptr<i8>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_I8_VTABLE));
    }
}

impl Matcher<Ptr<f64>, f64> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<f64>>>) {
        MatcherBase::<Ptr<f64>, f64>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_F64_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<f64>>) {
        MatcherBase::<Ptr<f64>, f64>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_F64_VTABLE));
    }

    pub unsafe fn construct_from_value(&self, value: f64) {
        *self.p().cast::<MatcherBase<Ptr<f64>, f64>>().m() = MatcherBase::<Ptr<f64>, f64>::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_F64_VTABLE));
        let mut t = rt::room!(EqMatcher<f64>);
        rt::object!(
            t_2 = Self::construct_from_value_void({
                t = eq(value);
                t.p()
            })
        );
        self.assign_move(t_2);
    }
}

impl Matcher<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<MapI32UseCounterFeature>>>) {
        MatcherBase::<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_USE_COUNTER_FEATURE_MAP_VTABLE));
    }
}

impl Matcher<Ptr<span<i32>>, span<i32>> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<span<i32>>>>) {
        MatcherBase::<Ptr<span<i32>>, span<i32>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_I32_SPAN_VTABLE));
    }
}

impl MatcherTask {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<unique_ptr<Task, default_delete<Task>>>>>) {
        MatcherBaseTask::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_TASK_VTABLE));
    }
}

impl Matcher<Ptr<UnorderedSetString>, UnorderedSetString> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<UnorderedSetString>>>) {
        MatcherBase::<Ptr<UnorderedSetString>, UnorderedSetString>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_STRING_UNORDERED_SET_VTABLE));
    }
}

impl gtest_matchers::MatcherI32Vector {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<vector<i32, allocator<i32>>>>>) {
        MatcherBaseI32::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_I32_VECTOR_2_VTABLE));
    }
}

impl MatcherStringVector {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<vector<string, allocator<string>>>>>) {
        MatcherBaseString::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_STRING_VECTOR_VTABLE));
    }
}

impl MatcherU8 {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<vector<u8, allocator<u8>>>>>) {
        MatcherBaseU8::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_U8_VECTOR_VTABLE));
    }
}

impl MatcherU16 {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<vector<u16, allocator<u16>>>>>) {
        MatcherBaseU16::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_U16_VECTOR_VTABLE));
    }
}

impl Matcher<Ptr<[u32; 4]>, [u32; 4]> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<[u32; 4]>>>) {
        MatcherBase::<Ptr<[u32; 4]>, [u32; 4]>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_U32_ARRAY_VTABLE));
    }
}

impl Matcher<Ptr<Local<Value>>, Local<Value>> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<Local<Value>>>>) {
        MatcherBase::<Ptr<Local<Value>>, Local<Value>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_VALUE_VTABLE));
    }
}

impl Matcher<Ptr<Vector<i32>>, Vector<i32>> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<Vector<i32>>>>) {
        MatcherBase::<Ptr<Vector<i32>>, Vector<i32>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_I32_VECTOR_VTABLE));
    }
}

impl Matcher<Ptr<TNode<Context>>, TNode<Context>> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<Context>>>>) {
        MatcherBase::<Ptr<TNode<Context>>, TNode<Context>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_CONTEXT_VTABLE));
    }
}

impl Matcher<Ptr<TNode<Int32T>>, TNode<Int32T>> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<Int32T>>>>) {
        MatcherBase::<Ptr<TNode<Int32T>>, TNode<Int32T>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_INT32_T_VTABLE));
    }
}

impl Matcher<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<IntPtrT>>>>) {
        MatcherBase::<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_INT_PTR_T_VTABLE));
    }
}

impl Matcher<Ptr<TNode<Object>>, TNode<Object>> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<Object>>>>) {
        MatcherBase::<Ptr<TNode<Object>>, TNode<Object>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_OBJECT_T_NODE_VTABLE));
    }
}

impl Matcher<Ptr<TNode<Smi>>, TNode<Smi>> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<Smi>>>>) {
        MatcherBase::<Ptr<TNode<Smi>>, TNode<Smi>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_SMI_VTABLE));
    }
}

impl Matcher<Ptr<TNode<Uint32T>>, TNode<Uint32T>> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<Uint32T>>>>) {
        MatcherBase::<Ptr<TNode<Uint32T>>, TNode<Uint32T>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_UINT32_T_VTABLE));
    }
}

impl Matcher<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<UintPtrT>>>>) {
        MatcherBase::<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_UINT_PTR_T_VTABLE));
    }
}

impl Matcher<Ptr<BasicBlockVector>, BasicBlockVector> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<BasicBlockVector>>>) {
        MatcherBase::<Ptr<BasicBlockVector>, BasicBlockVector>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASIC_BLOCK_VECTOR_VTABLE));
    }
}

impl Matcher<Ptr<NodeVector>, NodeVector> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<NodeVector>>>) {
        MatcherBase::<Ptr<NodeVector>, NodeVector>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_VECTOR_VTABLE));
    }
}

impl Matcher<Ptr<BasicBlock>, BasicBlock> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<BasicBlock>>>) {
        MatcherBase::<Ptr<BasicBlock>, BasicBlock>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASIC_BLOCK_VTABLE));
    }
}

impl Matcher<Ptr<NodeInputs>, NodeInputs> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<NodeInputs>>>) {
        MatcherBase::<Ptr<NodeInputs>, NodeInputs>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_INPUTS_VTABLE));
    }
}

impl Matcher<Ptr<NodeUses>, NodeUses> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<NodeUses>>>) {
        MatcherBase::<Ptr<NodeUses>, NodeUses>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_USES_VTABLE));
    }
}

impl MatcherU32 {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<BitMask<u32, 16>>>>) {
        MatcherBaseU32::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_U32_BIT_MASK_VTABLE));
    }
}

impl MatcherUsize {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<BitMask<usize, 8, 3>>>>) {
        MatcherBaseUsize::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_USIZE_BIT_MASK_VTABLE));
    }
}

impl Matcher<Ptr<Status>, Status> {
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<Status>>>) {
        MatcherBase::<Ptr<Status>, Status>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_STATUS_VTABLE));
    }
}

impl Matcher<Ptr<tuple_0>, tuple_0> {
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        MatcherBase::<Ptr<tuple_0>, tuple_0>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_TUPLE_VTABLE));
    }
}

impl Matcher<Ptr<TupleGCConfig>, TupleGCConfig> {
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        MatcherBase::<Ptr<TupleGCConfig>, TupleGCConfig>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_GC_CONFIG_TUPLE_VTABLE));
    }
}

impl Matcher<Ptr<TupleF64>, TupleF64> {
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        MatcherBase::<Ptr<TupleF64>, TupleF64>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_F64_TUPLE_VTABLE));
    }
}

impl MatcherTaskTuple {
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        MatcherBaseTaskTuple::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_TASK_TUPLE_VTABLE));
    }
}

impl Matcher<Ptr<tuple_1_3>, tuple_1_3> {
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        MatcherBase::<Ptr<tuple_1_3>, tuple_1_3>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_USIZE_TUPLE_VTABLE));
    }
}

impl Matcher<Ptr<TupleIsolateU32>, TupleIsolateU32> {
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        MatcherBase::<Ptr<TupleIsolateU32>, TupleIsolateU32>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_ISOLATE_TUPLE_VTABLE));
    }
}

impl MatcherIsolate {
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        MatcherBaseIsolate::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_ISOLATE_TUPLE_2_VTABLE));
    }
}

impl MatcherIsolate_2 {
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        MatcherBaseIsolate_2::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_ISOLATE_TUPLE_3_VTABLE));
    }
}

impl Matcher<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>> {
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        MatcherBase::<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_ISOLATE_TUPLE_4_VTABLE));
    }
}

impl MatcherNode_2 {
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        MatcherBaseNode_2::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_TUPLE_VTABLE));
    }
}

impl MatcherNode_3 {
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        MatcherBaseNode_3::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_TUPLE_2_VTABLE));
    }
}

impl Matcher<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>> {
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<AnythingMatcher>) {
        MatcherBase::<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_TUPLE_3_VTABLE));
    }
}

impl Matcher<Ptr<usize>, usize> {
    #[inline]
    pub unsafe fn construct_from_value_void(&self, m: Ptr<EqMatcher<u32>>) {
        MatcherBase::<Ptr<usize>, usize>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_USIZE_VTABLE));
    }
}

pub static MATCHER_I8_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<Ptr<i8>>, Matcher<Ptr<Ptr<i8>>, Ptr<i8>>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<Ptr<i8>>, Matcher<Ptr<Ptr<i8>>, Ptr<i8>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<Ptr<i8>>, Ptr<i8>>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<Ptr<i8>>, Ptr<i8>>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_EMBEDDER_STACK_STATE_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<EmbedderStackState>, Matcher<Ptr<EmbedderStackState>, EmbedderStackState>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<EmbedderStackState>, Matcher<Ptr<EmbedderStackState>, EmbedderStackState>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<EmbedderStackState>, EmbedderStackState>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<EmbedderStackState>, EmbedderStackState>)
                .describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_F64_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<f64>, Matcher<Ptr<f64>, f64>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<f64>, Matcher<Ptr<f64>, f64>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<Ptr<f64>, f64>).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<f64>, f64>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_I32_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<i32>, Matcher<Ptr<i32>, i32>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<i32>, Matcher<Ptr<i32>, i32>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<Ptr<i32>, i32>).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<i32>, i32>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_USE_COUNTER_FEATURE_MAP_VTABLE: rt::Const<(
    rt::VTable<
        MatcherVtable<Ptr<MapI32UseCounterFeature>, Matcher<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<
        Ptr<MapI32UseCounterFeature>,
        Matcher<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>)
                .describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>)
                .describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_USE_COUNTER_FEATURE_PAIR_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<pair<UseCounterFeature, i32>>, MatcherUseCounterFeature>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<pair<UseCounterFeature, i32>>, MatcherUseCounterFeature> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseUseCounterFeature).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBaseUseCounterFeature).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_I32_SPAN_VTABLE: rt::Const<(rt::VTable<MatcherVtableI32Span>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableI32Span {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<span<i32>>, span<i32>>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<span<i32>>, span<i32>>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

impl rt::Destroy for MatcherI32Span {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherI32Span) { MatcherI32Span::destroy(&*this) }
}

pub static MATCHER_I32_SPAN_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<span<i32>>, MatcherI32Span>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<span<i32>>, MatcherI32Span> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<span<i32>>, span<i32>>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<span<i32>>, span<i32>>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<tuple_0>, Matcher<Ptr<tuple_0>, tuple_0>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<tuple_0>, Matcher<Ptr<tuple_0>, tuple_0>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<tuple_0>, tuple_0>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<tuple_0>, tuple_0>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_GC_CONFIG_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<TupleGCConfig>, Matcher<Ptr<TupleGCConfig>, TupleGCConfig>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<TupleGCConfig>, Matcher<Ptr<TupleGCConfig>, TupleGCConfig>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TupleGCConfig>, TupleGCConfig>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TupleGCConfig>, TupleGCConfig>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_F64_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<TupleF64>, Matcher<Ptr<TupleF64>, TupleF64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<TupleF64>, Matcher<Ptr<TupleF64>, TupleF64>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TupleF64>, TupleF64>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TupleF64>, TupleF64>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_TASK_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherVtableTaskTuple>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableTaskTuple {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseTaskTuple).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBaseTaskTuple).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_USIZE_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<tuple_1_3>, Matcher<Ptr<tuple_1_3>, tuple_1_3>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<tuple_1_3>, Matcher<Ptr<tuple_1_3>, tuple_1_3>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<tuple_1_3>, tuple_1_3>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<tuple_1_3>, tuple_1_3>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_ISOLATE_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<TupleIsolateU32>, Matcher<Ptr<TupleIsolateU32>, TupleIsolateU32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<TupleIsolateU32>, Matcher<Ptr<TupleIsolateU32>, TupleIsolateU32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TupleIsolateU32>, TupleIsolateU32>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TupleIsolateU32>, TupleIsolateU32>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_ISOLATE_TUPLE_2_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<TupleIsolateLocal<Local<v8_object::Object>>>, MatcherIsolate>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<TupleIsolateLocal<Local<v8_object::Object>>>, MatcherIsolate> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseIsolate).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBaseIsolate).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_ISOLATE_TUPLE_3_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>, MatcherIsolate_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>, MatcherIsolate_2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseIsolate_2).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBaseIsolate_2).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_ISOLATE_TUPLE_4_VTABLE: rt::Const<(rt::VTable<MatcherVtableIsolate>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtableIsolate {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>>)
                    .describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>>)
                    .describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_NODE_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherVtableNode>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableNode {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseNode_2).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBaseNode_2).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_NODE_TUPLE_2_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, MatcherNode_3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, MatcherNode_3> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseNode_3).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBaseNode_3).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_NODE_TUPLE_3_VTABLE: rt::Const<(rt::VTable<MatcherVtableNode_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableNode_2 {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>>)
                .describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_TASK_VTABLE: rt::Const<(rt::VTable<MatcherVtableTask>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableTask {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseTask).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBaseTask).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_STRING_UNORDERED_SET_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<UnorderedSetString>, Matcher<Ptr<UnorderedSetString>, UnorderedSetString>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<UnorderedSetString>, Matcher<Ptr<UnorderedSetString>, UnorderedSetString>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<UnorderedSetString>, UnorderedSetString>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<UnorderedSetString>, UnorderedSetString>)
                .describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_I32_VECTOR_2_VTABLE: rt::Const<(rt::VTable<MatcherVtableI32Vector>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtableI32Vector {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseI32).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBaseI32).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_STRING_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherVtableString>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableString {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseString).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBaseString).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_U8_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherVtableU8>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableU8 {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseU8).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseU8).describe_negation_to(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static MATCHER_U16_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherVtableU16>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableU16 {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseU16).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBaseU16).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_U8_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<u8>, Matcher<Ptr<u8>, u8>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<u8>, Matcher<Ptr<u8>, u8>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<Ptr<u8>, u8>).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<u8>, u8>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_U32_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<u32>, Matcher<Ptr<u32>, u32>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<u32>, Matcher<Ptr<u32>, u32>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<Ptr<u32>, u32>).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<u32>, u32>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_U32_ARRAY_VTABLE: rt::Const<(rt::VTable<MatcherVtableU32>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableU32 {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<[u32; 4]>, [u32; 4]>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<[u32; 4]>, [u32; 4]>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_USIZE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<usize>, Matcher<Ptr<usize>, usize>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<usize>, Matcher<Ptr<usize>, usize>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<usize>, usize>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<usize>, usize>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_U16_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<u16>, Matcher<Ptr<u16>, u16>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<u16>, Matcher<Ptr<u16>, u16>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<Ptr<u16>, u16>).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<u16>, u16>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_VALUE_VTABLE: rt::Const<(rt::VTable<MatcherVtableValue>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableValue {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<Local<Value>>, Local<Value>>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<Local<Value>>, Local<Value>>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_SOURCE_LOCATION_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<SourceLocation>, Matcher<Ptr<SourceLocation>, SourceLocation>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<SourceLocation>, Matcher<Ptr<SourceLocation>, SourceLocation>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<SourceLocation>, SourceLocation>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<SourceLocation>, SourceLocation>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_I32_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherVtableI32Vector_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtableI32Vector_2 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<Vector<i32>>, Vector<i32>>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<Vector<i32>>, Vector<i32>>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

impl rt::Destroy for MatcherI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherI32Vector) { MatcherI32Vector::destroy(&*this) }
}

pub static MATCHER_I32_VECTOR_3_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<Vector<i32>>, MatcherI32Vector>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<Vector<i32>>, MatcherI32Vector> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<Vector<i32>>, Vector<i32>>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<Vector<i32>>, Vector<i32>>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_CONTEXT_VTABLE: rt::Const<(rt::VTable<MatcherVtableContext>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableContext {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<Context>>, TNode<Context>>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<Context>>, TNode<Context>>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_INT32_T_VTABLE: rt::Const<(rt::VTable<MatcherVtableInt32T>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableInt32T {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<Int32T>>, TNode<Int32T>>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<Int32T>>, TNode<Int32T>>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_INT_PTR_T_VTABLE: rt::Const<(rt::VTable<MatcherVtableIntPtrT>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableIntPtrT {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_OBJECT_T_NODE_VTABLE: rt::Const<(rt::VTable<MatcherVtableObject>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableObject {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<Object>>, TNode<Object>>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<Object>>, TNode<Object>>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_SMI_VTABLE: rt::Const<(rt::VTable<MatcherVtableSmi>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableSmi {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<Smi>>, TNode<Smi>>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<Smi>>, TNode<Smi>>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_UINT32_T_VTABLE: rt::Const<(rt::VTable<MatcherVtableUint32T>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableUint32T {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<Uint32T>>, TNode<Uint32T>>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<Uint32T>>, TNode<Uint32T>>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_UINT_PTR_T_VTABLE: rt::Const<(rt::VTable<MatcherVtableUintPtrT>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableUintPtrT {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_TRY_ABORT_RESULT_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<TryAbortResult>, Matcher<Ptr<TryAbortResult>, TryAbortResult>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<TryAbortResult>, Matcher<Ptr<TryAbortResult>, TryAbortResult>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TryAbortResult>, TryAbortResult>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<TryAbortResult>, TryAbortResult>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASIC_BLOCK_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<BasicBlockVector>, Matcher<Ptr<BasicBlockVector>, BasicBlockVector>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<BasicBlockVector>, Matcher<Ptr<BasicBlockVector>, BasicBlockVector>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<BasicBlockVector>, BasicBlockVector>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<BasicBlockVector>, BasicBlockVector>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_NODE_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<NodeVector>, Matcher<Ptr<NodeVector>, NodeVector>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<NodeVector>, Matcher<Ptr<NodeVector>, NodeVector>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<NodeVector>, NodeVector>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<NodeVector>, NodeVector>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_BASIC_BLOCK_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<BasicBlock>, Matcher<Ptr<BasicBlock>, BasicBlock>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<BasicBlock>, Matcher<Ptr<BasicBlock>, BasicBlock>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<BasicBlock>, BasicBlock>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<BasicBlock>, BasicBlock>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_CALL_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<CallDescriptor>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<CallDescriptor>, Matcher<Ptr<CallDescriptor>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<CallDescriptor>>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<CallDescriptor>>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_NODE_INPUTS_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<NodeInputs>, Matcher<Ptr<NodeInputs>, NodeInputs>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<NodeInputs>, Matcher<Ptr<NodeInputs>, NodeInputs>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<NodeInputs>, NodeInputs>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<NodeInputs>, NodeInputs>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_NODE_USES_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<NodeUses>, Matcher<Ptr<NodeUses>, NodeUses>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<NodeUses>, Matcher<Ptr<NodeUses>, NodeUses>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<NodeUses>, NodeUses>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<NodeUses>, NodeUses>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_U32_BIT_MASK_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<BitMask<u32, 16>>, MatcherU32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<BitMask<u32, 16>>, MatcherU32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseU32).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBaseU32).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_USIZE_BIT_MASK_VTABLE: rt::Const<(rt::VTable<MatcherVtableUsize>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtableUsize {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBaseUsize).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBaseUsize).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_STATUS_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<Status>, Matcher<Ptr<Status>, Status>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<Status>, Matcher<Ptr<Status>, Status>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<Status>, Status>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<Status>, Status>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_EMBEDDER_STACK_STATE_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<EmbedderStackState>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<EmbedderStackState, Matcher<EmbedderStackState>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<EmbedderStackState>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<EmbedderStackState>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_GC_CONFIG_VTABLE: rt::Const<(rt::VTable<MatcherVtable<GCConfig>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<GCConfig, Matcher<GCConfig>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<GCConfig>).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<GCConfig>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_F64_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<f64, Matcher<f64>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<f64>).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<f64>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_F32_VTABLE: rt::Const<(rt::VTable<MatcherVtable<f32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<f32, Matcher<f32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<f32>).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<f32>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_I32_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<i32, Matcher<i32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<i32>).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<i32>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_ISIZE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<isize, Matcher<isize>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<isize>).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<isize>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_IDLE_TASK_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<unique_ptr<IdleTask, default_delete<IdleTask>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<
        unique_ptr<IdleTask, default_delete<IdleTask>>,
        Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>)
                .describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_TASK_TASK_VTABLE: rt::Const<(rt::VTable<MatcherVtable<unique_ptr<Task, default_delete<Task>>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<unique_ptr<Task, default_delete<Task>>, Matcher<unique_ptr<Task, default_delete<Task>>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<unique_ptr<Task, default_delete<Task>>>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<unique_ptr<Task, default_delete<Task>>>)
                    .describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_U32_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<u32, Matcher<u32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<u32>).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<u32>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_USIZE_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<usize, Matcher<usize>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<usize>).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<usize>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_ISOLATE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<Isolate>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Ptr<Isolate>, Matcher<Ptr<Isolate>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<Ptr<Isolate>>).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<Isolate>>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_OBJECT_LOCAL_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Local<v8_object::Object>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Local<v8_object::Object>, Matcher<Local<v8_object::Object>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Local<v8_object::Object>>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Local<v8_object::Object>>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_SHARED_ARRAY_BUFFER_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Local<SharedArrayBuffer>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Local<SharedArrayBuffer>, Matcher<Local<SharedArrayBuffer>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Local<SharedArrayBuffer>>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Local<SharedArrayBuffer>>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_FN_VTABLE: rt::Const<(rt::VTable<MatcherVtable<FunctionRef<unsafe fn(usize) -> bool>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<FunctionRef<unsafe fn(usize) -> bool>, Matcher<FunctionRef<unsafe fn(usize) -> bool>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>)
                    .describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_EXTERNAL_REFERENCE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<ExternalReference>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<ExternalReference, Matcher<ExternalReference>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<ExternalReference>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<ExternalReference>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_HEAP_OBJECT_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Handle_2<HeapObject>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<Handle_2<HeapObject>, Matcher<Handle_2<HeapObject>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Handle_2<HeapObject>>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Handle_2<HeapObject>>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_MACHINE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<MatcherVtable<MachineRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<MachineRepresentation, Matcher<MachineRepresentation>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<MachineRepresentation>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<MachineRepresentation>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_MACHINE_TYPE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<MachineType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<MachineType, Matcher<MachineType>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<MachineType>).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<MachineType>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASIC_BLOCK_PTR_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<Ptr<BasicBlock>>, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<Ptr<BasicBlock>>, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_CONTEXT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherVtable<ContextAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<ContextAccess, Matcher<ContextAccess>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<ContextAccess>).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<ContextAccess>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_ELEMENT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherVtable<ElementAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<ElementAccess, Matcher<ElementAccess>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<ElementAccess>).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<ElementAccess>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_FIELD_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherVtable<FieldAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<FieldAccess, Matcher<FieldAccess>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<FieldAccess>).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<FieldAccess>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_IF_VALUE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<MatcherVtable<IfValueParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<IfValueParameters, Matcher<IfValueParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<IfValueParameters>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<IfValueParameters>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_NODE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Ptr<Node>>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<Node>, Matcher<Ptr<Node>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<Ptr<Node>>).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<Node>>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_NODE_2_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<Ptr<Ptr<Node>>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Ptr<Ptr<Node>>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<Ptr<Node>>, Ptr<Node>>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<Ptr<Node>>, Ptr<Node>>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub static MATCHER_NUMBER_OPERATION_HINT_VTABLE: rt::Const<(rt::VTable<MatcherVtable<NumberOperationHint>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<NumberOperationHint, Matcher<NumberOperationHint>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<NumberOperationHint>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<NumberOperationHint>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_OBJECT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherVtable<ObjectAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<ObjectAccess, Matcher<ObjectAccess>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<ObjectAccess>).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<ObjectAccess>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_STACK_SLOT_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<MatcherVtable<StackSlotRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<StackSlotRepresentation, Matcher<StackSlotRepresentation>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<StackSlotRepresentation>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<StackSlotRepresentation>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_STORE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<MatcherVtable<StoreRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherVtable::<StoreRepresentation, Matcher<StoreRepresentation>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<StoreRepresentation>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<StoreRepresentation>).describe_negation_to(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub static MATCHER_STATUS_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Status>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherVtable::<Status, Matcher<Status>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<Status>).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Status>).describe_negation_to(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

impl PolymorphicMatcher<EndsWithMatcher> {
    #[inline]
    pub unsafe fn destroy(&self) { self.impl_.destroy(); }
}

impl PolymorphicMatcher<FieldMatcher> {
    #[inline]
    pub unsafe fn destroy(&self) { self.impl_.destroy(); }
}

impl PolymorphicMatcher<HasSubstrMatcher> {
    #[inline]
    pub unsafe fn destroy(&self) { self.impl_.destroy(); }
}

impl PolymorphicMatcher<MatchesRegexMatcher> {
    #[inline]
    pub unsafe fn destroy(&self) { self.impl_.destroy(); }
}

impl PolymorphicMatcher<StartsWithMatcher> {
    #[inline]
    pub unsafe fn destroy(&self) { self.impl_.destroy(); }
}

impl PolymorphicMatcher<StrEqualityMatcher> {
    #[inline]
    pub unsafe fn destroy(&self) { self.impl_.destroy(); }
}

impl PolymorphicMatcherMonomorphicImpl<EndsWithMatcher, Ptr<string>> {
    #[inline]
    pub unsafe fn new(impl_: Ptr<EndsWithMatcher>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<string>>::new_string(),
            impl_: EndsWithMatcher::new_copy(impl_),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_ENDS_WITH_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) { self.impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) { self.impl_.describe_negation_to(os); }

    #[inline]
    pub unsafe fn match_and_explain(&self, x: Ptr<string>, listener: Ptr<MatchResultListener>) -> bool {
        self.impl_.match_and_explain(x, listener)
    }

    #[inline]
    pub unsafe fn destroy_string_ends_with_matcher(&self) {
        self.m().vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_ENDS_WITH_MATCHER_VTABLE));
        self.impl_.destroy();
        MatcherInterface::<Ptr<string>>::destroy(self);
    }
}

impl PolymorphicMatcherMonomorphicImpl<FieldMatcher, Ptr<GCConfig>> {
    #[inline]
    pub unsafe fn new(impl_: Ptr<FieldMatcher>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<GCConfig>>::new_gc_config(),
            impl_: FieldMatcher::new_copy(impl_),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_GC_CONFIG_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) { self.impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) { self.impl_.describe_negation_to(os); }

    #[inline]
    pub unsafe fn match_and_explain(&self, x: Ptr<GCConfig>, listener: Ptr<MatchResultListener>) -> bool {
        self.impl_.match_and_explain(x, listener)
    }

    #[inline]
    pub unsafe fn destroy_gc_config(&self) {
        self.m().vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_GC_CONFIG_VTABLE));
        self.impl_.destroy();
        MatcherInterface::<Ptr<GCConfig>>::destroy(self);
    }
}

impl PolymorphicMatcherMonomorphicImpl<HasSubstrMatcher, Ptr<string>> {
    #[inline]
    pub unsafe fn new(impl_: Ptr<HasSubstrMatcher>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<string>>::new_string(),
            impl_: HasSubstrMatcher::new_copy(impl_),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_HAS_SUBSTR_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) { self.impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) { self.impl_.describe_negation_to(os); }

    #[inline]
    pub unsafe fn match_and_explain(&self, x: Ptr<string>, listener: Ptr<MatchResultListener>) -> bool {
        self.impl_.match_and_explain(x, listener)
    }

    #[inline]
    pub unsafe fn destroy_string_has_substr_matcher(&self) {
        self.m().vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_HAS_SUBSTR_MATCHER_VTABLE));
        self.impl_.destroy();
        MatcherInterface::<Ptr<string>>::destroy(self);
    }
}

impl PolymorphicMatcherMonomorphicImpl<IsEmptyMatcher, Ptr<UnorderedSetString>> {
    #[inline]
    pub unsafe fn new(impl_: IsEmptyMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<UnorderedSetString>>::new_string_unordered_set(),
            impl_,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_IS_EMPTY_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) { self.impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) { self.impl_.describe_negation_to(os); }

    #[inline]
    pub unsafe fn match_and_explain(&self, x: Ptr<UnorderedSetString>, listener: Ptr<MatchResultListener>) -> bool {
        self.impl_.match_and_explain(x, listener)
    }
}

impl PolymorphicMatcherMonomorphicImplTask {
    #[inline]
    pub unsafe fn new(impl_: IsNullMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<unique_ptr<Task, default_delete<Task>>>>::new_task(),
            impl_,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_IS_NULL_MATCHER_TASK_VTABLE));
        this
    }
}

impl PolymorphicMatcherMonomorphicImpl<IsNullMatcher, Ptr<Ptr<Node>>> {
    #[inline]
    pub unsafe fn new(impl_: IsNullMatcher) -> Self {
        let mut this = Self { base: MatcherInterface::<Ptr<Ptr<Node>>>::new_node(), impl_, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_IS_NULL_MATCHER_NODE_VTABLE));
        this
    }
}

impl PolymorphicMatcherMonomorphicImpl<MatchesRegexMatcher, Ptr<string>> {
    #[inline]
    pub unsafe fn new(impl_: Ptr<MatchesRegexMatcher>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<string>>::new_string(),
            impl_: MatchesRegexMatcher::new_copy(impl_),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_MATCHES_REGEX_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) { self.impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) { self.impl_.describe_negation_to(os); }

    #[inline]
    pub unsafe fn match_and_explain(&self, x: Ptr<string>, listener: Ptr<MatchResultListener>) -> bool {
        self.impl_.match_and_explain(x, listener)
    }

    #[inline]
    pub unsafe fn destroy_matches_regex_matcher(&self) {
        self.m().vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_MATCHES_REGEX_MATCHER_VTABLE));
        self.impl_.destroy();
        MatcherInterface::<Ptr<string>>::destroy(self);
    }
}

impl PolymorphicMatcherMonomorphicImpl<StartsWithMatcher, Ptr<string>> {
    #[inline]
    pub unsafe fn new(impl_: Ptr<StartsWithMatcher>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<string>>::new_string(),
            impl_: StartsWithMatcher::new_copy(impl_),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_STARTS_WITH_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) { self.impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) { self.impl_.describe_negation_to(os); }

    #[inline]
    pub unsafe fn match_and_explain(&self, x: Ptr<string>, listener: Ptr<MatchResultListener>) -> bool {
        self.impl_.match_and_explain(x, listener)
    }

    #[inline]
    pub unsafe fn destroy_string_starts_with_matcher(&self) {
        self.m().vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_STARTS_WITH_MATCHER_VTABLE));
        self.impl_.destroy();
        MatcherInterface::<Ptr<string>>::destroy(self);
    }
}

impl PolymorphicMatcherMonomorphicImpl<StrEqualityMatcher, Ptr<Ptr<i8>>> {
    #[inline]
    pub unsafe fn new(impl_: Ptr<StrEqualityMatcher>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<Ptr<i8>>>::new_i8(),
            impl_: StrEqualityMatcher::new_copy(impl_),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_STR_EQUALITY_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) { self.impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) { self.impl_.describe_negation_to(os); }

    #[inline]
    pub unsafe fn match_and_explain(&self, x: Ptr<Ptr<i8>>, listener: Ptr<MatchResultListener>) -> bool {
        self.impl_.match_and_explain(*x, listener)
    }

    #[inline]
    pub unsafe fn destroy_string_str_equality_matcher(&self) {
        self.m().vptr = Ptr::new(rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_STR_EQUALITY_MATCHER_VTABLE));
        self.impl_.destroy();
        MatcherInterface::<Ptr<Ptr<i8>>>::destroy(self);
    }
}

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_ENDS_WITH_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<EndsWithMatcher>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<EndsWithMatcher, string> {
        destroy: |p0| unsafe { (*p0).destroy_string_ends_with_matcher() },
        delete: |p0| unsafe {
            (*p0).destroy_string_ends_with_matcher();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_GC_CONFIG_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<FieldMatcher, GCConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<FieldMatcher, GCConfig> {
        destroy: |p0| unsafe { (*p0).destroy_gc_config() },
        delete: |p0| unsafe {
            (*p0).destroy_gc_config();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_HAS_SUBSTR_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<HasSubstrMatcher>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<HasSubstrMatcher, string> {
        destroy: |p0| unsafe { (*p0).destroy_string_has_substr_matcher() },
        delete: |p0| unsafe {
            (*p0).destroy_string_has_substr_matcher();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_IS_EMPTY_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<IsEmptyMatcher, UnorderedSetString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<IsEmptyMatcher, UnorderedSetString> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_IS_NULL_MATCHER_TASK_VTABLE: rt::Const<(
    rt::VTable<MonomorphicImplVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MonomorphicImplVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_IS_NULL_MATCHER_NODE_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<IsNullMatcher, Ptr<Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, Ptr<Node>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_MATCHES_REGEX_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<MatchesRegexMatcher>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<MatchesRegexMatcher, string> {
        destroy: |p0| unsafe { (*p0).destroy_matches_regex_matcher() },
        delete: |p0| unsafe {
            (*p0).destroy_matches_regex_matcher();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_STARTS_WITH_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<StartsWithMatcher>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<StartsWithMatcher, string> {
        destroy: |p0| unsafe { (*p0).destroy_string_starts_with_matcher() },
        delete: |p0| unsafe {
            (*p0).destroy_string_starts_with_matcher();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_STR_EQUALITY_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<StrEqualityMatcher, Ptr<i8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<StrEqualityMatcher, Ptr<i8>> {
        destroy: |p0| unsafe { (*p0).destroy_string_str_equality_matcher() },
        delete: |p0| unsafe {
            (*p0).destroy_string_str_equality_matcher();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

/// The PolymorphicMatcher class template makes it easy to implement a
/// polymorphic matcher (i.e. a matcher that can match values of more
/// than one type, e.g. Eq(n) and NotNull()).
///
/// To define a polymorphic matcher, a user should provide an Impl
/// class that has a DescribeTo() method and a describe_negation_to()
/// method, and define a member function (or member function template)
///
///   bool MatchAndExplain(const Value& value,
///                        MatchResultListener* listener) const;
///
/// See the definition of NotNull() for a complete example.
impl rt::Destroy for PolymorphicMatcher<EndsWithMatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<EndsWithMatcher>) {
        PolymorphicMatcher::<EndsWithMatcher>::destroy(&*this)
    }
}

impl rt::Destroy for PolymorphicMatcher<FieldMatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<FieldMatcher>) {
        PolymorphicMatcher::<FieldMatcher>::destroy(&*this)
    }
}

impl rt::Destroy for PolymorphicMatcher<HasSubstrMatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<HasSubstrMatcher>) {
        PolymorphicMatcher::<HasSubstrMatcher>::destroy(&*this)
    }
}

impl rt::Destroy for PolymorphicMatcher<MatchesRegexMatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<MatchesRegexMatcher>) {
        PolymorphicMatcher::<MatchesRegexMatcher>::destroy(&*this)
    }
}

impl rt::Destroy for PolymorphicMatcher<StartsWithMatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<StartsWithMatcher>) {
        PolymorphicMatcher::<StartsWithMatcher>::destroy(&*this)
    }
}

impl rt::Destroy for PolymorphicMatcher<StrEqualityMatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<StrEqualityMatcher>) {
        PolymorphicMatcher::<StrEqualityMatcher>::destroy(&*this)
    }
}

/// Creates a matcher from its implementation.
/// DEPRECATED: Especially in the generic code, prefer:
///   Matcher<T>(new MyMatcherImpl<const T&>(...));
///
/// make_matcher may create a Matcher that accepts its argument by value, which
/// leads to unnecessary copies & lack of support for non-copyable types.
#[inline]
pub unsafe fn make_matcher(ret: Ptr<Matcher<Ptr<f64>, f64>>, impl_: Ptr<MatcherInterface<Ptr<f64>>>) {
    ret.construct(impl_);
}

/// Creates a polymorphic matcher from its implementation.  This is
/// easier to use than the PolymorphicMatcher<Impl> constructor as it
/// doesn't require you to explicitly write the template argument, e.g.
///
///   make_polymorphic_matcher(foo);
/// vs
///   PolymorphicMatcher<TypeOfFoo>(foo);
#[inline]
pub unsafe fn make_polymorphic_matcher(impl_: Ptr<MatchesRegexMatcher>) -> PolymorphicMatcher<MatchesRegexMatcher> {
    PolymorphicMatcher::new(impl_)
}

impl ComparisonBase<string> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { rhs: string::new_copy(other.rhs.p()) } }
}

impl ComparisonBase<Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn from_ptrrtcvoid(rhs: Ptr<Ptr<rt::c_void>>) -> Self { Self { rhs: Ptr::null() } }

    #[inline]
    pub unsafe fn describe_to_ptrrtcvoid(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<Ptr<rt::c_void>>::desc()), c" ".p());
        universal_print_ptrrtcvoid(self.rhs.p(), os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_ptrrtcvoid(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<Ptr<rt::c_void>>::negated_desc()), c" ".p());
        universal_print_ptrrtcvoid(self.rhs.p(), os);
    }
}

impl ComparisonBase<FieldAccess> {
    #[inline]
    pub unsafe fn from_field_access(rhs: Ptr<FieldAccess>) -> Self { Self { rhs: *rhs } }

    #[inline]
    pub unsafe fn describe_to_field_access(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<FieldAccess>::desc()), c" ".p());
        universal_print::<_, UniversalPrinter>(self.rhs.p(), os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_field_access(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<FieldAccess>::negated_desc()), c" ".p());
        universal_print::<_, UniversalPrinter>(self.rhs.p(), os);
    }
}

impl ComparisonBase<pair<UseCounterFeature, i32>> {
    #[inline]
    pub unsafe fn describe_to_use_counter_feature(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<pair<UseCounterFeature, i32>>::desc()), c" ".p());
        universal_print_4(self.rhs.p(), os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_use_counter_feature(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<pair<UseCounterFeature, i32>>::negated_desc()), c" ".p());
        universal_print_4(self.rhs.p(), os);
    }
}

impl ComparisonBase<u8> {
    #[inline]
    pub unsafe fn describe_to_u8(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<u8>::desc()), c" ".p());
        universal_print_u8(self.rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_u8(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<u8>::negated_desc()), c" ".p());
        universal_print_u8(self.rhs, os);
    }
}

impl ComparisonBase<Handle_2<HeapObject>> {
    #[inline]
    pub unsafe fn describe_to_heap_object(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<Handle_2<HeapObject>>::desc()), c" ".p());
        universal_print_5(self.rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_heap_object(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<Handle_2<HeapObject>>::negated_desc()), c" ".p());
        universal_print_5(self.rhs, os);
    }
}

impl EqMatcher<string> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { base: ComparisonBase::<string>::new_copy(other.cast()) } }
}

impl EqMatcher<Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn from_ptrrtcvoid(rhs: Ptr<Ptr<rt::c_void>>) -> Self {
        Self { base: ComparisonBase::<Ptr<rt::c_void>>::from_ptrrtcvoid(rhs) }
    }
}

impl EqMatcher<FieldAccess> {
    #[inline]
    pub unsafe fn from_field_access(rhs: Ptr<FieldAccess>) -> Self {
        Self { base: ComparisonBase::<FieldAccess>::from_field_access(rhs) }
    }
}

impl MatchesRegexMatcher {
    /// Matches anything that can convert to std::string.
    ///
    /// This is a template, not just a plain function with const std::string&,
    /// because std::string_view has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain(&self, s: Ptr<string>, p2: Ptr<MatchResultListener>) -> bool {
        rt::scoped!(string, s2 = string::new_copy(s));
        if self.full_match {
            RE::full_match(s2.p(), self.regex.deref())
        } else {
            RE::partial_match(s2.p(), self.regex.deref())
        }
    }
}

pub unsafe fn contains_regex_str(regex: Ptr<i8>) -> PolymorphicMatcher<MatchesRegexMatcher> {
    let p = rt::operator_new(size_of::<RE>()).cast::<RE>();
    rt::scoped!(string, t = string::with_value(regex, rt::zeroed!(allocator<i8>)));
    p.construct(t.p());
    contains_regex(p)
}

pub unsafe fn contains_regex_string(regex: Ptr<string>) -> PolymorphicMatcher<MatchesRegexMatcher> {
    let p = rt::operator_new(size_of::<RE>()).cast::<RE>();
    rt::scoped!(string, t = string::new_copy(regex));
    p.construct(t.p());
    contains_regex(p)
}
